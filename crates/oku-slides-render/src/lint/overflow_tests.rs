use serde_json::json;
use speculoos::prelude::*;

use super::super::fixture::{deck, elem, field, layout, no_lists, registry, slide, zone};
use super::super::{Finding, FindingKind, LintThresholds, OverflowSide, lint};

fn overflow(element: Option<&str>, side: OverflowSide, pt: u32) -> Finding {
    Finding { slide: "s1".into(), element: element.map(Into::into), kind: FindingKind::Overflow { side, pt } }
}

/// One full slide `s1` with element `a`, its box at `rect`.
fn run(rect: (f64, f64, f64, f64)) -> Vec<Finding> {
    let d = deck(json!([slide("s1", &["a"], json!({}))]));
    let mut l = layout(&[("s1", 1)]);
    l.zones = vec![zone(1)];
    l.boxes = vec![elem("a", 1, rect)];
    lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None)
}

#[test]
fn overflow_box_below_zone_reports_bottom_by_its_excess() {
    // Zone bottom 500; the box ends at 530.
    assert_that!(run((40.0, 100.0, 400.0, 430.0))).contains(overflow(Some("a"), OverflowSide::Bottom, 30));
}

#[test]
fn lint_overflow_reports_one_finding_per_box() {
    // The box ends at 640: past the zone (500) and the page's content area (500) at once, and
    // is listed twice; the rule alone keeps one finding, `lint` does not dedup.
    let d = deck(json!([slide("s1", &["a"], json!({}))]));
    let mut l = layout(&[("s1", 1)]);
    l.zones = vec![zone(1)];
    l.boxes = vec![elem("a", 1, (40.0, 100.0, 400.0, 540.0)), elem("a", 1, (40.0, 100.0, 400.0, 540.0))];
    assert_that!(lint(&d, &oku_slides_core::ResolvedLists::new(), &l, &registry(), &LintThresholds::DEFAULT, None))
        .is_equal_to(vec![overflow(Some("a"), OverflowSide::Bottom, 140)]);
}

#[test]
fn overflow_box_within_tolerance_reports_nothing() {
    assert_that!(run((40.0, 100.0, 880.0, 402.0))).is_empty();
}

#[test]
fn overflow_box_past_right_edge_reports_right() {
    // Zone right 920; the box ends at 950.
    assert_that!(run((40.0, 100.0, 910.0, 300.0))).is_equal_to(vec![overflow(Some("a"), OverflowSide::Right, 30)]);
}

#[test]
fn overflow_box_on_a_spill_page_reports_page() {
    let d = deck(json!([slide("s1", &["a"], json!({})), slide("s2", &[], json!({}))]));
    let mut l = layout(&[("s1", 1), ("s2", 3)]);
    l.zones = vec![zone(1)];
    l.boxes = vec![elem("a", 2, (40.0, 100.0, 400.0, 300.0))];
    assert_that!(lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None)).is_equal_to(vec![overflow(
        Some("a"),
        OverflowSide::Page,
        0,
    )]);
}

#[test]
fn overflow_slide_spilling_several_boxes_reports_one_page_finding() {
    let d = deck(json!([slide("s1", &["a", "b"], json!({})), slide("s2", &[], json!({}))]));
    let mut l = layout(&[("s1", 1), ("s2", 3)]);
    l.zones = vec![zone(1)];
    l.boxes = vec![elem("a", 2, (40.0, 100.0, 400.0, 100.0)), elem("b", 2, (40.0, 250.0, 400.0, 100.0))];
    assert_that!(lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None)).is_equal_to(vec![overflow(
        Some("a"),
        OverflowSide::Page,
        0,
    )]);
}

#[test]
fn overflow_field_below_its_frame_reports_bottom() {
    let d = deck(json!([slide("s1", &["a"], json!({}))]));
    let mut l = layout(&[("s1", 1)]);
    l.zones = vec![zone(1)];
    l.boxes = vec![elem("a", 1, (40.0, 100.0, 400.0, 300.0))];
    l.fields = vec![field("a", "text", 1, (40.0, 100.0, 400.0, 320.0))];
    assert_that!(lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None)).is_equal_to(vec![overflow(
        Some("a"),
        OverflowSide::Bottom,
        20,
    )]);
}

#[test]
fn overflow_slide_field_past_page_margin_reports_the_slide() {
    // A title field ending at 520, below the page's content bottom (500).
    let d = deck(json!([slide("s1", &[], json!({}))]));
    let mut l = layout(&[("s1", 1)]);
    l.fields = vec![field("s1", "title", 1, (40.0, 40.0, 400.0, 480.0))];
    assert_that!(lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None)).is_equal_to(vec![overflow(
        None,
        OverflowSide::Bottom,
        20,
    )]);
}

#[test]
fn overflow_same_element_id_on_two_slides_is_read_per_slide() {
    // Ids are unique per slide only: `a` of s2 overflows, `a` of s1 does not.
    let d = deck(json!([slide("s1", &["a"], json!({})), slide("s2", &["a"], json!({}))]));
    let mut l = layout(&[("s1", 1), ("s2", 2)]);
    l.zones = vec![zone(1), zone(2)];
    l.boxes = vec![elem("a", 1, (40.0, 100.0, 400.0, 300.0)), elem("a", 2, (40.0, 100.0, 400.0, 430.0))];
    let found = lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None);
    assert_that!(found).has_length(1);
    assert_that!(found[0].slide.as_str()).is_equal_to("s2");
}

#[test]
fn overflow_unknown_or_non_finite_boxes_are_ignored() {
    let d = deck(json!([slide("s1", &["a"], json!({}))]));
    let mut l = layout(&[("s1", 1)]);
    l.zones = vec![zone(1)];
    let mut infinite = elem("a", 1, (40.0, 100.0, 400.0, 300.0));
    infinite.x = f64::INFINITY;
    l.boxes = vec![infinite, elem("ghost", 1, (40.0, 100.0, 400.0, 900.0))];
    l.fields = vec![field("a", "text", 1, (40.0, 100.0, -5.0, 900.0))];
    assert_that!(lint(&d, &no_lists(), &l, &registry(), &LintThresholds::DEFAULT, None)).is_empty();
}
