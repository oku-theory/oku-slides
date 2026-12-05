use std::collections::HashSet;

use oku_slides_core::{Deck, Op, Target as OpTarget};
use oku_slides_i18n::Localizer;
use serde_json::json;
use speculoos::prelude::*;

use super::{Finding, FindingKind, OverflowSide, counts, fresh, lines};
use crate::lib_tests_support::session_with_fixture;

fn placeholder(slide: &str) -> Finding {
    Finding {
        slide: slide.into(),
        element: None,
        kind: FindingKind::Placeholder { field: "title".into(), text: "[Name]".into() },
    }
}

fn overflow(slide: &str, element: &str) -> Finding {
    Finding {
        slide: slide.into(),
        element: Some(element.into()),
        kind: FindingKind::Overflow { side: OverflowSide::Bottom, pt: 12 },
    }
}

fn deck(ids: &[&str]) -> Deck {
    let slides: Vec<_> = ids.iter().map(|id| json!({ "id": id, "kind": "essentiel/blank" })).collect();
    Deck::from_json(&json!({ "slides": slides }).to_string()).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn fresh_old_finding_on_untouched_slide_is_left_out() {
    let before = vec![placeholder("a")];
    let after = vec![placeholder("a"), overflow("b", "e")];
    assert_that!(fresh(&before, &after, &HashSet::new())).is_equal_to(vec![overflow("b", "e")]);
}

#[test]
fn fresh_old_finding_on_touched_slide_is_kept() {
    let before = vec![placeholder("a")];
    let touched = HashSet::from(["a"]);
    assert_that!(fresh(&before, &before, &touched)).is_equal_to(vec![placeholder("a")]);
}

#[test]
fn counts_every_rule_present_and_counted() {
    let c = counts(&[placeholder("a"), placeholder("b"), overflow("a", "e")]);
    let mut keys = FindingKind::KEYS.to_vec();
    keys.sort_unstable();
    assert_that!(c.keys().map(String::as_str).collect::<Vec<_>>()).is_equal_to(keys);
    assert_that!(c.get("placeholder")).is_equal_to(Some(&2));
    assert_that!(c.get("overflow")).is_equal_to(Some(&1));
    assert_that!(c.get("overlap")).is_equal_to(Some(&0));
}

#[test]
fn lines_unknown_slide_is_left_out() {
    let l = oku_slides_i18n::english();
    assert_that!(lines(&[placeholder("gone")], &deck(&["a"]), l)).is_empty();
}

#[test]
fn lines_french_names_slide_element_and_side() {
    let fr = Localizer::new(Some("fr"));
    let out = lines(&[overflow("b", "e7")], &deck(&["a", "b"]), &fr);
    assert_that!(out).has_length(1);
    assert_that!(out[0]).contains("diapositive 2 (b), élément e7");
    assert_that!(out[0]).contains("bord bas de 12 pt");
}

#[test]
fn lines_title_count_names_both_counts_in_french() {
    let finding = Finding { slide: "a".into(), element: None, kind: FindingKind::TitleCount { said: 5, shown: 3 } };
    let fr = Localizer::new(Some("fr"));
    let out = lines(std::slice::from_ref(&finding), &deck(&["a"]), &fr);
    assert_that!(out).has_length(1);
    assert_that!(out[0]).starts_with("diapositive 1 (a)");
    assert_that!(out[0]).contains("titre annonce 5");
    assert_that!(out[0]).contains("en a 3");
    assert_that!(counts(&[finding]).get("title_count")).is_equal_to(Some(&1));
}

#[test]
fn lines_every_rule_resolves_its_message() {
    let kinds = [
        FindingKind::Underfilled { fill_pct: 40 },
        FindingKind::Overflow { side: OverflowSide::Page, pt: 0 },
        FindingKind::Overflow { side: OverflowSide::Right, pt: 5 },
        FindingKind::Overlap { with: "e2".into(), pct: 30 },
        FindingKind::Placeholder { field: "title".into(), text: "[x]".into() },
        FindingKind::TitleCount { said: 5, shown: 3 },
    ];
    let findings: Vec<Finding> =
        kinds.into_iter().map(|kind| Finding { slide: "a".into(), element: None, kind }).collect();
    let fr = Localizer::new(Some("fr"));
    for line in lines(&findings, &deck(&["a"]), &fr) {
        assert_that!(line.starts_with("lint-")).is_false();
        assert_that!(line).starts_with("diapositive 1 (a)");
    }
}

#[test]
fn lint_since_placeholder_title_is_reported() {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    let mark = s.lint_mark();
    let title = Op::SetParam {
        target: OpTarget { slide: "s-ch1".into(), element: None },
        param: "title".into(),
        value: json!("[Chapter name]"),
    };
    s.apply("Titre", vec![title], None).unwrap();
    s.ensure_rendered().unwrap();
    let found = s.lint_since(&mark);
    let expected = Finding {
        slide: "s-ch1".into(),
        element: None,
        kind: FindingKind::Placeholder { field: "title".into(), text: "[Chapter name]".into() },
    };
    assert_that!(found).contains(expected);
}

#[test]
fn lint_since_unrendered_mark_reports_only_touched_slides() {
    let mut s = session_with_fixture();
    let mark = s.lint_mark();
    let title = Op::SetParam {
        target: OpTarget { slide: "s-ch1".into(), element: None },
        param: "title".into(),
        value: json!("[Chapter name]"),
    };
    s.apply("Titre", vec![title], None).unwrap();
    s.ensure_rendered().unwrap();
    let found = s.lint_since(&mark);
    assert_that!(found.is_empty()).is_false();
    assert_that!(found.iter().all(|f| f.slide == "s-ch1")).is_true();
}
