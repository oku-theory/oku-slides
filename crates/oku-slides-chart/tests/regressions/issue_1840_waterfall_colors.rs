//! Waterfall colors were fixed to the palette (total 0, decrease 1, increase 2); they are now settable.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

use oku_slides_chart::{ChartRenderer, ChartTheme, ChartsRsRenderer, Size, parse_option};
use serde_json::{Value, json};
use speculoos::prelude::*;

const SIZE: Size = Size { width: 320.0, height: 200.0 };

fn render(style: &Value) -> String {
    let theme =
        ChartTheme { palette: vec!["#111111".into(), "#222222".into(), "#333333".into()], ..Default::default() };
    let option = parse_option(&json!({
        "dataset": {
            "source": [["Item", "Amount", "Total"], ["a", 10, false], ["b", -4, false], ["t", null, true]],
            "ids": ["", "r-a", "r-b", "r-t"]
        },
        "series": [{ "type": "waterfall" }],
        "waterfall": style
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    ChartsRsRenderer::new(theme).render(&option, SIZE).unwrap_or_else(|e| panic!("{e}"))
}

/// Fill of each bar, in drawing order.
fn bar_fills(rows: &Value, ids: &Value) -> Vec<String> {
    let option = parse_option(&json!({
        "dataset": { "source": rows, "ids": ids },
        "series": [{ "type": "waterfall" }],
        "waterfall": { "rowColors": { "r-b": "#0b0b0b" } }
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    let svg = ChartsRsRenderer::default().render(&option, SIZE).unwrap_or_else(|e| panic!("{e}"));
    svg.split("<rect")
        .filter(|t| t.split('>').next().is_some_and(|t| t.contains(" data-total=")))
        .filter_map(|t| t.split(" fill=\"").nth(1)?.split('"').next().map(str::to_lowercase))
        .collect()
}

#[test]
fn waterfall_row_color_follows_its_id_across_a_sort_and_leaves_with_it() {
    let header = json!(["Item", "Amount", "Total"]);
    let sorted = bar_fills(&json!([header, ["b", -4, false], ["a", 10, false]]), &json!(["", "r-b", "r-a"]));
    assert_that!(sorted.len()).is_equal_to(2);
    assert_that!(sorted.iter().position(|c| c == "#0b0b0b")).is_equal_to(Some(0));
    let deleted = bar_fills(&json!([header, ["a", 10, false]]), &json!(["", "r-a"]));
    assert_that!(deleted.len()).is_equal_to(1);
    assert_that!(deleted.contains(&"#0b0b0b".to_owned())).is_false();
}

#[test]
fn waterfall_set_colors_replace_the_palette_ones() {
    let svg = render(&json!({
        "colors": { "increase": "#0a0a0a", "decrease": "#0b0b0b" },
        "rowColors": { "r-t": "#0c0c0c" }
    }))
    .to_lowercase();
    let found = ["#0a0a0a", "#0b0b0b", "#0c0c0c", "#111111", "#222222", "#333333"].map(|c| svg.contains(c));
    assert_that!(found).is_equal_to([true, true, true, false, false, false]);
}
