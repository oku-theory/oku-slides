//! Columns of a `ListTable`, its nested list, checked when read, and the data it shows.

use serde::{Deserialize, Serialize};

use crate::{Action, DataChoice, props::ChoiceOption};

/// The data a [`ComponentKind::ListTable`](crate::ComponentKind::ListTable) shows: its header.
///
/// The UI writes the picked data id into the table's `change`, then `bind_action` fires.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListData {
    /// The data's name, unique in the deck: the current one among `choices` has it.
    pub name: String,
    /// The views that show it, this one included, as labels: the first [`Self::VIEWS_MAX`].
    pub views: Vec<String>,
    /// How many views show it, `views` past its cap included.
    pub view_count: u32,
    /// The data the list can switch to, the current one included.
    pub choices: Vec<DataChoice>,
    /// True when the data is a query's result: its items cannot be edited.
    pub read_only: bool,
    /// The cells their field refuses, which the slide leaves out: the first [`Self::INVALID_MAX`].
    pub invalid: Vec<CellRef>,
    /// How many cells their field refuses, `invalid` past its cap included.
    pub invalid_count: u32,
    /// Sent after the picked data id is written into `change`.
    pub bind_action: Action,
}

impl ListData {
    /// Most views a header lists, as the UI schema allows.
    pub const VIEWS_MAX: usize = 64;
    /// Most data a header offers, as the UI schema allows.
    pub const CHOICES_MAX: usize = 256;
    /// Most refused cells a header lists, as the UI schema allows.
    pub const INVALID_MAX: usize = 256;
}

/// A cell of a [`ListData`]'s list: its row id and its column key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CellRef {
    /// Row id.
    pub row: String,
    /// Column key, as [`ListColumn::key`].
    pub column: String,
}

impl CellRef {
    /// Most characters of a row id or a column key, as the UI schema allows.
    pub const ID_MAX: usize = 256;
}

/// A column of a [`ComponentKind::ListTable`](crate::ComponentKind::ListTable): the item key, its
/// label and its input.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListColumn {
    /// Key of the item field shown in the column.
    pub key: String,
    /// Column header.
    pub label: String,
    /// Column input.
    pub kind: ColumnKind,
    /// Options of a `select` column.
    #[serde(default)]
    pub options: Vec<ChoiceOption>,
    /// Columns, bounds and label of a `list` column (nested list, one level).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<Box<SubList>>,
}

/// The nested list of a `list` column.
///
/// It holds its columns (never `list`: a single level), its bounds
/// (`min` ≤ `max`) and the name of one of its items.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields, try_from = "SubListRaw")]
pub struct SubList {
    /// The columns of the detail table, with no `list` column.
    pub columns: Vec<SubColumn>,
    /// Minimum number of items.
    pub min: u32,
    /// Maximum number of items, at least `min`; absent: no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
    /// Name of one item, for the add and remove buttons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_label: Option<String>,
}

/// A column of a nested list: like [`ListColumn`], without a nested list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SubColumn {
    /// Key of the item field shown in the column.
    pub key: String,
    /// Column header.
    pub label: String,
    /// Column input, never `list`.
    pub kind: ColumnKind,
    /// Options of a `select` column.
    #[serde(default)]
    pub options: Vec<ChoiceOption>,
}

/// A nested list as it arrives, checked into a [`SubList`].
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SubListRaw {
    /// The columns of the detail table, with no `list` column.
    columns: Vec<SubColumn>,
    /// Minimum number of items.
    min: u32,
    /// Maximum number of items, at least `min`; absent: no limit.
    #[serde(default)]
    max: Option<u32>,
    /// Name of one item, for the add and remove buttons.
    #[serde(default)]
    item_label: Option<String>,
}

/// Rejection of a [`SubList`]: a `list` column (two levels), or `max` below `min`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubListFault {
    /// A column of the nested list is itself a list.
    NestedList,
    /// `max` is below `min`.
    MaxBelowMin,
}

impl std::fmt::Display for SubListFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SubListFault::NestedList => "a nested list column cannot be a list",
            SubListFault::MaxBelowMin => "nested list max below min",
        })
    }
}

impl TryFrom<SubListRaw> for SubList {
    type Error = SubListFault;

    fn try_from(r: SubListRaw) -> Result<Self, Self::Error> {
        SubList::new(r.columns, r.min, r.max, r.item_label)
    }
}

impl SubList {
    /// The nested list, checked: no `list` column, `max` at least `min`.
    ///
    /// # Errors
    ///
    /// [`SubListFault::NestedList`] if a column is a `list`, [`SubListFault::MaxBelowMin`]
    /// if `max` is below `min`.
    pub fn new(
        columns: Vec<SubColumn>,
        min: u32,
        max: Option<u32>,
        item_label: Option<String>,
    ) -> Result<Self, SubListFault> {
        if columns.iter().any(|c| c.kind == ColumnKind::List) {
            return Err(SubListFault::NestedList);
        }
        if max.is_some_and(|m| m < min) {
            return Err(SubListFault::MaxBelowMin);
        }
        Ok(Self { columns, min, max, item_label })
    }
}

/// Input of a list column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    /// Single-line text.
    Text,
    /// Paragraphs, edited in a popover.
    Rich,
    /// Number.
    Number,
    /// Checkbox.
    Flag,
    /// Dropdown list of `options`.
    Select,
    /// Asset identifier, read-only.
    Asset,
    /// Nested list: its items are edited in a detail table (see [`SubList`]).
    List,
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
