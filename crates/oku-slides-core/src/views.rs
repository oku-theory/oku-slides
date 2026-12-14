//! What each chart, table and list view reads of its data: columns, rows and the render budget.
//!
//! A view names a data and, optionally, the columns it reads. A table shows at most
//! `MAX_TABLE_ROWS - 1` rows and `MAX_TABLE_COLUMNS` columns; a chart reads every row of the
//! columns it uses; a bound list reads its mapped columns in schema order, at most its
//! schema's `max` (or `LIST_ITEMS_MAX`) rows. Views are counted in document order against the
//! deck's render budget: one that would pass it gets no data. The render resolves the views
//! from these plans.

use std::collections::{BTreeSet, HashSet};
use std::ops::Range;

use oku_slides_chart::{ChartOption, MAX_TABLE_CELL_CHARS, MAX_TABLE_COLUMNS, MAX_TABLE_ROWS};
use oku_slides_data::{DataCell, Table};
use oku_slides_i18n::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::data_users::ViewRef;
use crate::list_binding::{ListBinding, check_item};
use crate::model::Deck;
use crate::ops::ListSpec;
use crate::params::{ParamValue, Params};
use crate::validate::Issue;
use crate::widget::{HostType, ParamSchema, ParamType, WidgetRegistry};

/// Cells all views of a deck may read for one render.
pub const MAX_RESOLVED_CELLS: usize = 200_000;
/// Text bytes (column names and text cells) all views of a deck may read for one render.
pub const MAX_RESOLVED_BYTES: usize = 16 * 1024 * 1024;

/// What a view shows its data as; serialized in lowercase (`chart`, `table`, `list`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewKind {
    /// A `host(chart)` param.
    Chart,
    /// A `host(table)` param.
    Table,
    /// A flat `list` param bound to a data ([`ListBinding`]).
    List,
}

impl ViewKind {
    /// The kind of view a param of type `ty` is; none for a param no data may show, a nested
    /// list included.
    #[must_use]
    pub fn of(ty: &ParamType) -> Option<Self> {
        match (ty, ty.host()) {
            (_, Some(HostType::Chart)) => Some(ViewKind::Chart),
            (_, Some(HostType::Table)) => Some(ViewKind::Table),
            (ParamType::List { item, .. }, _) if check_item(item).is_ok() => Some(ViewKind::List),
            _ => None,
        }
    }

    /// The host type of a chart or table view; none for a list.
    #[must_use]
    pub fn host(self) -> Option<HostType> {
        match self {
            ViewKind::Chart => Some(HostType::Chart),
            ViewKind::Table => Some(HostType::Table),
            ViewKind::List => None,
        }
    }
}

/// What one view reads, and whether it can.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewPlan {
    /// The view and the data it names.
    pub view: ViewRef,
    /// The id of the data.
    pub data: String,
    /// Whether the view is a chart, a table or a list.
    pub kind: ViewKind,
    /// Column ids read, in order: a list's in schema order.
    pub columns: Vec<String>,
    /// A list's mapped column ids its data lacks, in schema order: those fields render absent.
    /// Always empty for a chart or table, which plans `MissingColumn` instead.
    pub missing: Vec<String>,
    /// Rows read, by position.
    pub rows: Range<usize>,
    /// Cells read.
    pub cells: usize,
    /// Text bytes read: column names and text cells, each cut to `MAX_TABLE_CELL_CHARS`
    /// (a list's read whole).
    pub text_bytes: usize,
    /// Whether the view resolves.
    pub outcome: PlanOutcome,
}

/// Whether a view resolves, and why not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanOutcome {
    /// The view reads its columns and rows; `cut` when a table or list shows only part of its
    /// data.
    Resolve {
        /// Whether rows or columns were left out.
        cut: bool,
    },
    /// The view names a data the deck does not have.
    MissingData,
    /// The view names a query data, whose rows the session computes: it plans the view on
    /// the query's result.
    Derived,
    /// The view reads a column its data does not have.
    MissingColumn(String),
    /// The view's option cannot be read: a column that is not an id, a chart option that
    /// does not parse, or a list value that is no binding.
    Unreadable,
    /// The view would pass the deck's render budget.
    OverBudget,
}

/// The plan of every view of `deck` in document order, and the issues they raise.
#[must_use]
pub fn plan_views(deck: &Deck, registry: &WidgetRegistry) -> (Vec<ViewPlan>, Vec<Issue>) {
    let mut planner = Planner { deck, registry, cells: 0, bytes: 0, plans: Vec::new(), issues: Vec::new() };
    for slide in &deck.slides {
        planner.params(&slide.id, &slide.id, &slide.kind, &slide.params);
        for located in slide.walk() {
            let e = located.element;
            planner.params(&slide.id, &e.id, &e.kind, &e.params);
        }
    }
    (planner.plans, planner.issues)
}

struct Planner<'a> {
    deck: &'a Deck,
    registry: &'a WidgetRegistry,
    cells: usize,
    bytes: usize,
    plans: Vec<ViewPlan>,
    issues: Vec<Issue>,
}

/// What a view reads before its data is looked at.
enum Reads<'v> {
    /// A chart option: its projection, else the columns its series use.
    Chart(&'v Value, Option<Vec<String>>),
    /// A table: its projection, else every column.
    Table(Option<Vec<String>>),
    /// A bound list: its mapped columns, at most `max` rows.
    List(Vec<String>, usize),
}

impl Planner<'_> {
    fn params(&mut self, slide: &str, owner: &str, kind: &str, params: &Params) {
        let Some(schema) = self.registry.get(kind) else { return };
        for p in &schema.params {
            let Some(kind) = ViewKind::of(&p.ty) else { continue };
            let Some(ParamValue::Value(value)) = params.get(&p.name) else { continue };
            let Some(data) = value.get("data").and_then(Value::as_str) else { continue };
            let view = |columns| ViewRef {
                slide: slide.to_owned(),
                element: owner.to_owned(),
                param: p.name.clone(),
                columns,
            };
            let plan = match kind {
                ViewKind::List => self.list(view, data, p, value),
                ViewKind::Chart | ViewKind::Table => {
                    let projection = value
                        .get("columns")
                        .and_then(Value::as_array)
                        .map(|c| c.iter().map(|c| c.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>());
                    let view = view(projection.clone().flatten());
                    match (projection, kind) {
                        (Some(None), _) => {
                            ViewPlan { outcome: PlanOutcome::Unreadable, ..empty_plan(view, data, kind) }
                        }
                        (projection, ViewKind::Chart) => {
                            self.plan(view, data, Reads::Chart(value, projection.flatten()))
                        }
                        (projection, _) => self.plan(view, data, Reads::Table(projection.flatten())),
                    }
                }
            };
            self.issue(&plan);
            if kind == ViewKind::Chart {
                self.stale_row_colors(&plan, value);
            }
            self.plans.push(plan);
        }
    }

    /// The plan of list param `p` holding `value`: its mapped columns in schema order.
    fn list(
        &mut self,
        view: impl FnOnce(Option<Vec<String>>) -> ViewRef,
        data: &str,
        p: &ParamSchema,
        value: &Value,
    ) -> ViewPlan {
        let (Some(binding), Some(spec)) = (ListBinding::from_value(value), ListSpec::of(&p.name, &p.ty)) else {
            return ViewPlan { outcome: PlanOutcome::Unreadable, ..empty_plan(view(None), data, ViewKind::List) };
        };
        let columns = spec.columns.iter().filter_map(|c| binding.fields.get(&c.name).cloned()).collect();
        let view = view(Some(binding.fields.into_values().collect()));
        self.plan(view, data, Reads::List(columns, spec.max_items()))
    }

    fn plan(&mut self, view: ViewRef, data: &str, reads: Reads<'_>) -> ViewPlan {
        let kind = match reads {
            Reads::Chart(..) => ViewKind::Chart,
            Reads::Table(_) => ViewKind::Table,
            Reads::List(..) => ViewKind::List,
        };
        let mut plan = empty_plan(view, data, kind);
        let Some(table) = self.deck.data.get(data).map(|d| d.table()) else {
            return plan;
        };
        let Some(table) = table else {
            return ViewPlan { outcome: PlanOutcome::Derived, ..plan };
        };
        let (mut columns, max_rows) = match reads {
            Reads::Chart(_, Some(columns)) => (columns, usize::MAX),
            Reads::Table(Some(columns)) => (columns, MAX_TABLE_ROWS - 1),
            Reads::Chart(value, None) => {
                let Ok(option) = serde_json::from_value::<ChartOption>(value.clone()) else {
                    plan.outcome = PlanOutcome::Unreadable;
                    return plan;
                };
                let names: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
                let used = option.used_columns(&names);
                (table.columns.iter().take(used).map(|c| c.id.clone()).collect(), usize::MAX)
            }
            Reads::Table(None) => (table.columns.iter().map(|c| c.id.clone()).collect(), MAX_TABLE_ROWS - 1),
            Reads::List(columns, max) => (columns, max),
        };
        let present = |c: &String| table.columns.iter().any(|col| col.id == *c);
        if kind == ViewKind::List {
            // A list renders its other fields: only the missing ones are left out.
            let missing;
            (columns, missing) = columns.into_iter().partition(present);
            plan.missing = missing;
        } else if let Some(missing) = columns.iter().find(|c| !present(c)) {
            plan.outcome = PlanOutcome::MissingColumn(missing.clone());
            return plan;
        }
        let total_rows = table.rows.len();
        let shown = total_rows.min(max_rows);
        let mut cut = shown < total_rows;
        if kind == ViewKind::Table {
            cut |= columns.len() > MAX_TABLE_COLUMNS;
            columns.truncate(MAX_TABLE_COLUMNS);
        }
        let rows = 0..shown;
        plan.cells = rows.len().saturating_mul(columns.len());
        let cells = self.cells.saturating_add(plan.cells);
        // Cells first: text is counted only for a view within the cell budget, and only
        // until it passes the bytes left.
        if cells <= MAX_RESOLVED_CELLS {
            let left = MAX_RESOLVED_BYTES - self.bytes;
            plan.text_bytes = text_bytes(table, &columns, rows.clone(), left, kind != ViewKind::List);
        }
        plan.columns = columns;
        plan.rows = rows;
        let bytes = self.bytes.saturating_add(plan.text_bytes);
        if cells > MAX_RESOLVED_CELLS || bytes > MAX_RESOLVED_BYTES {
            plan.outcome = PlanOutcome::OverBudget;
        } else {
            self.cells = cells;
            self.bytes = bytes;
            plan.outcome = PlanOutcome::Resolve { cut };
        }
        plan
    }

    fn issue(&mut self, plan: &ViewPlan) {
        let element = plan.view.element.as_str();
        let missing = plan.missing.iter().map(|column| {
            Message::new("issue-view-column-missing").arg("element", element).arg("column", column.as_str())
        });
        let mut messages: Vec<Message> = missing.collect();
        messages.extend(match &plan.outcome {
            // The session plans a derived view; a broken query has its own data issue.
            PlanOutcome::Resolve { cut: false } | PlanOutcome::Derived => Vec::new(),
            // A cut plan was made from this deck's data, which is still there.
            PlanOutcome::Resolve { cut: true } => {
                let table = self.deck.data.get(plan.data.as_str()).and_then(|d| d.table());
                match table {
                    None => Vec::new(),
                    Some(table) if plan.kind == ViewKind::List => vec![
                        Message::new("issue-list-cut")
                            .arg("element", element)
                            .arg("shown", plan.rows.len())
                            .arg("rows", table.rows.len()),
                    ],
                    Some(table) => {
                        let truncated = |what: &str, shown: usize, total: usize| {
                            (shown < total).then(|| {
                                Message::new("issue-view-truncated")
                                    .arg("element", element)
                                    .arg("what", what.to_owned())
                                    .arg("shown", shown)
                                    .arg("total", total)
                            })
                        };
                        let columns = plan.view.columns.as_ref().map_or(table.columns.len(), Vec::len);
                        let rows = truncated("rows", plan.rows.len(), table.rows.len());
                        rows.into_iter().chain(truncated("columns", plan.columns.len(), columns)).collect()
                    }
                }
            }
            PlanOutcome::MissingData => {
                vec![Message::new("issue-data-missing").arg("element", element).arg("data", plan.data.as_str())]
            }
            PlanOutcome::MissingColumn(column) => {
                vec![Message::new("issue-view-column-missing").arg("element", element).arg("column", column.as_str())]
            }
            PlanOutcome::Unreadable => vec![Message::new("issue-view-unreadable").arg("element", element)],
            PlanOutcome::OverBudget => vec![Message::new("issue-render-budget").arg("element", element)],
        });
        for message in messages {
            self.push(plan, message);
        }
    }

    /// `issue-chart-row-color-stale` and `issue-chart-annotation-stale`: series `rowColors` and `annotations`
    /// keys of chart `value` its data's rows lack.
    ///
    /// An op checks only the keys it adds (`ops/refs.rs`); a row removed or replaced since, or a
    /// merge, leaves keys the render refuses (`check_row_ids`, on every series, like here). The
    /// smallest is named, each distinct key counted. Only a resolved plan is checked: the others
    /// already report their own issue, and a query data (`Derived`) has no row ids to name.
    fn stale_row_colors(&mut self, plan: &ViewPlan, value: &Value) {
        if !matches!(plan.outcome, PlanOutcome::Resolve { .. }) {
            return;
        }
        // `Resolve` is planned only from a table data of this deck, so this always finds it.
        let Some(table) = self.deck.data.get(plan.data.as_str()).and_then(|d| d.table()) else { return };
        let element = plan.view.element.as_str();
        // A projected chart (`columns`) was not parsed by `plan`: a bad option is reported here.
        let Ok(option) = ChartOption::deserialize(value) else {
            self.push(plan, Message::new("issue-view-unreadable").arg("element", element));
            return;
        };
        let stale: BTreeSet<&String> = option
            .series
            .iter()
            .flat_map(|s| s.row_colors.keys())
            .filter(|id| !table.rows.contains(id.as_str()))
            .collect();
        if let Some(first) = stale.first() {
            let message = Message::new("issue-chart-row-color-stale")
                .arg("element", element)
                .arg("id", first.as_str())
                .arg("count", stale.len());
            self.push(plan, message);
        }
        let stale: BTreeSet<&String> = option
            .series
            .iter()
            .flat_map(|s| s.annotations.keys())
            .filter(|id| !table.rows.contains(id.as_str()))
            .collect();
        if let Some(first) = stale.first() {
            let message = Message::new("issue-chart-annotation-stale")
                .arg("element", element)
                .arg("id", first.as_str())
                .arg("count", stale.len());
            self.push(plan, message);
        }
    }

    /// Records `message` on the slide and element of `plan`'s view.
    fn push(&mut self, plan: &ViewPlan, message: Message) {
        let slide = plan.view.slide.clone();
        let element = (plan.view.element != slide).then(|| plan.view.element.clone());
        self.issues.push(Issue { slide: Some(slide), element, message });
    }
}

/// A plan of `view` reading nothing, as for a data the deck does not have.
fn empty_plan(view: ViewRef, data: &str, kind: ViewKind) -> ViewPlan {
    ViewPlan {
        view,
        data: data.to_owned(),
        kind,
        columns: Vec::new(),
        missing: Vec::new(),
        rows: 0..0,
        cells: 0,
        text_bytes: 0,
        outcome: PlanOutcome::MissingData,
    }
}

/// Column names and text cells read, each cell cut to `MAX_TABLE_CELL_CHARS` when `cut_cells`;
/// the count stops once it passes `left`.
///
/// Only text cells count: the overlay's entries are walked, never every (row, column) of the
/// view; a based column counts its base's text bytes in proportion to the rows read.
fn text_bytes(table: &Table, columns: &[String], rows: Range<usize>, left: usize, cut_cells: bool) -> usize {
    let mut bytes: usize = table.columns.iter().filter(|c| columns.contains(&c.id)).map(|c| c.name.len()).sum();
    if let Some(base) = &table.base {
        let read = u64::try_from(rows.len()).unwrap_or(u64::MAX);
        for column in base.columns.iter().filter(|c| columns.contains(&c.id)) {
            let share = column.text_bytes.saturating_mul(read) / u64::from(base.rows.max(1));
            bytes = bytes.saturating_add(usize::try_from(share).unwrap_or(usize::MAX));
        }
    }
    let read: HashSet<&str> = columns.iter().map(String::as_str).collect();
    for (key, cell) in &table.cells {
        if bytes > left {
            break;
        }
        let DataCell::Text(s) = cell else { continue };
        if read.contains(key.column.as_str()) && table.rows.index_of(&key.row).is_some_and(|i| rows.contains(&i)) {
            bytes = bytes.saturating_add(if cut_cells { cut_len(s) } else { s.len() });
        }
    }
    bytes
}

/// Bytes of the first `MAX_TABLE_CELL_CHARS` chars of `s`.
fn cut_len(s: &str) -> usize {
    s.char_indices().nth(MAX_TABLE_CELL_CHARS).map_or(s.len(), |(i, _)| i)
}

#[cfg(test)]
#[path = "views_tests.rs"]
mod views_tests;
