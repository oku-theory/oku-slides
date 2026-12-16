use serde_json::json;
use speculoos::prelude::*;

use super::super::fixture::{deck, layout, no_lists, registry};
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
    let found = lint(&d, &no_lists(), &layout(&[("s1", 1)]), &registry(), &LintThresholds::DEFAULT, None);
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
    let found = lint(&d, &no_lists(), &layout(&[("s1", 1)]), &registry(), &LintThresholds::DEFAULT, None);
    let Some(FindingKind::Placeholder { text, .. }) =
        found.iter().map(|f| &f.kind).find(|k| matches!(k, FindingKind::Placeholder { .. }))
    else {
        panic!("{found:?}")
    };
    assert_that!(text.chars().count()).is_equal_to(40);
    assert_that!(text.ends_with('…')).is_true();
}

/// The findings of slide `s1` holding a parts bar `w` whose `segments` are bound to a deck
/// data, read through `list`, the render's resolution of that binding.
fn bound_bar_findings(list: oku_slides_core::ResolvedList) -> Vec<Finding> {
    let binding = json!({ "data": "segments", "fields": { "label": "label", "value": "value" } });
    let bar = json!({ "id": "w", "kind": "base/bar", "params": { "mode": "parts", "segments": binding } });
    let d = deck(json!([{ "id": "s1", "kind": "essentiel/content", "params": { "blocks": [bar] } }]));
    let key = oku_slides_core::ViewKey { slide: "s1".into(), element: "w".into(), param: "segments".into() };
    let lists = oku_slides_core::ResolvedLists::from([(key, list)]);
    lint(&d, &lists, &layout(&[("s1", 1)]), &registry(), &LintThresholds::DEFAULT, None)
}

fn segment(id: &str, label: &str) -> oku_slides_core::params::ListItem {
    serde_json::from_value(json!({ "id": id, "label": label, "value": 50 })).unwrap()
}

#[test]
fn placeholder_in_a_bound_list_is_read_from_the_render_items() {
    let items = vec![segment("a", "Done"), segment("b", "[Segment two]")];
    let found = bound_bar_findings(oku_slides_core::ResolvedList::Items(items));
    assert_that!(found).is_equal_to(vec![placeholder(Some("w"), "segments", "[Segment two]")]);
}

#[test]
fn placeholder_in_a_pending_bound_list_is_not_reported() {
    assert_that!(bound_bar_findings(oku_slides_core::ResolvedList::Pending)).is_empty();
}
