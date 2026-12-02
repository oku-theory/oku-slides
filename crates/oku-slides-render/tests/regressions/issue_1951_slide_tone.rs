//! `tone` paints a content or chapter slide: `dark` sits on the theme's dark
//! surface with on-dark text, `accent` on the accent with on-accent text, and
//! `default` stays the plain page. Widgets and the page chrome stay readable on a painted slide.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{theme_pins, theme_tokens};

/// The hex of the theme color `name`, lowercased; a theme without its own colors takes the defaults.
fn color(theme: &str, name: &str) -> String {
    let tokens = theme_tokens(Some(theme));
    let defaults: Value = serde_json::from_str(include_str!("../../../../typst/oku-slides/src/default-tokens.json"))
        .unwrap_or_else(|e| panic!("{e}"));
    let colors = tokens.get("color").unwrap_or(&defaults["color"]);
    colors[name].as_str().unwrap_or_else(|| panic!("color {name}")).to_lowercase()
}

/// The hex of the color a component token names, lowercased.
fn hex(theme: &str, path: &[&str]) -> String {
    let tokens = theme_tokens(Some(theme));
    let mut v = &tokens["component"];
    for k in path {
        v = &v[*k];
    }
    color(theme, v.as_str().unwrap_or_else(|| panic!("{path:?} is not a color name")))
}

const PAGE: &str = "fill-rule=\"nonzero\" d=\"m 0 0v 1080h 1920v -1080z";

/// SVG of every slide of `slides` in `theme`.
fn render(theme: &str, slides: &Value) -> Vec<String> {
    let deck = json!({ "theme": theme, "themes": theme_pins(theme), "slides": slides });
    let deck = crate::common::deck_with_data(deck);
    let mut r = crate::common::renderer();
    r.set_theme(Some(theme_tokens(Some(theme)))).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    (0..doc.page_count()).map(|i| doc.svg(i).unwrap_or_else(|e| panic!("{e}")).to_lowercase()).collect()
}

fn slide(kind: &str, tone: Option<&str>, blocks: Value) -> Value {
    let mut params = json!({ "title": "Titre" });
    if kind == essentiel::CONTENT {
        params["kicker"] = json!("Surtitre");
        params["blocks"] = blocks;
    }
    if let Some(tone) = tone {
        params["tone"] = Value::from(tone);
    }
    json!({ "id": format!("s{}", tone.unwrap_or("none")), "kind": kind, "params": params })
}

fn card() -> Value {
    json!([{ "id": "c", "kind": base::CARD,
        "params": { "title": "Carte", "body": [{ "runs": [{ "t": "Corps" }] }] } }])
}

fn chart() -> Value {
    json!([{ "id": "g", "kind": base::CHART, "params": { "option": {
        "dataset": { "source": [["Mois", "Ventes"], ["Jan", 3], ["Fev", 5]] },
        "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } } }])
}

fn table() -> Value {
    json!([{ "id": "t", "kind": base::TABLE, "params": { "data": {
        "dataset": { "source": [["Pays", "Ventes"], ["A", 1], ["B", 2], ["C", 3]] } } } }])
}

/// SVG of one slide of `kind` in `theme`, with `tone` when given; a card sits in the content blocks.
fn svg(theme: &str, kind: &str, tone: Option<&str>) -> String {
    render(theme, &json!([slide(kind, tone, card())])).remove(0)
}

fn fill(hex: &str) -> String {
    format!("fill=\"{hex}\"")
}

/// The page background rect painted with `hex`.
fn page_rect(hex: &str) -> String {
    format!("{} {PAGE}", fill(hex))
}

#[rstest]
fn dark_tone_paints_the_page_and_sets_on_dark_text(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values(essentiel::CONTENT, essentiel::CHAPTER)] kind: &str,
) {
    let out = svg(theme, kind, Some("dark"));
    assert_that!(out.contains(&page_rect(&hex(theme, &["essentiel", "tone", "dark", "bg"])))).is_true();
    assert_that!(out.contains(&fill(&hex(theme, &["essentiel", "tone", "dark", "ink"])))).is_true();
}

#[rstest]
fn accent_tone_paints_the_page_on_accent_and_sets_on_accent_text(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values(essentiel::CONTENT, essentiel::CHAPTER)] kind: &str,
) {
    let out = svg(theme, kind, Some("accent"));
    assert_that!(out.contains(&page_rect(&color(theme, "accent")))).is_true();
    assert_that!(out.contains(&fill(&color(theme, "on-accent")))).is_true();
    if kind == essentiel::CONTENT {
        assert_that!(svg(theme, kind, None).contains(&page_rect(&color(theme, "accent")))).is_false();
    }
}

#[rstest]
fn default_tone_is_the_plain_page(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values(essentiel::CONTENT, essentiel::CHAPTER)] kind: &str,
) {
    assert_that!(svg(theme, kind, Some("default"))).is_equal_to(svg(theme, kind, None));
}

#[rstest]
fn dark_tone_neutre_kicker_and_accent_differ_from_the_body_text() {
    let out = svg("neutre", essentiel::CONTENT, Some("dark"));
    let ink = hex("neutre", &["essentiel", "tone", "dark", "ink"]);
    let accent = hex("neutre", &["essentiel", "tone", "dark", "accent"]);
    assert_that!(accent).is_not_equal_to(ink);
    assert_that!(out.contains(&fill(&accent))).is_true();
}

#[test]
fn card_ink_is_set_on_a_painted_slide() {
    let ink = hex("pro", &["base", "card", "ink"]);
    let out = svg("pro", essentiel::CONTENT, Some("dark"));
    assert_that!(out.contains(&fill(&ink))).is_true();
}

#[test]
fn page_chrome_takes_the_muted_color_on_a_painted_slide_only() {
    let muted = hex("neutre", &["essentiel", "tone", "dark", "muted"]);
    let normal = color("neutre", "ink-muted");
    let out = render(
        "neutre",
        &json!([slide(essentiel::CONTENT, Some("dark"), card()), slide(essentiel::CONTENT, None, card())]),
    );
    assert_that!(out[0].contains(&fill(&muted))).is_true();
    assert_that!(out[0].contains(&fill(&normal))).is_false();
    assert_that!(out[1].contains(&fill(&normal))).is_true();
    assert_that!(out[1].contains(&fill(&muted))).is_false();
    assert_that!(out[1].contains(&page_rect(&color("neutre", "bg")))).is_true();
}

#[test]
fn chart_sits_on_a_panel_on_a_painted_slide_only() {
    let panel = hex("neutre", &["base", "chart", "panel-bg"]);
    let out = render(
        "neutre",
        &json!([slide(essentiel::CONTENT, Some("dark"), chart()), slide(essentiel::CONTENT, None, chart())]),
    );
    assert_that!(out[0].contains(&fill(&panel))).is_true();
    assert_that!(out[1].contains(&fill(&panel))).is_false();
}

#[test]
fn table_body_text_takes_the_body_color_on_a_painted_slide() {
    let body = hex("neutre", &["base", "table", "body-color"]);
    let out = render(
        "neutre",
        &json!([slide(essentiel::CONTENT, Some("dark"), table()), slide(essentiel::CONTENT, None, table())]),
    );
    assert_that!(out[0].contains(&fill(&body))).is_true();
    assert_that!(out[0].contains(&page_rect(&hex("neutre", &["essentiel", "tone", "dark", "bg"])))).is_true();
}
