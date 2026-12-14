//! `params`: widget params a widget cannot honor, so it draws a visible fallback (equal
//! columns for a ratio of the wrong length, one cell for a first cell spanning more columns
//! than the grid has, an empty bar for a bar with nothing to share, a flow link left
//! undrawn, a comparison cell with no column, a one-number sparkline, an empty gauge range).
//! The rule reads the deck model and applies the same test as the widget's Typst code,
//! so the finding names what the slide shows.
//!
//! A stored deck holds a flat list as a binding to a deck data: the rules read the deck the
//! lint filled with the items the render read ([`super::filled`]). A list still pending (its
//! base not read yet) stays a binding, and its element is not checked.

use std::collections::{HashMap, HashSet};

use oku_slides_core::kinds::base;
use oku_slides_core::params::{ListItem, ParamValue, Params};
use oku_slides_core::{Deck, ListBinding, ResolvedList, ResolvedLists, ViewKey};
use serde_json::Value;

use super::{Finding, FindingKind, ParamFault};

/// One finding per element param its widget draws a fallback for, in each slide of `filled`
/// (the deck with its read lists filled in); `lists`, the render's, tells a pending list.
pub(super) fn check(filled: &Deck, lists: &ResolvedLists, out: &mut Vec<Finding>) {
    for slide in &filled.slides {
        for located in slide.walk() {
            let e = located.element;
            let pending = |param: &str| {
                let key = ViewKey { slide: slide.id.clone(), element: e.id.clone(), param: param.to_owned() };
                matches!(lists.get(&key), Some(ResolvedList::Pending))
            };
            let faults = match e.kind.as_str() {
                base::STACK => stack(&e.params),
                base::BAR => bar(&e.params, &pending),
                base::FLOW => flow(&e.params, &pending),
                base::COMPARE => compare(&e.params, &pending),
                base::STAT => stat(&e.params, &pending),
                base::GAUGE => gauge(&e.params, &pending),
                _ => continue,
            };
            out.extend(faults.into_iter().map(|(param, fault)| Finding {
                slide: slide.id.clone(),
                element: Some(e.id.clone()),
                kind: FindingKind::Param { param: param.to_owned(), fault },
            }));
        }
    }
}

/// `base/stack` (`stack.typ`): in columns or grid mode, a `weights` ratio sizes the `count`
/// columns (one per child when unset) only when it has one part per column; else they stay
/// equal. In grid mode, a `hero` of `wide` or `big` spans the first child over two columns
/// only when there are two; else it stays one cell. Rows mode and a stack with no column
/// ignore both.
fn stack(params: &Params) -> Vec<(&'static str, ParamFault)> {
    let layout = params.text("layout");
    if layout.is_none_or(|l| l == "rows") {
        return Vec::new();
    }
    let children = match params.get("children") {
        Some(ParamValue::Slot(children)) => children.len(),
        _ => 0,
    };
    let columns = match params.get("count") {
        Some(ParamValue::Value(v)) if !v.is_null() => {
            // A count that is not a whole number fails the render: nothing to compare.
            let Some(n) = v.as_u64().and_then(|n| usize::try_from(n).ok()) else { return Vec::new() };
            n
        }
        _ => children,
    };
    let mut out = Vec::new();
    if let Some(weights) = params.text("weights").filter(|w| *w != "equal") {
        let parts = weights.split(':').count();
        if columns != 0 && parts != columns {
            out.push(("weights", ParamFault::WeightsCount { parts, columns }));
        }
    }
    let wide = matches!(params.text("hero"), Some("wide" | "big"));
    if layout == Some("grid") && wide && children > 0 && columns < 2 {
        out.push(("hero", ParamFault::SpanColumns { span: 2, columns }));
    }
    out
}

/// A number param as a float; `None` when it is unset, null or not a number.
fn number(params: &Params, name: &str) -> Option<f64> {
    match params.get(name) {
        Some(ParamValue::Value(v)) => v.as_f64(),
        _ => None,
    }
}

/// `base/bar` (`bar.typ`): an unset segment value counts as zero. In `parts` mode a negative
/// value, else a total of zero, leaves nothing to share. In `progress` mode only the first
/// segment counts: a negative value, and a `target` that is unset or not above zero, each
/// leave nothing to fill. The widget then draws an empty bar.
fn bar(params: &Params, pending: &Pending<'_>) -> Vec<(&'static str, ParamFault)> {
    let progress = params.text("mode") == Some("progress");
    let Some(segments) = items(params, "segments", pending) else { return Vec::new() };
    let values: Vec<f64> = segments.iter().map(|item| number(&item.values, "value").unwrap_or(0.0)).collect();
    let counted = if progress { &values[..values.len().min(1)] } else { &values[..] };
    let mut out = Vec::new();
    if counted.iter().any(|v| *v < 0.0) {
        out.push(("segments", ParamFault::NegativeValue));
    } else if !progress && counted.iter().sum::<f64>() <= 0.0 {
        out.push(("segments", ParamFault::ZeroTotal));
    }
    if progress {
        match number(params, "target") {
            None => out.push(("target", ParamFault::MissingTarget)),
            Some(t) if t <= 0.0 => out.push(("target", ParamFault::TargetNotPositive)),
            Some(_) => {}
        }
    }
    out
}

/// `base/flow` (`flow.typ`): a node's `key` names it in `links`. A repeated key keeps its
/// first node, later ones are not drawn. In declaration order, a link is not drawn when an
/// endpoint is unset, empty or names no node, when it links a node to itself, or when it
/// repeats an earlier such link; then, over the links left, when its target already reaches
/// its source through the links kept before it (it would close a cycle).
fn flow(params: &Params, pending: &Pending<'_>) -> Vec<(&'static str, ParamFault)> {
    let key = |p: &Params, name: &str| p.text(name).filter(|k| !k.is_empty()).map(str::to_owned);
    let mut out = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut shown = 0;
    let (Some(nodes), Some(links)) = (items(params, "nodes", pending), items(params, "links", pending)) else {
        return Vec::new();
    };
    for node in nodes {
        match key(&node.values, "key") {
            Some(k) if index.contains_key(&k) => out.push(("nodes", ParamFault::DuplicateKey { key: k })),
            Some(k) => {
                index.insert(k, shown);
                shown += 1;
            }
            None => shown += 1,
        }
    }
    // Link faults by link position, so they come out in declaration order.
    let mut faults: Vec<(usize, ParamFault)> = Vec::new();
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for (at, link) in links.iter().enumerate() {
        let (from, to) = (key(&link.values, "from"), key(&link.values, "to"));
        let (Some(a), Some(b)) = (from.as_ref().and_then(|k| index.get(k)), to.as_ref().and_then(|k| index.get(k)))
        else {
            let (from, to) = (from.unwrap_or_default(), to.unwrap_or_default());
            faults.push((at, ParamFault::UnknownEndpoint { from, to }));
            continue;
        };
        let (from, to) = (from.unwrap_or_default(), to.unwrap_or_default());
        if a == b {
            faults.push((at, ParamFault::SelfLink { key: from }));
        } else if !seen.insert((*a, *b)) {
            faults.push((at, ParamFault::DuplicateLink { from, to }));
        } else {
            edges.push((at, *a, *b, from, to));
        }
    }
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); shown];
    for (at, a, b, from, to) in edges {
        if reaches(&next, b, a) {
            faults.push((at, ParamFault::Cycle { from, to }));
        } else {
            next[a].push(b);
        }
    }
    faults.sort_by_key(|(at, _)| *at);
    out.extend(faults.into_iter().map(|(_, fault)| ("links", fault)));
    out
}

/// `base/compare` (`compare.typ`): each criterion holds one cell per option, in order. A
/// criterion with fewer cells leaves the last columns empty, one with more does not draw the
/// extra ones. When several options are marked `recommended`, only the first is highlighted.
fn compare(params: &Params, pending: &Pending<'_>) -> Vec<(&'static str, ParamFault)> {
    let (Some(options), Some(criteria)) = (items(params, "options", pending), items(params, "criteria", pending))
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let recommended =
        options.iter().filter(|o| matches!(o.values.value("recommended"), Some(Value::Bool(true)))).count();
    if recommended > 1 {
        out.push(("options", ParamFault::SeveralRecommended { count: recommended }));
    }
    let expected = options.len();
    for criterion in criteria {
        let found = criterion.values.list("cells").unwrap_or_default().len();
        match found.cmp(&expected) {
            std::cmp::Ordering::Less => out.push(("criteria", ParamFault::MissingCells { found, expected })),
            std::cmp::Ordering::Greater => out.push(("criteria", ParamFault::ExtraCells { found, expected })),
            std::cmp::Ordering::Equal => {}
        }
    }
    out
}

/// `base/stat` (`stat.typ`): a figure's `trend` needs two numbers to draw a sparkline; with
/// fewer, nothing is drawn. The numbers are those the widget reads: words split by blanks or
/// `;`, a decimal comma allowed, other words skipped.
fn stat(params: &Params, pending: &Pending<'_>) -> Vec<(&'static str, ParamFault)> {
    let Some(figures) = items(params, "figures", pending) else { return Vec::new() };
    let short = figures.iter().any(|f| {
        let text = f.values.text("trend").unwrap_or_default();
        !text.trim().is_empty() && trend_numbers(text) < 2
    });
    if short { vec![("figures", ParamFault::ShortTrend)] } else { Vec::new() }
}

/// How many numbers the trend `text` holds, as `stat.typ` reads it: `-?digits` with an optional
/// `.digits` part (a comma stands for the point); `inf`, `1e3`, `+3` and `.5` are not numbers.
fn trend_numbers(text: &str) -> usize {
    let is_number = |w: &str| {
        let w = w.strip_prefix('-').unwrap_or(w);
        let (whole, frac) = w.split_once('.').map_or((w, None), |(a, b)| (a, Some(b)));
        let digits = |d: &str| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit());
        digits(whole) && frac.is_none_or(digits)
    };
    text.split(|c: char| c.is_whitespace() || c == ';')
        .filter(|w| is_number(&w.trim_matches(',').replace(',', ".")))
        .count()
}

/// `base/gauge` (`gauge.typ`): `min` defaults to 0 and `max` to 100; a `max` not above `min`
/// leaves no range to fill, so only the track is drawn.
fn gauge(params: &Params, pending: &Pending<'_>) -> Vec<(&'static str, ParamFault)> {
    let Some(gauges) = items(params, "gauges", pending) else { return Vec::new() };
    let bad =
        gauges.iter().any(|g| number(&g.values, "max").unwrap_or(100.0) <= number(&g.values, "min").unwrap_or(0.0));
    if bad { vec![("gauges", ParamFault::GaugeRange)] } else { Vec::new() }
}

/// Whether list param `name` of the element being checked is pending in the render's lists.
type Pending<'a> = dyn Fn(&str) -> bool + 'a;

/// The items of list param `name`, after filling: none when it is unset or not a list, as
/// Typst reads it. `None` for a binding left in place, whose items are not known: a pending
/// list, or a binding the render's lists miss (a caller bug, warned about).
fn items<'a>(params: &'a Params, name: &str, pending: &Pending<'_>) -> Option<&'a [ListItem]> {
    match params.get(name) {
        Some(ParamValue::Value(v)) if ListBinding::from_value(v).is_some() => {
            if !pending(name) {
                debug_assert!(false, "list param {name} is bound but the render's lists miss it");
                tracing::warn!(param = name, "bound list param missing from the render's lists: not checked");
            }
            None
        }
        _ => Some(params.list(name).unwrap_or_default()),
    }
}

/// Whether `target` is reachable from `start` over the arcs `next`, in at most `next.len()`
/// breadth-first steps, as `flow.typ` walks them.
fn reaches(next: &[Vec<usize>], start: usize, target: usize) -> bool {
    let mut reached = vec![false; next.len()];
    reached[start] = true;
    let mut frontier = vec![start];
    for _ in 0..next.len() {
        let mut grown = Vec::new();
        for u in frontier {
            for &v in &next[u] {
                if !reached[v] {
                    reached[v] = true;
                    grown.push(v);
                }
            }
        }
        if grown.is_empty() {
            break;
        }
        frontier = grown;
    }
    reached[target]
}

#[cfg(test)]
#[path = "params_tests.rs"]
mod params_tests;
