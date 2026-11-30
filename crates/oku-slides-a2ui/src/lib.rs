//! Oku Slides A2UI surfaces: the v0.9 messages the session sends to the UI.
//!
//! - [`ServerMessage`]: `createSurface`, `updateComponents`,
//!   `updateDataModel`, `deleteSurface`, in v0.9 format.
//! - [`Component`] / [`ComponentKind`]: the [`CATALOG_ID`] catalog (Column,
//!   Row, Card, Text, `TextField`, `RichTextField`, Stepper, Button, `ChoiceChips`,
//!   Slider, `ColorField`, Select, `ListTable`, `SlideThumb`, `ThemeChoice`, `DiffText`, Prompt,
//!   Timeline, Receipt, Disclosure, Badge, Markdown, Notice, `ChartData`, `TableData`, `DataList`,
//!   `DataSheet`, `TagList`), flat, linked by identifiers.
//! - [`SeriesSwatch`], [`RowColor`]: a colorable series, a waterfall row of a `ChartData`;
//!   [`DataRef`], [`DataChoice`]: the data a view shows and those it can switch to; [`DataRow`],
//!   [`DataUser`], [`DataState`]: the deck's data as its panel lists them; [`QueryView`]: a query
//!   data's SQL, state and inputs; [`TagRow`]: a tag of the deck.
//! - [`TimelineStep`] / [`ToolCallDetail`]: the steps of a turn and the detail of their tool calls.
//! - [`Dynamic`]: a literal value or a path (JSON Pointer) into the
//!   surface's data model.
//! - [`Action`]: the event a component sends; the UI handles it.
//! - [`examples`]: the playbook, every component in its variants (gallery, agent).
//! - [`ButtonBuilder`]: a button with its flags (`primary`, `danger`, `icon`).
//!
//! This crate only produces: the UI (`@a2ui/web_core`) validates the
//! messages against the catalog, described in zod in `ui/src/a2ui`.
//! Specification: <https://a2ui.org/specification/v0.9-a2ui/>.

mod action;
mod button;
mod component;
mod data;
mod list;
mod message;
mod playbook;
mod props;

pub use action::{Action, Dynamic, Event};
pub use button::ButtonBuilder;
pub use component::{Component, ComponentKind};
pub use data::{DataChoice, DataRef, DataRow, DataState, DataUser, QueryView, RowColor, SeriesSwatch, TagRow};
pub use list::{CellRef, ColumnKind, ListColumn, ListData, SubColumn, SubList, SubListFault};
pub use message::{
    CATALOG_ID, CreateSurface, DeleteSurface, ServerBody, ServerMessage, UpdateComponents, UpdateDataModel, Version,
};
pub use playbook::{
    ComponentReference, Example, ExampleReference, Group, PlaybookError, PropReference, agent_reference, examples,
    render_components,
};
pub use props::{
    ButtonIcon, ChoiceOption, DiffKind, DiffSegment, PromptDocument, PromptDocumentKind, PromptImage, SlideRef,
    StepStatus, TextVariant, TimelineStep, Tone, ToolCallDetail,
};

#[cfg(test)]
#[path = "catalog_schema_tests.rs"]
mod catalog_schema_tests;
