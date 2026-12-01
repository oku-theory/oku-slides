//! Flat lists as views on deck data, at prepare time.
//!
//! The inline items a batch gives a flat list (one without a nested list column), or the schema
//! default of a list a created object leaves out, become a sealed `PutViewData` whose table has
//! one column per schema column, in schema order, and one row per item; the param becomes a
//! [`ListBinding`]. An `edit_list` of a bound list becomes an `edit_data` of its data.

use std::collections::{BTreeMap, BTreeSet};

use oku_slides_data::limits::{MAX_COLUMNS, MAX_OVERLAY, MAX_ROWS, MAX_TEXT_BYTES};
use oku_slides_data::{ColumnType, DataCell, DataError, NewColumn, NewRow, NewTable, TableOp, clean_label, valid_id};
use oku_slides_i18n::Message;
use serde_json::{Map, Value};

use crate::error::{
    DataFault, IndexOutOfRangeSnafu, ItemNotFoundSnafu, ListBound, OpError, OpErrorKind, ParamTypeSnafu, Shape,
    UnknownParamSnafu, ValueReason,
};
use crate::list_binding::ListBinding;
use crate::model::Deck;
use crate::ops::{
    Fill, ListOp, ListPath, ListSpec, Op, Seal, Target, item_values, param_value, seed_row_ids, target_params,
    text_fits,
};
use crate::params::{ParamValue, Params};
use crate::prepare_view::Lifter;
use crate::rich_markdown::{markdown_to_paragraphs, paragraphs_to_markdown};
use crate::widget::{ParamSchema, ParamType, WidgetRegistry};
use oku_slides_data::IdGen;

impl<'a> Lifter<'a> {
    /// Lifts the flat lists of a created object's `params`: inline items, an empty list
    /// (removed), or with `defaults` the schema default of an absent one.
    #[expect(clippy::too_many_arguments, reason = "the walk state of one tree")]
    pub(crate) fn lists(
        &mut self,
        scratch: &Deck,
        ids: &mut IdGen<'_>,
        puts: &mut Vec<Op>,
        target: &Target,
        kind: &str,
        params: &mut Params,
        defaults: bool,
    ) -> Result<(), OpError> {
        let Some(schema) = self.registry.get(kind) else { return Ok(()) };
        for p in &schema.params {
            let Some(spec) = ListSpec::of(&p.name, &p.ty).filter(ListSpec::flat) else { continue };
            let rows = match params.get(&p.name) {
                Some(ParamValue::List(items)) => match serde_json::to_value(items) {
                    Ok(Value::Array(rows)) => rows,
                    _ => return Err(DataFault::Internal.into()),
                },
                // `[]` reads as empty rich text.
                Some(ParamValue::Rich(empty)) if empty.is_empty() => Vec::new(),
                None if defaults => match &p.default {
                    // Rows keep the ids Typst gives a default's items (`d0`, `d1`…).
                    Some(Value::Array(rows)) if !rows.is_empty() => seed_row_ids(rows.clone()),
                    _ => continue,
                },
                _ => continue,
            };
            match self.list_site(scratch, ids, puts, target, &spec, rows)? {
                Some(binding) => drop(params.set(p.name.clone(), ParamValue::Value(binding))),
                None => drop(params.remove(&p.name)),
            }
        }
        Ok(())
    }

    /// `set_param` of the inline items of a flat list: lifted, the value becomes the binding.
    #[expect(clippy::too_many_arguments, reason = "the scratch deck, id drawing and puts every lift borrows")]
    pub(crate) fn set_list(
        &mut self,
        scratch: &Deck,
        ids: &mut IdGen<'_>,
        puts: &mut Vec<Op>,
        target: &Target,
        param: &str,
        value: &mut Value,
    ) -> Result<(), OpError> {
        let Value::Array(rows) = value else { return Ok(()) };
        let Some(p) = self.param(scratch, target, param) else { return Ok(()) };
        let Some(spec) = ListSpec::of(&p.name, &p.ty).filter(ListSpec::flat) else { return Ok(()) };
        let rows = std::mem::take(rows);
        *value = self.list_site(scratch, ids, puts, target, &spec, rows)?.unwrap_or(Value::Null);
        Ok(())
    }

    /// The ops seeding the flat lists `target` lacks once `set_kind` made it a `kind` with
    /// list defaults: for each, a `PutViewData` then a `set_param` of its binding.
    pub(crate) fn seed_kind(
        &mut self,
        scratch: &Deck,
        ids: &mut IdGen<'_>,
        target: &Target,
    ) -> Result<Vec<Op>, OpError> {
        let Some((kind, params)) = target_params(scratch, target) else { return Ok(Vec::new()) };
        let mut lifted = params.clone();
        let mut puts = Vec::new();
        self.lists(scratch, ids, &mut puts, target, kind, &mut lifted, true)?;
        let mut out = Vec::with_capacity(2 * puts.len());
        for put in puts {
            let Op::PutViewData { param, .. } = &put else { return Err(DataFault::Internal.into()) };
            let Some(value) = lifted.value(param).cloned() else { return Err(DataFault::Internal.into()) };
            let set = Op::SetParam { target: target.clone(), param: param.clone(), value };
            out.extend([put, set]);
        }
        Ok(out)
    }

    /// `edit_list` of a flat list: of its data when bound, a lift when an insert starts it.
    ///
    /// `None` leaves the op as is: a nested list, or one the apply refuses.
    #[expect(clippy::too_many_arguments, reason = "the walk state of one op")]
    pub(crate) fn edit_list(
        &mut self,
        scratch: &Deck,
        ids: &mut IdGen<'_>,
        puts: &mut Vec<Op>,
        target: &Target,
        param: &str,
        change: &ListOp,
    ) -> Result<Option<Op>, OpError> {
        let Some(path) = ListPath::parse(param).filter(|p| p.nested.is_none()) else { return Ok(None) };
        let Some(p) = self.param(scratch, target, path.param) else { return Ok(None) };
        let Some(spec) = ListSpec::of(&p.name, &p.ty).filter(ListSpec::flat) else { return Ok(None) };
        let Some((_, params)) = target_params(scratch, target) else { return Ok(None) };
        match params.get(path.param) {
            Some(ParamValue::Value(v)) => match ListBinding::from_value(v) {
                Some(binding) => edit_data(scratch, &spec, &binding, change).map(Some),
                None => Ok(None),
            },
            None => match change {
                ListOp::Insert { index, id, values } => {
                    if let Some(index) = index.filter(|i| *i > 0) {
                        return Err(IndexOutOfRangeSnafu { index, len: 0_usize }.build().into());
                    }
                    if !valid_id(id) {
                        return Err(DataError::id_invalid(id).into());
                    }
                    let mut row = rich_values(&spec, values)?;
                    row.insert("id".to_owned(), Value::String(id.clone()));
                    let value = self.list_site(scratch, ids, puts, target, &spec, vec![Value::Object(row)])?;
                    let value = value.unwrap_or(Value::Null);
                    Ok(Some(Op::SetParam { target: target.clone(), param: path.param.to_owned(), value }))
                }
                ListOp::Remove { item } | ListOp::Move { item, .. } | ListOp::SetField { item, .. } => {
                    Err(ItemNotFoundSnafu { list: spec.name, item: item.as_str() }.build().into())
                }
            },
            Some(_) => Ok(None),
        }
    }

    /// The schema of the param `param` of an existing target.
    fn param(&self, scratch: &Deck, target: &Target, param: &str) -> Option<&'a ParamSchema> {
        let (kind, _) = target_params(scratch, target)?;
        let registry: &'a WidgetRegistry = self.registry;
        registry.get(kind)?.params.iter().find(|p| p.name == param)
    }

    /// Lifts the items `rows` of the flat list `spec` of `target`; the binding naming the data,
    /// or `None` for no item.
    ///
    /// A tolerant lift (a stored deck's own lists) keeps what a batch would be refused: the
    /// items past the list's bounds, a drawn id for an invalid or repeated one, an unknown key as
    /// a text column the binding leaves unmapped, an out-of-range value as is, and a mistyped
    /// value as text: in its own column for a text field, in an unmapped `<column>_text` column
    /// beside a number or flag one. Each change it makes is a warning.
    ///
    /// # Errors
    ///
    /// `op-data-list-too-large` past the list's item cap (tolerant: past the data's row cap);
    /// `ListBound` below its `min` or past a cell's bound (tolerant: a text past the data's cap,
    /// an unknown key that is no valid column name, or more columns than the data holds);
    /// a row that is not an object; an unknown column or a mistyped value (except tolerant).
    #[expect(clippy::too_many_arguments, reason = "the scratch deck, id drawing and puts every lift borrows")]
    fn list_site(
        &mut self,
        scratch: &Deck,
        ids: &mut IdGen<'_>,
        puts: &mut Vec<Op>,
        target: &Target,
        spec: &ListSpec<'_>,
        rows: Vec<Value>,
    ) -> Result<Option<Value>, OpError> {
        let max = if self.tolerant { MAX_ROWS } else { spec.max_items() };
        if rows.len() > max {
            return Err(DataFault::ListTooLarge { max }.into());
        }
        if rows.len() < spec.min && !self.tolerant {
            return Err(spec.refuse(ListBound::Minimum { min: spec.min }));
        }
        if rows.is_empty() {
            return Ok(None);
        }
        let mut columns = spec
            .columns
            .iter()
            .map(|c| Ok(NewColumn { id: None, name: c.name.clone(), ty: Some(column_type(&c.ty)?) }))
            .collect::<Result<Vec<_>, OpError>>()?;
        let Read { mut rows, stale, as_text, spilled, redrawn } = self.read_rows(spec, rows)?;
        let schema = columns.len();
        let (kept, spilled) = tolerated_columns(spec, &mut columns, &mut rows, &stale, spilled)?;
        if self.tolerant {
            for row in &rows {
                for (cell, c) in row.cells.iter().zip(&columns) {
                    if matches!(cell, DataCell::Text(t) if t.len() > MAX_TEXT_BYTES) {
                        return Err(spec.refuse(ListBound::CellTooLong { column: c.name.clone() }));
                    }
                }
            }
        }
        // Per mistyped column, in schema order, the column its values were kept in as text.
        let texts: BTreeMap<usize, String> =
            as_text.into_iter().map(|i| (i, columns[i].name.clone())).chain(spilled).collect();
        let mut table = NewTable { generation: None, columns, rows, base: None, overlay: imbl::OrdMap::new() };
        let (id, name) = self.draw(scratch, ids, target, spec.name, spec.name, &mut table)?;
        // `draw` gives every column an id.
        let fields: BTreeMap<String, String> = table.columns[..schema]
            .iter()
            .map(|c| c.id.clone().map(|id| (c.name.clone(), id)).ok_or_else(|| OpError::from(DataFault::Internal)))
            .collect::<Result<_, _>>()?;
        puts.push(Op::PutViewData {
            target: target.clone(),
            param: spec.name.to_owned(),
            id: id.clone(),
            name,
            label: None,
            table,
            seal: Seal::sealed(),
        });
        for column in kept {
            let message = Message::new("issue-list-lift-column-kept").arg("param", spec.name).arg("column", column);
            self.push_warning(target, message);
        }
        for (i, kept) in texts {
            let message = Message::new("issue-list-lift-column-text")
                .arg("param", spec.name)
                .arg("column", spec.columns[i].name.clone())
                .arg("kept", kept);
            self.push_warning(target, message);
        }
        if redrawn > 0 {
            self.push_warning(
                target,
                Message::new("issue-list-lift-ids-redrawn").arg("param", spec.name).arg("count", redrawn),
            );
        }
        Ok(Some(ListBinding { data: id, fields }.to_value()))
    }

    /// The rows of the items `rows` of the flat list `spec`, one cell per schema column.
    ///
    /// # Errors
    ///
    /// As [`Self::list_site`], but the data caps.
    fn read_rows(&self, spec: &ListSpec<'_>, rows: Vec<Value>) -> Result<Read, OpError> {
        let mut seen = BTreeSet::new();
        let text_field: Vec<bool> =
            spec.columns.iter().map(|c| Ok(column_type(&c.ty)? == ColumnType::Text)).collect::<Result<_, OpError>>()?;
        let mut read = Read {
            rows: Vec::with_capacity(rows.len()),
            stale: Vec::with_capacity(rows.len()),
            as_text: BTreeSet::new(),
            spilled: BTreeMap::new(),
            redrawn: 0,
        };
        for row in rows {
            let Value::Object(mut obj) = row else {
                return Err(ParamTypeSnafu { param: spec.name, expected: Shape::Items.or_null() }.build().into());
            };
            // A missing or repeated id is drawn; an invalid one is refused, as by an insert, or
            // drawn by a tolerant lift.
            let id = match obj.remove("id") {
                Some(Value::String(id)) if valid_id(&id) && seen.insert(id.clone()) => Some(id),
                Some(_) if self.tolerant => {
                    read.redrawn += 1;
                    None
                }
                Some(Value::String(id)) if !valid_id(&id) => return Err(DataError::id_invalid(&id).into()),
                None | Some(Value::String(_)) => None,
                Some(other) => return Err(DataError::id_invalid(&other.to_string()).into()),
            };
            if !self.tolerant
                && let Some(k) = obj.keys().find(|k| !spec.columns.iter().any(|c| c.name == **k))
            {
                return Err(UnknownParamSnafu { widget: spec.name, param: k.as_str() }.build().into());
            }
            let mut cells = Vec::with_capacity(spec.columns.len());
            for (i, c) in spec.columns.iter().enumerate() {
                let raw = obj.remove(&c.name).or_else(|| c.default.clone()).unwrap_or(Value::Null);
                let cell = match param_value(&c.ty, &c.name, raw.clone()) {
                    Ok(v) if v.as_ref().is_some_and(|v| !text_fits(&c.ty, v)) && !self.tolerant => {
                        return Err(spec.refuse(ListBound::CellTooLong { column: c.name.clone() }));
                    }
                    Ok(v) => cell_of(v.as_ref())?,
                    Err(e) if !self.tolerant => return Err(e),
                    Err(e)
                        if e.kind() == OpErrorKind::ChoiceOutOfRange
                            || e.value_reason() == Some(ValueReason::OutOfBounds) =>
                    {
                        raw_cell(&raw)
                    }
                    Err(_) if text_field[i] => {
                        read.as_text.insert(i);
                        stale_text(&raw)
                    }
                    Err(_) => {
                        read.spilled.entry(i).or_default().push((read.rows.len(), stale_text(&raw)));
                        DataCell::Null
                    }
                };
                cells.push(cell);
            }
            read.stale.push(obj);
            read.rows.push(NewRow { id, cells });
        }
        Ok(read)
    }
}

/// The items of a flat list read as rows, and what a tolerant lift changed in them.
struct Read {
    /// One row per item, one cell per schema column.
    rows: Vec<NewRow>,
    /// Per item, its keys the schema does not know (tolerant only).
    stale: Vec<Map<String, Value>>,
    /// The text schema columns holding a mistyped value, kept as text in place.
    as_text: BTreeSet<usize>,
    /// Per number or flag schema column, the row and text of each value it could not hold.
    spilled: BTreeMap<usize, Vec<(usize, DataCell)>>,
    /// The item ids redrawn.
    redrawn: usize,
}

/// Appends to `columns` a text column per key of `stale` they lack, in first-seen order, then
/// one per column of `spilled` for its values, with their cells in `rows`.
///
/// Returns the names of the columns of `stale`, and per column of `spilled` the name of its own.
///
/// # Errors
///
/// `ListBound` for a key that is no valid column name, or for more columns than the data may
/// hold, both checked before any column or cell is added.
fn tolerated_columns(
    spec: &ListSpec<'_>,
    columns: &mut Vec<NewColumn>,
    rows: &mut [NewRow],
    stale: &[Map<String, Value>],
    spilled: BTreeMap<usize, Vec<(usize, DataCell)>>,
) -> Result<(Vec<String>, BTreeMap<usize, String>), OpError> {
    let schema = columns.len();
    let mut names: BTreeSet<String> = columns.iter().map(|c| c.name.clone()).collect();
    let mut kept = Vec::new();
    // Each row holds a cell per column: past `MAX_OVERLAY / rows` the data would be refused at
    // apply, after every cell was built.
    let cap = MAX_COLUMNS.min(MAX_OVERLAY / rows.len().max(1));
    for key in stale.iter().flat_map(Map::keys) {
        if names.contains(key) {
            continue;
        }
        // Checked before any warning names it: it would reach logs and the CLI's stderr as is.
        if clean_label(key) != *key {
            return Err(spec.refuse(ListBound::FieldNameInvalid));
        }
        if schema + kept.len() + 1 + spilled.len() > cap {
            return Err(spec.refuse(ListBound::TooManyFields { max: cap }));
        }
        names.insert(key.clone());
        kept.push(key.clone());
    }
    if !spilled.is_empty() && schema + kept.len() + spilled.len() > cap {
        return Err(spec.refuse(ListBound::TooManyFields { max: cap }));
    }
    columns.extend(kept.iter().map(|name| NewColumn { id: None, name: name.clone(), ty: Some(ColumnType::Text) }));
    for (row, obj) in rows.iter_mut().zip(stale) {
        row.cells.extend(kept.iter().map(|name| obj.get(name).map_or(DataCell::Null, stale_text)));
    }
    let mut beside = BTreeMap::new();
    for (i, texts) in spilled {
        let name = free_name(&names, &format!("{}_text", columns[i].name));
        names.insert(name.clone());
        columns.push(NewColumn { id: None, name: name.clone(), ty: Some(ColumnType::Text) });
        for row in rows.iter_mut() {
            row.cells.push(DataCell::Null);
        }
        let at = columns.len() - 1;
        for (r, text) in texts {
            rows[r].cells[at] = text;
        }
        beside.insert(i, name);
    }
    Ok((kept, beside))
}

/// `base` if `taken` lacks it, else the first free `base_2`, `base_3`…
fn free_name(taken: &BTreeSet<String>, base: &str) -> String {
    if !taken.contains(base) {
        return base.to_owned();
    }
    let mut n = 2_usize;
    loop {
        let name = format!("{base}_{n}");
        if !taken.contains(&name) {
            return name;
        }
        n += 1;
    }
}

/// The `edit_data` of the data `binding` names for the list edit `change`.
///
/// Positions count the rows the list shows: the first [`ListSpec::max_items`].
///
/// # Errors
///
/// `op-data-derived` over a query; `data-no-row` for an item the data lacks; `data-id-invalid`
/// or `data-id-taken` for an inserted id; the list's bounds; a mistyped value.
fn edit_data(scratch: &Deck, spec: &ListSpec<'_>, binding: &ListBinding, change: &ListOp) -> Result<Op, OpError> {
    let data =
        scratch.data.get(&binding.data).ok_or_else(|| DataFault::Missing { data: binding.data.as_str().to_owned() })?;
    let Some(table) = data.table() else { return Err(OpError::data_derived(binding.data.as_str())) };
    let shown: Vec<&str> = table.rows.iter().take(spec.max_items()).collect();
    let row = |item: &str| -> Result<String, OpError> {
        if table.rows.contains(item) { Ok(item.to_owned()) } else { Err(DataError::no_row(item).into()) }
    };
    let change = match change {
        ListOp::Insert { index, id, values } => {
            if !valid_id(id) {
                return Err(DataError::id_invalid(id).into());
            }
            if table.rows.contains(id) {
                return Err(DataError::id_taken(id).into());
            }
            if shown.len() >= spec.max_items() {
                return Err(spec.refuse(ListBound::Full { max: spec.max_items() }));
            }
            let at = index.unwrap_or(shown.len());
            if at > shown.len() {
                return Err(IndexOutOfRangeSnafu { index: at, len: shown.len() }.build().into());
            }
            let values = item_values(spec, &rich_values(spec, values)?, Fill::New)?;
            let mut cells = BTreeMap::new();
            for (name, v) in values.iter() {
                if let Some(column) = binding.fields.get(name) {
                    cells.insert(column.clone(), cell_of(Some(v))?);
                }
            }
            let after = at.checked_sub(1).map(|i| shown[i].to_owned());
            TableOp::InsertRow { id: Some(id.clone()), after, cells }
        }
        ListOp::Remove { item } => {
            let row = row(item)?;
            if shown.len() <= spec.min {
                return Err(spec.refuse(ListBound::Minimum { min: spec.min }));
            }
            TableOp::RemoveRow { row }
        }
        ListOp::Move { item, to } => {
            let row = row(item)?;
            let rest: Vec<&str> = shown.iter().copied().filter(|r| *r != row).collect();
            if *to > rest.len() {
                return Err(IndexOutOfRangeSnafu { index: *to, len: shown.len() }.build().into());
            }
            let after = to.checked_sub(1).map(|i| rest[i].to_owned());
            TableOp::MoveRow { row, after }
        }
        ListOp::SetField { item, field, value } => {
            let row = row(item)?;
            let c = spec.column(field)?;
            let column = binding.fields.get(field).ok_or_else(|| OpError::from(DataError::no_column(field)))?;
            let value = cell_of(spec.cell(c, rich_input(c, value.clone())?)?.as_ref())?;
            TableOp::SetCell { row, column: column.clone(), value }
        }
    };
    Ok(Op::EditData { data: binding.data.clone(), change })
}

/// A rich value given as markdown, as the paragraphs it parses to; any other value as is.
fn rich_input(c: &ParamSchema, value: Value) -> Result<Value, OpError> {
    match (&c.ty, value) {
        (ParamType::Rich, Value::String(md)) => {
            let paragraphs = markdown_to_paragraphs(&md)?;
            serde_json::to_value(paragraphs).map_err(|_| DataFault::Internal.into())
        }
        (_, value) => Ok(value),
    }
}

/// `values` with each markdown string of a rich column parsed, as by [`rich_input`].
fn rich_values(spec: &ListSpec<'_>, values: &Map<String, Value>) -> Result<Map<String, Value>, OpError> {
    values
        .iter()
        .map(|(name, value)| {
            let value = match spec.columns.iter().find(|c| c.name == *name) {
                Some(c) => rich_input(c, value.clone())?,
                None => value.clone(),
            };
            Ok((name.clone(), value))
        })
        .collect()
}

/// The data column type of a flat list column: text, number or bool.
fn column_type(ty: &ParamType) -> Result<ColumnType, OpError> {
    match ty {
        ParamType::Plain | ParamType::Choice { .. } | ParamType::Asset | ParamType::Rich => Ok(ColumnType::Text),
        ParamType::Flag => Ok(ColumnType::Bool),
        ParamType::Number { .. } => Ok(ColumnType::Number),
        ParamType::Slot { .. } | ParamType::Grid | ParamType::Host { .. } | ParamType::List { .. } => {
            Err(DataFault::Internal.into())
        }
    }
}

/// The text cell of a value a tolerant lift keeps as is: a string, else its compact JSON;
/// `null` stays empty.
fn stale_text(v: &Value) -> DataCell {
    match v {
        Value::Null => DataCell::Null,
        Value::String(s) => DataCell::Text(s.clone()),
        other => DataCell::Text(other.to_string()),
    }
}

/// The cell of a value out of its field's range, kept as is: a string as text, a number as a
/// number, anything else as [`stale_text`].
fn raw_cell(v: &Value) -> DataCell {
    match v {
        Value::Number(n) => n.as_f64().map_or_else(|| stale_text(v), DataCell::Number),
        other => stale_text(other),
    }
}

/// The data cell of a converted list value: rich text as its markdown.
fn cell_of(v: Option<&ParamValue>) -> Result<DataCell, OpError> {
    Ok(match v {
        None => DataCell::Null,
        Some(ParamValue::Text(s)) => DataCell::Text(s.clone()),
        Some(ParamValue::Rich(ps)) => DataCell::Text(paragraphs_to_markdown(ps)),
        Some(ParamValue::Value(Value::Bool(b))) => DataCell::Bool(*b),
        Some(ParamValue::Value(Value::Number(n))) => {
            DataCell::Number(n.as_f64().ok_or_else(|| OpError::from(DataFault::Internal))?)
        }
        Some(_) => return Err(DataFault::Internal.into()),
    })
}

#[cfg(test)]
#[path = "prepare_list_tests.rs"]
mod prepare_list_tests;
