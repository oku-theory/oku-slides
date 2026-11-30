//! Writes the frozen `fixtures/compat/v12.3.0-app.zip` as the app of tag `v12.3.0` saves a deck.
//!
//! Not compiled by the workspace: copied to `crates/oku-slides-session/examples/make_compat_fixture.rs`
//! in a worktree of the tag, then run with
//! `cargo run -p oku-slides-session --example make_compat_fixture -- <out.zip>` (see the README).
//! Like the tag's `Session::new`, the deck adopts the default packs (`base`, `essentiel`, pinned
//! and embedded) and the default theme from the tag's built-in libraries, then one slide gets a
//! chart and a table, their data inline (the v12 shape). The registry is the tag's built-in
//! probe (`crates/oku-slides-core/tests/common`), whose widgets those packs are.
#![expect(clippy::panic, reason = "a one-shot generator: any failure aborts it")]

#[path = "../../oku-slides-core/tests/common/mod.rs"]
mod common;

use std::sync::Arc;

use oku_slides_core::{Deck, Op, SourceBundle, SourceLimits, apply_all, canonicalize};
use oku_slides_session::{PackLibrary, Platform, Settings, ThemeLibrary, adopt_default_packs, adopt_default_theme};
use serde_json::json;

const LIMITS: SourceLimits =
    SourceLimits { replica_bytes: 64 << 20, total_bytes: 256 << 20, compact_after_secs: 0 };

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| panic!("usage: make_compat_fixture <out.zip>"));
    // The built-in libraries only: a fresh, empty data folder holds no user pack or theme.
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("data dir: {e}"));
    let mut settings = Settings::defaults().unwrap_or_else(|e| panic!("settings: {e}"));
    settings.paths.data = Some(data.path().to_owned());
    settings.paths.decks = Some(data.path().join("decks"));
    let platform = Platform::with_settings(settings).unwrap_or_else(|e| panic!("platform: {e}"));
    let themes = ThemeLibrary::user(&platform);
    let library = PackLibrary::with_themes(&platform, themes.clone());

    let registry = Arc::new(common::registry());
    let start = Deck::from_json(r#"{"slides":[{"id":"s1","kind":"essentiel/content"}]}"#)
        .unwrap_or_else(|e| panic!("deck: {e}"));
    let mut bundle = SourceBundle::new(start, registry.clone()).unwrap_or_else(|e| panic!("new: {e}"));
    bundle.set_author(Some("Alice".to_owned()));
    adopt_default_packs(&library, &mut bundle).unwrap_or_else(|e| panic!("packs: {e:?}"));
    adopt_default_theme(&themes, &mut bundle).unwrap_or_else(|e| panic!("theme: {e:?}"));

    // A chart and a table, their data inline: 15 significant digits on Jan, Feb's cost empty.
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
        ["Lyon", "France", ""],
        ["Nantes", "France", "West"]
    ] } });
    let add = |element| {
        json!({ "op": "add_element", "slot": { "owner": { "slide": "s1" }, "param": "blocks" }, "element": element })
    };
    let ops: Vec<Op> = serde_json::from_value(json!([
        { "op": "set_param", "target": { "slide": "s1" }, "param": "title", "value": "Figures" },
        add(json!({ "id": "g1", "kind": "base/chart", "params": { "option": chart } })),
        add(json!({ "id": "tb1", "kind": "base/table", "params": { "data": table } })),
    ]))
    .unwrap_or_else(|e| panic!("ops: {e}"));
    let mut deck = bundle.deck().clone();
    apply_all(&mut deck, ops, &registry).unwrap_or_else(|e| panic!("ops: {e}"));
    canonicalize(&mut deck);
    bundle.apply(deck, "Figures", None).unwrap_or_else(|e| panic!("apply: {e}"));

    // Saved, then read back as the app reopens it.
    let bytes = bundle.to_zip().unwrap_or_else(|e| panic!("save: {e}"));
    let (reopened, issues) =
        SourceBundle::from_zip(&bytes, LIMITS, registry).unwrap_or_else(|e| panic!("reopen: {e}"));
    assert!(issues.is_empty(), "reopen issues: {issues:?}");
    let pins: Vec<String> = reopened.deck().all_pins().map(|(_, ns, _)| ns.to_string()).collect();
    println!("pins: {pins:?}, theme: {:?}, packs: {}", reopened.deck().theme, reopened.packs.len());
    std::fs::write(&out, &bytes).unwrap_or_else(|e| panic!("{out}: {e}"));
    println!("wrote {out}: {} bytes, {} versions", bytes.len(), reopened.history().versions().len());
}
