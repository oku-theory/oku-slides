//! Flat lists as views on deck data, at prepare time.
//!
//! The inline items a batch gives a flat list (one without a nested list column), or the schema
//! default of a list a created object leaves out, become a sealed `PutViewData` whose table has
//! one column per schema column, in schema order, and one row per item; the param becomes a
//! [`ListBinding`]. An `edit_list` of a bound list becomes an `edit_data` of its data.

use std::collections::{BTreeMap, BTreeSet};

use oku_slides_data::{ColumnType, DataCell, DataError, NewColumn, NewRow, NewTable, TableOp, valid_id};
use serde_json::{Map, Value};

use crate::error::{
    DataFault, IndexOutOfRangeSnafu, ItemNotFoundSnafu, ListBound, OpError, ParamTypeSnafu, Shape, UnknownParamSnafu,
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
    /// # Errors
    ///
    /// `op-data-list-too-large` past the list's item cap; `ListBound` below its `min` or past a cell's bound; a row
    /// that is not an object, an unknown column or a mistyped value.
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
        if rows.len() > spec.max_items() {
            return Err(DataFault::ListTooLarge { max: spec.max_items() }.into());
        }
        if rows.len() < spec.min {
            return Err(spec.refuse(ListBound::Minimum { min: spec.min }));
        }
        if rows.is_empty() {
            return Ok(None);
        }
        let columns = spec
            .columns
            .iter()
            .map(|c| Ok(NewColumn { id: None, name: c.name.clone(), ty: Some(column_type(&c.ty)?) }))
            .collect::<Result<Vec<_>, OpError>>()?;
        let mut seen = BTreeSet::new();
        let mut new_rows = Vec::with_capacity(rows.len());
        for row in rows {
            let Value::Object(mut obj) = row else {
                return Err(ParamTypeSnafu { param: spec.name, expected: Shape::Items.or_null() }.build().into());
            };
            // A missing or repeated id is drawn; an invalid one is refused, as by an insert.
            let id = match obj.remove("id") {
                None => None,
                Some(Value::String(id)) if !valid_id(&id) => return Err(DataError::id_invalid(&id).into()),
                Some(Value::String(id)) => seen.insert(id.clone()).then_some(id),
                Some(other) => return Err(DataError::id_invalid(&other.to_string()).into()),
            };
            if let Some(k) = obj.keys().find(|k| !spec.columns.iter().any(|c| c.name == **k)) {
                return Err(UnknownParamSnafu { widget: spec.name, param: k.as_str() }.build().into());
            }
            let mut cells = Vec::with_capacity(spec.columns.len());
            for c in spec.columns {
                let raw = obj.remove(&c.name).or_else(|| c.default.clone()).unwrap_or(Value::Null);
                let v = param_value(&c.ty, &c.name, raw)?;
                if v.as_ref().is_some_and(|v| !text_fits(&c.ty, v)) {
                    return Err(spec.refuse(ListBound::CellTooLong { column: c.name.clone() }));
                }
                cells.push(cell_of(v.as_ref())?);
            }
            new_rows.push(NewRow { id, cells });
        }
        let mut table =
            NewTable { generation: None, columns, rows: new_rows, base: None, overlay: imbl::OrdMap::new() };
        let (id, name) = self.draw(scratch, ids, target, spec.name, spec.name, &mut table)?;
        // `draw` gives every column an id.
        let fields: BTreeMap<String, String> = table
            .columns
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
        Ok(Some(ListBinding { data: id, fields }.to_value()))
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
