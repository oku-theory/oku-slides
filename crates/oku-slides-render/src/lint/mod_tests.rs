use serde_json::json;
use speculoos::prelude::*;

use super::fixture::{deck, elem, layout, slide, zone};
use super::{Finding, FindingKind, LintThresholds, OverflowSide, lint};

#[test]
fn finding_kind_keys_match_their_variants() {
    let kinds = [
        FindingKind::Underfilled { fill_pct: 1 },
        FindingKind::Overflow { side: OverflowSide::Page, pt: 0 },
        FindingKind::Overlap { with: "b".into(), pct: 1 },
        FindingKind::Placeholder { field: "f".into(), text: "[t]".into() },
        FindingKind::TitleCount { said: 5, shown: 3 },
    ];
    assert_that!(kinds.iter().map(FindingKind::key).collect::<Vec<_>>()).is_equal_to(FindingKind::KEYS.to_vec());
}

#[test]
fn finding_serializes_with_a_rule_tag_and_round_trips() {
    let f = Finding {
        slide: "s1".into(),
        element: Some("a".into()),
        kind: FindingKind::Overflow { side: OverflowSide::Bottom, pt: 3 },
    };
    let v = serde_json::to_value(&f).unwrap();
    assert_that!(v).is_equal_to(
        json!({ "slide": "s1", "element": "a", "kind": { "rule": "overflow", "side": "bottom", "pt": 3 } }),
    );
    assert_that!(serde_json::from_value::<Finding>(v).unwrap()).is_equal_to(f);
}

#[test]
fn lint_findings_come_in_deck_order_and_are_capped() {
    let d =
        deck(json!([slide("s2", &["a"], json!({ "title": "[B]" })), slide("s1", &["a"], json!({ "title": "[A]" }))]));
    let mut l = layout(&[("s2", 1), ("s1", 2)]);
    l.zones = vec![zone(1), zone(2)];
    l.boxes = vec![elem("a", 1, (40.0, 100.0, 100.0, 20.0)), elem("a", 2, (40.0, 100.0, 100.0, 20.0))];
    let all = lint(&d, &l, &LintThresholds::DEFAULT, None);
    let slides: Vec<&str> = all.iter().map(|f| f.slide.as_str()).collect();
    assert_that!(slides).is_equal_to(vec!["s2", "s2", "s1", "s1"]);
    let capped = lint(&d, &l, &LintThresholds { max_findings: 3, ..LintThresholds::DEFAULT }, None);
    assert_that!(capped).has_length(3);
}

#[test]
fn lint_empty_layout_reports_only_placeholders() {
    let d = deck(json!([slide("s1", &["a"], json!({ "title": "[A]" }))]));
    let found = lint(&d, &crate::Layout::default(), &LintThresholds::DEFAULT, None);
    assert_that!(found.iter().map(|f| f.kind.key()).collect::<Vec<_>>()).is_equal_to(vec!["placeholder"]);
}
