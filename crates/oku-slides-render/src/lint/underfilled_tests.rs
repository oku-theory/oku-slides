use std::collections::HashSet;

use serde_json::{Value, json};
use speculoos::prelude::*;

use super::super::fixture::{acme, deck, elem, layout, no_lists, registry, registry_with, slide, zone};
use super::super::scope::Scope;
use super::super::{Finding, FindingKind, LintThresholds, lint};
use super::check;
use crate::Layout;

/// One page holding slide `s1` and its element `a`, from 100 down to `bottom` in a zone 100..500.
fn page(bottom: f64) -> Layout {
    let mut l = layout(&[("s1", 1)]);
    l.zones = vec![zone(1)];
    let mut a = elem("a", 1, (40.0, 100.0, 400.0, 0.0));
    a.h = bottom - 100.0;
    l.boxes = vec![a];
    l
}

fn run(bottom: f64, layout_param: Option<&str>) -> Vec<Finding> {
    let params = layout_param.map_or_else(|| json!({}), |l| json!({ "layout": l }));
    let d = deck(json!([slide("s1", &["a"], params)]));
    lint(&d, &no_lists(), &page(bottom), &registry(), &LintThresholds::DEFAULT, None)
}

/// The underfilled findings of the `acme/page` slide `s1` with `params`, its `a` ending at 150.
fn run_acme(params: &Value) -> Vec<Finding> {
    let text = json!({ "id": "a", "kind": "base/text", "params": { "body": "Real" } });
    let mut p = params.clone();
    p["body"] = json!([text]);
    let d = deck(json!([{ "id": "s1", "kind": "acme/page", "params": p }]));
    lint(&d, &no_lists(), &page(150.0), &registry_with(&[acme()]), &LintThresholds::DEFAULT, None)
}

#[test]
fn underfilled_layout_left_unset_or_unknown_is_read_as_its_default() {
    assert_that!(run_acme(&json!({}))).is_empty();
    assert_that!(run_acme(&json!({ "layout": "centre" }))).is_empty();
    assert_that!(run_acme(&json!({ "layout": "default" }))).has_length(1);
}

#[test]
fn underfilled_skipped_slide_reports_nothing() {
    let d = deck(json!([slide("s1", &["a"], json!({}))]));
    let l = page(150.0);
    let (mut skipped, mut kept) = (Vec::new(), Vec::new());
    check(&Scope::new(&d, &l), &registry(), &LintThresholds::DEFAULT, &HashSet::from(["s1"]), &mut skipped);
    check(&Scope::new(&d, &l), &registry(), &LintThresholds::DEFAULT, &HashSet::new(), &mut kept);
    assert_that!(skipped).is_empty();
    assert_that!(kept).has_length(1);
}

#[test]
fn underfilled_content_ends_at_half_the_zone_reports_its_fill() {
    // Zone 100..500: an element ending at 300 fills 50 %.
    assert_that!(run(300.0, None)).is_equal_to(vec![Finding {
        slide: "s1".into(),
        element: None,
        kind: FindingKind::Underfilled { fill_pct: 50 },
    }]);
}

#[test]
fn underfilled_content_ends_at_the_threshold_reports_nothing() {
    // 60 % of 400 is 240: an element ending at 340 meets it.
    assert_that!(run(340.0, None)).is_empty();
}

#[test]
fn underfilled_sparse_layout_reports_nothing() {
    assert_that!(run(150.0, Some("center"))).is_empty();
    assert_that!(run(150.0, Some("quote"))).is_empty();
}

#[test]
fn underfilled_slide_without_zone_or_elements_reports_nothing() {
    let d = deck(json!([slide("s1", &["a"], json!({})), slide("s2", &[], json!({}))]));
    let mut l = layout(&[("s1", 1), ("s2", 2)]);
    l.boxes = vec![elem("a", 1, (40.0, 100.0, 100.0, 20.0))];
    l.zones = vec![zone(2)];
    assert_that!(lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None)).is_empty();
}

#[test]
fn underfilled_non_finite_box_is_ignored() {
    assert_that!(run(f64::NAN, None)).is_empty();
}
