//! A recolor that fails (a vector asset, which the raster decoder cannot read) used to draw the
//! original image with only a log line: nothing in the deck said the recolor was not applied.
//! The render now carries a warning naming the element, which the user reads in their language.

use std::collections::BTreeMap;

use oku_slides_core::kinds::base;
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_render::Cause;
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{blank_with_element, renderer};

const SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="#c00"/></svg>"##;

#[test]
fn a_vector_asset_asked_to_recolor_is_drawn_and_reported() {
    let deck = blank_with_element(&json!({"id": "pic", "kind": base::IMAGE,
        "frame": {"x": 100.0, "y": 100.0, "w": 200.0, "h": 200.0},
        "params": {"asset": "sha256:aa", "recolor": "duotone"}}));
    let assets = BTreeMap::from([("sha256:aa".to_owned(), SVG.to_vec())]);
    let compiled = renderer().render(&deck, &assets).unwrap_or_else(|e| panic!("{e}"));
    let failed: Vec<_> = compiled.warnings.iter().filter_map(|w| w.cause.as_ref()).collect();
    assert_that!(failed)
        .is_equal_to(vec![&Cause::RecolorFailed { element: "pic".to_owned(), mode: "duotone".to_owned() }]);
    let recolor = compiled.warnings.iter().find(|w| w.cause.is_some()).unwrap_or_else(|| panic!("no warning"));
    let text = |lang| recolor.localize(&Localizer::new(Some(lang)));
    assert_that!(text("fr")).contains("recolorée");
    assert_that!(text("fr")).contains("duotone");
    assert_that!(text("en")).contains("cannot be recolored");
}
