//! A waterfall whose first bar was a total with a value drew 0: a checked total always drew
//! the running sum and dropped its own value. A total with a value now draws it and the
//! running sum restarts from it; an empty total still draws the running sum.

use oku_slides_chart::{ChartRenderer, ChartsRsRenderer, Size, parse_option};
use serde_json::json;
use speculoos::prelude::*;

/// Texts of the SVG that read as numbers, in drawing order.
fn numeric_texts(svg: &str) -> Vec<String> {
    svg.split("<text")
        .skip(1)
        .filter_map(|t| t.split_once('>').and_then(|(_, rest)| rest.split_once("</text>")).map(|(text, _)| text.trim()))
        .filter(|text| text.parse::<f64>().is_ok())
        .map(str::to_owned)
        .collect()
}

#[test]
fn waterfall_first_total_with_a_value_draws_it_and_restarts_the_sum() {
    let option = json!({
        "dataset": { "source": [
            ["Étape", "Variation", "Total"],
            ["Départ", 90, true],
            ["Étape 1", 31, false],
            ["Étape 2", -20, false],
            ["Arrivée", null, true]
        ] },
        "series": [{ "type": "waterfall" }]
    });
    let option = parse_option(&option).unwrap_or_else(|e| panic!("{e}"));
    let svg = ChartsRsRenderer::default()
        .render(&option, Size { width: 640.0, height: 400.0 })
        .unwrap_or_else(|e| panic!("{e}"));
    let labels = numeric_texts(&svg);
    // Départ draws 90, Arrivée the running sum 90 + 31 − 20; neither is an axis tick.
    assert_that!(labels).contains("90".to_owned());
    assert_that!(labels).contains("101".to_owned());
}
