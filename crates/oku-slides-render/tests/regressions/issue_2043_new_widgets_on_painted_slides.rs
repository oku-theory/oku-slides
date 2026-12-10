//! The base widgets of t-2044..t-2051 (stat, callout, bar, flow, compare, device) stay readable on a
//! content slide painted dark or on the accent (Essentiel's `tone`): a mark drawn straight on the page
//! takes the page's ink, never the theme's ink or accent, which can be the page's own color.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{theme_pins, theme_tokens};

/// Contrast below which a mark is lost on the page (WCAG's minimum for large text and graphics).
const MIN_CONTRAST: f64 = 3.0;

const PAGE: &str = "fill-rule=\"nonzero\" d=\"m 0 0v 1080h 1920v -1080z";

/// The hex of the theme color `name` (or `name` itself when it is a hex), lowercased.
fn color(theme: &str, name: &str) -> String {
    if name.starts_with('#') {
        return name.to_lowercase();
    }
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

/// The page fill and the page ink of a slide painted `tone`.
fn page_colors(theme: &str, tone: &str) -> (String, String) {
    if tone == "dark" {
        (hex(theme, &["essentiel", "tone", "dark", "bg"]), hex(theme, &["essentiel", "tone", "dark", "ink"]))
    } else {
        (color(theme, "accent"), color(theme, "on-accent"))
    }
}

/// The chart palette of `theme`, as hexes: the colors a bar draws inside its own track.
fn palette(theme: &str) -> Vec<String> {
    let tokens = theme_tokens(Some(theme));
    let defaults: Value = serde_json::from_str(include_str!("../../../../typst/oku-slides/src/default-tokens.json"))
        .unwrap_or_else(|e| panic!("{e}"));
    let p = tokens.get("chart").map_or(&defaults["chart"]["palette"], |c| &c["palette"]);
    let p = if p.is_array() { p } else { &defaults["chart"]["palette"] };
    p.as_array().unwrap_or_else(|| panic!("palette")).iter().map(|c| color(theme, c.as_str().unwrap_or(""))).collect()
}

/// SVG of a content slide of `theme` painted `tone` whose only block is `kind` with `params`,
/// lowercased, its page background rect removed.
fn painted(theme: &str, tone: &str, kind: &str, params: &Value) -> String {
    let slide = json!({ "id": "s", "kind": essentiel::CONTENT, "params": { "title": "Titre", "kicker": "Surtitre",
        "tone": tone, "blocks": [{ "id": "w", "kind": kind, "params": params }] } });
    let deck = json!({ "theme": theme, "themes": theme_pins(theme), "slides": [slide] });
    let deck = crate::common::deck_with_data(deck);
    let mut r = crate::common::renderer();
    r.set_theme(Some(theme_tokens(Some(theme)))).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let svg = doc.svg(0).unwrap_or_else(|e| panic!("{e}")).to_lowercase();
    let (bg, _) = page_colors(theme, tone);
    let rect = format!("fill=\"{bg}\" {PAGE}");
    assert_that!(svg.contains(&rect)).is_true();
    svg.replacen(&rect, "", 1)
}

/// Every `#rrggbb` color the SVG gives to `attr` (fill or stroke), once each.
fn paints(svg: &str, attr: &str) -> Vec<String> {
    let key = format!("{attr}=\"#");
    let mut out: Vec<String> = svg
        .match_indices(&key)
        .filter_map(|(i, _)| svg.get(i + key.len()..i + key.len() + 6))
        .map(|h| format!("#{h}"))
        .collect();
    out.sort();
    out.dedup();
    out
}

fn luminance(hex: &str) -> f64 {
    let channel = |i: usize| {
        let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or_else(|e| panic!("{hex}: {e}"))) / 255.0;
        if c <= 0.039_28 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The colors of `attr` that the slide's own chrome (kicker, title rule, header, footer) paints on a
/// slide of `theme` painted `tone`: Essentiel's, not the widget's, left out of [`faint`].
fn chrome(theme: &str, tone: &str, attr: &str) -> Vec<String> {
    let body = json!({ "body": [{ "runs": [{ "t": "Texte" }] }] });
    paints(&painted(theme, tone, base::TEXT, &body), attr)
}

/// The colors of `attr` the widget in `svg` paints that are lost on a slide of `theme` painted `tone`,
/// the slide's chrome and `inside` (colors drawn on the widget's own surface) left out.
fn faint(svg: &str, attr: &str, theme: &str, tone: &str, inside: &[String]) -> Vec<String> {
    let (bg, _) = page_colors(theme, tone);
    let chrome = chrome(theme, tone, attr);
    paints(svg, attr)
        .into_iter()
        .filter(|c| !inside.contains(c) && !chrome.contains(c) && contrast(c, &bg) < MIN_CONTRAST)
        .collect()
}

fn stat() -> Value {
    json!({ "figures": [{ "id": "a", "value": "92", "unit": "%", "label": "Clients", "delta": "+4 pts",
        "context": "Survey" }] })
}

fn bar(mode: &str) -> Value {
    json!({ "mode": mode, "target": 10, "unit": "k", "segments": [
        { "id": "a", "label": "A", "value": 3 }, { "id": "b", "label": "B", "value": 1 }] })
}

fn flow() -> Value {
    json!({ "nodes": [{ "id": "n0", "key": "a", "title": "A" }, { "id": "n1", "key": "b", "title": "B" }],
        "links": [{ "id": "l0", "from": "a", "to": "b" }] })
}

fn compare() -> Value {
    json!({ "options": [{ "id": "o0", "name": "A", "recommended": true }, { "id": "o1", "name": "B" }],
        "criteria": [{ "id": "c0", "label": "Price", "cells": [{ "id": "x0", "value": "✓" }, { "id": "x1", "value": "✗" }] },
            { "id": "c1", "label": "Speed", "cells": [{ "id": "x2", "value": "Fast" }, { "id": "x3", "value": "Slow" }] }] })
}

#[rstest]
fn stat_figures_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let svg = painted(theme, tone, base::STAT, &stat());
    assert_that!(faint(&svg, "fill", theme, tone, &[]).join(" ")).is_empty();
    assert_that!(paints(&svg, "fill")).contains(ink);
}

#[rstest]
fn bar_labels_and_outline_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("parts", "progress")] mode: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let svg = painted(theme, tone, base::BAR, &bar(mode));
    // The segments, swatches and the progress fill sit in the bar's light track or by an outlined swatch;
    // the track is the bar's own surface, like a card's.
    let mut inside = palette(theme);
    inside.extend([color(theme, "accent"), color(theme, "surface")]);
    assert_that!(faint(&svg, "fill", theme, tone, &inside).join(" ")).is_empty();
    assert_that!(faint(&svg, "stroke", theme, tone, &[]).join(" ")).is_empty();
    assert_that!(paints(&svg, "stroke")).contains(ink);
}

#[rstest]
fn flow_arrows_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let svg = painted(theme, tone, base::FLOW, &flow());
    // Node titles and details sit on the node's own surface panel.
    let inside = [color(theme, "surface"), color(theme, "ink"), color(theme, "ink-muted")];
    assert_that!(faint(&svg, "fill", theme, tone, &inside).join(" ")).is_empty();
    assert_that!(faint(&svg, "stroke", theme, tone, &[]).join(" ")).is_empty();
    assert_that!(paints(&svg, "stroke")).contains(ink);
}

#[rstest]
fn compare_texts_marks_and_edge_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let svg = painted(theme, tone, base::COMPARE, &compare());
    assert_that!(faint(&svg, "fill", theme, tone, &[]).join(" ")).is_empty();
    assert_that!(paints(&svg, "fill")).contains(ink);
}

#[rstest]
fn device_frame_and_caption_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("phone", "laptop", "browser")] frame: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let svg = painted(theme, tone, base::DEVICE, &json!({ "frame": frame, "caption": "App" }));
    // The screen placeholder and the browser dots sit on the frame's own surface.
    let inside = [color(theme, "surface")];
    assert_that!(faint(&svg, "fill", theme, tone, &inside).join(" ")).is_empty();
    assert_that!(paints(&svg, "fill")).contains(ink);
}

#[rstest]
fn callout_text_stays_readable_on_its_band(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("accent", "dark", "soft")] band: &str,
) {
    let (fill, ink) = match band {
        "dark" => (color(theme, "ink"), color(theme, "surface")),
        "soft" => (color(theme, "surface"), color(theme, "ink")),
        _ => (color(theme, "accent"), color(theme, "on-accent")),
    };
    let svg = painted(
        theme,
        tone,
        base::CALLOUT,
        &json!({ "tone": band, "icon": "none", "text": [{ "runs": [{ "t": "Note" }] }] }),
    );
    assert_that!(paints(&svg, "fill")).contains(fill.clone());
    assert_that!(paints(&svg, "fill")).contains(ink.clone());
    assert_that!(contrast(&fill, &ink)).is_greater_than_or_equal_to(MIN_CONTRAST);
}
