//! Writes the frozen `fixtures/compat/v13.0.1.zip` with the core of tag `v13.0.1`.
//!
//! Not compiled by the workspace: copied to `crates/oku-slides-core/examples/make_compat_fixture.rs`
//! in a worktree of the tag, then run with
//! `cargo run -p oku-slides-core --example make_compat_fixture -- <out.zip>` (see the README).
//! It goes through the tag's public API only, as the app does: each batch through
//! `prepare_ops` (which lifts inline chart, table and flat list data into deck data and stamps
//! a tag) then `apply_all`, the canonical deck written with `SourceBundle::apply`, and a save and
//! a reopen between the two authors. The widgets are those of the tag's test registry
//! (`tests/common`), whose `test-el/liste` is the flat list widget.
#![expect(clippy::panic, reason = "a one-shot generator: any failure aborts it")]

#[path = "../tests/common/mod.rs"]
mod common;

use std::sync::Arc;

use oku_slides_core::{
    ChartLabels, Deck, Element, Op, Origin, PrepareCtx, SourceBundle, SourceLimits, WidgetRegistry, apply_all,
    canonicalize, fresh_ids, prepare_ops,
};
use serde_json::{Value, json};

const LIMITS: SourceLimits =
    SourceLimits { replica_bytes: 64 << 20, total_bytes: 256 << 20, compact_after_secs: 0 };

fn ops(values: Value) -> Vec<Op> {
    serde_json::from_value(values).unwrap_or_else(|e| panic!("ops: {e}"))
}

/// One History version: `batch` prepared and applied to the current deck, written as one undo
/// step `label`.
fn edit(bundle: &mut SourceBundle, registry: &WidgetRegistry, label: &str, batch: Vec<Op>) {
    let mut deck = bundle.deck().clone();
    let labels = ChartLabels::default();
    let frontier = bundle.replica().tag_frontier();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck: &deck,
        registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::External,
        frontier: Some(&frontier),
        now: time::OffsetDateTime::now_utc(),
    };
    let prepared = prepare_ops(batch, &mut ctx).unwrap_or_else(|e| panic!("{label}: {e}"));
    apply_all(&mut deck, prepared.ops, registry).unwrap_or_else(|e| panic!("{label}: {e}"));
    canonicalize(&mut deck);
    bundle.apply(deck, label, None).unwrap_or_else(|e| panic!("{label}: {e}"));
}

fn add(slide: &str, element: Value) -> Value {
    json!({ "op": "add_element", "slot": { "owner": { "slide": slide }, "param": "blocks" }, "element": element })
}

/// The data id, row ids and column ids `(name, id)` of the data the chart `g1` reads.
fn chart_data(deck: &Deck) -> (String, Vec<String>, Vec<(String, String)>) {
    let slide = deck.slide("s2").unwrap_or_else(|| panic!("no s2"));
    let chart = slide.locate("g1").unwrap_or_else(|| panic!("no g1")).element;
    let option = chart.params.value("option").unwrap_or_else(|| panic!("no option"));
    let id = option["data"].as_str().unwrap_or_else(|| panic!("g1 not bound: {option}")).to_owned();
    let data = deck.data.iter().find(|(k, _)| k.as_str() == id).map(|(_, d)| d);
    let table = data.and_then(|d| d.table()).unwrap_or_else(|| panic!("no table for {id}"));
    let rows = table.rows.iter().map(str::to_owned).collect();
    let columns = table.columns.iter().map(|c| (c.name.clone(), c.id.clone())).collect();
    (id, rows, columns)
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

    // Slide 2: a chart and a table given inline, lifted into deck data by `prepare_ops`.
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

    // Tag `v1`, alone in its batch: between the version above and the ones below.
    edit(&mut alice, &registry, "Tag v1", ops(json!([{ "op": "tag_version", "name": "v1" }])));

    // Slide 3: a pack widget with a flat list of 3 items, lifted into deck data.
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

    // An edited data cell: Cost of Mar, 950 to 975.
    let (data, rows, columns) = chart_data(bob.deck());
    let cost = columns.iter().find(|(name, _)| name == "Cost").map(|(_, id)| id.clone());
    let cost = cost.unwrap_or_else(|| panic!("no Cost column: {columns:?}"));
    edit(
        &mut bob,
        &registry,
        "Edit cell",
        ops(json!([{ "op": "edit_data", "data": data,
            "change": { "op": "set_cell", "row": rows[2], "column": cost, "value": 975 } }])),
    );

    edit(
        &mut bob,
        &registry,
        "Knowledge",
        ops(json!([{ "op": "knowledge_write", "path": "/notes/brief.md",
            "text": "---\ntype: Note\ntitle: Brief\n---\nThe deck shows sales and costs.\n",
            "id": "0123456789abcdef0123456789abcdef" }])),
    );

    // A flat list kept inline, as v13.0.1 keeps one its open lift refuses (`étape-1` is a list
    // item id, never a row id): ops refuse inline lists, so it is written into the deck
    // directly, as the tag's session tests do.
    let mut deck = bob.deck().clone();
    let kept: Element = serde_json::from_value(json!({ "id": "l2", "kind": "test-el/liste", "params": { "etapes": [
        { "id": "étape-1", "date": "2027", "texte": "Scale" },
        { "id": "b", "date": "2028", "texte": "Expand" }
    ] } }))
    .unwrap_or_else(|e| panic!("l2: {e}"));
    let slide = deck.slide_mut("s3").unwrap_or_else(|| panic!("no s3"));
    slide.params.slot_mut("blocks").unwrap_or_else(|| panic!("no blocks")).push(kept);
    canonicalize(&mut deck);
    bob.apply(deck, "Inline list", None).unwrap_or_else(|e| panic!("inline list: {e}"));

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
    println!("data: {}", bob.deck().data.len());
    println!("wrote {out}: {} bytes, {} versions", bytes.len(), history.versions().len());
}
