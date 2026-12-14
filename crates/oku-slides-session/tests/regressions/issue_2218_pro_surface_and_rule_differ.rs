//! t-2218: Pro gave `surface` and `rule` the same #e1e5ea, so two nested blocks filled with
//! them read as one. A built-in theme's base fill colors must all differ.

use rstest::rstest;
use serde_json::Value;
use speculoos::prelude::*;

/// Base colors a widget fills a block with; text colors may repeat a fill.
const FILLS: [&str; 5] = ["bg", "surface", "rule", "accent-soft", "accent"];

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}"))
}

#[rstest]
#[case::papier(include_str!("../../../../typst/oku-slides/themes/papier.json"))]
#[case::pro(include_str!("../../../../typst/oku-slides/themes/pro.json"))]
fn builtin_theme_fill_colors_are_distinct(#[case] manifest: &str) {
    let theme = json(manifest);
    let name = theme["name"].as_str().unwrap_or_else(|| panic!("theme name"));
    assert_fills_distinct(name, &theme["tokens"]["color"]);
}

/// Neutre sets no color, so its fills are the default tokens'.
#[test]
fn default_token_fill_colors_are_distinct() {
    let neutre = json(include_str!("../../../../typst/oku-slides/themes/neutre.json"));
    asserting("Neutre sets no color").that(&neutre["tokens"].get("color")).is_none();
    let tokens = json(include_str!("../../../../typst/oku-slides/src/default-tokens.json"));
    assert_fills_distinct("default tokens", &tokens["color"]);
}

fn assert_fills_distinct(name: &str, colors: &Value) {
    let fills: Vec<String> = FILLS
        .iter()
        .map(|k| colors[k].as_str().unwrap_or_else(|| panic!("{name}: no color {k}")).to_ascii_lowercase())
        .collect();
    let mut distinct = fills.clone();
    distinct.sort();
    distinct.dedup();
    asserting(&format!("{name} fills {FILLS:?} = {fills:?}")).that(&distinct.len()).is_equal_to(FILLS.len());
}
