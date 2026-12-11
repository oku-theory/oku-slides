use serde_json::json;
use speculoos::prelude::*;

use super::super::fixture::{deck, field, layout, slide};
use super::super::{Finding, FindingKind, LintThresholds, lint};

fn overlap(element: Option<&str>, with: &str, pct: u32) -> Finding {
    Finding {
        slide: "s1".into(),
        element: element.map(Into::into),
        kind: FindingKind::Overlap { with: with.into(), pct },
    }
}

fn run(fields: Vec<crate::FieldBox>) -> Vec<Finding> {
    let d = deck(json!([slide("s1", &["a", "b"], json!({}))]));
    let mut l = layout(&[("s1", 1)]);
    l.fields = fields;
    lint(&d, &oku_slides_core::ResolvedLists::new(), &l, &LintThresholds::DEFAULT, None)
}

#[test]
fn overlap_two_element_texts_report_the_shared_share() {
    // b covers the left half of a, both 100 × 20.
    let found = run(vec![
        field("a", "text", 1, (100.0, 100.0, 100.0, 20.0)),
        field("b", "text", 1, (150.0, 100.0, 100.0, 20.0)),
    ]);
    assert_that!(found).is_equal_to(vec![overlap(Some("a"), "b", 50)]);
}

#[test]
fn overlap_at_the_threshold_reports_nothing() {
    // 10 × 20 of 100 × 20 is exactly 10 %.
    let found = run(vec![
        field("a", "text", 1, (100.0, 100.0, 100.0, 20.0)),
        field("b", "text", 1, (190.0, 100.0, 100.0, 20.0)),
    ]);
    assert_that!(found).is_empty();
}

#[test]
fn overlap_with_a_slide_field_names_the_element_and_the_field() {
    let found = run(vec![
        field("s1", "title", 1, (100.0, 40.0, 400.0, 40.0)),
        field("a", "text", 1, (100.0, 60.0, 400.0, 40.0)),
    ]);
    assert_that!(found).is_equal_to(vec![overlap(Some("a"), "title", 50)]);
}

#[test]
fn overlap_nested_elements_report_nothing() {
    let card = json!({ "id": "card", "kind": "base/card", "params": {
        "title": "t",
        "body": [{ "id": "inner", "kind": "base/text", "params": { "text": "x" } }]
    }});
    let d = deck(json!([{ "id": "s1", "kind": "essentiel/content", "params": { "body": [card] } }]));
    let mut l = layout(&[("s1", 1)]);
    l.fields = vec![
        field("card", "title", 1, (100.0, 100.0, 300.0, 100.0)),
        field("inner", "text", 1, (100.0, 120.0, 300.0, 40.0)),
    ];
    assert_that!(lint(&d, &oku_slides_core::ResolvedLists::new(), &l, &LintThresholds::DEFAULT, None)).is_empty();
}

#[test]
fn overlap_same_owner_empty_or_degenerate_fields_report_nothing() {
    let mut empty = field("b", "text", 1, (100.0, 100.0, 100.0, 20.0));
    empty.empty = true;
    let mut nan = field("b", "x", 1, (100.0, 100.0, 100.0, 20.0));
    nan.x = f64::NAN;
    let found = run(vec![
        field("a", "text", 1, (100.0, 100.0, 100.0, 20.0)),
        field("a", "caption", 1, (100.0, 100.0, 100.0, 20.0)),
        empty,
        field("b", "note", 1, (100.0, 100.0, 0.0, 20.0)),
        nan,
    ]);
    assert_that!(found).is_empty();
}

#[test]
fn overlap_beyond_the_per_page_cap_is_not_compared() {
    let t = LintThresholds { max_texts_per_page: 1, ..LintThresholds::DEFAULT };
    let d = deck(json!([slide("s1", &["a", "b"], json!({}))]));
    let mut l = layout(&[("s1", 1)]);
    l.fields =
        vec![field("a", "text", 1, (100.0, 100.0, 100.0, 20.0)), field("b", "text", 1, (100.0, 100.0, 100.0, 20.0))];
    assert_that!(lint(&d, &oku_slides_core::ResolvedLists::new(), &l, &t, None)).is_empty();
}
