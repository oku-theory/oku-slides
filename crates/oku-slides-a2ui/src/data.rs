//! Data components, host only: a chart's or a table's (`ChartData`, `TableData`), the deck's
//! data list (`DataList`) and one data's rows (`DataSheet`), a query's with its SQL ([`QueryView`]).
//!
//! The session builds them from the deck; the UI writes a change at the model's `edit` path,
//! then sends the action, which the session applies as one undoable op.

use serde::{Deserialize, Serialize};

/// A series that can be colored: its name (its column header), its own and automatic colors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeriesSwatch {
    /// The series name, read in its column header.
    pub name: String,
    /// Its own `#rrggbb` color; absent: the theme palette.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The color it takes without its own, as `#rrggbb`; absent: none to show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<String>,
}

/// A waterfall row that can be colored: its id, its own color and the one it takes without.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RowColor {
    /// The row's id, one of the `ChartData`'s `row_ids`.
    pub row: String,
    /// Its own `#rrggbb` color; absent: the color of its kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The color it takes without its own, as `#rrggbb`; absent: none to show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<String>,
}

/// The data a view shows: what the pane names, and how many views share it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DataRef {
    /// The data's id, which a `bind` edit names.
    pub id: String,
    /// Its name, unique in the deck.
    pub name: String,
    /// Its display label, shown instead of the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The views that show it, this one included.
    pub users: usize,
}

/// A data the view can switch to (it holds every column the view reads), or a query's input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DataChoice {
    /// The data's id, which a `bind` edit names.
    pub id: String,
    /// Its name, unique in the deck.
    pub name: String,
    /// Its display label, shown instead of the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// A data of the deck, as the data panel lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DataRow {
    /// The data's id, which the panel's actions name; unique in the list.
    pub id: String,
    /// Its name, unique in the deck.
    pub name: String,
    /// Its display label, shown instead of the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// What makes its rows: `manual` (typed in or imported) or `query` (a SQL over other data).
    pub kind: String,
    /// Its number of columns; a query's ready result's, else 0.
    pub columns: u32,
    /// Its number of rows; a query's ready result's, else 0.
    pub rows: u32,
    /// The views that show it, in document order.
    pub users: Vec<DataUser>,
    /// A query's result state; absent for a data entered by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<DataState>,
    /// The refusal of the panel's last action on it, localized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// A view showing a data: its element and how the panel names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DataUser {
    /// The slide that holds the view.
    pub slide: String,
    /// The element; the slide id for a slide param.
    pub element: String,
    /// Its localized label.
    pub label: String,
}

/// The state of a query's result for its current inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum DataState {
    /// Being computed.
    Pending,
    /// Computed: its rows can be read.
    Ready,
    /// Refused or failed: see the error.
    Failed,
}

/// A query data as its sheet shows it: its SQL, its result's state and the data it reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QueryView {
    /// The SQL, which a `set-query` edit replaces.
    pub sql: String,
    /// Its result's state.
    pub state: DataState,
    /// Why it failed, localized; only when `failed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The deck's data it reads, by name.
    pub inputs: Vec<DataChoice>,
}

#[cfg(test)]
#[path = "data_tests.rs"]
mod tests;

/// A tag of the deck, as the data panel lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TagRow {
    /// The tag's id, which `remove-tag` names; unique in the list.
    pub id: String,
    /// Its name, unique in the deck.
    pub name: String,
    /// When it was tagged, RFC 3339 in UTC; absent when it cannot be written so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Whether this copy holds the history it points to; `false`: a read at it fails here.
    pub readable: bool,
    /// Whether `PREVIOUS` reads this tag now.
    pub previous: bool,
}
