use serde_json::json;
use speculoos::prelude::*;

use super::super::fixture::{deck, layout};
use super::super::{Finding, FindingKind, LintThresholds, lint};
use super::find;

#[test]
fn find_words_in_brackets_returns_them() {
    assert_that!(find("Revenue: [To be specified] this year")).is_equal_to(Some("[To be specified]"));
    assert_that!(find("[Nom du client]")).is_equal_to(Some("[Nom du client]"));
}

#[test]
fn find_links_references_checkboxes_and_elisions_returns_none() {
    for s in [
        "see [the docs](https://x.y)",
        "see [the docs][ref]",
        "a note[^1]",
        "[^note] text",
        "a[i] = b[j]",
        "as shown [1]",
        "[2, 3-4]",
        "[ ] todo",
        "[x] done",
        "[X]",
        "[…]",
        "[...]",
        "[]",
    ] {
        assert_that!(find(s)).named(s).is_none();
    }
}

#[test]
fn find_unbalanced_or_nested_brackets_returns_the_innermost_closed_pair() {
    assert_that!(find("a ] b [ c")).is_none();
    assert_that!(find("[outer [inner] tail]")).is_equal_to(Some("[inner]"));
}

#[test]
fn find_multibyte_text_keeps_char_boundaries() {
    assert_that!(find("日本 [à préciser] ✓")).is_equal_to(Some("[à préciser]"));
}

fn placeholder(element: Option<&str>, field: &str, text: &str) -> Finding {
    Finding {
        slide: "s1".into(),
        element: element.map(Into::into),
        kind: FindingKind::Placeholder { field: field.into(), text: text.into() },
    }
}

#[test]
fn placeholder_in_slide_rich_and_list_params_is_reported_once_per_param() {
    let rich = json!([{ "runs": [{ "t": "Date: [" }, { "t": "TBD", "bold": true }, { "t": "]" }] }]);
    let items = json!([{ "id": "i1", "label": "ok" }, { "id": "i2", "label": "[Step two]" }]);
    let d = deck(json!([{ "id": "s1", "kind": "essentiel/content", "params": {
        "title": "[Title] and [Other]",
        "body": [
            { "id": "a", "kind": "base/text", "params": { "text": rich } },
            { "id": "l", "kind": "base/steps", "params": { "items": items } },
        ]
    }}]));
    let found = lint(&d, &oku_slides_core::ResolvedLists::new(), &layout(&[("s1", 1)]), &LintThresholds::DEFAULT, None);
    assert_that!(found).contains_all_of(&[
        &placeholder(None, "title", "[Title]"),
        &placeholder(Some("a"), "text", "[TBD]"),
        &placeholder(Some("l"), "items", "[Step two]"),
    ]);
    assert_that!(found).has_length(3);
}

#[test]
fn placeholder_long_text_is_cut_to_the_quote_limit() {
    let long = format!("[{}]", "w".repeat(100));
    let d = deck(json!([{ "id": "s1", "kind": "essentiel/content", "params": { "title": long } }]));
    let found = lint(&d, &oku_slides_core::ResolvedLists::new(), &layout(&[("s1", 1)]), &LintThresholds::DEFAULT, None);
    let FindingKind::Placeholder { text, .. } = &found[0].kind else { panic!("{found:?}") };
    assert_that!(text.chars().count()).is_equal_to(40);
    assert_that!(text.ends_with('…')).is_true();
}
