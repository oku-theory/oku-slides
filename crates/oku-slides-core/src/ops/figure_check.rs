//! Key figures set by an op: a new or changed figure value must carry a number.
//!
//! [`Figures`] holds, for some slides and their elements, the value of every
//! `plain(figure: true)` param and of every cell of a flat list's figure column (its inline
//! items, or the overlay cells of its bound data), before the op; after it, each figure value
//! absent from it or different is checked (`is_figure`). An unchanged value is never checked
//! again: a deck stored before the rule must not block an unrelated edit. `refs::Guard` checks
//! the slide an op changes; [`DataGuard`] the slides whose lists show the data a data op
//! changes, the list `bind_data` binds, or the view `put_view_data` repoints. A base cell,
//! outside the deck, is not read. Editing the input data of a query can change a figure it
//! derives; that is not checked (derived cells are computed, never written by the agent).

use std::collections::BTreeMap;
use std::sync::Arc;

use oku_slides_data::{CellRead, Data, DataId, Table};

use super::Op;
use crate::error::OpError;
use crate::figure::is_figure;
use crate::list_binding::ListBinding;
use crate::list_view::{ListCell, list_cell};
use crate::model::{Deck, Slide};
use crate::params::{ListItem, ParamValue, Params};
use crate::widget::{ParamSchema, ParamType, WidgetRegistry, WidgetSchema};

/// Where a figure value sits: a param of an owner (the slide id owns the slide's params), or
/// one column of one item of its list.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Site {
    owner: String,
    param: String,
    /// The item id and column name of a list cell.
    cell: Option<(String, String)>,
}

/// Figure values by site.
#[derive(Default)]
pub(super) struct Figures(BTreeMap<Site, String>);

impl Figures {
    /// The figure values of the slides `slides` of `deck` and of their elements.
    pub(super) fn take(deck: &Deck, registry: &WidgetRegistry, slides: &[String]) -> Figures {
        let mut out = BTreeMap::new();
        for slide in deck.slides.iter().filter(|s| slides.contains(&s.id)) {
            push(&mut out, deck, registry, &slide.kind, &slide.id, &slide.params);
            for located in slide.walk() {
                let e = located.element;
                push(&mut out, deck, registry, &e.kind, &e.id, &e.params);
            }
        }
        Figures(out)
    }

    /// Refuses the first figure value of `slides` new since `self` that is not a number.
    pub(super) fn check(&self, deck: &Deck, registry: &WidgetRegistry, slides: &[String]) -> Result<(), OpError> {
        let after = Figures::take(deck, registry, slides);
        for (site, value) in after.0 {
            if self.0.get(&site) != Some(&value) && !is_figure(&value) {
                return Err(OpError::not_a_figure(&site.owner, &value));
            }
        }
        Ok(())
    }
}

/// Where a list cell sits: its item (or bound row) id and its column.
pub(crate) struct CellAt<'a> {
    pub id: &'a str,
    pub column: &'a str,
    /// Whether the value lives in the bound data table, not in the list itself.
    pub bound: bool,
}

/// A figure value that is not a number, as the deck stores it.
pub(crate) struct NonFigure<'a> {
    /// The param, or the list param whose cell holds the value.
    pub param: &'a str,
    pub cell: Option<CellAt<'a>>,
    pub value: &'a str,
}

/// Calls `f` for each figure value of an owner's `params`, a widget of `schema`, that is not a
/// number (`is_figure`), as stored: what a deck written before the rule, a pack swap or a
/// merge can hold, which no op checks (the guards above check what an op sets). Values are
/// visited in place, none is copied. Reported by `validate`.
pub(crate) fn non_figures(deck: &Deck, schema: &WidgetSchema, params: &Params, mut f: impl FnMut(NonFigure<'_>)) {
    visit(deck, schema, params, &mut |param, cell, value| {
        if !is_figure(value) {
            f(NonFigure { param, cell, value });
        }
    });
}

/// The figure values of an owner's `params`, a widget of `kind`.
fn push(
    out: &mut BTreeMap<Site, String>,
    deck: &Deck,
    registry: &WidgetRegistry,
    kind: &str,
    owner: &str,
    params: &Params,
) {
    let Some(schema) = registry.get(kind) else { return };
    visit(deck, schema, params, &mut |param, cell, value| {
        let cell = cell.map(|c| (c.id.to_owned(), c.column.to_owned()));
        out.insert(Site { owner: owner.to_owned(), param: param.to_owned(), cell }, value.to_owned());
    });
}

/// What [`visit`] calls for each figure value: the param, its list cell, the value.
type Visit<'f> = dyn FnMut(&str, Option<CellAt<'_>>, &str) + 'f;

/// Calls `f` with each figure value of `params`, a widget of `schema`.
fn visit(deck: &Deck, schema: &WidgetSchema, params: &Params, f: &mut Visit<'_>) {
    for p in &schema.params {
        let mut site = |cell: Option<CellAt<'_>>, value: &str| f(&p.name, cell, value);
        if p.figure {
            if let Some(ParamValue::Text(v)) = params.get(&p.name) {
                site(None, v);
            }
            continue;
        }
        let columns = figure_columns(&p.ty);
        if columns.is_empty() {
            continue;
        }
        match params.get(&p.name) {
            Some(ParamValue::List(items)) => item_cells(items, &columns, &mut site),
            Some(ParamValue::Value(v)) => {
                if let Some(binding) = ListBinding::from_value(v)
                    && let Some(table) = deck.data.get(&binding.data).and_then(|d| d.table())
                {
                    row_cells(table, &binding, &columns, &mut site);
                }
            }
            _ => {}
        }
    }
}

/// The figure columns of a list param of type `ty`; none for another type.
fn figure_columns(ty: &ParamType) -> Vec<&ParamSchema> {
    match ty {
        ParamType::List { item, .. } => item.iter().filter(|c| c.figure).collect(),
        _ => Vec::new(),
    }
}

/// The figure cells of inline `items`.
fn item_cells(items: &[ListItem], columns: &[&ParamSchema], site: &mut impl FnMut(Option<CellAt<'_>>, &str)) {
    for item in items {
        for c in columns {
            if let Some(ParamValue::Text(v)) = item.values.get(&c.name) {
                site(Some(CellAt { id: &item.id, column: &c.name, bound: false }), v);
            }
        }
    }
}

/// The figure cells `table` holds for a list bound by `binding`, read as the list reads them.
fn row_cells(
    table: &Table,
    binding: &ListBinding,
    columns: &[&ParamSchema],
    site: &mut impl FnMut(Option<CellAt<'_>>, &str),
) {
    for c in columns {
        let Some(id) = binding.fields.get(&c.name) else { continue };
        let Some(column) = table.columns.iter().find(|col| col.id == *id) else { continue };
        for row in table.rows.iter() {
            let CellRead::Overlay(cell) = table.cell(row, id) else { continue };
            if let ListCell::Value(ParamValue::Text(v)) = list_cell(c, column.ty, cell, &|_| false) {
                site(Some(CellAt { id: row, column: &c.name, bound: true }), &v);
            }
        }
    }
}

/// The key figures a data op may change, and what to put back on refusal.
pub(super) struct DataGuard {
    slides: Vec<String>,
    figures: Figures,
    saved_slides: Vec<(usize, Slide)>,
    /// The data the op changes, if any, and whether it was truncated.
    saved_data: Option<(DataId, Option<Arc<Data>>, bool)>,
}

impl DataGuard {
    /// The guard of `op`: the list `bind_data` binds, or the lists with a figure column showing
    /// the data `edit_data`, `set_column_type` or `put_view_data` changes, and the slide of the
    /// view `put_view_data` may point at a new data. `None` for another op, or no such slide.
    ///
    /// `set_column_type` is guarded because converting any column to text goes through its
    /// label: a number or flag column retyped to text yields text cells (`0`, `true`) a figure
    /// column reads. Only the slides an op can change are saved: the bound or repointed one,
    /// none for `edit_data` and `set_column_type`, which change the data alone.
    pub(super) fn take(op: &Op, deck: &Deck, registry: &WidgetRegistry) -> Option<DataGuard> {
        let (slides, changed, saved_data) = match op {
            Op::BindData { target, .. } => (vec![target.slide.clone()], Some(target.slide.as_str()), None),
            Op::EditData { data, .. } | Op::SetColumnType { data, .. } | Op::PutViewData { id: data, .. } => {
                let mut slides: Vec<String> = deck
                    .data_users(data)
                    .into_iter()
                    .filter(|v| {
                        crate::list_view::view_binding(deck, registry, v)
                            .is_some_and(|(_, spec)| spec.columns.iter().any(|c| c.figure))
                    })
                    .map(|v| v.slide)
                    .collect();
                let mut changed = None;
                if let Op::PutViewData { target, .. } = op {
                    slides.push(target.slide.clone());
                    changed = Some(target.slide.as_str());
                }
                slides.sort_unstable();
                slides.dedup();
                let saved = (data.clone(), deck.data.get(data).cloned(), deck.truncated.contains(data));
                (slides, changed, Some(saved))
            }
            _ => return None,
        };
        if !slides.iter().any(|id| deck.slide_index(id).is_some()) {
            return None;
        }
        let saved_slides: Vec<(usize, Slide)> =
            changed.and_then(|id| deck.slide_index(id)).map(|i| (i, deck.slides[i].clone())).into_iter().collect();
        let figures = Figures::take(deck, registry, &slides);
        Some(DataGuard { slides, figures, saved_slides, saved_data })
    }

    /// Checks the figures the op changed; on refusal, puts the slides and the data back.
    pub(super) fn check(self, deck: &mut Deck, registry: &WidgetRegistry) -> Result<(), OpError> {
        let result = self.figures.check(deck, registry, &self.slides);
        if result.is_err() {
            for (i, slide) in self.saved_slides {
                deck.slides[i] = slide;
            }
            if let Some((id, data, truncated)) = self.saved_data {
                match data {
                    Some(d) => drop(deck.data.insert(id.clone(), d)),
                    None => drop(deck.data.remove(&id)),
                }
                if truncated {
                    deck.truncated.insert(id);
                } else {
                    deck.truncated.remove(&id);
                }
            }
        }
        result
    }
}

#[cfg(test)]
#[path = "figure_check_tests.rs"]
mod figure_check_tests;
