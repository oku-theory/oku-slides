use serde_json::{Value, json};
use speculoos::prelude::*;

use super::check;
use crate::lint::filled;
use crate::lint::fixture::{deck, no_lists};
use crate::lint::{Finding, FindingKind, ParamFault};

fn card(id: &str) -> Value {
    json!({ "id": id, "kind": "base/card", "params": { "title": id } })
}

/// A content slide `s` whose only block is a stack `st` of `children` cards with `params`.
fn findings(children: usize, params: Value) -> Vec<Finding> {
    let mut p = params;
    p["children"] = Value::Array((0..children).map(|i| card(&format!("c{i}"))).collect());
    let stack = json!({ "id": "st", "kind": "base/stack", "params": p });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [stack] } }]));
    let mut out = Vec::new();
    check(&d, &no_lists(), &mut out);
    out
}

fn weights(parts: usize, columns: usize) -> Finding {
    Finding {
        slide: "s".into(),
        element: Some("st".into()),
        kind: FindingKind::Param { param: "weights".into(), fault: ParamFault::WeightsCount { parts, columns } },
    }
}

#[test]
fn matching_ratio_in_columns_is_fine() {
    assert_that!(findings(2, json!({ "layout": "columns", "weights": "2:1" }))).is_empty();
    assert_that!(findings(3, json!({ "layout": "columns", "weights": "1:2:1" }))).is_empty();
}

#[test]
fn ratio_of_two_on_three_columns_is_a_finding() {
    let out = findings(3, json!({ "layout": "columns", "weights": "2:1" }));
    assert_that!(out).is_equal_to(vec![weights(2, 3)]);
}

#[test]
fn grid_counts_its_count_columns() {
    assert_that!(findings(6, json!({ "layout": "grid", "count": 3, "weights": "1:2:1" }))).is_empty();
    let out = findings(6, json!({ "layout": "grid", "count": 2, "weights": "1:2:1" }));
    assert_that!(out).is_equal_to(vec![weights(3, 2)]);
}

#[test]
fn rows_mode_ignores_weights() {
    assert_that!(findings(3, json!({ "layout": "rows", "weights": "2:1" }))).is_empty();
}

#[test]
fn equal_or_absent_weights_are_fine() {
    assert_that!(findings(3, json!({ "layout": "columns", "weights": "equal" }))).is_empty();
    assert_that!(findings(3, json!({ "layout": "columns" }))).is_empty();
}

#[test]
fn empty_stack_has_no_column_to_size() {
    assert_that!(findings(0, json!({ "layout": "columns", "weights": "2:1" }))).is_empty();
}

#[test]
fn nested_stack_is_checked() {
    let inner = json!({ "id": "in", "kind": "base/stack",
        "params": { "layout": "columns", "weights": "3:1", "children": [card("a"), card("b"), card("c")] } });
    let outer = json!({ "id": "out", "kind": "base/stack", "params": { "layout": "rows", "children": [inner] } });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [outer] } }]));
    let mut out = Vec::new();
    check(&d, &no_lists(), &mut out);
    let expected = Finding {
        slide: "s".into(),
        element: Some("in".into()),
        kind: FindingKind::Param { param: "weights".into(), fault: ParamFault::WeightsCount { parts: 2, columns: 3 } },
    };
    assert_that!(out).is_equal_to(vec![expected]);
}

#[test]
fn other_kinds_are_not_read() {
    let card = json!({ "id": "k", "kind": "base/card", "params": { "layout": "columns", "weights": "2:1" } });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [card] } }]));
    let mut out = Vec::new();
    check(&d, &no_lists(), &mut out);
    assert_that!(out).is_empty();
}

fn bar_findings(params: Value, values: &[Option<f64>]) -> Vec<Finding> {
    let mut p = params;
    let items: Vec<Value> = values
        .iter()
        .enumerate()
        .map(|(i, v)| match v {
            Some(v) => json!({ "id": format!("i{i}"), "label": "L", "value": v }),
            None => json!({ "id": format!("i{i}"), "label": "L" }),
        })
        .collect();
    if !items.is_empty() {
        p["segments"] = Value::Array(items);
    }
    let bar = json!({ "id": "b", "kind": "base/bar", "params": p });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [bar] } }]));
    let mut out = Vec::new();
    check(&d, &no_lists(), &mut out);
    out
}

fn bar_fault(param: &str, fault: ParamFault) -> Finding {
    Finding {
        slide: "s".into(),
        element: Some("b".into()),
        kind: FindingKind::Param { param: param.to_owned(), fault },
    }
}

#[test]
fn parts_with_a_positive_total_is_fine() {
    assert_that!(bar_findings(json!({}), &[Some(3.0), Some(1.0)])).is_empty();
    assert_that!(bar_findings(json!({ "mode": "parts" }), &[Some(0.0), Some(1.0)])).is_empty();
}

#[test]
fn parts_with_a_zero_total_is_a_finding() {
    let out = bar_findings(json!({}), &[Some(0.0), Some(0.0)]);
    assert_that!(out).is_equal_to(vec![bar_fault("segments", ParamFault::ZeroTotal)]);
    // An unset value counts as zero, and so does a bar with no segment at all.
    let out = bar_findings(json!({}), &[None, Some(0.0)]);
    assert_that!(out).is_equal_to(vec![bar_fault("segments", ParamFault::ZeroTotal)]);
    let out = bar_findings(json!({}), &[]);
    assert_that!(out).is_equal_to(vec![bar_fault("segments", ParamFault::ZeroTotal)]);
}

#[test]
fn a_negative_value_is_one_finding_even_with_a_zero_total() {
    let out = bar_findings(json!({}), &[Some(3.0), Some(-1.0)]);
    assert_that!(out).is_equal_to(vec![bar_fault("segments", ParamFault::NegativeValue)]);
    let out = bar_findings(json!({}), &[Some(-1.0), Some(1.0)]);
    assert_that!(out).is_equal_to(vec![bar_fault("segments", ParamFault::NegativeValue)]);
}

#[test]
fn progress_needs_a_positive_target() {
    let progress = |target: Value| {
        let mut p = json!({ "mode": "progress" });
        if !target.is_null() {
            p["target"] = target;
        }
        bar_findings(p, &[Some(5.0)])
    };
    assert_that!(progress(json!(10))).is_empty();
    assert_that!(progress(json!(0.5))).is_empty();
    assert_that!(progress(Value::Null)).is_equal_to(vec![bar_fault("target", ParamFault::MissingTarget)]);
    assert_that!(progress(json!(0))).is_equal_to(vec![bar_fault("target", ParamFault::TargetNotPositive)]);
    assert_that!(progress(json!(-3))).is_equal_to(vec![bar_fault("target", ParamFault::TargetNotPositive)]);
}

#[test]
fn progress_reads_the_first_segment_only_and_a_zero_value_is_fine() {
    let p = json!({ "mode": "progress", "target": 10 });
    assert_that!(bar_findings(p.clone(), &[Some(0.0)])).is_empty();
    assert_that!(bar_findings(p.clone(), &[Some(2.0), Some(-1.0)])).is_empty();
    let out = bar_findings(p, &[Some(-2.0), Some(1.0)]);
    assert_that!(out).is_equal_to(vec![bar_fault("segments", ParamFault::NegativeValue)]);
}

#[test]
fn progress_reports_a_negative_value_and_a_missing_target_together() {
    let out = bar_findings(json!({ "mode": "progress" }), &[Some(-2.0)]);
    assert_that!(out).is_equal_to(vec![
        bar_fault("segments", ParamFault::NegativeValue),
        bar_fault("target", ParamFault::MissingTarget),
    ]);
}

#[test]
fn target_is_ignored_in_parts_mode() {
    assert_that!(bar_findings(json!({ "target": -4 }), &[Some(1.0)])).is_empty();
}

/// The param findings of a flow `f` with nodes of these keys (`None`: no key) and these links.
fn flow_findings(keys: &[Option<&str>], pairs: &[(&str, &str)]) -> Vec<Finding> {
    let nodes: Vec<Value> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| match k {
            Some(k) => json!({ "id": format!("n{i}"), "key": k, "title": "T" }),
            None => json!({ "id": format!("n{i}"), "title": "T" }),
        })
        .collect();
    let links: Vec<Value> =
        pairs.iter().enumerate().map(|(i, (f, t))| json!({ "id": format!("l{i}"), "from": f, "to": t })).collect();
    let flow = json!({ "id": "f", "kind": "base/flow", "params": { "nodes": nodes, "links": links } });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [flow] } }]));
    let mut out = Vec::new();
    check(&d, &no_lists(), &mut out);
    out
}

fn flow_fault(param: &str, fault: ParamFault) -> Finding {
    Finding {
        slide: "s".into(),
        element: Some("f".into()),
        kind: FindingKind::Param { param: param.to_owned(), fault },
    }
}

fn keys<'a>(names: &[&'a str]) -> Vec<Option<&'a str>> {
    names.iter().map(|n| Some(*n)).collect()
}

fn cycle(from: &str, to: &str) -> Finding {
    flow_fault("links", ParamFault::Cycle { from: from.into(), to: to.into() })
}

#[test]
fn a_flow_without_a_bad_link_is_fine() {
    let k = keys(&["a", "b", "c", "d"]);
    assert_that!(flow_findings(&k, &[("a", "b"), ("b", "c"), ("a", "c"), ("d", "c")])).is_empty();
    assert_that!(flow_findings(&k, &[])).is_empty();
    // Nodes without a key are drawn and never duplicates of each other.
    assert_that!(flow_findings(&[None, None, Some("a")], &[])).is_empty();
}

#[test]
fn a_link_with_an_unknown_or_empty_endpoint_is_a_finding() {
    let out = flow_findings(&keys(&["a", "b"]), &[("a", "z"), ("", "b"), ("y", "y")]);
    assert_that!(out).is_equal_to(vec![
        flow_fault("links", ParamFault::UnknownEndpoint { from: "a".into(), to: "z".into() }),
        flow_fault("links", ParamFault::UnknownEndpoint { from: String::new(), to: "b".into() }),
        flow_fault("links", ParamFault::UnknownEndpoint { from: "y".into(), to: "y".into() }),
    ]);
    // A node without a key cannot be linked to, even by an empty key.
    let out = flow_findings(&[None, Some("a")], &[("", "a")]);
    assert_that!(out)
        .is_equal_to(vec![flow_fault("links", ParamFault::UnknownEndpoint { from: String::new(), to: "a".into() })]);
}

#[test]
fn a_self_link_and_a_duplicate_link_are_findings() {
    let out = flow_findings(&keys(&["a", "b"]), &[("a", "a"), ("a", "b"), ("a", "b")]);
    assert_that!(out).is_equal_to(vec![
        flow_fault("links", ParamFault::SelfLink { key: "a".into() }),
        flow_fault("links", ParamFault::DuplicateLink { from: "a".into(), to: "b".into() }),
    ]);
}

#[test]
fn the_link_that_closes_a_cycle_in_declaration_order_is_the_finding() {
    let k = keys(&["a", "b", "c"]);
    assert_that!(flow_findings(&k, &[("a", "b"), ("b", "a")])).is_equal_to(vec![cycle("b", "a")]);
    assert_that!(flow_findings(&k, &[("a", "b"), ("b", "c"), ("c", "a")])).is_equal_to(vec![cycle("c", "a")]);
    assert_that!(flow_findings(&k, &[("c", "a"), ("a", "b"), ("b", "c")])).is_equal_to(vec![cycle("b", "c")]);
    // c→a reaches back over the two kept links a→b and b→c.
    let out = flow_findings(&k, &[("a", "b"), ("b", "a"), ("b", "c"), ("c", "a")]);
    assert_that!(out).is_equal_to(vec![cycle("b", "a"), cycle("c", "a")]);
}

#[test]
fn a_copy_of_a_link_is_a_duplicate_even_when_the_first_closes_a_cycle() {
    let out = flow_findings(&keys(&["a", "b"]), &[("a", "b"), ("b", "a"), ("b", "a")]);
    assert_that!(out).is_equal_to(vec![
        cycle("b", "a"),
        flow_fault("links", ParamFault::DuplicateLink { from: "b".into(), to: "a".into() }),
    ]);
}

#[test]
fn a_duplicate_key_is_a_finding_and_links_resolve_to_the_first_node() {
    let out = flow_findings(&keys(&["a", "b", "a", "a"]), &[("a", "b"), ("b", "a")]);
    assert_that!(out).is_equal_to(vec![
        flow_fault("nodes", ParamFault::DuplicateKey { key: "a".into() }),
        flow_fault("nodes", ParamFault::DuplicateKey { key: "a".into() }),
        cycle("b", "a"),
    ]);
}

#[test]
fn a_flow_without_nodes_has_only_unknown_endpoints() {
    let out = flow_findings(&[], &[("a", "b")]);
    assert_that!(out)
        .is_equal_to(vec![flow_fault("links", ParamFault::UnknownEndpoint { from: "a".into(), to: "b".into() })]);
}

/// The param findings of a compare with `options` (`true`: recommended) and criteria holding
/// these numbers of cells.
fn compare_findings(options: &[bool], cells: &[usize]) -> Vec<Finding> {
    let options: Vec<Value> = options
        .iter()
        .enumerate()
        .map(|(i, r)| json!({ "id": format!("o{i}"), "name": "N", "recommended": r }))
        .collect();
    let criteria: Vec<Value> = cells
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let cells: Vec<Value> = (0..*n).map(|k| json!({ "id": format!("k{k}"), "value": "v" })).collect();
            json!({ "id": format!("c{i}"), "label": "L", "cells": cells })
        })
        .collect();
    let compare = json!({ "id": "w", "kind": "base/compare", "params": { "options": options, "criteria": criteria } });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [compare] } }]));
    let mut out = Vec::new();
    check(&d, &no_lists(), &mut out);
    out
}

/// The finding of `fault` on param `param` of element `w` in slide `s`, as the fixtures name them.
fn w_finding(param: &str, fault: ParamFault) -> Finding {
    Finding {
        slide: "s".into(),
        element: Some("w".into()),
        kind: FindingKind::Param { param: param.to_owned(), fault },
    }
}

#[test]
fn a_compare_with_one_cell_per_option_and_at_most_one_recommended_is_fine() {
    assert_that!(compare_findings(&[false, true, false], &[3, 3])).is_empty();
    assert_that!(compare_findings(&[false, false], &[2])).is_empty();
}

#[test]
fn a_criterion_with_fewer_or_more_cells_than_options_is_a_finding() {
    let out = compare_findings(&[false, false, false], &[3, 1, 0, 5]);
    assert_that!(out).is_equal_to(vec![
        w_finding("criteria", ParamFault::MissingCells { found: 1, expected: 3 }),
        w_finding("criteria", ParamFault::MissingCells { found: 0, expected: 3 }),
        w_finding("criteria", ParamFault::ExtraCells { found: 5, expected: 3 }),
    ]);
}

#[test]
fn several_recommended_options_are_one_finding_with_their_count() {
    let out = compare_findings(&[true, true, false, true], &[4]);
    assert_that!(out).is_equal_to(vec![w_finding("options", ParamFault::SeveralRecommended { count: 3 })]);
}

#[test]
fn a_compare_without_options_counts_every_cell_as_extra() {
    let out = compare_findings(&[], &[2]);
    assert_that!(out).is_equal_to(vec![w_finding("criteria", ParamFault::ExtraCells { found: 2, expected: 0 })]);
}

fn span(columns: usize) -> Finding {
    Finding {
        slide: "s".into(),
        element: Some("st".into()),
        kind: FindingKind::Param { param: "hero".into(), fault: ParamFault::SpanColumns { span: 2, columns } },
    }
}

#[test]
fn wide_or_big_hero_on_one_column_is_a_finding() {
    for hero in ["wide", "big"] {
        let out = findings(3, json!({ "layout": "grid", "count": 1, "hero": hero }));
        asserting(hero).that(&out).is_equal_to(vec![span(1)]);
    }
    // One child and no count: one column.
    assert_that!(findings(1, json!({ "layout": "grid", "hero": "wide" }))).is_equal_to(vec![span(1)]);
}

#[test]
fn hero_on_two_columns_or_more_is_fine() {
    for hero in ["wide", "big", "tall"] {
        asserting(hero).that(&findings(5, json!({ "layout": "grid", "count": 3, "hero": hero }))).is_empty();
        asserting(hero).that(&findings(2, json!({ "layout": "grid", "hero": hero }))).is_empty();
    }
}

#[test]
fn tall_or_none_hero_needs_no_second_column() {
    assert_that!(findings(3, json!({ "layout": "grid", "count": 1, "hero": "tall" }))).is_empty();
    assert_that!(findings(3, json!({ "layout": "grid", "count": 1, "hero": "none" }))).is_empty();
    assert_that!(findings(3, json!({ "layout": "grid", "count": 1 }))).is_empty();
}

#[test]
fn hero_outside_grid_mode_or_without_a_child_is_ignored() {
    for layout in ["rows", "columns"] {
        let out = findings(1, json!({ "layout": layout, "count": 1, "hero": "big" }));
        asserting(layout).that(&out).is_empty();
    }
    assert_that!(findings(0, json!({ "layout": "grid", "hero": "wide" }))).is_empty();
    assert_that!(findings(0, json!({ "layout": "grid", "count": 1, "hero": "wide" }))).is_empty();
}

#[test]
fn weights_and_hero_faults_are_both_reported() {
    let out = findings(2, json!({ "layout": "grid", "count": 1, "weights": "2:1", "hero": "wide" }));
    assert_that!(out).is_equal_to(vec![weights(2, 1), span(1)]);
}

/// The findings of a parts bar `w` whose `segments` are bound to a deck data, read through
/// `list`, the render's resolution of that binding.
fn bound_bar_findings(list: oku_slides_core::ResolvedList) -> Vec<Finding> {
    let binding = json!({ "data": "segments", "fields": { "label": "label", "value": "value" } });
    let bar = json!({ "id": "w", "kind": "base/bar", "params": { "mode": "parts", "segments": binding } });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [bar] } }]));
    let key = oku_slides_core::ViewKey { slide: "s".into(), element: "w".into(), param: "segments".into() };
    let lists = oku_slides_core::ResolvedLists::from([(key, list)]);
    let mut out = Vec::new();
    check(&filled(&d, &lists), &lists, &mut out);
    out
}

fn segment(id: &str, value: f64) -> oku_slides_core::params::ListItem {
    serde_json::from_value(json!({ "id": id, "label": id, "value": value })).unwrap()
}

#[test]
fn a_bound_list_is_checked_on_the_items_the_render_read() {
    let valid = bound_bar_findings(oku_slides_core::ResolvedList::Items(vec![segment("a", 60.0), segment("b", 40.0)]));
    assert_that!(valid).is_empty();
    let zero = bound_bar_findings(oku_slides_core::ResolvedList::Items(vec![segment("a", 0.0)]));
    assert_that!(zero).is_equal_to(vec![w_finding("segments", ParamFault::ZeroTotal)]);
}

// A pending list draws no items yet and is reported pending elsewhere: no fault from it.
#[test]
fn a_pending_bound_list_is_not_checked() {
    assert_that!(bound_bar_findings(oku_slides_core::ResolvedList::Pending)).is_empty();
}

// A binding the render's lists do not name is a caller bug: it is not silently skipped.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "the render's lists miss it")]
fn a_bound_list_missing_from_the_lists_is_a_caller_bug() {
    let binding = json!({ "data": "segments", "fields": { "label": "label", "value": "value" } });
    let bar = json!({ "id": "w", "kind": "base/bar", "params": { "mode": "parts", "segments": binding } });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [bar] } }]));
    check(&filled(&d, &no_lists()), &no_lists(), &mut Vec::new());
}

/// The param findings of one element `kind` with `params`, alone in a content slide.
fn element_findings(kind: &str, params: &Value) -> Vec<Finding> {
    let element = json!({ "id": "w", "kind": kind, "params": params });
    let d = deck(json!([{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [element] } }]));
    let mut out = Vec::new();
    check(&d, &no_lists(), &mut out);
    out
}

fn fault(param: &str, fault: ParamFault) -> Finding {
    Finding { slide: "s".into(), element: Some("w".into()), kind: FindingKind::Param { param: param.into(), fault } }
}

fn figure(trend: &str) -> Value {
    json!({ "figures": [{ "id": "i0", "value": "1", "trend": trend }] })
}

#[test]
fn a_trend_of_fewer_than_two_numbers_is_a_finding_and_two_numbers_are_fine() {
    for short in ["3", "3 words", "words only", "84 inf", "1e3 2e3", "+3 +4", ".5 .6", "5. 6."] {
        let out = element_findings("base/stat", &figure(short));
        assert_that!(out).is_equal_to(vec![fault("figures", ParamFault::ShortTrend)]);
    }
    for ok in ["3 4", "3, 4", "3;4,5", "1,5 2,5", ""] {
        assert_that!(element_findings("base/stat", &figure(ok))).is_empty();
    }
}

#[test]
fn a_gauge_with_max_not_above_min_is_a_finding_and_defaults_are_fine() {
    let ok = json!({ "gauges": [{ "id": "i0", "value": 5 }, { "id": "i1", "value": 5, "min": 10, "max": 20 }] });
    assert_that!(element_findings("base/gauge", &ok)).is_empty();
    let flat = json!({ "gauges": [{ "id": "i0", "value": 5, "min": 10, "max": 10 }] });
    assert_that!(element_findings("base/gauge", &flat)).is_equal_to(vec![fault("gauges", ParamFault::GaugeRange)]);
    let low = json!({ "gauges": [{ "id": "i0", "value": 5, "min": 150 }] });
    assert_that!(element_findings("base/gauge", &low)).is_equal_to(vec![fault("gauges", ParamFault::GaugeRange)]);
}
