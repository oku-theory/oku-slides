//! t-2129: a stored deck never holds a flat list inline: adding one lifts it into a deck data
//! and leaves a binding in the param. The params lint read that binding as an empty list, so a
//! valid `base/bar` totalled zero, every `base/compare` criterion had extra cells, and no
//! `base/flow` fault was seen. The lint now reads the lists the render filled, so Typst and the
//! lint see the same items.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::{ChartLabels, Deck, Op, Origin, PrepareCtx, apply_all, fresh_ids, prepare_ops};
use oku_slides_render::{Finding, FindingKind, LintThresholds, ParamFault, lint};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::renderer;

/// A deck whose slide `s` holds element `w` of `kind` with `params`, built as a stored deck
/// is: the add op prepared (flat lists lifted into deck data, a binding left), then applied.
fn stored_deck(kind: &str, params: &Value) -> Deck {
    let blank = json!({ "slides": [{ "id": "s", "kind": essentiel::CONTENT, "params": { "title": "T" } }] });
    let mut deck = Deck::from_json(&blank.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let r = renderer();
    let registry = r.registry();
    let add = json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "blocks" },
        "element": { "id": "w", "kind": kind, "params": params } });
    let op: Op = serde_json::from_value(add).unwrap_or_else(|e| panic!("op: {e}"));
    let labels = ChartLabels::default();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck: &deck,
        registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::External,
        frontier: None,
        now: time::OffsetDateTime::UNIX_EPOCH,
    };
    let prepared = prepare_ops(vec![op], &mut ctx).unwrap_or_else(|e| panic!("prepare: {e:?}"));
    apply_all(&mut deck, prepared.ops, registry).unwrap_or_else(|e| panic!("apply: {e:?}"));
    deck
}

/// The param findings of `deck`, linted on its own render as the worker does.
fn param_findings(deck: &Deck) -> Vec<Finding> {
    let mut r = renderer();
    let compiled = r.render(deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    lint(deck, r.lists(), compiled.layout(), r.registry(), &LintThresholds::DEFAULT, None)
        .into_iter()
        .filter(|f| matches!(f.kind, FindingKind::Param { .. }))
        .collect()
}

fn finding(param: &str, fault: ParamFault) -> Finding {
    Finding { slide: "s".into(), element: Some("w".into()), kind: FindingKind::Param { param: param.into(), fault } }
}

/// The stored params of element `w`.
fn stored_params(deck: &Deck) -> Value {
    let stored: Value =
        serde_json::from_str(&deck.to_json().unwrap_or_else(|e| panic!("{e}"))).unwrap_or_else(|e| panic!("{e}"));
    stored["slides"][0]["params"]["blocks"][0]["params"].clone()
}

fn bar(values: [f64; 2]) -> Value {
    json!({ "mode": "parts", "segments": [
        { "id": "a", "label": "A", "value": values[0] },
        { "id": "b", "label": "B", "value": values[1] }] })
}

fn compare() -> Value {
    json!({
        "options": [
            { "id": "o1", "name": "Build", "recommended": true },
            { "id": "o2", "name": "Buy" }],
        "criteria": [
            { "id": "c1", "label": "Cost", "cells": [{ "id": "x1", "value": "High" }, { "id": "x2", "value": "Low" }] },
            { "id": "c2", "label": "Speed", "cells": [{ "id": "y1", "value": "Slow" }, { "id": "y2", "value": "Fast" }] }]
    })
}

fn flow(links: &[(&str, &str)]) -> Value {
    let links: Vec<Value> = links
        .iter()
        .enumerate()
        .map(|(i, (from, to))| json!({ "id": format!("l{i}"), "from": from, "to": to }))
        .collect();
    json!({
        "nodes": [
            { "id": "n1", "key": "a", "title": "Plan" },
            { "id": "n2", "key": "b", "title": "Build" },
            { "id": "n3", "key": "c", "title": "Ship" }],
        "links": links
    })
}

#[test]
fn stored_flat_lists_are_bindings() {
    let bar = stored_params(&stored_deck(base::BAR, &bar([60.0, 40.0])));
    let compare = stored_params(&stored_deck(base::COMPARE, &compare()));
    let flow = stored_params(&stored_deck(base::FLOW, &flow(&[("a", "b")])));
    for list in [&bar["segments"], &compare["options"], &flow["nodes"], &flow["links"]] {
        asserting(&format!("{list} is a binding")).that(&list.get("data").is_some()).is_true();
    }
}

#[test]
fn valid_parts_bar_gives_no_finding() {
    assert_that!(param_findings(&stored_deck(base::BAR, &bar([60.0, 40.0])))).is_empty();
}

#[test]
fn zero_total_bar_is_still_reported() {
    assert_that!(param_findings(&stored_deck(base::BAR, &bar([0.0, 0.0]))))
        .is_equal_to(vec![finding("segments", ParamFault::ZeroTotal)]);
}

#[test]
fn negative_progress_bar_is_still_reported() {
    let params = json!({ "mode": "progress", "target": 100, "segments": [{ "id": "a", "label": "A", "value": -5 }] });
    assert_that!(param_findings(&stored_deck(base::BAR, &params)))
        .is_equal_to(vec![finding("segments", ParamFault::NegativeValue)]);
}

#[test]
fn valid_compare_gives_no_finding() {
    assert_that!(param_findings(&stored_deck(base::COMPARE, &compare()))).is_empty();
}

#[test]
fn several_recommended_options_are_still_reported() {
    let mut params = compare();
    params["options"][1]["recommended"] = json!(true);
    assert_that!(param_findings(&stored_deck(base::COMPARE, &params)))
        .is_equal_to(vec![finding("options", ParamFault::SeveralRecommended { count: 2 })]);
}

#[test]
fn valid_flow_gives_no_finding() {
    assert_that!(param_findings(&stored_deck(base::FLOW, &flow(&[("a", "b"), ("b", "c")])))).is_empty();
}

#[test]
fn flow_cycle_is_still_reported() {
    let found = param_findings(&stored_deck(base::FLOW, &flow(&[("a", "b"), ("b", "c"), ("c", "a")])));
    assert_that!(found).is_equal_to(vec![finding("links", ParamFault::Cycle { from: "c".into(), to: "a".into() })]);
}
