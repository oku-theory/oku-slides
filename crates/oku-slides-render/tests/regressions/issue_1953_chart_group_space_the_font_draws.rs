//! t-1953: a French chart wrote its labels "1900" in the slide pictures.
//!
//! The chart grouped thousands with U+202F, but Instrument Sans (Papier's body font) and Inter
//! have no glyph for it. The SVG shaper then draws half a space, too thin to see, and never falls
//! back to another font. A chart now groups with a no-break space when its font lacks U+202F.

use std::collections::BTreeMap;

use base64::Engine;
use oku_slides_core::Deck;
use oku_slides_core::kinds::{base, essentiel};
use oku_slides_render::{Fonts, Renderer};
use serde_json::json;
use speculoos::prelude::*;

/// A French deck with one bar chart, its values labelled.
fn french_bars() -> Deck {
    let option = json!({
        "dataset": { "source": [["Trimestre", "Vélos"], ["T1", 1900], ["T2", 2600]] },
        "xAxis": { "type": "category" },
        "series": [{ "type": "bar", "label": { "show": true } }]
    });
    crate::common::deck_with_data(json!({ "params": { "lang": "fr" }, "slides": [
        { "id": "s", "kind": essentiel::BLANK, "params": {
          "elements": [{ "id": "g", "kind": base::CHART, "params": { "option": option },
                         "frame": { "x": 100, "y": 100, "w": 900, "h": 500 } }] } }
    ] }))
}

/// How the page embeds the chart image.
const PREFIX: &str = "data:image/svg+xml;base64,";

/// The texts of the chart drawn on the only slide, in `font`.
fn chart_texts(font: &str) -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/");
    let fonts = Fonts::new(
        ["inter-400.ttf", "instrument-sans-latin-standard-normal.ttf", "liberation-sans-400.ttf"]
            .map(|f| std::fs::read(format!("{dir}{f}")).unwrap_or_else(|e| panic!("{f} unreadable: {e}"))),
    );
    let mut r = Renderer::with_builtins(fonts).unwrap_or_else(|e| panic!("{e}"));
    r.set_theme(json!({ "font": { "body": [font] } }).as_object().cloned()).unwrap_or_else(|e| panic!("{e}"));
    let page = r.render(&french_bars(), &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let page = page.svg(0).unwrap_or_else(|e| panic!("{e}"));
    let start = page.find(PREFIX).unwrap_or_else(|| panic!("no chart on the page")) + PREFIX.len();
    let end = start + page[start..].find('"').unwrap_or_else(|| panic!("data URI not closed"));
    let bytes = base64::engine::general_purpose::STANDARD.decode(&page[start..end]).unwrap_or_else(|e| panic!("{e}"));
    let svg = String::from_utf8(bytes).unwrap_or_else(|e| panic!("{e}"));
    svg.split("<text")
        .skip(1)
        .filter_map(|t| t.split_once('>'))
        .map(|(_, t)| t.split('<').next().unwrap_or("").trim().to_owned())
        .collect()
}

#[test]
fn issue_1953_chart_in_a_font_without_narrow_space_groups_with_a_no_break_space() {
    for font in ["Instrument Sans", "Inter"] {
        let texts = chart_texts(font);
        asserting(font).that(&texts).contains("1\u{A0}900".to_owned());
        asserting(font).that(&texts.iter().any(|t| t.contains('\u{202F}'))).is_false();
    }
}

#[test]
fn issue_1953_chart_in_a_font_with_narrow_space_keeps_it() {
    assert_that!(chart_texts("Liberation Sans")).contains("1\u{202F}900".to_owned());
}
