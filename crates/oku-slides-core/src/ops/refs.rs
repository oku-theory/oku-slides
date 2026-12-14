//! Data refs set by option edits: checked after the op, against the views it found.
//!
//! An op carrying chart or table options or list bindings (`set_param`, `set_chart_option`,
//! `set_table_option`, `replace_element`, `add_element`, `add_slide`,
//! `edit_list`, `set_kind`) may point a view at a data. After it applies, each
//! view of the slide it changed must name an existing, whole data and columns
//! it has (of the types a list column reads); a view that lost its ref gets it back (no
//! unbinding); a view moved to another data is refused (use `bind_data`). Inline data never
//! get here: the op's value check refuses them (`host.rs`). The same guard then checks the
//! slide's key figures (`figure_check.rs`). On either refusal the slide is restored.

use std::collections::{BTreeMap, BTreeSet};

use oku_slides_chart::{check_row_ids, parse_option, parse_table, require_data_in_chart, require_data_in_table};
use oku_slides_data::{DataError, Table};
use serde_json::Value;
use snafu::ResultExt;

use super::Op;
use super::figure_check::Figures;
use crate::error::{ChartSnafu, DataFault, OpError, TableSnafu};
use crate::list_binding::{ListBinding, check_fields};
use crate::model::{Deck, Slide};
use crate::params::{ParamValue, Params};
use crate::widget::{HostType, ParamSchema, ParamType, WidgetRegistry};

/// What a view param is: a chart or table option, or a list of these columns.
enum Kind {
    Host(HostType),
    List(Vec<ParamSchema>),
}

/// A chart or table param, or a bound list, as found before or after the op.
struct View {
    kind: Kind,
    value: Value,
}

impl View {
    fn data(&self) -> Option<&str> {
        self.value.get("data").and_then(Value::as_str)
    }
}

/// Views by (owner id, param): the slide id owns the slide's params.
type Views = BTreeMap<(String, String), View>;

/// The slide whose views `op` may change, if it carries options.
pub(super) fn scope(op: &Op) -> Option<&str> {
    match op {
        Op::SetParam { target, .. }
        | Op::SetChartOption { target, .. }
        | Op::SetTableOption { target, .. }
        | Op::EditList { target, .. }
        | Op::SetKind { target, .. } => Some(&target.slide),
        Op::ReplaceElement { slide, .. } => Some(slide),
        Op::AddElement { slot, .. } => Some(&slot.owner.slide),
        Op::AddSlide { slide, .. } => Some(&slide.id),
        Op::SetDeckParam { .. }
        | Op::SetStyle { .. }
        | Op::ReplaceStyle { .. }
        | Op::SetFrame { .. }
        | Op::SetCell { .. }
        | Op::SetGrid { .. }
        | Op::RemoveElement { .. }
        | Op::MoveElement { .. }
        | Op::RemoveSlide { .. }
        | Op::MoveSlide { .. }
        | Op::SetNotes { .. }
        | Op::SetTheme { .. }
        | Op::AddPack { .. }
        | Op::RemovePack { .. }
        | Op::SetToken { .. }
        | Op::UnsetToken { .. }
        | Op::SetTokens { .. }
        | Op::SetVar { .. }
        | Op::AddData { .. }
        | Op::SetQuery { .. }
        | Op::EditData { .. }
        | Op::BindData { .. }
        | Op::RemoveData { .. }
        | Op::RenameData { .. }
        | Op::SetColumnType { .. }
        | Op::PutViewData { .. }
        | Op::TagVersion { .. }
        | Op::RemoveTag { .. }
        | Op::KnowledgeWrite { .. }
        | Op::KnowledgeEdit { .. }
        | Op::KnowledgeMove { .. }
        | Op::KnowledgeDelete { .. } => None,
    }
}

/// The views and figures of slide `id` before an op, and the slide to restore on refusal.
pub(super) struct Guard {
    slide: String,
    saved: Option<(usize, Slide)>,
    before: Views,
    figures: Figures,
}

impl Guard {
    pub(super) fn take(deck: &Deck, registry: &WidgetRegistry, slide: &str) -> Guard {
        let saved = deck.slide_index(slide).map(|i| (i, deck.slides[i].clone()));
        let before = saved.as_ref().map(|(_, s)| views(registry, s)).unwrap_or_default();
        let figures = Figures::take(deck, registry, &[slide.to_owned()]);
        Guard { slide: slide.to_owned(), saved, before, figures }
    }

    /// Checks the views and figures the op changed; on refusal, puts the slide back.
    pub(super) fn check(self, deck: &mut Deck, registry: &WidgetRegistry) -> Result<(), OpError> {
        let Some(i) = deck.slide_index(&self.slide) else { return Ok(()) };
        let result = check_slide(deck, registry, i, &self.before)
            .and_then(|()| self.figures.check(deck, registry, std::slice::from_ref(&self.slide)));
        if result.is_err() {
            match self.saved {
                Some((at, slide)) => deck.slides[at] = slide,
                None => {
                    deck.slides.remove(i);
                }
            }
        }
        result
    }
}

fn check_slide(deck: &mut Deck, registry: &WidgetRegistry, i: usize, before: &Views) -> Result<(), OpError> {
    let after = views(registry, &deck.slides[i]);
    let mut restores = Vec::new();
    for (key, view) in &after {
        let prev = before.get(key);
        if prev.is_some_and(|p| p.value == view.value) {
            continue;
        }
        let old = prev.and_then(View::data);
        match (old, view.data()) {
            (Some(old), Some(new)) if old != new => return Err(DataFault::Rebind { subject: key.0.clone() }.into()),
            (Some(_), None) => {
                let Some(prev) = prev else { continue };
                restores.push((key.clone(), with_ref(view, &prev.value)));
            }
            (_, Some(new)) => check_ref(deck, &key.0, new, view, prev)?,
            (None, None) => require_data(&key.0, view)?,
        }
    }
    for ((owner, param), restored) in restores {
        let slide = &mut deck.slides[i];
        let params = if owner == slide.id {
            &mut slide.params
        } else {
            let Some(e) = super::element_mut(slide, &owner) else { continue };
            &mut e.params
        };
        params.set(&param, ParamValue::Value(restored));
    }
    Ok(())
}

/// A ref to an existing, whole data, projected on columns it has; `subject` owns the view.
///
/// A projection over a query data is refused as derived: its columns are a result, unknown
/// until it runs, not a missing column.
fn check_ref(deck: &Deck, subject: &str, data: &str, view: &View, prev: Option<&View>) -> Result<(), OpError> {
    let Some((id, d)) = deck.data.get_key_value(data) else {
        return Err(DataFault::Missing { data: data.to_owned() }.into());
    };
    if deck.truncated.contains(id) {
        return Err(DataFault::Truncated { data: data.to_owned() }.into());
    }
    if let Kind::List(item) = &view.kind {
        // The value check (`fits`) let only a binding through; a query data's columns are its
        // result's, which the session checks.
        return match (ListBinding::from_value(&view.value), d.table()) {
            (Some(binding), Some(table)) => check_fields(item, &binding.fields, &table.columns),
            _ => Ok(()),
        };
    }
    if matches!(view.kind, Kind::Host(HostType::Chart)) {
        check_row_colors(d.table(), subject, data, view, prev)?;
    }
    let mut columns = view.value.get("columns").and_then(Value::as_array).into_iter().flatten().peekable();
    if columns.peek().is_none() {
        return Ok(());
    }
    let Some(table) = d.table() else { return Err(OpError::data_derived(data)) };
    if let Some(missing) = columns.filter_map(Value::as_str).find(|c| !table.columns.iter().any(|col| col.id == *c)) {
        return Err(DataError::no_column(missing).into());
    }
    Ok(())
}

/// Refuses `series[].rowColors` and `annotations` keys, new since `prev`, naming no row of the chart's data.
///
/// The chart's own check cannot: a stored view has no `dataset`, only the ref. A query data's
/// rows are a result, minted anew at each run: no row of it can be named. A key `prev` already
/// had is not checked again: a row removed since leaves it stale, which validate reports
/// (`issue-chart-row-color-stale`, `views.rs`) and the render refuses
/// (listing the row ids), and an unrelated edit of the chart must not fail on it.
fn check_row_colors(
    table: Option<&Table>,
    subject: &str,
    data: &str,
    view: &View,
    prev: Option<&View>,
) -> Result<(), OpError> {
    let mut option = parse_option(&view.value).context(ChartSnafu { subject })?;
    let kept: BTreeSet<String> = prev
        .and_then(|p| parse_option(&p.value).ok())
        .into_iter()
        .flat_map(|o| o.series.into_iter().flat_map(|s| s.row_colors.into_keys().chain(s.annotations.into_keys())))
        .collect();
    for series in &mut option.series {
        series.row_colors.retain(|id, _| !kept.contains(id));
        series.annotations.retain(|id, _| !kept.contains(id));
    }
    if option.series.iter().all(|s| s.row_colors.is_empty() && s.annotations.is_empty()) {
        return Ok(());
    }
    let Some(table) = table else { return Err(OpError::data_derived(data)) };
    let ids: Vec<String> = table.rows.iter().map(str::to_owned).collect();
    Ok(check_row_ids(&option, &ids).context(ChartSnafu { subject })?)
}

/// Refuses a view without a ref, as the host would.
fn require_data(subject: &str, view: &View) -> Result<(), OpError> {
    let Kind::Host(host) = view.kind else {
        // A list value is a binding, naming its data (`fits`): never here.
        return Err(DataFault::Internal.into());
    };
    match host {
        HostType::Chart => {
            let option = parse_option(&view.value).context(ChartSnafu { subject })?;
            Ok(require_data_in_chart(&option).context(ChartSnafu { subject })?)
        }
        HostType::Table => {
            let option = parse_table(&view.value).context(TableSnafu { subject })?;
            Ok(require_data_in_table(&option).context(TableSnafu { subject })?)
        }
        HostType::Path => Ok(()),
    }
}

/// The value of `view` with the ref and projection (or fields) of `prev` put back.
fn with_ref(view: &View, prev: &Value) -> Value {
    let mut out = view.value.clone();
    let fields = match view.kind {
        Kind::Host(_) => ["data", "columns"],
        Kind::List(_) => ["data", "fields"],
    };
    if let Value::Object(option) = &mut out {
        for field in fields {
            if let Some(v) = prev.get(field) {
                option.insert(field.to_owned(), v.clone());
            }
        }
    }
    out
}

/// The chart and table params and bound lists of `slide` and its elements.
fn views(registry: &WidgetRegistry, slide: &Slide) -> Views {
    let mut out = Views::new();
    push(&mut out, registry, &slide.kind, &slide.id, &slide.params);
    for located in slide.walk() {
        let e = located.element;
        push(&mut out, registry, &e.kind, &e.id, &e.params);
    }
    out
}

fn push(out: &mut Views, registry: &WidgetRegistry, kind: &str, owner: &str, params: &Params) {
    let Some(schema) = registry.get(kind) else { return };
    for p in &schema.params {
        let kind = match (&p.ty, p.ty.host()) {
            (_, Some(host @ (HostType::Chart | HostType::Table))) => Kind::Host(host),
            (ParamType::List { item, .. }, _) => Kind::List(item.clone()),
            _ => continue,
        };
        if let Some(ParamValue::Value(v)) = params.get(&p.name) {
            out.insert((owner.to_owned(), p.name.clone()), View { kind, value: v.clone() });
        }
    }
}
