use oku_slides_core::{ResolvedList, ResolvedLists, ViewKey};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::super::fixture::{deck, elem, layout, no_lists, zone};
use super::super::{Finding, FindingKind, LintThresholds, lint};

fn heading(t: &str) -> Value {
    json!({ "runs": [{ "t": t }], "heading": 2 })
}

fn paragraph(t: &str) -> Value {
    json!({ "runs": [{ "t": t }] })
}

fn text(id: &str, body: &Value) -> Value {
    json!({ "id": id, "kind": "base/text", "params": { "body": body } })
}

fn empty_body(heading_only: bool) -> Finding {
    Finding { slide: "s1".into(), element: None, kind: FindingKind::EmptyBody { heading_only } }
}

/// The empty-body findings of slide `s1` of `kind` with `params`, its bound lists read as `lists`.
fn run_with(kind: &str, params: &Value, lists: &ResolvedLists) -> Vec<Finding> {
    let d = deck(json!([{ "id": "s1", "kind": kind, "params": params }]));
    lint(&d, lists, &layout(&[("s1", 1)]), &LintThresholds::DEFAULT, None)
        .into_iter()
        .filter(|f| matches!(f.kind, FindingKind::EmptyBody { .. }))
        .collect()
}

fn run(params: &Value) -> Vec<Finding> {
    run_with("essentiel/content", params, &no_lists())
}

#[test]
fn empty_body_title_alone_is_reported_as_empty() {
    assert_that!(run(&json!({ "title": "Decision" }))).is_equal_to(vec![empty_body(false)]);
}

#[test]
fn empty_body_blank_text_and_empty_paragraphs_are_reported_as_empty() {
    for body in [json!([]), json!([paragraph("")]), json!([paragraph("  ")]), json!("")] {
        let blocks = json!([text("t", &body)]);
        assert_that!(run(&json!({ "title": "Decision", "blocks": blocks })))
            .named(&body.to_string())
            .is_equal_to(vec![empty_body(false)]);
    }
}

#[test]
fn empty_body_heading_lines_only_are_reported_as_headings() {
    let one = json!([text("t", &json!([heading("Decision")]))]);
    assert_that!(run(&json!({ "title": "Decision", "blocks": one }))).is_equal_to(vec![empty_body(true)]);
    let two = json!([text("t", &json!([heading("A"), heading("B")])), text("u", &json!([heading("C")]))]);
    assert_that!(run(&json!({ "title": "Decision", "elements": two }))).is_equal_to(vec![empty_body(true)]);
}

#[test]
fn empty_body_heading_over_a_paragraph_or_a_plain_text_is_content() {
    let mixed = json!([text("t", &json!([heading("Decision"), paragraph("We keep option B.")]))]);
    assert_that!(run(&json!({ "title": "Decision", "blocks": mixed }))).is_empty();
    let plain = json!([text("t", &json!("We keep option B."))]);
    assert_that!(run(&json!({ "title": "Decision", "blocks": plain }))).is_empty();
}

#[test]
fn empty_body_a_picture_a_chart_or_any_widget_is_content() {
    for kind in ["base/image", "base/chart", "base/stat", "base/shape"] {
        let blocks = json!([{ "id": "w", "kind": kind, "params": {} }]);
        assert_that!(run(&json!({ "blocks": blocks }))).named(kind).is_empty();
    }
}

#[test]
fn empty_body_a_container_is_judged_by_its_children() {
    let with = |child: Value| json!([{ "id": "st", "kind": "base/stack", "params": { "blocks": [child] } }]);
    assert_that!(run(&json!({ "blocks": with(text("t", &json!([paragraph("Real")]))) }))).is_empty();
    assert_that!(run(&json!({ "blocks": with(text("t", &json!([heading("Only")]))) })))
        .is_equal_to(vec![empty_body(true)]);
    let picture = json!({ "id": "i", "kind": "base/image", "params": {} });
    assert_that!(run(&json!({ "blocks": with(picture) }))).is_empty();
}

#[test]
fn empty_body_sparse_layouts_let_a_lone_heading_through_but_not_an_empty_body() {
    let lone = json!([text("t", &json!([heading("Ship it")]))]);
    for layout in ["center", "quote"] {
        assert_that!(run(&json!({ "layout": layout, "blocks": lone }))).named(layout).is_empty();
        assert_that!(run(&json!({ "layout": layout, "title": "Q" })))
            .named(layout)
            .is_equal_to(vec![empty_body(false)]);
    }
}

#[test]
fn empty_body_other_layouts_are_not_content_slides() {
    for kind in ["essentiel/title", "essentiel/chapter", "essentiel/toc", "essentiel/end", "essentiel/blank"] {
        assert_that!(run_with(kind, &json!({ "title": "Chapter two" }), &no_lists())).named(kind).is_empty();
    }
}

fn bound_bar(list: ResolvedList) -> Vec<Finding> {
    let binding = json!({ "data": "segments", "fields": { "label": "label", "value": "value" } });
    let bar = json!({ "id": "w", "kind": "base/bar", "params": { "mode": "parts", "segments": binding } });
    let key = ViewKey { slide: "s1".into(), element: "w".into(), param: "segments".into() };
    run_with("essentiel/content", &json!({ "blocks": [bar] }), &ResolvedLists::from([(key, list)]))
}

#[test]
fn empty_body_an_empty_bound_list_is_reported_as_empty() {
    assert_that!(bound_bar(ResolvedList::Items(Vec::new()))).is_equal_to(vec![empty_body(false)]);
}

#[test]
fn empty_body_a_pending_or_filled_bound_list_is_not_reported() {
    assert_that!(bound_bar(ResolvedList::Pending)).is_empty();
    let item =
        serde_json::from_value(json!({ "id": "a", "label": "A", "value": 50 })).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(bound_bar(ResolvedList::Items(vec![item]))).is_empty();
}

#[test]
fn empty_body_replaces_underfilled_on_the_slide_it_reports() {
    let blocks = json!([text("t", &json!([heading("Decision")]))]);
    let d = deck(json!([{ "id": "s1", "kind": "essentiel/content", "params": { "blocks": blocks } }]));
    let mut l = layout(&[("s1", 1)]);
    l.zones = vec![zone(1)];
    l.boxes = vec![elem("t", 1, (40.0, 100.0, 400.0, 20.0))];
    assert_that!(lint(&d, &no_lists(), &l, &LintThresholds::DEFAULT, None)).is_equal_to(vec![empty_body(true)]);
}

#[test]
fn empty_body_is_an_advisory_with_its_own_key() {
    let kind = FindingKind::EmptyBody { heading_only: false };
    assert_that!(kind.key()).is_equal_to("empty_body");
    assert_that!(FindingKind::KEYS.contains(&"empty_body")).is_true();
    assert_that!(kind.severity()).is_equal_to(crate::lint::LintSeverity::Advisory);
}
