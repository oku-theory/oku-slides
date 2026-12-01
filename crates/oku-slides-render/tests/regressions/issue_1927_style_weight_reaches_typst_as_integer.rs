//! An element style's numeric weight (`"weight": 800`) is stored as a
//! `TokenValue::Number(f64)` and reached Typst as `800.0`: `text(weight:)`
//! refuses a float, so every render of such a slide failed at
//! `widgets/text.typ` ("expected integer … found float").

use std::collections::BTreeMap;

use oku_slides_core::Deck;
use oku_slides_core::kinds::{base, essentiel};
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{theme_pins, theme_tokens};

#[test]
fn text_with_numeric_style_weight_renders() {
    let text = json!({ "id": "t", "kind": base::TEXT, "frame": { "x": 40, "y": 40, "w": 400, "h": 200 },
        "params": { "body": [{ "runs": [{ "t": "~20" }] }] }, "style": { "weight": 800 } });
    let deck = json!({ "theme": "pro", "themes": theme_pins("pro"),
        "slides": [{ "id": "s", "kind": essentiel::BLANK, "params": { "elements": [text] } }] });
    let deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let mut r = crate::common::renderer();
    r.set_theme(Some(theme_tokens(Some("pro")))).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(r.render(&deck, &BTreeMap::new()).map(|_| ())).is_ok();
}
