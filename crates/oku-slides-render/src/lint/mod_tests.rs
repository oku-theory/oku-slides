use serde_json::json;
use speculoos::prelude::*;

use super::fixture::{deck, elem, layout, slide, zone};
use super::{Finding, FindingKind, LintThresholds, OverflowSide, ParamFault, lint};

#[test]
fn finding_kind_keys_match_their_variants() {
    let kinds = [
        FindingKind::Underfilled { fill_pct: 1 },
        FindingKind::Overflow { side: OverflowSide::Page, pt: 0 },
        FindingKind::Overlap { with: "b".into(), pct: 1 },
        FindingKind::Placeholder { field: "f".into(), text: "[t]".into() },
        FindingKind::TitleCount { said: 5, shown: 3 },
        FindingKind::Param { param: "weights".into(), fault: ParamFault::WeightsCount { parts: 2, columns: 3 } },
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
fn param_finding_serializes_its_fault_with_a_tag() {
    let kind = FindingKind::Param { param: "weights".into(), fault: ParamFault::WeightsCount { parts: 2, columns: 3 } };
    let v = serde_json::to_value(&kind).unwrap();
    assert_that!(v).is_equal_to(
        json!({ "rule": "param", "param": "weights", "fault": { "kind": "weights_count", "parts": 2, "columns": 3 } }),
    );
    assert_that!(serde_json::from_value::<FindingKind>(v).unwrap()).is_equal_to(kind);
}

#[test]
fn bar_faults_serialize_with_a_tag_and_round_trip() {
    for (fault, tag) in [
        (ParamFault::ZeroTotal, "zero_total"),
        (ParamFault::NegativeValue, "negative_value"),
        (ParamFault::MissingTarget, "missing_target"),
        (ParamFault::TargetNotPositive, "target_not_positive"),
    ] {
        let kind = FindingKind::Param { param: "target".into(), fault };
        let v = serde_json::to_value(&kind).unwrap();
        assert_that!(v.clone()).is_equal_to(json!({ "rule": "param", "param": "target", "fault": { "kind": tag } }));
        assert_that!(serde_json::from_value::<FindingKind>(v).unwrap()).is_equal_to(kind);
    }
}

#[test]
fn lint_findings_come_in_deck_order_and_are_capped() {
    let d =
        deck(json!([slide("s2", &["a"], json!({ "title": "[B]" })), slide("s1", &["a"], json!({ "title": "[A]" }))]));
    let mut l = layout(&[("s2", 1), ("s1", 2)]);
    l.zones = vec![zone(1), zone(2)];
    l.boxes = vec![elem("a", 1, (40.0, 100.0, 100.0, 20.0)), elem("a", 2, (40.0, 100.0, 100.0, 20.0))];
    let all = lint(&d, &oku_slides_core::ResolvedLists::new(), &l, &LintThresholds::DEFAULT, None);
    let slides: Vec<&str> = all.iter().map(|f| f.slide.as_str()).collect();
    assert_that!(slides).is_equal_to(vec!["s2", "s2", "s1", "s1"]);
    let capped = lint(
        &d,
        &oku_slides_core::ResolvedLists::new(),
        &l,
        &LintThresholds { max_findings: 3, ..LintThresholds::DEFAULT },
        None,
    );
    assert_that!(capped).has_length(3);
}

#[test]
fn lint_empty_layout_reports_only_placeholders() {
    let d = deck(json!([slide("s1", &["a"], json!({ "title": "[A]" }))]));
    let found =
        lint(&d, &oku_slides_core::ResolvedLists::new(), &crate::Layout::default(), &LintThresholds::DEFAULT, None);
    assert_that!(found.iter().map(|f| f.kind.key()).collect::<Vec<_>>()).is_equal_to(vec!["placeholder"]);
}

#[test]
fn flow_faults_serialize_their_keys_with_a_tag_and_round_trip() {
    let (from, to) = (String::from("a"), String::from("b"));
    for (fault, want) in [
        (
            ParamFault::UnknownEndpoint { from: from.clone(), to: to.clone() },
            json!({ "kind": "unknown_endpoint", "from": "a", "to": "b" }),
        ),
        (ParamFault::SelfLink { key: from.clone() }, json!({ "kind": "self_link", "key": "a" })),
        (
            ParamFault::DuplicateLink { from: from.clone(), to: to.clone() },
            json!({ "kind": "duplicate_link", "from": "a", "to": "b" }),
        ),
        (ParamFault::Cycle { from, to }, json!({ "kind": "cycle", "from": "a", "to": "b" })),
        (ParamFault::DuplicateKey { key: "a".into() }, json!({ "kind": "duplicate_key", "key": "a" })),
    ] {
        let kind = FindingKind::Param { param: "links".into(), fault };
        let v = serde_json::to_value(&kind).unwrap();
        assert_that!(v.clone()).is_equal_to(json!({ "rule": "param", "param": "links", "fault": want }));
        assert_that!(serde_json::from_value::<FindingKind>(v).unwrap()).is_equal_to(kind);
    }
}

#[test]
fn compare_faults_serialize_their_counts_with_a_tag_and_round_trip() {
    for (param, fault, want) in [
        (
            "criteria",
            ParamFault::MissingCells { found: 1, expected: 3 },
            json!({ "kind": "missing_cells", "found": 1, "expected": 3 }),
        ),
        (
            "criteria",
            ParamFault::ExtraCells { found: 5, expected: 3 },
            json!({ "kind": "extra_cells", "found": 5, "expected": 3 }),
        ),
        ("options", ParamFault::SeveralRecommended { count: 2 }, json!({ "kind": "several_recommended", "count": 2 })),
    ] {
        let kind = FindingKind::Param { param: param.into(), fault };
        let v = serde_json::to_value(&kind).unwrap();
        assert_that!(v.clone()).is_equal_to(json!({ "rule": "param", "param": param, "fault": want }));
        assert_that!(serde_json::from_value::<FindingKind>(v).unwrap()).is_equal_to(kind);
    }
}

#[test]
fn span_columns_serializes_its_counts_with_a_tag_and_round_trips() {
    let kind = FindingKind::Param { param: "hero".into(), fault: ParamFault::SpanColumns { span: 2, columns: 1 } };
    let v = serde_json::to_value(&kind).unwrap();
    let want = json!({ "kind": "span_columns", "span": 2, "columns": 1 });
    assert_that!(v.clone()).is_equal_to(json!({ "rule": "param", "param": "hero", "fault": want }));
    assert_that!(serde_json::from_value::<FindingKind>(v).unwrap()).is_equal_to(kind);
}
