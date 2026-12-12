//! The chrome of an Essentiel slide painted dark or on the accent stays visible (t-2142): the kicker's
//! accent and the title rule read on the page, the surface panels of the widgets are edged in the page's
//! ink, a callout band keeps its edge, the compare row rules and the progress fill take the page ink.

use oku_slides_core::kinds::{base, essentiel};
use rstest::rstest;
use serde_json::{Map, Value, json};
use speculoos::prelude::*;

use super::issue_2043_new_widgets_on_painted_slides::{
    MIN_CONTRAST, bar, color, compare, contrast, drawn, faint, flow, hex, page_colors,
};
use crate::common::theme_tokens;

#[rstest]
fn the_title_rule_reads_on_a_painted_page(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    // The slide's chrome (kicker, rule, title), without a widget: every fill it draws is read on the page.
    let slide = json!({ "id": "s", "kind": essentiel::CONTENT,
        "params": { "tone": tone, "kicker": "K", "title": "T", "blocks": [] } });
    let (bg, ink) = page_colors(theme, tone);
    let svg = painted_slide(theme, &slide, &bg);
    let rules: Vec<String> = fills_of(&svg).into_iter().filter(|c| *c != ink).collect();
    let lost: Vec<String> = faint(&rules, theme, tone, &[]);
    assert_that!(lost.join(" ")).is_empty();
}

/// SVG of `slide` of `theme` with the page background rect removed.
fn painted_slide(theme: &str, slide: &Value, bg: &str) -> String {
    painted_slide_with(theme, theme_tokens(Some(theme)), slide, bg)
}

/// As `painted_slide`, with the theme's tokens `tokens` (a custom theme built from them).
fn painted_slide_with(theme: &str, tokens: Map<String, Value>, slide: &Value, bg: &str) -> String {
    use std::collections::BTreeMap;

    use crate::common::{deck_with_data, renderer, theme_pins};
    let deck = deck_with_data(json!({ "theme": theme, "themes": theme_pins(theme), "slides": [slide] }));
    let mut r = renderer();
    r.set_theme(Some(tokens)).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let svg = doc.svg(0).unwrap_or_else(|e| panic!("{e}")).to_lowercase();
    svg.replacen(&format!("fill=\"{bg}\" fill-rule=\"nonzero\" d=\"m 0 0v 1080h 1920v -1080z"), "", 1)
}

/// The `#rrggbb` colors given to `fill` in the SVG, once each.
fn fills_of(svg: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, _) in svg.match_indices("fill=\"#") {
        if let Some(h) = svg.get(i + 7..i + 13) {
            let c = format!("#{h}");
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

#[rstest]
fn surface_panels_are_edged_in_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("flow", "process", "before-after", "callout-accent", "callout-dark")] widget: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let (kind, params) = match widget {
        "flow" => (base::FLOW, flow()),
        "process" => (base::PROCESS, json!({ "steps": [{ "id": "a", "title": "A", "detail": "d" }] })),
        "before-after" => (
            base::BEFORE_AFTER,
            json!({ "before-label": "B", "before": [{ "runs": [{ "t": "x" }] }],
            "after-label": "A", "after": [{ "runs": [{ "t": "y" }] }] }),
        ),
        "callout-accent" => (base::CALLOUT, json!({ "tone": "accent", "text": [{ "runs": [{ "t": "Note" }] }] })),
        _ => (base::CALLOUT, json!({ "tone": "dark", "text": [{ "runs": [{ "t": "Note" }] }] })),
    };
    let strokes = drawn(theme, tone, (kind, &params), "stroke");
    assert_that!(strokes).contains(ink);
}

#[rstest]
fn the_chart_panel_is_edged_in_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let params = json!({ "option": { "series": [] } });
    let strokes = drawn(theme, tone, (base::CHART, &params), "stroke");
    assert_that!(strokes).contains(ink);
}

#[rstest]
fn compare_row_rules_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let params = compare();
    let strokes = drawn(theme, tone, (base::COMPARE, &params), "stroke");
    assert_that!(faint(&strokes, theme, tone, &[]).join(" ")).is_empty();
}

#[rstest]
fn the_progress_fill_is_not_painted_over_the_surface_track(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (bg, ink) = page_colors(theme, tone);
    let params = bar("progress");
    let fills = drawn(theme, tone, (base::BAR, &params), "fill");
    assert_that!(fills.contains(&color(theme, "surface"))).is_false();
    assert_that!(fills).contains(ink.clone());
    assert_that!(contrast(&ink, &bg)).is_greater_than_or_equal_to(MIN_CONTRAST);
}

/// The fills a dark content slide with a kicker draws on a copy of neutre whose accent is `accent`: neutre
/// sets no `tone.dark` token, so the kicker takes the pack default (the theme's accent), as a custom theme does.
fn custom_dark_fills(accent: &str) -> (Vec<String>, String) {
    let mut tokens = theme_tokens(Some("neutre"));
    tokens.insert("color".into(), json!({ "accent": accent }));
    let slide = json!({ "id": "s", "kind": essentiel::CONTENT,
        "params": { "tone": "dark", "kicker": "K", "title": "T", "blocks": [] } });
    let (bg, _) = page_colors("neutre", "dark");
    let svg = painted_slide_with("neutre", tokens, &slide, &bg);
    (fills_of(&svg), bg)
}

#[test]
fn a_custom_theme_keeps_its_brand_accent_on_dark_slides_when_it_reads() {
    let brand = "#ffb000";
    let (bg, _) = page_colors("neutre", "dark");
    assert_that!(contrast(brand, &bg)).is_greater_than_or_equal_to(4.5);
    let (fills, _) = custom_dark_fills(brand);
    assert_that!(fills).contains(brand.to_string());
}

#[test]
fn a_custom_accent_too_dark_for_the_dark_page_gives_way_to_the_muted_color() {
    let brand = "#1a2a5c";
    let (bg, _) = page_colors("neutre", "dark");
    assert_that!(contrast(brand, &bg)).is_less_than(4.5);
    let (fills, _) = custom_dark_fills(brand);
    assert_that!(fills.contains(&brand.to_string())).is_false();
    let muted = hex("neutre", &["essentiel", "tone", "dark", "muted"]);
    assert_that!(fills).contains(muted.clone());
    assert_that!(contrast(&muted, &bg)).is_greater_than_or_equal_to(4.5);
}

#[rstest]
fn the_kicker_of_a_built_in_theme_reads_on_the_dark_page(#[values("neutre", "papier", "pro")] theme: &str) {
    let slide = json!({ "id": "s", "kind": essentiel::CONTENT,
        "params": { "tone": "dark", "kicker": "K", "title": "T", "blocks": [] } });
    let (bg, ink) = page_colors(theme, "dark");
    let fills: Vec<String> = fills_of(&painted_slide(theme, &slide, &bg)).into_iter().filter(|c| *c != ink).collect();
    // Every fill the chrome draws besides the ink (the kicker) reads on the page.
    assert_that!(fills.iter().filter(|c| contrast(c, &bg) < 4.5).cloned().collect::<Vec<_>>().join(" ")).is_empty();
}

#[rstest]
fn the_before_after_arrow_takes_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    // The arrow between the two panels of a before/after.
    let arrow = json!({ "before-label": "B", "before": [{ "runs": [{ "t": "x" }] }],
        "after-label": "A", "after": [{ "runs": [{ "t": "y" }] }] });
    assert_that!(drawn(theme, tone, (base::BEFORE_AFTER, &arrow), "fill")).contains(ink.clone());
}

/// The chevron between two steps of a process takes the page ink. Dark slides of pro, whose page ink no
/// other fill of the widget shares (a step's circle and number take the accent and on-accent): a single step,
/// without chevron, draws none, so the ink found with two steps is the chevron's.
#[test]
fn process_chevrons_take_the_page_ink() {
    let theme = "pro";
    let (_, ink) = page_colors(theme, "dark");
    let one = json!({ "steps": [{ "id": "a", "title": "A", "detail": "d" }] });
    let two =
        json!({ "steps": [{ "id": "a", "title": "A", "detail": "d" }, { "id": "b", "title": "B", "detail": "d" }] });
    assert_that!(drawn(theme, "dark", (base::PROCESS, &one), "fill").contains(&ink)).is_false();
    assert_that!(drawn(theme, "dark", (base::PROCESS, &two), "fill")).contains(ink);
}
