//! t-2014: `render` of a JSON deck loads the deck's packs (so the essentiel layouts).
//!
//! Before: `render` opened a JSON deck with the base registry alone, without its packs: every essentiel
//! slide came out as an unknown slide (red text), with or without `--theme`.

use speculoos::prelude::*;

use crate::common::{deck_json, oku_slides, workdir};

/// Typst red, the color of the unknown slide text.
const UNKNOWN_SLIDE_RED: &str = "#ff4136";

#[test]
fn render_json_deck_with_theme_draws_essentiel_slides() {
    let dir = workdir("render-json-packs");
    let deck = dir.join("deck.json");
    let json = deck_json(
        serde_json::json!({}),
        serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "title": "Titre", "blocks": [] } }]),
    );
    std::fs::write(&deck, serde_json::to_vec(&json).unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or_else(|e| panic!("{e}"));
    let out_dir = dir.join("out");
    let out = oku_slides(&dir, "en")
        .arg("render")
        .arg(&deck)
        .args(["--theme", "pro", "--out"])
        .arg(&out_dir)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_that!(out.status.success()).is_true();
    let svg = std::fs::read_to_string(out_dir.join("page-01.svg")).unwrap_or_else(|e| panic!("page-01.svg : {e}"));
    assert_that!(svg.to_lowercase().contains(UNKNOWN_SLIDE_RED)).is_false();
}
