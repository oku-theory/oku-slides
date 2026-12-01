//! A flat list param bound to a deck data: `{data, fields}`, each schema column of the item
//! mapped to a data column id.
//!
//! Matched by name when bound, stored by id so a renamed column keeps the view. Over a query
//! data the ids are its result's column names.

use std::collections::BTreeMap;

use oku_slides_data::{Column, ColumnType, DataCell, DataError, DataId, limits::MAX_COLUMNS};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{DataFault, OpError};
use crate::model::Deck;
use crate::ops::ListSpec;
use crate::params::{ParamValue, Params};
use crate::widget::{ParamSchema, ParamType, WidgetSchema};

/// The value of a list param bound to a data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListBinding {
    /// The data whose rows are the items.
    pub data: DataId,
    /// The data column id of each schema column, by schema column name.
    pub fields: BTreeMap<String, String>,
}

impl ListBinding {
    /// The binding `value` holds; `None` when it is not one: another shape, an unknown key, or
    /// more fields than a data has columns (each field names a distinct column).
    #[must_use]
    pub fn from_value(value: &Value) -> Option<Self> {
        if value.get("fields").and_then(Value::as_object).is_some_and(|f| f.len() > MAX_COLUMNS) {
            return None;
        }
        Self::deserialize(value).ok()
    }

    /// The param value of the binding, as [`from_value`](Self::from_value) reads it.
    pub(crate) fn to_value(&self) -> Value {
        let fields: Map<String, Value> =
            self.fields.iter().map(|(name, id)| (name.clone(), Value::String(id.clone()))).collect();
        let mut value = Map::new();
        value.insert("data".to_owned(), Value::String(self.data.as_str().to_owned()));
        value.insert("fields".to_owned(), Value::Object(fields));
        Value::Object(value)
    }
}

/// What a schema column of a bound list reads from its data column, as a refusal names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldKind {
    /// Plain, choice and asset columns: text or dates.
    TextOrDate,
    /// Rich columns: text.
    Text,
    /// Flag columns: true or false.
    Bool,
    /// Number columns: numbers or integers.
    Number,
}

impl FieldKind {
    /// The kind of a schema column of type `ty`; none for a nested list, which no data maps.
    pub(crate) fn of(ty: &ParamType) -> Option<Self> {
        match ty {
            ParamType::Plain | ParamType::Choice { .. } | ParamType::Asset => Some(FieldKind::TextOrDate),
            ParamType::Rich => Some(FieldKind::Text),
            ParamType::Flag => Some(FieldKind::Bool),
            ParamType::Number { .. } => Some(FieldKind::Number),
            ParamType::Slot { .. } | ParamType::Grid | ParamType::Host { .. } | ParamType::List { .. } => None,
        }
    }

    /// The data column types this kind reads.
    fn types(self) -> &'static [ColumnType] {
        match self {
            FieldKind::TextOrDate => &[ColumnType::Text, ColumnType::Date],
            FieldKind::Text => &[ColumnType::Text],
            FieldKind::Bool => &[ColumnType::Bool],
            FieldKind::Number => &[ColumnType::Number, ColumnType::Integer],
        }
    }

    /// Whether this kind reads a data column of type `ty`.
    pub(crate) fn reads(self, ty: ColumnType) -> bool {
        self.types().contains(&ty)
    }

    /// The Fluent selector of the kind, for `op-data-list-column`.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            FieldKind::TextOrDate => "text-or-date",
            FieldKind::Text => "text",
            FieldKind::Bool => "bool",
            FieldKind::Number => "number",
        }
    }
}

/// The kind of each column of `item`, in order.
///
/// # Errors
///
/// `op-data-list-nested` for the first nested list column: a list holding one stays inline.
fn kinds(item: &[ParamSchema]) -> Result<Vec<(&ParamSchema, FieldKind)>, OpError> {
    item.iter()
        .map(|c| match FieldKind::of(&c.ty) {
            Some(kind) => Ok((c, kind)),
            None => Err(DataFault::ListNested { column: c.name.clone() }.into()),
        })
        .collect()
}

/// Refuses a list of columns `item` that no data may show.
///
/// # Errors
///
/// `op-data-list-nested` for the first nested list column.
pub(crate) fn check_item(item: &[ParamSchema]) -> Result<(), OpError> {
    kinds(item).map(drop)
}

/// Whether the binding `value` fits a list of columns `item`: none nested, and each field
/// names one of them.
pub(crate) fn fits_item(item: &[ParamSchema], value: &Value) -> bool {
    check_item(item).is_ok()
        && ListBinding::from_value(value)
            .is_some_and(|b| b.fields.keys().all(|name| item.iter().any(|c| c.name == *name)))
}

/// The field map binding a list of columns `item` to a data of columns `columns`: each schema
/// column to the data column of its name, which must have a compatible type.
///
/// # Errors
///
/// `op-data-list-nested` when `item` has a nested list column; `op-data-list-column` for the
/// first schema column without such a data column.
pub fn list_fields(item: &[ParamSchema], columns: &[Column]) -> Result<BTreeMap<String, String>, OpError> {
    kinds(item)?
        .into_iter()
        .map(|(c, kind)| {
            columns
                .iter()
                .find(|col| col.name == c.name && kind.reads(col.ty))
                .map(|col| (c.name.clone(), col.id.clone()))
                .ok_or_else(|| DataFault::ListColumn { column: c.name.clone(), kind }.into())
        })
        .collect()
}

/// Checks that each field of `fields` names a data column of `columns` the schema column reads.
///
/// # Errors
///
/// `data-no-column` for a field id the data lacks; `op-data-list-column` for one of another
/// type; `op-data-list-nested` when `item` has a nested list column.
pub(crate) fn check_fields(
    item: &[ParamSchema],
    fields: &BTreeMap<String, String>,
    columns: &[Column],
) -> Result<(), OpError> {
    for (c, kind) in kinds(item)? {
        let Some(id) = fields.get(&c.name) else { continue };
        let Some(col) = columns.iter().find(|col| col.id == *id) else {
            return Err(DataError::no_column(id).into());
        };
        if !kind.reads(col.ty) {
            return Err(DataFault::ListColumn { column: c.name.clone(), kind }.into());
        }
    }
    Ok(())
}

/// The data a list of columns `item` may be bound to, in id order: its current data, then
/// each whole data whose columns pass [`list_fields`]. A query data, whose columns only the
/// session knows, and a truncated data, which `bind_data` refuses, are left out.
#[must_use]
pub fn list_bind_choices(deck: &Deck, item: &[ParamSchema], current: Option<&ListBinding>) -> Vec<DataId> {
    deck.data
        .iter()
        .filter(|(id, data)| {
            current.is_some_and(|b| b.data == **id)
                || (!deck.truncated.contains(*id)
                    && data.table().is_some_and(|t| list_fields(item, &t.columns).is_ok()))
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// The asset ids in the cells the bound lists of `params` map to an `asset` field.
///
/// Only the cells the deck holds count: every cell of a manual data, the overlay of a based one.
/// A base cell is read by the render worker alone, so an asset only a base cell names is not
/// listed. A query data holds no cells.
pub(crate) fn bound_asset_refs<'d>(deck: &'d Deck, schema: &WidgetSchema, params: &Params) -> Vec<&'d str> {
    bound_text_cells(deck, schema, params, &ParamType::Asset)
}

/// The text of the cells the bound lists of `params` map to a field of type `ty`, from the cells
/// the deck holds (see [`bound_asset_refs`]).
pub(crate) fn bound_text_cells<'d>(
    deck: &'d Deck,
    schema: &WidgetSchema,
    params: &Params,
    ty: &ParamType,
) -> Vec<&'d str> {
    let mut out = Vec::new();
    for p in &schema.params {
        let Some(spec) = ListSpec::of(&p.name, &p.ty).filter(ListSpec::flat) else { continue };
        let Some(ParamValue::Value(value)) = params.get(&p.name) else { continue };
        let Some(binding) = ListBinding::from_value(value) else { continue };
        let Some(table) = deck.data.get(&binding.data).and_then(|d| d.table()) else { continue };
        for column in spec.columns.iter().filter(|c| c.ty == *ty) {
            let Some(id) = binding.fields.get(&column.name) else { continue };
            out.extend(table.cells.iter().filter(|(k, _)| k.column == *id).filter_map(|(_, cell)| match cell {
                DataCell::Text(text) => Some(text.as_str()),
                _ => None,
            }));
        }
    }
    out
}

#[cfg(test)]
#[path = "list_binding_tests.rs"]
mod list_binding_tests;
