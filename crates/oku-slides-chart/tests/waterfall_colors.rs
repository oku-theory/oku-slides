//! End-to-end waterfall colors: kind colors, row colors and the data pane's fills.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]
use oku_slides_chart::*;
use serde_json::{Value, json};
use speculoos::prelude::*;

const SIZE: Size = Size { width: 640.0, height: 400.0 };

fn palette() -> Vec<String> {
    vec!["#111111".into(), "#222222".into(), "#333333".into()]
}

/// Rows `a` (+100), `b` (+30), `c` (-20), `t` (total).
fn option(style: &Value) -> ChartOption {
    let v = json!({
        "dataset": {
            "source": [["Item", "Amount", "Total"], ["a", 100, false], ["b", 30, false], ["c", -20, false], ["t", null, true]],
            "ids": ["", "r-a", "r-b", "r-c", "r-t"]
        },
        "series": [{ "type": "waterfall" }],
        "waterfall": style
    });
    parse_option(&v).unwrap_or_else(|e| panic!("{e}\n{v}"))
}

fn render(o: &ChartOption) -> String {
    let theme = ChartTheme { palette: palette(), ..Default::default() };
    ChartsRsRenderer::new(theme).render(o, SIZE).unwrap_or_else(|e| panic!("render failed: {e}"))
}

/// Quoted value of `name` in `tag`.
fn text_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    tag[start..].split('"').next()
}

/// `(fill, stroke, data-total)` of each waterfall bar, in drawing order.
fn bars(svg: &str) -> Vec<(String, String, String)> {
    svg.split("<rect")
        .skip(1)
        .filter_map(|t| t.split('>').next())
        .filter(|t| t.contains(" data-total=\""))
        .map(|t| {
            let get = |n| text_attr(t, n).unwrap_or_default().to_lowercase();
            (get("fill"), get("stroke"), get("data-total"))
        })
        .collect()
}

fn fills(o: &ChartOption) -> WaterfallFills {
    let dataset = o.dataset.clone().unwrap_or_default();
    match waterfall_fills(o, &dataset, &palette()) {
        Ok(Some(f)) => f,
        other => panic!("waterfall fills expected: {other:?}"),
    }
}

/// The canary of a charts-rs bump: each drawn bar carries the color `waterfall_fills` gives the data pane.
#[test]
fn render_waterfall_bars_match_the_fills_given_to_the_data_pane() {
    let o = option(&json!({ "colors": { "decrease": "#ABCDEF" }, "rowColors": { "r-b": "#0F0" } }));
    let drawn: Vec<_> =
        bars(&render(&o)).into_iter().map(|(fill, stroke, total)| (fill.clone(), fill == stroke, total)).collect();
    let expected: Vec<_> = fills(&o)
        .rows
        .iter()
        .zip(["false", "false", "false", "true"])
        .map(|(f, total)| (f.drawn().unwrap_or_default().to_owned(), true, total.to_owned()))
        .collect();
    assert_that!(drawn).is_equal_to(expected);
}

/// Steps `5, 0, -1e-50, 1e39, -3`, a total, then `-8` and a total that ends negative.
fn edge_option(style: &Value) -> ChartOption {
    let v = json!({
        "dataset": {
            "source": [
                ["Item", "Amount", "Total"], ["a", 5, false], ["b", 0, false], ["c", -1e-50, false], ["d", 1e39, false],
                ["e", -3, false], ["t", null, true], ["f", -8, false], ["u", null, true]
            ],
            "ids": ["", "a", "b", "c", "d", "e", "t", "f", "u"]
        },
        "series": [{ "type": "waterfall" }],
        "waterfall": style
    });
    parse_option(&v).unwrap_or_else(|e| panic!("{e}\n{v}"))
}

/// Raw bar tags are what charts-rs draws: one per row, data-total literal, stroke = fill, no opacity.
#[rstest::rstest]
#[case::kinds_only(json!({ "colors": { "increase": "#0a0a0a", "decrease": "#0b0b0b", "total": "#0c0c0c" } }))]
#[case::every_row(json!({ "rowColors": {
    "a": "#000001", "b": "#000002", "c": "#000003", "d": "#000004", "e": "#000005", "t": "#000006", "f": "#000007", "u": "#000008"
} }))]
fn render_waterfall_edge_steps_draw_the_predicted_bars(#[case] style: Value) {
    let o = edge_option(&style);
    let svg = render(&o);
    let tags: Vec<&str> =
        svg.split("<rect").skip(1).filter_map(|t| t.split('>').next()).filter(|t| t.contains(" data-total=")).collect();
    assert_that!(tags.iter().any(|t| t.contains("opacity"))).is_false();
    let expected: Vec<_> = fills(&o)
        .rows
        .iter()
        .zip([false, false, false, false, false, true, false, true])
        .map(|(f, total)| {
            let c = f.drawn().unwrap_or_default().to_owned();
            (c.clone(), c, total.to_string())
        })
        .collect();
    assert_that!(bars(&svg)).is_equal_to(expected);
}

#[test]
fn render_waterfall_kind_colors_reach_the_engine() {
    let o = option(&json!({ "colors": { "increase": "#0a0a0a", "decrease": "#0b0b0b", "total": "#0c0c0c" } }));
    let drawn: Vec<_> = bars(&render(&o)).into_iter().map(|(fill, ..)| fill).collect();
    assert_that!(drawn).is_equal_to(vec!["#0a0a0a".into(), "#0a0a0a".into(), "#0b0b0b".into(), "#0c0c0c".to_owned()]);
}

#[test]
fn render_waterfall_row_colors_repaint_only_their_bars() {
    let o = option(&json!({ "rowColors": { "r-a": "#ABC", "r-t": "#123456", "gone": "#999999" } }));
    let drawn: Vec<_> = bars(&render(&o)).into_iter().map(|(fill, ..)| fill).collect();
    assert_that!(drawn).is_equal_to(vec!["#aabbcc".into(), "#333333".into(), "#222222".into(), "#123456".to_owned()]);
}

#[test]
fn render_waterfall_with_unmatched_or_empty_row_colors_matches_the_plain_render() {
    let plain = render(&option(&Value::Null));
    assert_that!(render(&option(&json!({ "rowColors": { "gone": "#999999" } })))).is_equal_to(&plain);
    assert_that!(render(&option(&json!({ "rowColors": {} })))).is_equal_to(plain);
}
