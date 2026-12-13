//! Papier listed `Newsreader` before `Newsreader 16pt`, but the shipped Newsreader files are named
//! `Newsreader 16pt`: Typst warned "unknown font family: newsreader" wherever a title was set (t-2196).
//! Every font family a built-in theme names must be one the app ships.

use std::collections::BTreeMap;

use oku_slides_core::Deck;
use oku_slides_core::kinds::{base, essentiel};
use oku_slides_render::Renderer;
use rstest::rstest;
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{app_fonts, theme_pins, theme_tokens};

#[rstest]
fn builtin_theme_fonts_are_all_known(#[values("papier", "pro", "neutre")] theme: &str) {
    let deck: Deck = serde_json::from_value(json!({
        "theme": theme, "themes": theme_pins(theme),
        "slides": [
            { "id": "c", "kind": essentiel::TITLE, "params": { "title": "Titre" } },
            { "id": "s", "kind": essentiel::CONTENT, "params": { "title": "Titre", "blocks": [
                { "id": "b", "kind": base::TEXT, "params": { "body": [{ "runs": [{ "t": "Texte" }] }] } }
            ] } }
        ]
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    let mut r = Renderer::with_builtins(app_fonts()).unwrap_or_else(|e| panic!("{e}"));
    r.set_theme(Some(theme_tokens(Some(theme)))).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let unknown: Vec<String> =
        doc.warnings.iter().filter(|w| w.message.contains("unknown font family")).map(ToString::to_string).collect();
    assert_that!(unknown).is_empty();
}
