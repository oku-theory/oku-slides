//! Writes the frozen `fixtures/compat/v12.3.0.zip` with the core of tag `v12.3.0`.
//!
//! Not compiled by the workspace: copied to `crates/oku-slides-core/examples/make_compat_fixture.rs`
//! in a worktree of the tag, then run with
//! `cargo run -p oku-slides-core --example make_compat_fixture -- <out.zip>` (see the README).
//! It goes through the tag's public API only: ops applied with `apply_all`, the canonical deck
//! written with `SourceBundle::apply`, a save and a reopen between the two authors, as the app
//! does. The widgets are those of the tag's test registry (`tests/common`), whose `test-el/liste`
//! is the flat list widget.
#![expect(clippy::panic, reason = "a one-shot generator: any failure aborts it")]

#[path = "../tests/common/mod.rs"]
mod common;

use std::sync::Arc;

use oku_slides_core::{Deck, Op, SourceBundle, SourceLimits, WidgetRegistry, apply_all, canonicalize};
use serde_json::{Value, json};

const LIMITS: SourceLimits =
    SourceLimits { replica_bytes: 64 << 20, total_bytes: 256 << 20, compact_after_secs: 0 };

fn ops(values: Value) -> Vec<Op> {
    serde_json::from_value(values).unwrap_or_else(|e| panic!("ops: {e}"))
}

/// One History version: `ops` applied to the current deck, written as one undo step `label`.
fn edit(bundle: &mut SourceBundle, registry: &WidgetRegistry, label: &str, batch: Vec<Op>) {
    let mut deck = bundle.deck().clone();
    apply_all(&mut deck, batch, registry).unwrap_or_else(|e| panic!("{label}: {e}"));
    canonicalize(&mut deck);
    bundle.apply(deck, label, None).unwrap_or_else(|e| panic!("{label}: {e}"));
}

fn add(slide: &str, element: Value) -> Value {
    json!({ "op": "add_element", "slot": { "owner": { "slide": slide }, "param": "blocks" }, "element": element })
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| panic!("usage: make_compat_fixture <out.zip>"));
    let registry = Arc::new(common::list_registry());
    let start = Deck::from_json(
        r#"{"slides":[{"id":"s1","kind":"essentiel/content"},{"id":"s2","kind":"essentiel/content"},{"id":"s3","kind":"essentiel/content"}]}"#,
    )
    .unwrap_or_else(|e| panic!("deck: {e}"));
    let mut alice = SourceBundle::new(start, registry.clone()).unwrap_or_else(|e| panic!("new: {e}"));
    alice.set_author(Some("Alice".to_owned()));

    // Slide 1: a title and a paragraph with bold, italic, a link and a highlight (`==…==`).
    let paragraph = json!([{ "runs": [
        { "t": "Plain, " },
        { "t": "bold", "bold": true },
        { "t": ", " },
        { "t": "italic", "italic": true },
        { "t": ", a " },
        { "t": "link", "link": "https://example.com/compat" },
        { "t": " and " },
        { "t": "highlight", "highlight": 1 },
        { "t": "." }
    ] }]);
    edit(
        &mut alice,
        &registry,
        "Slide 1",
        ops(json!([
            { "op": "set_param", "target": { "slide": "s1" }, "param": "title", "value": "Compatibility" },
            add("s1", json!({ "id": "t1", "kind": "base/text", "params": { "body": paragraph } })),
        ])),
    );

    // Slide 2: a chart and a table, their data inline (the v12 shape).
    let chart = json!({ "dataset": { "source": [
            ["Month", "Sales", "Cost"],
            ["Jan", 1234.56789012345, 800],
            ["Feb", 1500, null],
            ["Mar", 1720.5, 950],
            ["Apr", 1810, 1020]
        ] }, "xAxis": { "type": "category" }, "series": [{ "type": "bar" }, { "type": "line" }] });
    let table = json!({ "dataset": { "source": [
        ["City", "Country", "Note"],
        ["Paris", "France", "**Capital** city"],
        ["Lyon", "France", "Second city"],
        ["Nantes", "France", "West"]
    ] } });
    edit(
        &mut alice,
        &registry,
        "Slide 2",
        ops(json!([
            { "op": "set_param", "target": { "slide": "s2" }, "param": "title", "value": "Figures" },
            add("s2", json!({ "id": "g1", "kind": "base/chart", "params": { "option": chart } })),
            add("s2", json!({ "id": "tb1", "kind": "base/table", "params": { "data": table } })),
        ])),
    );

    // Slide 3: a pack widget with a flat list of 3 items, inline (the v12 shape).
    let items = json!([
        { "id": "a", "date": "2024", "texte": "Kickoff", "note": [{ "runs": [{ "t": "first", "bold": true }] }] },
        { "id": "b", "date": "2025", "texte": "Pilot" },
        { "id": "c", "date": "2026", "texte": "Launch" }
    ]);
    edit(
        &mut alice,
        &registry,
        "Slide 3",
        ops(json!([add("s3", json!({ "id": "l1", "kind": "test-el/liste", "params": { "etapes": items } }))])),
    );

    // Saved by Alice, reopened by Bob: a new peer, a second author.
    let saved = alice.to_zip().unwrap_or_else(|e| panic!("save: {e}"));
    let (mut bob, issues) =
        SourceBundle::from_zip(&saved, LIMITS, registry.clone()).unwrap_or_else(|e| panic!("reopen: {e}"));
    assert!(issues.is_empty(), "reopen issues: {issues:?}");
    bob.set_author(Some("Bob".to_owned()));

    edit(
        &mut bob,
        &registry,
        "Knowledge",
        ops(json!([{ "op": "knowledge_write", "path": "/notes/brief.md",
            "text": "---\ntype: Note\ntitle: Brief\n---\nThe deck shows sales and costs.\n",
            "id": "0123456789abcdef0123456789abcdef" }])),
    );
    edit(
        &mut bob,
        &registry,
        "Roadmap title",
        ops(json!([{ "op": "set_param", "target": { "slide": "s3" }, "param": "title", "value": "Roadmap" }])),
    );

    let bytes = bob.to_zip().unwrap_or_else(|e| panic!("save: {e}"));
    std::fs::write(&out, &bytes).unwrap_or_else(|e| panic!("{out}: {e}"));
    let history = bob.history();
    for v in history.versions() {
        println!("version: author={:?} label={:?}", v.author, v.label);
    }
    println!("wrote {out}: {} bytes, {} versions", bytes.len(), history.versions().len());
}
