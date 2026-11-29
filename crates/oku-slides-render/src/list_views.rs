//! Bound list views read into items: each planned row becomes an item whose fields are its
//! mapped cells, each checked against its column param ([`list_cell`]).
//!
//! A cell the param refuses is left out with `issue-list-cell-invalid`; a list over a base
//! without a [`BaseRead`], or one that fails to read it (the session's cache before a render
//! read that base), is pending (`issue-list-pending`), never shown empty or with older items. A
//! view that does not resolve has no items; its plan already raised its issue. The base cells
//! read are kept ([`BaseCells`]): the session reads lists over them without a render.

use std::collections::BTreeMap;

use oku_slides_core::{
    Deck, Issue, ListCell, ListItem, Params, PlanOutcome, ResolvedList, ResolvedLists, ViewKey, ViewKind, ViewPlan,
    WidgetRegistry, list_cell, view_binding,
};
use oku_slides_data::{CellKey, CellRead, DataCell, Dataset, Table};
use oku_slides_i18n::Message;
use serde::{Deserialize, Serialize};

use crate::views::{BaseRead, Results, with_results};

/// Row ids cited in an issue, at most this many characters.
const ROW_CITED_MAX: usize = 64;

/// The cells of one base that list views read, by row and column id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaseCells {
    /// The base id, in hexadecimal.
    pub base: String,
    /// Each cell read, as the base holds it (never an overlay value).
    #[serde(with = "cell_list")]
    pub cells: BTreeMap<CellKey, DataCell>,
}

/// The list views of `deck` planned in `plans`, read into items, and the issues of their cells.
/// A based data reads through `bases`; a query data reads its result in `results`; an asset
/// field must name an asset `has_asset` knows.
#[must_use]
pub fn resolve_lists(
    deck: &Deck,
    registry: &WidgetRegistry,
    plans: &[ViewPlan],
    bases: Option<&dyn BaseRead>,
    results: &Results,
    has_asset: &dyn Fn(&str) -> bool,
) -> (ResolvedLists, Vec<Issue>) {
    let read = read_lists(deck, registry, plans, bases, results, has_asset);
    (read.lists, read.issues)
}

/// What [`read_lists`] reads: the lists, their issues and the base cells read.
pub(crate) struct ReadLists {
    pub(crate) lists: ResolvedLists,
    pub(crate) issues: Vec<Issue>,
    pub(crate) base_cells: Vec<BaseCells>,
}

/// [`resolve_lists`], keeping the base cells read.
pub(crate) fn read_lists(
    deck: &Deck,
    registry: &WidgetRegistry,
    plans: &[ViewPlan],
    bases: Option<&dyn BaseRead>,
    results: &Results,
    has_asset: &dyn Fn(&str) -> bool,
) -> ReadLists {
    let derived = with_results(deck, results);
    let mut read = ReadLists { lists: ResolvedLists::new(), issues: Vec::new(), base_cells: Vec::new() };
    let mut base_cells: BTreeMap<String, BTreeMap<CellKey, DataCell>> = BTreeMap::new();
    let source = Source { deck: &derived, registry, bases, has_asset };
    for plan in plans.iter().filter(|p| p.kind == ViewKind::List) {
        let list = match list(&source, plan, &mut read.issues, &mut base_cells) {
            Some(list) => list,
            None => ResolvedList::Items(Vec::new()),
        };
        read.lists.insert(ViewKey::of(&plan.view), list);
    }
    read.base_cells = base_cells.into_iter().map(|(base, cells)| BaseCells { base, cells }).collect();
    read
}

/// What list views read: the deck (query results in place), its widgets, its bases and assets.
struct Source<'a> {
    deck: &'a Deck,
    registry: &'a WidgetRegistry,
    bases: Option<&'a dyn BaseRead>,
    has_asset: &'a dyn Fn(&str) -> bool,
}

/// The list `plan` resolves to; `None` when it has no items.
fn list(
    source: &Source<'_>,
    plan: &ViewPlan,
    issues: &mut Vec<Issue>,
    base_cells: &mut BTreeMap<String, BTreeMap<CellKey, DataCell>>,
) -> Option<ResolvedList> {
    let Source { deck, registry, bases, has_asset } = *source;
    if !matches!(plan.outcome, PlanOutcome::Resolve { .. }) {
        return None;
    }
    let table = deck.data.get(plan.data.as_str())?.table()?;
    let (binding, spec) = view_binding(deck, registry, &plan.view)?;
    // Read whole, as the plan counted it: a list's text is checked, never cut.
    let dataset = match (&table.base, bases) {
        (None, _) => table.to_dataset(Some(&plan.columns), plan.rows.clone(), usize::MAX),
        (Some(base), Some(bases)) => match bases.read_view(table, &plan.columns, plan.rows.clone(), usize::MAX) {
            Ok(dataset) => {
                record(table, plan, &dataset, base_cells.entry(base.id.hex().to_owned()).or_default());
                Ok(dataset)
            }
            // A base the reader cannot read (yet): pending, never empty nor older.
            Err(err) => {
                tracing::warn!(error = %err, data = plan.data, "list view base not read");
                issues.push(issue(plan, Message::new("issue-list-pending").arg("element", plan.view.element.as_str())));
                return Some(ResolvedList::Pending);
            }
        },
        (Some(_), None) => {
            issues.push(issue(plan, Message::new("issue-list-pending").arg("element", plan.view.element.as_str())));
            return Some(ResolvedList::Pending);
        }
    };
    let dataset = dataset
        .inspect_err(|err| tracing::error!(error = %err, data = plan.data, "planned list view does not resolve"))
        .ok()?;
    let mut items = Vec::with_capacity(plan.rows.len());
    for (row, cells) in plan.rows.clone().zip(dataset.source.iter().skip(1)) {
        let id = table.rows.get(row)?;
        let mut values = Params::default();
        for column in spec.columns {
            let Some(id_in_data) = binding.fields.get(&column.name) else { continue };
            // A mapped column the data lacks is in `plan.missing`: its issue is the plan's.
            let Some(at) = plan.columns.iter().position(|c| c == id_in_data) else { continue };
            let (Some(cell), Some(data_column)) = (cells.get(at), table.columns.iter().find(|c| c.id == *id_in_data))
            else {
                continue;
            };
            match list_cell(column, data_column.ty, cell, has_asset) {
                ListCell::Value(v) => {
                    values.set(column.name.clone(), v);
                }
                ListCell::Empty => {}
                ListCell::Invalid => {
                    let cited: String = id.chars().take(ROW_CITED_MAX).collect();
                    let message = Message::new("issue-list-cell-invalid")
                        .arg("element", plan.view.element.as_str())
                        .arg("column", column.name.as_str())
                        .arg("row", cited);
                    issues.push(issue(plan, message));
                }
            }
        }
        items.push(ListItem { id: id.to_owned(), values });
    }
    Some(ResolvedList::Items(items))
}

/// Keeps in `cells` each cell of `dataset` (read by `plan` over `table`) that its base holds.
fn record(table: &Table, plan: &ViewPlan, dataset: &Dataset, cells: &mut BTreeMap<CellKey, DataCell>) {
    for (row, read) in plan.rows.clone().zip(dataset.source.iter().skip(1)) {
        let Some(row) = table.rows.get(row) else { continue };
        for (column, cell) in plan.columns.iter().zip(read) {
            if table.cell(row, column) == CellRead::Base {
                cells.insert(CellKey { row: row.to_owned(), column: column.clone() }, cell.clone());
            }
        }
    }
}

/// An issue of `plan`'s view.
fn issue(plan: &ViewPlan, message: Message) -> Issue {
    let slide = plan.view.slide.clone();
    let element = (plan.view.element != slide).then(|| plan.view.element.clone());
    Issue { slide: Some(slide), element, message }
}

/// Base cells as a list of `[row, column, cell]`: a query result's column ids are its output
/// names, which a `row/column` key may not hold.
mod cell_list {
    use std::collections::BTreeMap;

    use oku_slides_data::{CellKey, DataCell};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(super) fn serialize<S: Serializer>(cells: &BTreeMap<CellKey, DataCell>, s: S) -> Result<S::Ok, S::Error> {
        let list: Vec<(&str, &str, &DataCell)> =
            cells.iter().map(|(k, cell)| (k.row.as_str(), k.column.as_str(), cell)).collect();
        list.serialize(s)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<CellKey, DataCell>, D::Error> {
        let list = Vec::<(String, String, DataCell)>::deserialize(d)?;
        Ok(list.into_iter().map(|(row, column, cell)| (CellKey { row, column }, cell)).collect())
    }
}

#[cfg(test)]
#[path = "list_views_tests.rs"]
mod list_views_tests;
