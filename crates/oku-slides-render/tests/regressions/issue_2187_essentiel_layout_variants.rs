//! The Essentiel layout variants (t-2187) draw a different slide than `default` in every built-in
//! theme, and `default` stays the layout decks already use.

use std::collections::BTreeMap;

use oku_slides_core::kinds::essentiel;
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{deck_with_data, renderer, theme_pins, theme_tokens};

/// SVG of page 0 of a deck of one slide of `kind` with `params`, in `theme`.
fn svg_of(theme: &str, kind: &str, params: &Value) -> String {
    let slide = json!({ "id": "s", "kind": kind, "params": params });
    let deck = deck_with_data(json!({ "theme": theme, "themes": theme_pins(theme), "slides": [slide] }));
    let mut r = renderer();
    r.set_theme(Some(theme_tokens(Some(theme)))).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    doc.svg(0).unwrap_or_else(|e| panic!("{e}"))
}

#[rstest]
#[case::chapter_centered(essentiel::CHAPTER, "centered")]
#[case::chapter_side(essentiel::CHAPTER, "side")]
#[case::content_centered(essentiel::CONTENT, "centered")]
#[case::content_sidebar(essentiel::CONTENT, "sidebar")]
fn a_variant_draws_differently_from_default(
    #[case] kind: &str,
    #[case] variant: &str,
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
) {
    let params = |v: &str| json!({ "title": "A title", "subtitle": "A subtitle", "variant": v, "blocks": [] });
    let default = svg_of(theme, kind, &params("default"));
    let other = svg_of(theme, kind, &params(variant));
    assert_that!(other == default).is_false();
}

/// Pro's cover is a fixed banded layout: the title variants apply to the other themes.
#[rstest]
#[case::centered("centered")]
#[case::top("top")]
fn a_title_variant_draws_differently_from_default(
    #[case] variant: &str,
    #[values("neutre", "papier", "editorial", "nocturne")] theme: &str,
) {
    let params = |v: &str| json!({ "title": "A title", "subtitle": "A subtitle", "variant": v });
    let default = svg_of(theme, essentiel::TITLE, &params("default"));
    assert_that!(svg_of(theme, essentiel::TITLE, &params(variant)) == default).is_false();
}

#[rstest]
fn the_default_variant_is_the_unset_one(#[values("papier", "nocturne")] theme: &str) {
    let params = json!({ "title": "A title", "subtitle": "A subtitle", "blocks": [] });
    let unset = svg_of(theme, essentiel::CHAPTER, &params);
    let mut with = params;
    with["variant"] = json!("default");
    assert_that!(svg_of(theme, essentiel::CHAPTER, &with) == unset).is_true();
}
