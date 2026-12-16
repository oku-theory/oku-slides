//! t-2179: the replay judge complained about decision slides left empty (a title, nothing or a
//! lone heading line under it). The lint of t-1971 reported none of them: `underfilled` only
//! reads slides that hold an element box, and a heading line centered in the body zone reaches
//! the fill threshold's neighbourhood without crossing it. The `empty_body` rule reports a
//! content slide whose body is empty or holds heading lines only, and leaves the cover, the
//! contents, chapter, end and blank slides, and a slide with a picture, alone.

use std::collections::BTreeMap;

use oku_slides_render::{Finding, FindingKind, LintThresholds, lint};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::renderer;

const SVG: &[u8] =
    br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100"/></svg>"#;

fn findings(slides: &Value) -> Vec<Finding> {
    let deck = crate::common::deck_with_data(json!({ "slides": slides }));
    let assets = BTreeMap::from([("sha256:2179".to_owned(), SVG.to_vec())]);
    let mut r = renderer();
    let compiled = r.render(&deck, &assets).unwrap_or_else(|e| panic!("{e}"));
    lint(&deck, r.lists(), compiled.layout(), r.registry(), &LintThresholds::DEFAULT, None)
}

fn content(blocks: &Value) -> Value {
    json!([{ "id": "s", "kind": "essentiel/content", "params": { "title": "Decision", "blocks": blocks } }])
}

fn text(body: &Value) -> Value {
    json!([{ "id": "t", "kind": "base/text", "params": { "body": body } }])
}

fn empty_body(heading_only: bool) -> Finding {
    Finding { slide: "s".into(), element: None, kind: FindingKind::EmptyBody { heading_only } }
}

#[test]
fn issue_2179_title_with_no_body_is_reported() {
    let deck = json!([{ "id": "s", "kind": "essentiel/content", "params": { "title": "Decision" } }]);
    assert_that!(findings(&deck)).is_equal_to(vec![empty_body(false)]);
}

#[test]
fn issue_2179_title_with_an_empty_text_is_reported() {
    assert_that!(findings(&content(&text(&json!([]))))).is_equal_to(vec![empty_body(false)]);
}

#[test]
fn issue_2179_title_with_a_lone_heading_line_is_reported_once() {
    let heading = json!([{ "runs": [{ "t": "Option B" }], "heading": 2 }]);
    assert_that!(findings(&content(&text(&heading)))).is_equal_to(vec![empty_body(true)]);
}

#[test]
fn issue_2179_slides_that_are_not_content_or_hold_a_picture_are_not_reported() {
    let picture = json!([{ "id": "i", "kind": "base/image", "params": { "asset": "sha256:2179", "fit": "cover" } }]);
    let paragraph = json!([{ "runs": [{ "t": "We keep option B." }] }]);
    let slides = json!([
        { "id": "a", "kind": "essentiel/title", "params": { "title": "Plan" } },
        { "id": "b", "kind": "essentiel/toc", "params": { "title": "Contents" } },
        { "id": "c", "kind": "essentiel/chapter", "params": { "title": "Part one" } },
        { "id": "d", "kind": "essentiel/content", "params": { "title": "Photo", "blocks": picture } },
        { "id": "e", "kind": "essentiel/content", "params": { "title": "Why", "blocks": text(&paragraph) } },
        { "id": "f", "kind": "essentiel/end", "params": { "text": "Thanks" } },
        { "id": "g", "kind": "essentiel/blank" }
    ]);
    let found = findings(&slides);
    let empty: Vec<&Finding> = found.iter().filter(|f| matches!(f.kind, FindingKind::EmptyBody { .. })).collect();
    assert_that!(empty).is_empty();
}
