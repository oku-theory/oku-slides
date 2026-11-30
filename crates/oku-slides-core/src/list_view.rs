//! Bound list views resolved into the inline item tree Typst reads.
//!
//! The render (and the session) reads each planned list view into [`ResolvedLists`];
//! [`fill_lists`] then puts the items in place of the bindings. A data cell becomes an item
//! field only through [`list_cell`], which applies the column param's checks: an invalid cell
//! is left out, never defaulted.

use std::borrow::Cow;
use std::collections::BTreeMap;

use oku_slides_data::{ColumnType, DataCell};
use serde_json::Value;

use crate::data_users::ViewRef;
use crate::list_binding::{FieldKind, ListBinding};
use crate::model::Deck;
use crate::ops::{ListSpec, PLAIN_MAX, text_fits};
use crate::params::{ListItem, ParamValue, Params};
use crate::rich_markdown::markdown_to_paragraphs;
use crate::widget::{ParamSchema, ParamType, WidgetRegistry};

/// A list view, without its columns: the slide, the param's owner and the param.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ViewKey {
    /// Slide id.
    pub slide: String,
    /// Element id, or the slide id for a slide param.
    pub element: String,
    /// List param name.
    pub param: String,
}

impl ViewKey {
    /// The key of `view`.
    #[must_use]
    pub fn of(view: &ViewRef) -> Self {
        Self { slide: view.slide.clone(), element: view.element.clone(), param: view.param.clone() }
    }
}

/// What a bound list shows.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedList {
    /// Its items, in row order; empty when the view does not resolve.
    Items(Vec<ListItem>),
    /// Its based cells are not read yet: no items until they are.
    Pending,
}

/// The resolved list views of a deck.
pub type ResolvedLists = BTreeMap<ViewKey, ResolvedList>;

/// Most refused cells a list view lists; the rest are only counted ([`RefusedCells::count`]).
pub const LIST_INVALID_MAX: usize = 256;

/// A list cell its field refuses: the row id and the list field (schema column) name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusedCell {
    /// Row id.
    pub row: String,
    /// List field name.
    pub column: String,
}

/// The cells a list view's fields refuse: the first [`LIST_INVALID_MAX`] in row order, and
/// how many there are in all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefusedCells {
    cells: Vec<RefusedCell>,
    count: u32,
}

impl RefusedCells {
    /// The first refused cells, in row order then schema column order.
    #[must_use]
    pub fn cells(&self) -> &[RefusedCell] {
        &self.cells
    }

    /// Every refused cell, [`cells`](Self::cells) included.
    #[must_use]
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Counts the cell of `row` in field `column`, listing it while under the cap.
    pub fn push(&mut self, row: &str, column: &str) {
        if self.cells.len() < LIST_INVALID_MAX {
            self.cells.push(RefusedCell { row: row.to_owned(), column: column.to_owned() });
        }
        self.count = self.count.saturating_add(1);
    }
}

/// The refused cells of each list view that has some.
pub type RefusedByView = BTreeMap<ViewKey, RefusedCells>;

/// What a data cell gives a list item field.
#[derive(Debug, Clone, PartialEq)]
pub enum ListCell {
    /// The field's value.
    Value(ParamValue),
    /// An empty cell: the field is absent.
    Empty,
    /// A cell the column param refuses: the field is absent, with an issue.
    Invalid,
}

/// The field `cell` of a data column of type `ty` gives schema column `column`: text kinds
/// read text, a flag a boolean, a number a finite number, each within its param's bounds. An
/// asset must be an asset id `has_asset` knows.
#[must_use]
pub fn list_cell(column: &ParamSchema, ty: ColumnType, cell: &DataCell, has_asset: &dyn Fn(&str) -> bool) -> ListCell {
    if *cell == DataCell::Null {
        return ListCell::Empty;
    }
    if !FieldKind::of(&column.ty).is_some_and(|kind| kind.reads(ty)) {
        return ListCell::Invalid;
    }
    let value = match (&column.ty, cell) {
        (ParamType::Plain, DataCell::Text(s)) => Some(ParamValue::Text(s.clone())),
        (ParamType::Choice { values }, DataCell::Text(s)) if values.contains(s) => Some(ParamValue::Text(s.clone())),
        (ParamType::Asset, DataCell::Text(s)) if is_asset_id(s) && has_asset(s) => Some(ParamValue::Text(s.clone())),
        (ParamType::Rich, DataCell::Text(s)) => markdown_to_paragraphs(s).ok().map(ParamValue::Rich),
        (ParamType::Flag, DataCell::Bool(b)) => Some(ParamValue::Value(Value::Bool(*b))),
        (ParamType::Number { min, max }, DataCell::Number(x))
            if x.is_finite() && !min.is_some_and(|m| *x < m) && !max.is_some_and(|m| *x > m) =>
        {
            serde_json::Number::from_f64(*x).map(|n| ParamValue::Value(Value::Number(n)))
        }
        _ => None,
    };
    match value {
        Some(v) if fits(&column.ty, &v) => ListCell::Value(v),
        _ => ListCell::Invalid,
    }
}

/// Whether `v` is within the text bounds of `ty` ([`PLAIN_MAX`] for every text kind).
fn fits(ty: &ParamType, v: &ParamValue) -> bool {
    match (ty, v) {
        (ParamType::Plain | ParamType::Choice { .. } | ParamType::Asset, ParamValue::Text(s)) => s.len() <= PLAIN_MAX,
        _ => text_fits(ty, v),
    }
}

/// An asset id: `sha256:` and 64 lowercase hex digits.
fn is_asset_id(s: &str) -> bool {
    s.strip_prefix("sha256:")
        .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// `deck` with each bound list of `lists` replaced by its items, or removed when it has none
/// or is pending. Only a param holding a binding is touched: an inline list, nested lists
/// included, is left as it is. Borrowed when `lists` names no binding of `deck`.
#[must_use]
pub fn fill_lists<'a>(deck: &'a Deck, lists: &ResolvedLists) -> Cow<'a, Deck> {
    let touched = lists.keys().any(|key| {
        deck.slides
            .iter()
            .find(|s| s.id == key.slide)
            .and_then(|s| owner(&s.id, &s.kind, &s.params, &key.element))
            .is_some_and(|(_, params)| is_binding(params.get(&key.param)))
    });
    if !touched {
        return Cow::Borrowed(deck);
    }
    let mut out = deck.clone();
    fill_lists_in(&mut out, lists);
    Cow::Owned(out)
}

/// [`fill_lists`] in place.
fn fill_lists_in(deck: &mut Deck, lists: &ResolvedLists) {
    for (key, list) in lists {
        let Some(slide) = deck.slides.iter_mut().find(|s| s.id == key.slide) else { continue };
        let slide_id = slide.id.clone();
        let Some(params) = owner_params_mut(&slide_id, &mut slide.params, &key.element) else { continue };
        if !is_binding(params.get(&key.param)) {
            continue;
        }
        match list {
            ResolvedList::Items(items) if !items.is_empty() => {
                params.set(key.param.clone(), ParamValue::List(items.clone()));
            }
            ResolvedList::Items(_) | ResolvedList::Pending => {
                params.remove(&key.param);
            }
        }
    }
}

fn is_binding(value: Option<&ParamValue>) -> bool {
    matches!(value, Some(ParamValue::Value(v)) if ListBinding::from_value(v).is_some())
}

/// The binding of list view `view` of `deck`, and its param's list spec in `registry`.
#[must_use]
pub fn view_binding<'r>(
    deck: &Deck,
    registry: &'r WidgetRegistry,
    view: &ViewRef,
) -> Option<(ListBinding, ListSpec<'r>)> {
    let slide = deck.slides.iter().find(|s| s.id == view.slide)?;
    let (kind, params) = owner(&slide.id, &slide.kind, &slide.params, &view.element)?;
    let p = registry.get(kind)?.params.iter().find(|p| p.name == view.param)?;
    let Some(ParamValue::Value(value)) = params.get(&view.param) else { return None };
    Some((ListBinding::from_value(value)?, ListSpec::of(&p.name, &p.ty)?))
}

/// The kind and params of `element` in the slide or element `id` (`kind`, `params`), itself
/// included.
fn owner<'p>(id: &str, kind: &'p str, params: &'p Params, element: &str) -> Option<(&'p str, &'p Params)> {
    if element == id {
        return Some((kind, params));
    }
    params.slots().flat_map(|(_, elements)| elements).find_map(|e| owner(&e.id, &e.kind, &e.params, element))
}

fn owner_params_mut<'p>(id: &str, params: &'p mut Params, element: &str) -> Option<&'p mut Params> {
    if element == id {
        return Some(params);
    }
    params
        .slots_mut()
        .flat_map(|(_, elements)| elements.iter_mut())
        .find_map(|e| owner_params_mut(&e.id.clone(), &mut e.params, element))
}

#[cfg(test)]
#[path = "list_view_tests.rs"]
mod list_view_tests;
