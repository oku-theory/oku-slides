use oku_slides_core::{Issue, Op};
use oku_slides_i18n::{Localize, Localizer, Message};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::{WARNINGS_MAX, kept_warnings};
use crate::derived::derived_tests::{apply, with_query};
use crate::lib_tests_support::session_with_frise;
use crate::test_support::{fresh_dir, opened_on};
use crate::{Session, Warning};

/// A slide layout `liste` whose list `items` holds at most two items.
pub(crate) const LIST_LAYOUT: &str = r#"#import "/oku-slides/lib.typ": widget, params as p
#let widget = widget("liste", category: "slide", params: (items: p.list(max: 2, item: (t: p.plain()),
  default: ((t: "un"),))), (args, ctx) => [#args.items.len()])
"#;

/// The manual data `id` of `rows` rows `r<i>`, its columns named `columns`, each cell `x`.
pub(crate) fn add_data(id: &str, columns: &[&str], rows: usize) -> Value {
    let columns: Vec<Value> =
        columns.iter().enumerate().map(|(i, c)| json!({ "id": format!("c{i}"), "name": c })).collect();
    let cells: Vec<&str> = vec!["x"; columns.len()];
    let rows: Vec<Value> = (0..rows).map(|i| json!({ "id": format!("r{i}"), "cells": cells })).collect();
    json!({ "op": "add_data", "id": id, "name": format!("n_{id}"), "table": { "generation": "g1", "columns": columns, "rows": rows } })
}

/// The fixture with a `frise` element `element` on `s-constat`, its `etapes` (at most 8) bound
/// to ten rows: the list is cut.
pub(crate) fn cut_frise(element: &str) -> Session {
    let mut s = session_with_frise();
    apply(
        &mut s,
        vec![
            json!({ "op": "add_element", "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
                "defaults": true, "element": { "id": element, "kind": "deck/frise" } }),
            add_data("d9", &["date", "texte"], 10),
            json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": element },
                "param": "etapes", "data": "d9" }),
        ],
    );
    s
}

/// The deck issue of `s` keyed `key`.
fn issue(s: &Session, key: &str) -> Issue {
    let issues = s.deck_issues();
    issues.iter().find(|i| i.message.id() == key).cloned().unwrap_or_else(|| panic!("no {key} in {issues:?}"))
}

/// The snapshot warning of `issue`, its text in the session's French.
fn warning_of(issue: &Issue) -> Warning {
    let text = issue.message.localize(&Localizer::new(Some("fr")));
    Warning { slide: issue.slide.clone(), element: issue.element.clone(), text }
}

#[test]
fn snapshot_cut_list_warning_carries_its_slide_and_element() {
    let s = cut_frise("fz");
    let message = Message::new("issue-list-cut").arg("element", "fz").arg("shown", 8_u32).arg("rows", 10_u32);
    let (fr, en) = (message.localize(&Localizer::new(Some("fr"))), message.localize(&Localizer::new(Some("en"))));
    let expected = Warning { slide: Some("s-constat".to_owned()), element: Some("fz".to_owned()), text: fr.clone() };
    let warnings = s.snapshot().warnings;
    assert_that!(warnings).contains(&expected);
    assert_that!(fr).is_not_equal_to(en);
    assert_that!(warnings.iter().any(|w| w.text.starts_with('['))).is_false();
}

#[test]
fn snapshot_slide_list_issue_warning_has_no_element() {
    let data = fresh_dir("oku-slides-session-view-");
    let mut s = opened_on(data.path());
    s.set_widget(None, "liste", LIST_LAYOUT.into()).unwrap_or_else(|e| panic!("layout: {}", e.one_line()));
    apply(
        &mut s,
        vec![
            json!({ "op": "add_slide", "slide": { "id": "s-liste", "kind": "deck-layouts/liste" } }),
            add_data("d9", &["t"], 3),
            json!({ "op": "bind_data", "target": { "slide": "s-liste" }, "param": "items", "data": "d9" }),
        ],
    );
    let cut = issue(&s, "issue-list-cut");
    assert_that!((cut.slide.as_deref(), cut.element.as_deref())).is_equal_to((Some("s-liste"), None));
    assert_that!(s.snapshot().warnings).contains(warning_of(&cut));
}

#[test]
fn snapshot_anchored_warnings_come_first() {
    let mut s = cut_frise("fz");
    let style = json!({ "op": "set_style", "slide": "s-libre", "element": "e-texte", "style": { "color": "nowhere" } });
    apply(&mut s, vec![style]);
    let snapshot = serde_json::to_value(s.snapshot()).unwrap_or_else(|e| panic!("{e}"));
    let warnings = snapshot["warnings"].as_array().cloned().unwrap_or_default();
    let color = warnings.iter().position(|w| w["text"].as_str().is_some_and(|t| t.contains("nowhere")));
    let Some(color) = color else { panic!("no color warning in {warnings:?}") };
    assert_that!(warnings[0]["element"].clone()).is_equal_to(json!("fz"));
    assert_that!(color).is_greater_than(0);
    assert_that!((warnings[color]["slide"].clone(), warnings[color]["element"].clone()))
        .is_equal_to((Value::Null, Value::Null));
}

/// A warning `text` on `slide`, if any.
fn warning(slide: Option<&str>, text: &str) -> Warning {
    Warning { slide: slide.map(str::to_owned), element: None, text: text.to_owned() }
}

#[test]
fn kept_warnings_anchored_first_in_slide_order_each_group_stable() {
    let all = vec![
        warning(None, "u1"),
        warning(Some("s2"), "a"),
        warning(Some("s1"), "b"),
        warning(None, "u2"),
        warning(Some("s2"), "c"),
    ];
    let (kept, count) = kept_warnings(all, &["s1", "s2"]);
    let texts: Vec<&str> = kept.iter().map(|w| w.text.as_str()).collect();
    assert_that!(texts).is_equal_to(vec!["b", "a", "c", "u1", "u2"]);
    assert_that!(count).is_equal_to(5);
}

/// A slide layout `nombres` whose list `items` holds numbers from 0 to 10.
const NUMBER_LAYOUT: &str = r#"#import "/oku-slides/lib.typ": widget, params as p
#let widget = widget("nombres", category: "slide", params: (items: p.list(item: (n: p.number(min: 0, max: 10)),
  default: ())), (args, ctx) => [#args.items.len()])
"#;

#[test]
fn snapshot_anchored_warnings_follow_the_slide_order() {
    let data = fresh_dir("oku-slides-session-view-");
    let mut s = opened_on(data.path());
    s.set_widget(None, "liste", LIST_LAYOUT.into()).unwrap_or_else(|e| panic!("layout: {}", e.one_line()));
    s.set_widget(None, "nombres", NUMBER_LAYOUT.into()).unwrap_or_else(|e| panic!("layout: {}", e.one_line()));
    apply(
        &mut s,
        vec![
            // The first slide's 11 is refused (a read issue), the second's list is cut
            // (a plan issue, listed before read issues).
            json!({ "op": "add_slide", "slide": { "id": "s-nombres", "kind": "deck-layouts/nombres" } }),
            json!({ "op": "add_slide", "slide": { "id": "s-liste", "kind": "deck-layouts/liste" } }),
            json!({ "op": "add_data", "id": "d8", "name": "n_d8", "table": { "generation": "g1",
                "columns": [{ "id": "c0", "name": "n", "type": "number" }],
                "rows": [{ "id": "r0", "cells": [11] }] } }),
            add_data("d9", &["t"], 3),
            json!({ "op": "bind_data", "target": { "slide": "s-nombres" }, "param": "items", "data": "d8" }),
            json!({ "op": "bind_data", "target": { "slide": "s-liste" }, "param": "items", "data": "d9" }),
        ],
    );
    let ids: Vec<&str> = s
        .deck_issues()
        .iter()
        .map(|i| i.message.id())
        .map(|id| match id {
            "issue-list-cut" => "cut",
            "issue-list-cell-invalid" => "invalid",
            _ => "other",
        })
        .collect();
    let (cut, invalid) = (ids.iter().position(|i| *i == "cut"), ids.iter().position(|i| *i == "invalid"));
    assert_that!(cut.zip(invalid).is_some_and(|(c, i)| c < i)).named("plan issue listed first").is_true();
    let slides: Vec<String> = s.snapshot().warnings.into_iter().filter_map(|w| w.slide).collect();
    assert_that!(slides).is_equal_to(vec!["s-nombres".to_owned(), "s-liste".to_owned()]);
}

#[test]
fn snapshot_truncated_view_is_a_warning() {
    let data = fresh_dir("oku-slides-session-view-");
    let mut s = opened_on(data.path());
    apply(
        &mut s,
        vec![
            add_data("big", &["a", "b"], 120),
            json!({ "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
                "element": { "id": "tb", "kind": "base/table", "frame": { "x": 0, "y": 300, "w": 400, "h": 200 },
                    "params": { "data": { "data": "big" } } } }),
        ],
    );
    let truncated = issue(&s, "issue-view-truncated");
    assert_that!((truncated.slide.as_deref(), truncated.element.as_deref())).is_equal_to((Some("s-libre"), Some("tb")));
    let warning = warning_of(&truncated);
    assert_that!(warning.text.as_str())
        .is_not_equal_to(truncated.message.localize(&Localizer::new(Some("en"))).as_str());
    assert_that!(s.snapshot().warnings).contains(&warning);
}

#[test]
fn snapshot_failed_query_is_a_warning() {
    let (mut s, _dir) = with_query("SELECT zzz FROM ventes");
    s.settle_queries();
    let failed = issue(&s, "issue-data-query-failed");
    assert_that!((failed.slide.clone(), failed.element.clone())).is_equal_to((None, None));
    assert_that!(s.snapshot().warnings).contains(warning_of(&failed));
}

#[test]
fn snapshot_warnings_past_the_cap_are_counted_anchored_kept() {
    let mut s = cut_frise("fz");
    // The test fonts leave Typst warnings (unknown families): counted beside the cut list's one.
    let before = s.snapshot().warnings_count;
    assert_that!(before).is_greater_than_or_equal_to(1);
    // Six hundred unknown color names, one per new text element.
    let name = |i: usize| {
        format!(
            "nope-{}{}",
            char::from(b'a' + u8::try_from(i / 26).unwrap_or(0)),
            char::from(b'a' + u8::try_from(i % 26).unwrap_or(0))
        )
    };
    let ops: Vec<Op> = (0..600)
        .map(|i| {
            let op = json!({ "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
                "element": { "id": format!("c{i}"), "kind": "base/text",
                    "frame": { "x": 0, "y": 0, "w": 10, "h": 10 }, "style": { "color": name(i) } } });
            serde_json::from_value(op).unwrap_or_else(|e| panic!("op: {e}"))
        })
        .collect();
    s.apply_silent_ops(ops).unwrap_or_else(|e| panic!("apply: {}", e.one_line()));
    let snapshot = s.snapshot();
    assert_that!(snapshot.warnings_count).is_equal_to(before + 600);
    assert_that!(snapshot.warnings).has_length(WARNINGS_MAX);
    assert_that!(snapshot.warnings[0].element.as_deref()).is_equal_to(Some("fz"));
}

#[test]
fn snapshot_warning_text_is_clean() {
    let element = "f\u{202E}z\ny";
    let s = cut_frise(element);
    let cut = issue(&s, "issue-list-cut");
    assert_that!(cut.element.as_deref()).is_equal_to(Some(element));
    let warnings = s.snapshot().warnings;
    let cut = warnings.iter().find(|w| w.element.as_deref() == Some(element));
    let Some(cut) = cut else { panic!("no warning on {element:?} in {warnings:?}") };
    // The bidi control is dropped and the line break becomes a space.
    assert_that!(cut.text.as_str()).contains("fz y");
    assert_that!(warnings.iter().any(|w| w.text.contains('\u{202E}') || w.text.contains('\n'))).is_false();
}
