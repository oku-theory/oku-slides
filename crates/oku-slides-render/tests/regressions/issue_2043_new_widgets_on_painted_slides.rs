//! The base widgets of t-2044..t-2051 (stat, callout, bar, flow, compare, device) stay readable on a
//! content slide painted dark or on the accent (Essentiel's `tone`): a mark drawn straight on the page
//! takes the page's ink, never the theme's ink or accent, which can be the page's own color. Since
//! t-2142 the callout band and the compare row rules take the page's palette (`page-tokens`), since t-2190
//! the stat figures too: the value and change in its accent.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{component_color, contrast, default_tokens, resolve_color, theme_pins, theme_tokens, tone_palette};

/// Contrast below which a mark is lost on the page (WCAG's minimum for large text and graphics).
const MIN_CONTRAST: f64 = 3.0;
/// Contrast below which text is hard to read on what it sits on.
const TEXT_CONTRAST: f64 = 4.5;

const PAGE: &str = "fill-rule=\"nonzero\" d=\"m 0 0v 1080h 1920v -1080z";

/// The chart palette of `theme`, as hexes: the colors a bar draws inside its own track.
fn palette(theme: &str) -> Vec<String> {
    let tokens = theme_tokens(Some(theme));
    let defaults = default_tokens();
    let p = tokens.get("chart").map_or(&defaults["chart"]["palette"], |c| &c["palette"]);
    let p = if p.is_array() { p } else { &defaults["chart"]["palette"] };
    p.as_array()
        .unwrap_or_else(|| panic!("palette"))
        .iter()
        .map(|c| resolve_color(theme, c.as_str().unwrap_or("")))
        .collect()
}

/// SVG of a content slide of `theme` painted `tone` with no title, its page background rect removed, whose
/// only block is `widget` (a kind and its params) or, with `None`, none: the slide's bare chrome.
fn painted(theme: &str, tone: &str, widget: Option<(&str, &Value)>) -> String {
    painted_titled(theme, tone, None, widget)
}

/// `painted`, with the slide title `title` when there is one.
fn painted_titled(theme: &str, tone: &str, title: Option<&str>, widget: Option<(&str, &Value)>) -> String {
    let blocks: Vec<Value> =
        widget.map(|(kind, params)| json!({ "id": "w", "kind": kind, "params": params })).into_iter().collect();
    let mut params = json!({ "tone": tone, "blocks": blocks });
    if let Some(title) = title {
        params["title"] = json!(title);
    }
    let slide = json!({ "id": "s", "kind": essentiel::CONTENT, "params": params });
    let deck = json!({ "theme": theme, "themes": theme_pins(theme), "slides": [slide] });
    let deck = crate::common::deck_with_data(deck);
    let mut r = crate::common::renderer();
    r.set_theme(Some(theme_tokens(Some(theme)))).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let svg = doc.svg(0).unwrap_or_else(|e| panic!("{e}")).to_lowercase();
    let bg = tone_palette(theme, tone, None).bg;
    let rect = format!("fill=\"{bg}\" {PAGE}");
    assert_that!(svg.contains(&rect)).is_true();
    svg.replacen(&rect, "", 1)
}

/// The `#rrggbb` fills of the `<tag>` elements of the SVG (`path` for shapes, `use` for glyphs), in drawing
/// order.
fn tag_fills(svg: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag} ");
    svg.split(&open)
        .skip(1)
        .filter_map(|rest| {
            let head = rest.split('>').next().unwrap_or("");
            head.find("fill=\"#").and_then(|i| head.get(i + 7..i + 13)).map(|h| format!("#{h}"))
        })
        .collect()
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

/// The colors among `drawn` that are lost on a slide of `theme` painted `tone`, those in `inside` (colors drawn
/// on the widget's own surface) left out.
fn faint(drawn: &[String], theme: &str, tone: &str, inside: &[String]) -> Vec<String> {
    let bg = tone_palette(theme, tone, None).bg;
    drawn.iter().filter(|c| !inside.contains(c) && contrast(c, &bg) < MIN_CONTRAST).cloned().collect()
}

fn stat() -> Value {
    json!({ "figures": [{ "id": "a", "value": "92", "unit": "%", "label": "Clients", "delta": "+4 pts",
        "context": "Survey" }] })
}

fn bar(mode: &str) -> Value {
    json!({ "mode": mode, "target": 10, "unit": "k", "segments": [
        { "id": "a", "label": "A", "value": 3 }, { "id": "b", "label": "B", "value": 1 }] })
}

pub(crate) fn flow() -> Value {
    json!({ "nodes": [{ "id": "n0", "key": "a", "title": "A" }, { "id": "n1", "key": "b", "title": "B" }],
        "links": [{ "id": "l0", "from": "a", "to": "b" }] })
}

fn compare() -> Value {
    json!({ "options": [{ "id": "o0", "name": "A", "recommended": true }, { "id": "o1", "name": "B" }],
        "criteria": [{ "id": "c0", "label": "Price", "cells": [{ "id": "x0", "value": "✓" }, { "id": "x1", "value": "✗" }] },
            { "id": "c1", "label": "Speed", "cells": [{ "id": "x2", "value": "Fast" }, { "id": "x3", "value": "Slow" }] }] })
}

#[rstest]
fn stat_figures_take_the_page_palette(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let palette = tone_palette(theme, tone, None);
    let params = stat();
    let fills = drawn(theme, tone, (base::STAT, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &[]).join(" ")).is_empty();
    assert_that!(fills).contains(palette.ink);
    assert_that!(fills).contains(palette.accent);
}

#[rstest]
fn bar_labels_and_outline_take_the_page_ink(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("parts", "progress")] mode: &str,
) {
    let ink = tone_palette(theme, tone, None).ink;
    let params = bar(mode);
    let fills = drawn(theme, tone, (base::BAR, &params), "fill");
    let (track, bar_fill) = (resolve_color(theme, "surface"), component_color(theme, "base", &["bar", "fill"]));
    // The segments, swatches and the progress fill sit in the bar's own track, like a card's surface, and are
    // outlined in the page ink (checked below): each is drawn, the bar fill included, and none else is lost.
    let filled = if mode == "parts" { palette(theme)[..2].to_vec() } else { vec![bar_fill] };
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
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let ink = tone_palette(theme, tone, None).ink;
    let params = flow();
    // Node titles and details sit on the node's own surface panel.
    let inside = [resolve_color(theme, "surface"), resolve_color(theme, "ink"), resolve_color(theme, "ink-muted")];
    let fills = drawn(theme, tone, (base::FLOW, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &inside).join(" ")).is_empty();
    let strokes = drawn(theme, tone, (base::FLOW, &params), "stroke");
    assert_that!(faint(&strokes, theme, tone, &[]).join(" ")).is_empty();
    assert_that!(strokes).contains(ink);
}

#[rstest]
fn compare_texts_marks_and_edge_take_the_page_ink(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let ink = tone_palette(theme, tone, None).ink;
    let params = compare();
    let fills = drawn(theme, tone, (base::COMPARE, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &[]).join(" ")).is_empty();
    assert_that!(fills).contains(ink);
}

#[rstest]
fn device_frame_and_caption_take_the_page_ink(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("phone", "laptop", "browser")] frame: &str,
) {
    let ink = tone_palette(theme, tone, None).ink;
    let params = json!({ "frame": frame, "caption": "App" });
    // The screen placeholder and the browser dots sit on the frame's own surface.
    let inside = [resolve_color(theme, "surface")];
    let fills = drawn(theme, tone, (base::DEVICE, &params), "fill");
    assert_that!(faint(&fills, theme, tone, &inside).join(" ")).is_empty();
    assert_that!(fills).contains(ink);
}

/// The band and text colors of a callout `band` on a page painted with `p`: accent and dark take the page's
/// palette, soft keeps its light panel (`surface`) and the deck's ink.
fn callout_colors(theme: &str, band: &str, p: &crate::common::Palette) -> (String, String) {
    match band {
        "dark" => (p.ink.clone(), p.bg.clone()),
        "soft" => (resolve_color(theme, "surface"), resolve_color(theme, "ink")),
        _ => (p.accent.clone(), p.on_accent.clone()),
    }
}

#[rstest]
fn callout_band_reads_on_the_page(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("accent", "dark", "soft")] band: &str,
) {
    let p = tone_palette(theme, tone, None);
    let (fill, ink) = callout_colors(theme, band, &p);
    let params = json!({ "tone": band, "icon": "info", "text": [{ "runs": [{ "t": "Note" }] }] });
    let svg = painted(theme, tone, Some((base::CALLOUT, &params)));
    let case = format!("{theme} {tone} callout {band}");
    let mut failing: Vec<String> = Vec::new();
    // The slide has no title, so the band is the first shape drawn after the page.
    let first = tag_fills(&svg, "path").into_iter().next();
    if first.as_ref() != Some(&fill) {
        failing.push(format!("band {first:?}, expected {fill}"));
    }
    if !drawn(theme, tone, (base::CALLOUT, &params), "fill").contains(&ink) {
        failing.push(format!("no text in {ink}"));
    }
    let pairs = if band == "soft" {
        vec![("text on band", &ink, &fill, TEXT_CONTRAST)]
    } else {
        vec![("band on page", &fill, &p.bg, MIN_CONTRAST), ("text on band", &ink, &fill, TEXT_CONTRAST)]
    };
    for (name, a, b, min) in pairs {
        if contrast(a, b) < min {
            failing.push(format!("{name}: {a} on {b} is {:.2}, below {min}", contrast(a, b)));
        }
    }
    asserting(&case).that(&failing.join("; ")).is_empty();
}

#[rstest]
fn compare_row_rules_read_on_the_page(
    #[values("neutre", "papier", "pro")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let p = tone_palette(theme, tone, None);
    let params = compare();
    let strokes = drawn(theme, tone, (base::COMPARE, &params), "stroke");
    let mut failing: Vec<String> = Vec::new();
    if strokes != [p.rule.clone()] {
        failing.push(format!("row rules in {strokes:?}, expected {}", p.rule));
    }
    if contrast(&p.rule, &p.bg) < MIN_CONTRAST {
        failing.push(format!("rule {} on {} is {:.2}", p.rule, p.bg, contrast(&p.rule, &p.bg)));
    }
    asserting(&format!("{theme} {tone}")).that(&failing.join("; ")).is_empty();
}

/// On pro's accent slide the title rule and an accent callout band share the palette's accent: the band
/// still counts as drawn by the widget, since `drawn` subtracts the chrome by count, not by color.
#[test]
fn a_mark_in_the_chrome_accent_still_counts() {
    let p = tone_palette("pro", "accent", None);
    let params = json!({ "tone": "accent", "icon": "none", "text": [{ "runs": [{ "t": "Note" }] }] });
    let without = painted_titled("pro", "accent", Some("Titre"), None);
    let with = painted_titled("pro", "accent", Some("Titre"), Some((base::CALLOUT, &params)));
    let rule = tag_fills(&without, "path").into_iter().next();
    asserting("title rule").that(&rule).is_equal_to(Some(p.accent.clone()));
    let band = tag_fills(&with, "path").get(1).cloned();
    asserting("band").that(&band).is_equal_to(Some(p.accent.clone()));
    let count = |svg: &str| counts(svg, "fill").get(&p.accent).copied().unwrap_or(0);
    asserting("accent fills").that(&count(&with)).is_greater_than_or_equal_to(count(&without) + 1);
}
