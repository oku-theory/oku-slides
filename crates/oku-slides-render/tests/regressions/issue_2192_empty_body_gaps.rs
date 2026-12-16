//! t-2192: the `empty_body` rule read any widget but a text as content, so a content slide
//! holding only an empty `base/stack`, or a timeline bound to a table with no row, was never
//! reported; and it checked `essentiel/content` alone, so another pack's content layout was
//! never reported either. Widgets are now read through their schema, and a slide is checked
//! when its layout declares a laid-out (flow) body.

use std::collections::BTreeMap;

use oku_slides_core::{DECK_VERSION, Deck, PackKind};
use oku_slides_render::{Finding, FindingKind, LintThresholds, PackSet, Renderer, lint};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{pack_of_kind, renderer, renderer_with};

/// A layout `acme/page`: a title over the laid-out `body`.
const PAGE: &str = "#import \"/oku-slides/lib.typ\": widget, blank-slide, params as p\n\
    #let widget = widget(\"page\", category: \"slide\", \
    params: (title: p.plain(), body: p.slot(mode: \"flow\")), \
    (args, ctx) => blank-slide(id: ctx.id, { args.title; for b in args.body { b.body } }))\n";

/// The empty-body findings of `deck`, linted on its own render by `r` as the worker does.
fn empty_findings(mut r: Renderer, deck: &Value) -> Vec<Finding> {
    let deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let compiled = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    lint(&deck, r.lists(), compiled.layout(), r.registry(), &LintThresholds::DEFAULT, None)
        .into_iter()
        .filter(|f| matches!(f.kind, FindingKind::EmptyBody { .. }))
        .collect()
}

fn empty_body() -> Vec<Finding> {
    vec![Finding { slide: "s".into(), element: None, kind: FindingKind::EmptyBody { heading_only: false } }]
}

/// A deck whose content slide `s` holds a timeline bound to deck data of `rows`.
fn bound_timeline(rows: &[&str]) -> Value {
    let cells: serde_json::Map<String, Value> =
        rows.iter().flat_map(|r| [(format!("{r}/an"), json!("2021")), (format!("{r}/tx"), json!("Launch"))]).collect();
    let data = json!({ "d": { "name": "steps", "kind": "manual", "table": {
        "generation": "g",
        "columns": [{ "id": "an", "name": "Year", "type": "text" }, { "id": "tx", "name": "Step", "type": "text" }],
        "rows": rows, "cells": cells } } });
    let binding = json!({ "data": "d", "fields": { "date": "an", "title": "tx" } });
    let timeline = json!({ "id": "w", "kind": "base/timeline", "params": { "steps": binding } });
    json!({ "version": DECK_VERSION, "data": data, "slides": [
        { "id": "s", "kind": "essentiel/content", "params": { "title": "Roadmap", "blocks": [timeline] } }] })
}

#[test]
fn issue_2192_a_timeline_bound_to_no_row_is_reported() {
    assert_that!(empty_findings(renderer(), &bound_timeline(&[]))).is_equal_to(empty_body());
    assert_that!(empty_findings(renderer(), &bound_timeline(&["r1"]))).is_empty();
}

#[test]
fn issue_2192_an_empty_stack_is_reported() {
    let stack = json!({ "id": "w", "kind": "base/stack", "params": { "layout": "columns", "children": [] } });
    let deck = json!({ "version": DECK_VERSION, "slides": [
        { "id": "s", "kind": "essentiel/content", "params": { "title": "Options", "blocks": [stack] } }] });
    assert_that!(empty_findings(renderer(), &deck)).is_equal_to(empty_body());
}

#[test]
fn issue_2192_a_content_layout_of_another_pack_is_reported() {
    let pack = pack_of_kind(PackKind::Layouts, "acme", "acme", &[("page", PAGE)]);
    let set = PackSet::new(vec![pack]).unwrap_or_else(|e| panic!("{e}"));
    let slide = |body: Value| {
        json!({ "version": DECK_VERSION, "slides": [
            { "id": "s", "kind": "acme/page", "params": { "title": "Q", "body": body } }] })
    };
    assert_that!(empty_findings(renderer_with(&set), &slide(json!([])))).is_equal_to(empty_body());
    let text = json!([{ "id": "t", "kind": "base/text", "params": { "body": "We keep option B." } }]);
    assert_that!(empty_findings(renderer_with(&set), &slide(text))).is_empty();
}
