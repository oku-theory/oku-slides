//! t-1853: `check`, `render` and `open` read a deck's inline flat lists as they were stored,
//! while the app lifts them into deck data at open. They now lift them the same way, in
//! memory only, and report what the lift tolerated or what stayed inline.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use oku_slides_core::{PackFiles, PackPin, WidgetFile};
use oku_slides_session::{PackLibrary, PackManifest, Storage};
use speculoos::prelude::*;

use crate::common::{assert_success, deck_json, oku_slides, workdir};

/// The test timeline: a flat list `etapes` of `date` and `texte`.
const FRISE: &str = include_str!("../../../../fixtures/widgets/frise-test.typ");

/// The pack `id` holding only the widget `frise`, under the namespace `pack`.
fn frise_pack(id: uuid::Uuid) -> PackFiles {
    let manifest = PackManifest {
        id,
        name: "Pack".to_owned(),
        namespace: oku_slides_core::Namespace::parse("pack").unwrap_or_else(|| panic!("namespace")),
        requires: vec![],
        description: String::new(),
        parent: None,
        created: "2026-12-01T00:00:00Z".to_owned(),
        scope: oku_slides_core::PackScope::Library,
        profiles: Vec::new(),
        examples: std::collections::BTreeMap::default(),
        styles: std::collections::BTreeMap::default(),
        tokens: Vec::new(),
        order: Vec::new(),
        guides: oku_slides_core::Guides::default(),
        data: std::collections::BTreeMap::new(),
    };
    let file = WidgetFile::parse("frise").unwrap_or_else(|| panic!("widget name"));
    manifest
        .to_files(oku_slides_core::PackKind::Widgets, [(file, FRISE.to_owned())].into())
        .unwrap_or_else(|e| panic!("widgets.json: {e}"))
}

/// Adds the `frise` pack to the library of `dir`; its pin.
fn library_frise(dir: &Path) -> PackPin {
    let id = uuid::Uuid::new_v4();
    let files = frise_pack(id);
    let storage = Storage::local().unwrap_or_else(|e| panic!("storage: {e}"));
    let themes = oku_slides_session::ThemeLibrary::new(Some(dir.join("data").join("themes")), storage.clone());
    let library = PackLibrary::new(
        Some(dir.join("data").join("widgets")),
        Some(dir.join("data").join("layouts")),
        themes,
        storage,
    );
    library.add_version(id, &files).unwrap_or_else(|e| panic!("library: {e}"));
    PackPin { id, version: files.version(), requires: vec![] }
}

/// A JSON deck in `dir` whose timeline `fr` holds the inline `etapes` `items`.
fn frise_deck(dir: &Path, items: &serde_json::Value) -> PathBuf {
    let pin = library_frise(dir);
    let fr = serde_json::json!({ "id": "fr", "kind": "pack/frise", "params": { "etapes": items } });
    let slides = serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT,
        "params": { "title": "T", "blocks": [fr] } }]);
    let json = deck_json(serde_json::json!({ "pack": pin }), slides);
    let deck = dir.join("deck.json");
    std::fs::write(&deck, serde_json::to_vec(&json).unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or_else(|e| panic!("{e}"));
    deck
}

/// Steps written while the pack still had a `notes` column: the flat schema no longer knows it.
fn stale_steps() -> serde_json::Value {
    serde_json::json!([
        { "id": "a", "date": "2019", "texte": "Création", "notes": "Une note" },
        { "id": "b", "date": "2021", "texte": "Client" },
    ])
}

/// The CLI on `dir`, its decks folder in `dir` too.
fn cli(dir: &Path) -> Command {
    let mut cmd = oku_slides(dir, "fr");
    cmd.env("OKU_SLIDES_PATHS__DECKS", dir.join("decks"));
    cmd
}

fn run(cmd: &mut Command) -> Output {
    cmd.output().unwrap_or_else(|e| panic!("oku-slides does not start: {e}"))
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn issue_1853_check_lifts_a_stale_inline_list_and_names_the_tolerated_column() {
    let dir = workdir("issue-1853-check");
    let deck = frise_deck(&dir, &stale_steps());

    let checked = run(cli(&dir).arg("check").arg(&deck));

    assert_success("check", &checked, &[]);
    assert_that!(stderr(&checked)).contains("issue-list-lift-column-kept");
    assert_that!(stderr(&checked)).does_not_contain("issue-list-inline-kept");
}

#[test]
fn issue_1853_render_draws_a_lifted_list_like_the_app() {
    let dir = workdir("issue-1853-render");
    let deck = frise_deck(&dir, &stale_steps());
    // A JSON deck embeds no pack: the document `save` writes does, with its list still inline.
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = run(cli(&dir).arg("save").arg(&deck).arg(&pdf));
    assert_success("save", &saved, &[]);
    let out = dir.join("out");

    let rendered = run(cli(&dir).arg("render").arg(&pdf).arg("--out").arg(&out));

    assert_success("render", &rendered, &[("save", &saved)]);
    assert_that!(stderr(&rendered)).contains("issue-list-lift-column-kept");
    assert_that!(out.join("page-01.svg").exists()).is_true();
    let layout = std::fs::read_to_string(out.join("layout.json")).unwrap_or_else(|e| panic!("layout.json: {e}"));
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap_or_else(|e| panic!("layout.json: {e}"));
    let fields = layout["fields"].as_array().unwrap_or_else(|| panic!("layout.json has no fields: {layout}"));
    let texts: Vec<&str> = fields
        .iter()
        .filter(|f| f["owner"] == "fr")
        .filter_map(|f| f["field"].as_str())
        .filter(|f| f.ends_with("/texte"))
        .collect();
    // The lift keeps the item ids: one `texte` field per step, as the app renders them.
    assert_that!(texts).is_equal_to(vec!["etapes/a/texte", "etapes/b/texte"]);
}

#[test]
fn issue_1853_check_reports_a_list_kept_inline() {
    let dir = workdir("issue-1853-kept");
    // A data cell holds at most `oku_slides_data::limits::MAX_TEXT_BYTES` (16 KiB), which the
    // CLI does not depend on: past it, the lift refuses the list, which stays inline.
    let long = "x".repeat(64 * 1024);
    let deck = frise_deck(&dir, &serde_json::json!([{ "id": "a", "texte": long }, { "id": "b", "texte": "Client" }]));

    let checked = run(cli(&dir).arg("check").arg(&deck));

    assert_success("check", &checked, &[]);
    assert_that!(stderr(&checked)).contains("issue-list-inline-kept");
}
