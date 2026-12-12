//! The subtitle of an Essentiel cover overlapped the descenders of the title's last line (the title box ended
//! at the baseline, the subtitle sat one gap below). The box now holds a descender under the baseline.

use std::collections::BTreeMap;

use oku_slides_core::kinds::essentiel;
use rstest::rstest;
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{deck_with_data, renderer, theme_pins, theme_tokens};

const SUBTITLE: &str = "Subtitle line under a wrapping title";
/// Long enough to wrap onto two lines at the cover's title size, with descenders on the last line.
const TWO_LINE_TITLE: &str = "Gypsy jumping quickly over wrapping lazy dogs";

/// The title and subtitle boxes of the cover of `theme` with this title, and the title size in points.
fn cover(theme: &str, title: &str) -> (oku_slides_render::FieldBox, oku_slides_render::FieldBox, f64) {
    let params = json!({ "title": title, "subtitle": SUBTITLE });
    let deck = deck_with_data(json!({ "theme": theme, "themes": theme_pins(theme), "params": params,
        "slides": [{ "id": "s", "kind": essentiel::TITLE }] }));
    let tokens = theme_tokens(Some(theme));
    let mut r = renderer();
    r.set_theme(Some(tokens.clone())).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let field = |name: &str| {
        doc.layout()
            .fields
            .iter()
            .find(|f| f.owner == "s" && f.field == name)
            .unwrap_or_else(|| panic!("no {name} field"))
            .clone()
    };
    // The size is the one the title-slide.title-size token names (the pack default when the theme sets none),
    // resolved through the theme's sizes, then the default sizes: not a hard-coded display size.
    let defaults: serde_json::Value =
        serde_json::from_str(include_str!("../../../../typst/oku-slides/src/default-tokens.json"))
            .unwrap_or_else(|e| panic!("{e}"));
    let size_name =
        tokens.get("component").and_then(|c| c["essentiel"]["title-slide"]["title-size"].as_str()).unwrap_or("display");
    let size = tokens
        .get("size")
        .and_then(|s| s[size_name].as_f64())
        .or_else(|| defaults["size"][size_name].as_f64())
        .unwrap_or_else(|| panic!("no {size_name} size"));
    (field("title"), field("subtitle"), size)
}

#[rstest]
fn cover_subtitle_does_not_overlap_a_two_line_title(
    // Pro is the band cover; the others are plain.
    #[values("neutre", "papier", "pro")] theme: &str,
) {
    let (title, subtitle, size) = cover(theme, TWO_LINE_TITLE);
    // The title does wrap: two lines at least.
    assert_that!(title.h).is_greater_than(1.5 * size);
    // The title box holds the descenders of its last line: the subtitle starts below its bottom edge.
    assert_that!(subtitle.y).is_greater_than_or_equal_to(title.y + title.h);
}

#[rstest]
fn an_empty_cover_title_takes_no_room(#[values("neutre", "pro")] theme: &str) {
    let (title, subtitle, _) = cover(theme, "");
    // The descender inset belongs to a drawn title: an empty one keeps its marker box, with no height, so the
    // subtitle keeps the layout it had before the title was typed.
    assert_that!(title.h).is_equal_to(0.0);
    let (_, filled_subtitle, _) = cover(theme, "Gypsy");
    assert_that!(subtitle.h).is_equal_to(filled_subtitle.h);
}
