//! The base widgets of t-2044..t-2051 (stat, callout, bar, flow, compare, device) stay readable on a
//! content slide painted dark or on the accent (Essentiel's `tone`): a mark drawn straight on the page
//! takes the page's ink, never the theme's ink or accent, which can be the page's own color.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{default_tokens, rgb, theme_color, theme_pins, theme_tokens};

/// Contrast below which a mark is lost on the page (WCAG's minimum for large text and graphics).
pub(crate) const MIN_CONTRAST: f64 = 3.0;

const PAGE: &str = "fill-rule=\"nonzero\" d=\"m 0 0v 1080h 1920v -1080z";

/// The hex of the theme color `name` (or `name` itself when it is a hex), lowercased.
pub(crate) fn color(theme: &str, name: &str) -> String {
    if name.starts_with('#') {
        return name.to_lowercase();
    }
    theme_color(Some(theme), name)
}

/// The hex of the color a component token names, lowercased.
pub(crate) fn hex(theme: &str, path: &[&str]) -> String {
    let tokens = theme_tokens(Some(theme));
    let mut v = &tokens["component"];
    for k in path {
        v = &v[*k];
    }
    color(theme, v.as_str().unwrap_or_else(|| panic!("{path:?} is not a color name")))
}

/// The page fill and the page ink of a slide painted `tone`.
pub(crate) fn page_colors(theme: &str, tone: &str) -> (String, String) {
    if tone == "dark" {
        (hex(theme, &["essentiel", "tone", "dark", "bg"]), hex(theme, &["essentiel", "tone", "dark", "ink"]))
    } else {
        (color(theme, "accent"), color(theme, "on-accent"))
    }
}

/// The chart palette of `theme`, as hexes: the colors a bar draws inside its own track.
fn palette(theme: &str) -> Vec<String> {
    let tokens = theme_tokens(Some(theme));
    let defaults = default_tokens();
    let p = tokens.get("chart").map_or(&defaults["chart"]["palette"], |c| &c["palette"]);
    let p = if p.is_array() { p } else { &defaults["chart"]["palette"] };
    p.as_array().unwrap_or_else(|| panic!("palette")).iter().map(|c| color(theme, c.as_str().unwrap_or(""))).collect()
}

/// SVG of a content slide of `theme` painted `tone` with no title, its page background rect removed, whose
/// only block is `widget` (a kind and its params) or, with `None`, none: the slide's bare chrome.
pub(crate) fn painted(theme: &str, tone: &str, widget: Option<(&str, &Value)>) -> String {
    let blocks: Vec<Value> =
        widget.map(|(kind, params)| json!({ "id": "w", "kind": kind, "params": params })).into_iter().collect();
    let slide = json!({ "id": "s", "kind": essentiel::CONTENT, "params": { "tone": tone, "blocks": blocks } });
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

/// How many times each `#rrggbb` color is given to `attr` (fill or stroke) in the SVG.
fn counts(svg: &str, attr: &str) -> BTreeMap<String, usize> {
    let key = format!("{attr}=\"#");
    let mut out = BTreeMap::new();
    for (i, _) in svg.match_indices(&key) {
        if let Some(h) = svg.get(i + key.len()..i + key.len() + 6) {
            *out.entry(format!("#{h}")).or_insert(0) += 1;
        }
    }
    out
}

/// The colors of `attr` the widget draws on a slide of `theme` painted `tone`: those the slide paints more
/// often with the widget than without it. What the slide's own chrome (kicker, rules, header, footer) paints
/// is left out by its count, not by its color, so a widget mark in a color the chrome also uses still counts.
pub(crate) fn drawn(theme: &str, tone: &str, widget: (&str, &Value), attr: &str) -> Vec<String> {
    let without = counts(&painted(theme, tone, None), attr);
    counts(&painted(theme, tone, Some(widget)), attr)
        .into_iter()
        .filter(|(c, n)| *n > without.get(c).copied().unwrap_or(0))
        .map(|(c, _)| c)
        .collect()
}

fn luminance(hex: &str) -> f64 {
    let channel = |byte: u8| {
        let c = f64::from(byte) / 255.0;
        if c <= 0.039_28 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let [r, g, b] = rgb(hex);
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

pub(crate) fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The colors among `drawn` that are lost on a slide of `theme` painted `tone`, those in `inside` (colors drawn
/// on the widget's own surface) left out.
pub(crate) fn faint(drawn: &[String], theme: &str, tone: &str, inside: &[String]) -> Vec<String> {
    let (bg, _) = page_colors(theme, tone);
    drawn.iter().filter(|c| !inside.contains(c) && contrast(c, &bg) < MIN_CONTRAST).cloned().collect()
}

fn stat() -> Value {
    json!({ "figures": [{ "id": "a", "value": "92", "unit": "%", "label": "Clients", "delta": "+4 pts",
        "context": "Survey" }] })
}

pub(crate) fn bar(mode: &str) -> Value {
    json!({ "mode": mode, "target": 10, "unit": "k", "segments": [
        { "id": "a", "label": "A", "value": 3 }, { "id": "b", "label": "B", "value": 1 }] })
}

pub(crate) fn flow() -> Value {
    json!({ "nodes": [{ "id": "n0", "key": "a", "title": "A" }, { "id": "n1", "key": "b", "title": "B" }],
        "links": [{ "id": "l0", "from": "a", "to": "b" }] })
}

pub(crate) fn compare() -> Value {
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
    let params = stat();
    let fills = drawn(theme, tone, (base::STAT, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &[]).join(" ")).is_empty();
    assert_that!(fills).contains(ink);
}

#[rstest]
fn bar_labels_and_outline_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("parts", "progress")] mode: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let params = bar(mode);
    let fills = drawn(theme, tone, (base::BAR, &params), "fill");
    let track = color(theme, "surface");
    // The segments and swatches sit in the bar's own track, like a card's surface, and are outlined in the
    // page ink (checked below): each is drawn and none else is lost. The progress fill takes the page ink (t-2142).
    let filled = if mode == "parts" { palette(theme)[..2].to_vec() } else { vec![] };
    for c in &filled {
        asserting(&format!("{c} is drawn")).that(&fills.contains(c)).is_true();
    }
    let mut inside = filled;
    inside.push(track);
    assert_that!(faint(&fills, theme, tone, &inside).join(" ")).is_empty();
    let strokes = drawn(theme, tone, (base::BAR, &params), "stroke");
    assert_that!(faint(&strokes, theme, tone, &[]).join(" ")).is_empty();
    assert_that!(strokes).contains(ink);
}

#[rstest]
fn flow_arrows_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let params = flow();
    // Node titles and details sit on the node's own surface panel.
    let inside = [color(theme, "surface"), color(theme, "ink"), color(theme, "ink-muted")];
    let fills = drawn(theme, tone, (base::FLOW, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &inside).join(" ")).is_empty();
    let strokes = drawn(theme, tone, (base::FLOW, &params), "stroke");
    assert_that!(faint(&strokes, theme, tone, &[]).join(" ")).is_empty();
    assert_that!(strokes).contains(ink);
}

#[rstest]
fn compare_texts_marks_and_edge_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let params = compare();
    let fills = drawn(theme, tone, (base::COMPARE, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &[]).join(" ")).is_empty();
    assert_that!(fills).contains(ink);
}

#[rstest]
fn device_frame_and_caption_take_the_page_ink(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("phone", "laptop", "browser")] frame: &str,
) {
    let (_, ink) = page_colors(theme, tone);
    let params = json!({ "frame": frame, "caption": "App" });
    // The screen placeholder and the browser dots sit on the frame's own surface.
    let inside = [color(theme, "surface")];
    let fills = drawn(theme, tone, (base::DEVICE, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &inside).join(" ")).is_empty();
    assert_that!(fills).contains(ink);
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
    let params = json!({ "tone": band, "icon": "none", "text": [{ "runs": [{ "t": "Note" }] }] });
    let fills = drawn(theme, tone, (base::CALLOUT, &params), "fill");
    assert_that!(fills).contains(fill.clone());
    assert_that!(fills).contains(ink.clone());
    assert_that!(contrast(&fill, &ink)).is_greater_than_or_equal_to(MIN_CONTRAST);
}
