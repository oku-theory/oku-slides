use std::collections::{HashMap, HashSet};

use oku_slides_core::{Deck, Op, Target as OpTarget};
use oku_slides_i18n::Localizer;
use serde_json::json;
use speculoos::prelude::*;

use super::{
    Finding, FindingKind, MAX_NUMBERED, MAX_NUMBERING_BYTES, OverflowSide, ParamFault, Unchanged, counts, fresh, lines,
    numbering, unchanged_slides_line,
};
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
    assert_that!(fresh(Some(&before), &after, &HashSet::new())).is_equal_to(vec![overflow("b", "e")]);
}

#[test]
fn fresh_old_error_on_a_touched_slide_is_kept_and_an_old_advisory_is_not() {
    let underfilled = Finding { slide: "a".into(), element: None, kind: FindingKind::Underfilled { fill_pct: 10 } };
    let before = vec![placeholder("a"), underfilled.clone()];
    let touched = HashSet::from(["a"]);
    assert_that!(fresh(Some(&before), &before, &touched)).is_equal_to(vec![placeholder("a")]);
    // The same error on a slide the write did not touch is not the write's.
    assert_that!(fresh(Some(&before), &before, &HashSet::new())).is_empty();
}

#[test]
fn fresh_old_advisory_on_touched_slide_is_left_out() {
    let before = vec![Finding { slide: "a".into(), element: None, kind: FindingKind::Underfilled { fill_pct: 10 } }];
    let touched = HashSet::from(["a"]);
    assert_that!(fresh(Some(&before), &before, &touched)).is_empty();
}

#[test]
fn fresh_moved_measure_on_touched_slide_is_kept() {
    let before = vec![overflow("a", "e")];
    let after = vec![Finding {
        slide: "a".into(),
        element: Some("e".into()),
        kind: FindingKind::Overflow { side: OverflowSide::Bottom, pt: 30 },
    }];
    assert_that!(fresh(Some(&before), &after, &HashSet::from(["a"]))).is_equal_to(after);
}

#[test]
fn fresh_one_more_equal_finding_is_the_changes() {
    let before = vec![placeholder("a")];
    let after = vec![placeholder("a"), placeholder("a")];
    assert_that!(fresh(Some(&before), &after, &HashSet::new())).is_equal_to(vec![placeholder("a")]);
}

#[test]
fn fresh_without_a_known_before_keeps_the_touched_slides() {
    let after = vec![placeholder("a"), overflow("b", "e")];
    assert_that!(fresh(None, &after, &HashSet::from(["b"]))).is_equal_to(vec![overflow("b", "e")]);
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
fn lines_weights_count_names_parts_and_columns_in_french() {
    let kind = FindingKind::Param { param: "weights".into(), fault: ParamFault::WeightsCount { parts: 2, columns: 3 } };
    let finding = Finding { slide: "a".into(), element: Some("st".into()), kind };
    let fr = Localizer::new(Some("fr"));
    let out = lines(std::slice::from_ref(&finding), &deck(&["a"]), &fr);
    assert_that!(out).has_length(1);
    assert_that!(out[0]).starts_with("diapositive 1 (a), élément st");
    assert_that!(out[0]).contains("weights");
    assert_that!(out[0]).contains("2 parts pour 3 colonnes");
    assert_that!(counts(&[finding]).get("param")).is_equal_to(Some(&1));
}

#[test]
fn lines_bar_faults_are_worded_in_french_with_their_param() {
    let fr = Localizer::new(Some("fr"));
    for (param, fault, text) in [
        ("segments", ParamFault::ZeroTotal, "total nul"),
        ("segments", ParamFault::NegativeValue, "est négative"),
        ("target", ParamFault::MissingTarget, "n’a pas de"),
        ("target", ParamFault::TargetNotPositive, "supérieur à zéro"),
    ] {
        let kind = FindingKind::Param { param: param.into(), fault };
        let finding = Finding { slide: "a".into(), element: Some("b".into()), kind };
        let out = lines(std::slice::from_ref(&finding), &deck(&["a"]), &fr);
        assert_that!(out).has_length(1);
        assert_that!(out[0]).starts_with("diapositive 1 (a), élément b");
        assert_that!(out[0]).contains(text);
    }
}

#[test]
fn lines_flow_faults_are_worded_in_french_with_their_keys() {
    let fr = Localizer::new(Some("fr"));
    let (a, b) = (String::from("idée"), String::from("lancement"));
    for (param, fault, text) in [
        ("links", ParamFault::UnknownEndpoint { from: a.clone(), to: b.clone() }, "n’appartient à aucun item"),
        ("links", ParamFault::SelfLink { key: a.clone() }, "à lui-même"),
        ("links", ParamFault::DuplicateLink { from: a.clone(), to: b.clone() }, "deux fois"),
        ("links", ParamFault::Cycle { from: a.clone(), to: b.clone() }, "ferme une boucle"),
        ("nodes", ParamFault::DuplicateKey { key: a.clone() }, "seul le premier"),
    ] {
        let kind = FindingKind::Param { param: param.into(), fault };
        let finding = Finding { slide: "a".into(), element: Some("f".into()), kind };
        let out = lines(std::slice::from_ref(&finding), &deck(&["a"]), &fr);
        assert_that!(out).has_length(1);
        assert_that!(out[0]).starts_with("diapositive 1 (a), élément f");
        assert_that!(out[0]).contains(text);
        assert_that!(out[0]).contains("« idée »");
        assert_that!(out[0]).contains(param);
    }
}

#[test]
fn lines_compare_faults_are_worded_in_french_with_their_counts() {
    let fr = Localizer::new(Some("fr"));
    for (param, fault, text) in [
        ("criteria", ParamFault::MissingCells { found: 1, expected: 3 }, "dessinées vides"),
        ("criteria", ParamFault::ExtraCells { found: 5, expected: 3 }, "ne sont donc pas dessinées"),
        ("options", ParamFault::SeveralRecommended { count: 2 }, "seul le premier"),
        ("figures", ParamFault::ShortTrend, "aucune courbe"),
        ("gauges", ParamFault::GaugeRange, "seule sa piste"),
    ] {
        let kind = FindingKind::Param { param: param.into(), fault };
        let finding = Finding { slide: "a".into(), element: Some("w".into()), kind };
        let out = lines(std::slice::from_ref(&finding), &deck(&["a"]), &fr);
        assert_that!(out).has_length(1);
        assert_that!(out[0]).starts_with("diapositive 1 (a), élément w");
        assert_that!(out[0]).contains(text);
        assert_that!(out[0]).contains(param);
    }
}

#[test]
fn lines_span_columns_names_both_counts_in_french() {
    let kind = FindingKind::Param { param: "hero".into(), fault: ParamFault::SpanColumns { span: 2, columns: 1 } };
    let finding = Finding { slide: "a".into(), element: Some("st".into()), kind };
    let fr = Localizer::new(Some("fr"));
    let out = lines(std::slice::from_ref(&finding), &deck(&["a"]), &fr);
    assert_that!(out).has_length(1);
    assert_that!(out[0]).starts_with("diapositive 1 (a), élément st");
    assert_that!(out[0]).contains("hero");
    assert_that!(out[0]).contains("couvre 2 colonnes alors qu’il n’y a que 1 colonne");
}

#[test]
fn lines_empty_body_words_each_case_in_french_and_japanese() {
    let finding =
        |heading_only| Finding { slide: "a".into(), element: None, kind: FindingKind::EmptyBody { heading_only } };
    for lang in ["fr", "ja"] {
        let l = Localizer::new(Some(lang));
        let said = |heading_only| lines(&[finding(heading_only)], &deck(&["a"]), &l);
        let (empty, headings) = (said(false), said(true));
        assert_that!(empty).has_length(1);
        assert_that!(headings).has_length(1);
        assert_that!(empty[0].starts_with("lint-")).is_false();
        assert_that!(empty[0]).is_not_equal_to(&headings[0]);
        assert_that!(empty[0])
            .is_not_equal_to(&lines(&[finding(false)], &deck(&["a"]), &Localizer::new(Some("en")))[0]);
    }
}

#[test]
fn lines_every_rule_resolves_its_message() {
    let kinds = [
        FindingKind::Underfilled { fill_pct: 40 },
        FindingKind::EmptyBody { heading_only: false },
        FindingKind::EmptyBody { heading_only: true },
        FindingKind::Overflow { side: OverflowSide::Page, pt: 0 },
        FindingKind::Overflow { side: OverflowSide::Right, pt: 5 },
        FindingKind::Overlap { with: "e2".into(), pct: 30 },
        FindingKind::Placeholder { field: "title".into(), text: "[x]".into() },
        FindingKind::TitleCount { said: 5, shown: 3 },
        FindingKind::Param { param: "weights".into(), fault: ParamFault::WeightsCount { parts: 2, columns: 3 } },
        FindingKind::Param { param: "segments".into(), fault: ParamFault::ZeroTotal },
        FindingKind::Param { param: "segments".into(), fault: ParamFault::NegativeValue },
        FindingKind::Param { param: "target".into(), fault: ParamFault::MissingTarget },
        FindingKind::Param { param: "target".into(), fault: ParamFault::TargetNotPositive },
        FindingKind::Param {
            param: "links".into(),
            fault: ParamFault::UnknownEndpoint { from: "a".into(), to: "b".into() },
        },
        FindingKind::Param { param: "links".into(), fault: ParamFault::SelfLink { key: "a".into() } },
        FindingKind::Param {
            param: "links".into(),
            fault: ParamFault::DuplicateLink { from: "a".into(), to: "b".into() },
        },
        FindingKind::Param { param: "links".into(), fault: ParamFault::Cycle { from: "a".into(), to: "b".into() } },
        FindingKind::Param { param: "nodes".into(), fault: ParamFault::DuplicateKey { key: "a".into() } },
        FindingKind::Param { param: "criteria".into(), fault: ParamFault::MissingCells { found: 1, expected: 3 } },
        FindingKind::Param { param: "criteria".into(), fault: ParamFault::ExtraCells { found: 5, expected: 3 } },
        FindingKind::Param { param: "options".into(), fault: ParamFault::SeveralRecommended { count: 2 } },
        FindingKind::Param { param: "hero".into(), fault: ParamFault::SpanColumns { span: 2, columns: 1 } },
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
    let found = s.lint_since(&mark).unwrap();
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
    let found = s.lint_since(&mark).unwrap();
    assert_that!(found.is_empty()).is_false();
    assert_that!(found.iter().all(|f| f.slide == "s-ch1")).is_true();
}

fn target(slide: &str) -> OpTarget {
    OpTarget { slide: slide.into(), element: None }
}

/// The slide [`invisible`] edits.
const INVISIBLE_SLIDE: &str = "s-ch2";

/// A write the render does not show: the chapter's default tone, set explicitly.
fn invisible() -> Op {
    Op::SetParam { target: target(INVISIBLE_SLIDE), param: "tone".into(), value: json!("default") }
}

fn visible() -> Op {
    Op::SetParam { target: target("s-ch1"), param: "title".into(), value: json!("Other") }
}

fn unused_token() -> Op {
    Op::SetToken { path: vec!["unused_key".into()], value: json!(1) }
}

fn move_toc_last() -> Op {
    Op::MoveSlide { slide: "s-toc".into(), index: 7 }
}

/// The session after `ops`, rendered, and the mark taken before them (rendered first unless
/// `unrendered`).
fn written(ops: Vec<Op>, unrendered: bool) -> (crate::Session, super::LintMark) {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    let mut mark = s.lint_mark();
    // A mark taken before the tab's first render (the fixture opens already rendered).
    if unrendered {
        mark = super::LintMark { render: None, looks: HashMap::new(), ..mark };
    }
    s.apply("w", ops, None).unwrap();
    s.ensure_rendered().unwrap();
    (s, mark)
}

#[test]
fn unchanged_since_invisible_edit_names_the_slide() {
    let (s, mark) = written(vec![invisible()], false);
    assert_that!(s.unchanged_since(&mark)).is_equal_to(Some(Unchanged::Slides(vec![INVISIBLE_SLIDE.into()])));
}

#[test]
fn unchanged_since_visible_edit_reports_nothing() {
    let (s, mark) = written(vec![visible()], false);
    assert_that!(s.unchanged_since(&mark)).is_none();
}

#[test]
fn unchanged_since_invisible_and_visible_reports_nothing() {
    let (s, mark) = written(vec![invisible(), visible()], false);
    assert_that!(s.unchanged_since(&mark)).is_none();
}

#[test]
fn unchanged_since_notes_only_reports_nothing() {
    let (s, mark) = written(vec![Op::SetNotes { slide: "s-ch1".into(), notes: "n".into() }], false);
    assert_that!(s.unchanged_since(&mark)).is_none();
}

#[test]
fn unchanged_since_unrendered_mark_reports_nothing() {
    let (s, mark) = written(vec![invisible()], true);
    assert_that!(s.unchanged_since(&mark)).is_none();
}

#[test]
fn unchanged_since_without_new_render_reports_nothing() {
    let (mut s, _) = written(vec![invisible()], false);
    let after = s.lint_mark();
    assert_that!(s.unchanged_since(&after)).is_none();
}

#[test]
fn unchanged_since_unused_token_is_deck() {
    let (s, mark) = written(vec![unused_token()], false);
    assert_that!(s.unchanged_since(&mark)).is_equal_to(Some(Unchanged::Deck));
}

#[test]
fn unchanged_since_token_with_added_slide_reports_nothing() {
    let add: Op = serde_json::from_value(json!({
        "op": "add_slide", "slide": { "id": "s-new", "kind": "essentiel/blank" }
    }))
    .unwrap();
    let (s, mark) = written(vec![unused_token(), add], false);
    assert_that!(s.unchanged_since(&mark)).is_none();
}

#[test]
fn unchanged_since_moved_slide_reports_nothing() {
    let (s, mark) = written(vec![move_toc_last()], false);
    assert_that!(s.unchanged_since(&mark)).is_none();
}

#[test]
fn write_check_moved_slide_lists_numbering() {
    let (mut s, mark) = written(vec![move_toc_last()], false);
    let l = oku_slides_i18n::english();
    let expected: Vec<String> = ["s-title", "s-ch1", "s-constat", "s-priorites", "s-ch2", "s-libre", "s-fin", "s-toc"]
        .iter()
        .enumerate()
        .map(|(i, id)| format!("{} \"{id}\"", i + 1))
        .collect();
    assert_that!(s.write_check(&mark, l).slides).is_equal_to(Some(expected));
    let mark = s.lint_mark();
    s.apply("w", vec![visible()], None).unwrap();
    s.ensure_rendered().unwrap();
    assert_that!(s.write_check(&mark, l).slides).is_none();
}

#[test]
fn write_check_unrendered_move_lists_numbering() {
    let mut s = session_with_fixture();
    let mark = s.lint_mark();
    s.apply("w", vec![move_toc_last()], None).unwrap();
    let check = s.write_check(&mark, oku_slides_i18n::english());
    assert_that!(check.slides.is_some()).is_true();
    assert_that!(check.unchanged).is_none();
}

#[test]
fn numbering_sixty_slides_are_all_listed() {
    let ids: Vec<String> = (0..MAX_NUMBERED).map(|i| format!("s{i}")).collect();
    let n = numbering(&deck(&ids.iter().map(String::as_str).collect::<Vec<_>>()), &[]);
    assert_that!(n.len()).is_equal_to(MAX_NUMBERED);
    assert_that!(n.last().map(String::as_str)).is_equal_to(Some("60 \"s59\""));
}

#[test]
fn numbering_past_the_cap_counts_the_rest() {
    let ids: Vec<String> = (0..=MAX_NUMBERED).map(|i| format!("s{i}")).collect();
    let n = numbering(&deck(&ids.iter().map(String::as_str).collect::<Vec<_>>()), &[]);
    assert_that!(n.len()).is_equal_to(MAX_NUMBERED + 1);
    assert_that!(n.last().map(String::as_str)).is_equal_to(Some("… +1"));
}

#[test]
fn numbering_hostile_id_is_escaped() {
    let n = numbering(&deck(&["a<b\nc"]), &[]);
    assert_that!(n[0].as_str()).contains("\\u003c");
    assert_that!(n[0].contains('\n') || n[0].contains('<')).is_false();
}

#[test]
fn write_check_unchanged_line_is_localized_in_french() {
    let fr = Localizer::new(Some("fr"));
    let (mut s, mark) = written(vec![invisible()], false);
    let number = s.deck().slides.iter().position(|x| x.id == INVISIBLE_SLIDE).unwrap() + 1;
    let at = fr.tr_with("lint-at-slide", &[("number", number.into()), ("slide", INVISIBLE_SLIDE.into())]);
    let expected = fr.tr_with("lint-unchanged-slides", &[("slides", at.into())]);
    assert_that!(s.write_check(&mark, &fr).unchanged).is_equal_to(Some(expected));
    let (mut s, mark) = written(vec![unused_token()], false);
    let deck_line = fr.tr("lint-unchanged-deck");
    assert_that!(deck_line).is_not_equal_to(oku_slides_i18n::english().tr("lint-unchanged-deck"));
    assert_that!(s.write_check(&mark, &fr).unchanged).is_equal_to(Some(deck_line));
}

#[test]
fn numbering_long_hostile_ids_stay_within_the_byte_cap() {
    let ids: Vec<String> = (0..MAX_NUMBERED).map(|i| format!("{i}{}", "<".repeat(199))).collect();
    let n = numbering(&deck(&ids.iter().map(String::as_str).collect::<Vec<_>>()), &[]);
    let (listed, more) = n.split_at(n.len() - 1);
    assert_that!(listed.iter().map(String::len).sum::<usize>()).is_less_than_or_equal_to(MAX_NUMBERING_BYTES);
    assert_that!(more[0].clone()).is_equal_to(format!("… +{}", MAX_NUMBERED - listed.len()));
}

#[test]
fn unchanged_line_skips_an_id_the_deck_lacks() {
    let d = deck(&["a", "b"]);
    let line = unchanged_slides_line(&["gone".into(), "b".into()], &d, oku_slides_i18n::english());
    assert_that!(line.as_str()).contains("slide 2 (");
    assert_that!(line.as_str()).does_not_contain("gone");
    assert_that!(line.as_str()).does_not_contain("slide 0");
}

#[test]
fn unchanged_line_names_at_most_eight() {
    let ids: Vec<String> = (0..10).map(|i| format!("s{i}")).collect();
    let d = deck(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    let line = unchanged_slides_line(&ids, &d, oku_slides_i18n::english());
    assert_that!(line.as_str()).contains("slide 8 (");
    assert_that!(line.as_str()).does_not_contain("slide 9 (");
    assert_that!(line.as_str()).contains("+2");
}

fn long_deck(n: usize) -> Deck {
    let ids: Vec<String> = (0..n).map(|i| format!("s{i}")).collect();
    deck(&ids.iter().map(String::as_str).collect::<Vec<_>>())
}

/// The numbering entry of the slide at 0-based `i` of [`long_deck`].
fn item(i: usize) -> String {
    format!("{} \"s{i}\"", i + 1)
}

/// The slides a numbering counts: its entries plus each `… +k` marker's `k`.
fn counted(n: &[String]) -> usize {
    n.iter().map(|e| e.strip_prefix("… +").map_or(1, |k| k.parse().unwrap_or_else(|err| panic!("{err}")))).sum()
}

#[test]
fn numbering_focus_lists_slides_around_it() {
    let mut expected = vec![item(0), "… +89".to_owned()];
    expected.extend((90..=148).map(item));
    expected.push("… +1".to_owned());
    assert_that!(numbering(&long_deck(150), &[119])).is_equal_to(expected);
}

#[test]
fn numbering_two_foci_list_both_windows() {
    let mut expected: Vec<String> = (0..=31).map(item).collect();
    expected.push("… +90".to_owned());
    expected.extend((122..=149).map(item));
    assert_that!(numbering(&long_deck(150), &[4, 149])).is_equal_to(expected);
}

#[test]
fn numbering_focus_past_the_end_is_clamped() {
    let n = numbering(&long_deck(150), &[400]);
    assert_that!(n.clone()).is_equal_to(numbering(&long_deck(150), &[149]));
    assert_that!(n.last().cloned()).is_equal_to(Some(item(149)));
}

#[test]
fn numbering_empty_deck_is_empty() {
    assert_that!(numbering(&deck(&[]), &[0])).is_empty();
}

#[test]
fn numbering_hostile_ids_with_a_focus_stay_within_the_byte_cap() {
    let ids: Vec<String> = (0..150).map(|i| format!("{i}{}", "<".repeat(199))).collect();
    let n = numbering(&deck(&ids.iter().map(String::as_str).collect::<Vec<_>>()), &[100]);
    let listed: Vec<&String> = n.iter().filter(|e| !e.starts_with("… +")).collect();
    assert_that!(listed.iter().map(|e| e.len()).sum::<usize>()).is_less_than_or_equal_to(MAX_NUMBERING_BYTES);
    assert_that!(listed.iter().any(|e| e.starts_with("101 "))).is_true();
    assert_that!(counted(&n)).is_equal_to(150);
}

#[test]
fn write_check_move_far_on_long_deck_lists_both_ends() {
    let mut s = crate::lib_tests_support::session_with_blank_slides(150);
    let mark = s.lint_mark();
    s.apply("w", vec![Op::MoveSlide { slide: "s4".into(), index: 149 }], None).unwrap();
    let slides = s.write_check(&mark, oku_slides_i18n::english()).slides.unwrap_or_default();
    let at = |e: &str| slides.iter().position(|x| x == e).unwrap_or_else(|| panic!("{e} not listed"));
    let between = &slides[at("5 \"s5\"")..at("150 \"s4\"")];
    assert_that!(between.iter().any(|x| x.starts_with("… +"))).is_true();
    assert_that!(slides.last().cloned()).is_equal_to(Some("150 \"s4\"".to_owned()));
    assert_that!(counted(&slides)).is_equal_to(150);
}

#[test]
fn write_check_remove_last_slides_on_long_deck_lists_the_new_tail() {
    let mut s = crate::lib_tests_support::session_with_blank_slides(150);
    let mark = s.lint_mark();
    let ops = vec![Op::RemoveSlide { slide: "s149".into() }, Op::RemoveSlide { slide: "s148".into() }];
    s.apply("w", ops, None).unwrap();
    let slides = s.write_check(&mark, oku_slides_i18n::english()).slides.unwrap_or_default();
    assert_that!(slides.last().cloned()).is_equal_to(Some(item(147)));
    assert_that!(slides.contains(&item(90))).is_true();
    assert_that!(counted(&slides)).is_equal_to(148);
}

#[test]
fn write_check_add_in_the_middle_of_a_long_deck_lists_the_added_slide() {
    let mut s = crate::lib_tests_support::session_with_blank_slides(150);
    let mark = s.lint_mark();
    let add: Op = serde_json::from_value(json!({
        "op": "add_slide", "index": 100, "slide": { "id": "s-new", "kind": "essentiel/blank" }
    }))
    .unwrap();
    s.apply("w", vec![add], None).unwrap();
    let slides = s.write_check(&mark, oku_slides_i18n::english()).slides.unwrap_or_default();
    assert_that!(slides.contains(&"101 \"s-new\"".to_owned())).is_true();
    assert_that!(slides.last().cloned()).is_equal_to(Some("151 \"s149\"".to_owned()));
    assert_that!(counted(&slides)).is_equal_to(151);
}

#[test]
fn numbering_scattered_foci_list_each_one() {
    let n = numbering(&long_deck(150), &[130, 10, 90, 50, 90]);
    for f in [10, 50, 90, 130] {
        assert_that!(n.contains(&item(f))).is_true();
    }
    assert_that!(n.iter().filter(|e| !e.starts_with("… +")).count()).is_equal_to(60);
    assert_that!(counted(&n)).is_equal_to(150);
}

#[test]
fn numbering_short_deck_with_a_focus_is_listed_whole() {
    assert_that!(numbering(&long_deck(60), &[30])).is_equal_to(numbering(&long_deck(60), &[]));
    assert_that!(numbering(&long_deck(60), &[30])).has_length(60);
}

#[test]
fn unchanged_since_successful_undo_then_invisible_write_names_the_slide() {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    s.apply("w", vec![visible()], None).unwrap();
    s.undo().unwrap();
    let mark = s.lint_mark();
    s.apply("w", vec![invisible()], None).unwrap();
    assert_that!(s.unchanged_since(&mark)).is_equal_to(Some(Unchanged::Slides(vec![INVISIBLE_SLIDE.into()])));
}

#[test]
fn unchanged_since_write_after_an_undo_whose_render_failed_reports_nothing() {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    s.apply("w", vec![visible()], None).unwrap();
    // The deck is undone but the render still draws the edit.
    s.failpoints.render = true;
    assert_that!(s.undo().is_err()).is_true();
    let mark = s.lint_mark();
    // Draws what the stale render drew, yet changes the deck the mark describes.
    s.apply("w", vec![visible()], None).unwrap();
    assert_that!(s.unchanged_since(&mark)).is_none();
}

#[test]
fn lint_mark_after_a_redo_whose_render_failed_knows_no_render() {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    s.apply("w", vec![visible()], None).unwrap();
    s.undo().unwrap();
    s.failpoints.render = true;
    assert_that!(s.redo().is_err()).is_true();
    let mark = s.lint_mark();
    assert_that!(mark.render).is_none();
    assert_that!(mark.findings).is_none();
    assert_that!(mark.looks.is_empty()).is_true();
}

fn slide_of(json: serde_json::Value) -> oku_slides_core::Slide {
    serde_json::from_value(json).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn slide_hash_covers_the_kind_and_the_params_but_not_the_notes() {
    let base = slide_of(json!({ "id": "a", "kind": "essentiel/blank", "params": { "title": "x" } }));
    let hash = super::slide_hash(&base);
    let noted = slide_of(json!({ "id": "a", "kind": "essentiel/blank", "params": { "title": "x" }, "notes": "n" }));
    assert_that!(super::slide_hash(&noted)).is_equal_to(hash);
    let retitled = slide_of(json!({ "id": "a", "kind": "essentiel/blank", "params": { "title": "y" } }));
    assert_that!(super::slide_hash(&retitled)).is_not_equal_to(hash);
    let rekinded = slide_of(json!({ "id": "a", "kind": "essentiel/chapter", "params": { "title": "x" } }));
    assert_that!(super::slide_hash(&rekinded)).is_not_equal_to(hash);
    let renamed = slide_of(json!({ "id": "b", "kind": "essentiel/blank", "params": { "title": "x" } }));
    assert_that!(super::slide_hash(&renamed)).is_not_equal_to(hash);
}

#[test]
fn deck_state_is_computed_once_per_deck_view() {
    use std::sync::atomic::Ordering;
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    let computed = |s: &crate::Session| s.lint_state.states.computed.load(Ordering::Relaxed);
    let mark = s.lint_mark();
    let _ = s.unchanged_since(&mark);
    let _ = s.unchanged_since(&mark);
    let _ = s.lint_mark();
    let settled = computed(&s);
    let _ = s.unchanged_since(&mark);
    assert_that!(computed(&s)).is_equal_to(settled);
    s.apply("w", vec![visible()], None).unwrap();
    s.ensure_rendered().unwrap();
    let _ = s.unchanged_since(&mark);
    let _ = s.unchanged_since(&mark);
    assert_that!(computed(&s)).is_equal_to(settled + 1);
}

#[test]
fn checked_write_after_a_linted_render_renders_once() {
    let mut s = session_with_fixture();
    s.linted().unwrap();
    let before = s.lint_state.renders;
    let ((), check) = s.checked(oku_slides_i18n::english(), |s| s.apply("w", vec![visible()], None)).unwrap();
    assert_that!(s.lint_state.renders - before).is_equal_to(1);
    assert_that!(check.unavailable).is_none();
    assert_that!(s.lint().is_some()).is_true();
}

#[test]
fn checked_scope_is_closed_after_a_failing_write() {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    let bad = Op::SetParam { target: target("s-missing"), param: "title".into(), value: json!("x") };
    let failed = s.checked(oku_slides_i18n::english(), |s| s.apply("w", vec![bad], None));
    assert_that!(failed.is_err()).is_true();
    assert_that!(s.lint_state.lint_renders).is_false();
    s.apply("w", vec![visible()], None).unwrap();
    s.ensure_rendered().unwrap();
    assert_that!(s.lint().is_none()).is_true();
}

#[test]
fn checked_scope_is_closed_after_a_failing_render() {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    s.apply("w", vec![visible()], None).unwrap();
    let failed = s.checked(oku_slides_i18n::english(), |s| {
        s.failpoints.render = true;
        s.undo()
    });
    assert_that!(failed.is_err()).is_true();
    assert_that!(s.lint_state.lint_renders).is_false();
}

#[test]
fn checked_write_whose_lint_render_fails_is_still_done_and_says_the_lint_is_unavailable() {
    let mut s = session_with_fixture();
    s.linted().unwrap();
    let fr = Localizer::new(Some("fr"));
    // The write is applied; then its render is unlinted and the next one fails.
    let ((), check) = s
        .checked(&fr, |s| {
            s.apply("w", vec![visible()], None)?;
            s.lint_state.lint_renders = false;
            s.rerender().unwrap();
            s.failpoints.render = true;
            Ok(())
        })
        .unwrap();
    let said = check.unavailable.unwrap();
    assert_that!(said.contains("lint-unavailable")).is_false();
    assert_that!(said.contains("deck_outline")).is_true();
    assert_that!(said)
        .is_not_equal_to(oku_slides_i18n::english().tr_with("lint-unavailable", &[("reason", "x".into())]));
    assert_that!(check.errors.is_empty() && check.warnings.is_empty()).is_true();
}

#[test]
fn checked_write_over_a_stale_render_says_the_lint_is_unavailable() {
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    s.apply("w", vec![visible()], None).unwrap();
    let (_, check) = s
        .checked(oku_slides_i18n::english(), |s| {
            s.failpoints.render = true;
            Ok(s.undo().is_err())
        })
        .unwrap();
    let said = check.unavailable.unwrap();
    assert_that!(said).contains(oku_slides_i18n::english().tr("lint-reason-stale"));
}

#[test]
fn slide_hash_ignores_the_order_of_object_keys() {
    let a =
        slide_of(json!({ "id": "a", "kind": "essentiel/blank", "params": { "x": 1, "y": { "p": 1, "q": [1, 2] } } }));
    let b =
        slide_of(json!({ "params": { "y": { "q": [1, 2], "p": 1 }, "x": 1 }, "kind": "essentiel/blank", "id": "a" }));
    assert_that!(super::slide_hash(&a)).is_equal_to(super::slide_hash(&b));
    let other =
        slide_of(json!({ "id": "a", "kind": "essentiel/blank", "params": { "x": 1, "y": { "p": 1, "q": [2, 1] } } }));
    assert_that!(super::slide_hash(&other)).is_not_equal_to(super::slide_hash(&a));
}

#[test]
fn installing_a_render_hashes_no_slide() {
    use std::sync::atomic::Ordering;
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    let computed = |s: &crate::Session| s.lint_state.states.computed.load(Ordering::Relaxed);
    assert_that!(computed(&s)).is_equal_to(0);
    s.apply("w", vec![visible()], None).unwrap();
    s.rerender().unwrap();
    assert_that!(computed(&s)).is_equal_to(0);
    assert_that!(s.renders_deck()).is_true();
    assert_that!(computed(&s)).is_equal_to(0);
    let _ = s.lint_mark();
    assert_that!(computed(&s)).is_equal_to(1);
}

#[test]
fn lint_gap_names_a_failed_lint_render_and_a_stale_render_and_is_none_when_linted() {
    let l = oku_slides_i18n::english();
    let mut s = session_with_fixture();
    s.ensure_rendered().unwrap();
    assert_that!(s.lint_gap(l)).is_none();
    s.lint_state.lint_renders = false;
    s.rerender().unwrap();
    s.failpoints.render = true;
    assert_that!(s.lint_gap(l)).is_some();
    s.apply("w", vec![visible()], None).unwrap();
    s.failpoints.render = true;
    assert_that!(s.undo().is_err()).is_true();
    assert_that!(s.lint_gap(l)).is_equal_to(Some(l.tr("lint-reason-stale")));
}
