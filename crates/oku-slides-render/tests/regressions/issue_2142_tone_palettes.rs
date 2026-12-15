//! An Essentiel slide painted `dark` or `accent` drew its kicker, title rule and widget marks in the
//! colors of a light page, so on some themes they vanished (neutre's kicker at 2.76:1 on a dark
//! page, pro's title rule at 1:1 on an accent page). Each tone is now a six-color palette (`bg`,
//! `ink`, `muted`, `accent`, `on-accent`, `rule`) declared by Essentiel and overridable per theme;
//! the chrome draws from it and every built-in theme meets the contrast targets on both tones. A
//! light slide keeps every color it draws, except pro's bar fill, which now reads on its track
//! (`component.base.bar.fill`). On a painted slide the surface panels of the widgets (flow, process,
//! before/after, chart, callout) are edged in the page's ink, and the marks drawn on the page itself
//! (process chevrons, the before/after arrow) take it.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::issue_2043_new_widgets_on_painted_slides::{drawn, flow};
use crate::common::{
    Palette, component_color, contrast, deck_with_data, renderer, theme_color, theme_pins, theme_tokens, tone_palette,
};

/// Text on what it sits on.
const TEXT: f64 = 4.5;
/// A mark that carries meaning (a rule) on what it sits on.
const MARK: f64 = 3.0;

/// The SVG of every page of a deck of `slides` on `theme`, the deck's own `tokens` merged in.
fn render(theme: &str, slides: &Value, tokens: Option<&Value>) -> Vec<String> {
    let mut deck = json!({ "theme": theme, "themes": theme_pins(theme),
        "params": { "title": "Deck", "author": "Ann", "organization": "Org" }, "slides": slides });
    if let Some(tokens) = tokens {
        deck["tokens"] = tokens.clone();
    }
    let deck = deck_with_data(deck);
    let mut r = renderer();
    r.set_theme(Some(theme_tokens(Some(theme)))).unwrap_or_else(|e| panic!("{e}"));
    let doc = r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    (0..doc.page_count()).map(|i| doc.svg(i).unwrap_or_else(|e| panic!("{e}")).to_lowercase()).collect()
}

/// The colored marks of `svg` in drawing order, each `<tag> <attr> #rrggbb` (a glyph is a `use`, a shape a
/// `path`), consecutive equal marks merged: one entry per run of text or shape in one color.
fn marks(svg: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in svg.split('<').skip(1) {
        let name = tag.split([' ', '>', '/']).next().unwrap_or("");
        for attr in ["fill", "stroke"] {
            let key = format!(" {attr}=\"#");
            if let Some(i) = tag.find(&key)
                && let Some(hex) = tag.get(i + key.len()..i + key.len() + 6)
            {
                let mark = format!("{name} {attr} #{hex}");
                if out.last() != Some(&mark) {
                    out.push(mark);
                }
            }
        }
    }
    out
}

/// A painted content slide with a title, a kicker and the deck's header and footer, and no block.
fn titled(tone: &str) -> Value {
    json!([{ "id": "s", "kind": essentiel::CONTENT,
        "params": { "tone": tone, "title": "Titre", "kicker": "Surtitre", "blocks": [] } }])
}

/// The marks a titled slide (`titled`) of `theme` draws with the palette `p`, as `marks` lists them: page,
/// kicker, title rule (pro, editorial and nocturne), title, then header and footer (editorial rules them).
fn chrome_marks(theme: &str, p: &Palette) -> Vec<String> {
    let mut want = vec![format!("path fill {}", p.bg), format!("use fill {}", p.accent)];
    if matches!(theme, "pro" | "editorial" | "nocturne") {
        want.push(format!("path fill {}", p.accent));
    }
    want.push(format!("use fill {}", p.ink));
    want.push(format!("use fill {}", p.muted));
    if theme == "editorial" {
        want.push(format!("path stroke {}", p.muted));
        want.push(format!("use fill {}", p.muted));
    }
    // `marks` merges consecutive equal marks: a palette whose keys share a color draws fewer runs.
    want.dedup();
    want
}

/// Each `(name, fg, bg, min)` pair whose contrast is below `min`, described.
fn failing_pairs(pairs: &[(&str, &String, &String, f64)]) -> Vec<String> {
    pairs
        .iter()
        .filter(|(_, a, b, min)| contrast(a, b) < *min)
        .map(|(name, a, b, min)| format!("{name}: {a} on {b} is {:.2}, below {min}", contrast(a, b)))
        .collect()
}

#[test]
fn contrast_of_black_on_white_is_21() {
    assert_that!(contrast("#000000", "#ffffff")).is_close_to(21.0, 1e-9);
    assert_that!(contrast("#ffffff", "#000000")).is_close_to(21.0, 1e-9);
}

#[rstest]
fn tone_palette_meets_the_targets(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let p = tone_palette(theme, tone, None);
    let pairs = [
        ("ink on bg", &p.ink, &p.bg, TEXT),
        ("muted on bg", &p.muted, &p.bg, TEXT),
        ("accent on bg", &p.accent, &p.bg, TEXT),
        ("on-accent on accent", &p.on_accent, &p.accent, TEXT),
        ("rule on bg", &p.rule, &p.bg, MARK),
    ];
    asserting(&format!("{theme} {tone}")).that(&failing_pairs(&pairs)).is_empty();
}

#[rstest]
fn panel_pairs_meet_the_targets(#[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str) {
    let (ink, surface) = (theme_color(Some(theme), "ink"), theme_color(Some(theme), "surface"));
    asserting(&format!("{theme} panels")).that(&failing_pairs(&[("ink on surface", &ink, &surface, TEXT)])).is_empty();
}

#[rstest]
fn rendered_chrome_matches_the_palette(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let svg = render(theme, &titled(tone), None).remove(0);
    let want = chrome_marks(theme, &tone_palette(theme, tone, None));
    asserting(&format!("{theme} {tone}")).that(&marks(&svg)).is_equal_to(want);
}

#[rstest]
fn deck_token_override_flows_into_the_palette(#[values("dark", "accent")] tone: &str) {
    let tokens = json!({ "color": { "accent": "#7a1f5c", "ink": "#202a44" } });
    let deck = json!({ "tokens": tokens });
    let decked = tone_palette("neutre", tone, Some(&deck));
    asserting(&format!("{tone}: the deck changes the palette"))
        .that(&decked)
        .is_not_equal_to(tone_palette("neutre", tone, None));
    let svg = render("neutre", &titled(tone), Some(&tokens)).remove(0);
    asserting(&format!("neutre {tone} with deck tokens"))
        .that(&marks(&svg))
        .is_equal_to(chrome_marks("neutre", &decked));
}

#[rstest]
fn painted_slide_without_title_renders(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let body = json!([{ "runs": [{ "t": "Un" }], "list": "bullet" }, { "runs": [{ "t": "Deux" }], "list": "bullet" }]);
    let slides = json!([{ "id": "s", "kind": essentiel::CONTENT, "params": { "tone": tone,
        "blocks": [{ "id": "w", "kind": base::TEXT, "params": { "body": body } }] } }]);
    let p = tone_palette(theme, tone, None);
    let got = marks(&render(theme, &slides, None).remove(0));
    asserting(&format!("{theme} {tone}: page")).that(&got.first()).is_equal_to(Some(&format!("path fill {}", p.bg)));
    asserting(&format!("{theme} {tone}: list text")).that(&got).contains(format!("use fill {}", p.ink));
}

#[rstest]
fn painted_chapter_uses_the_palette(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let slides = json!([{ "id": "c", "kind": essentiel::CHAPTER, "params": { "tone": tone, "title": "Chapitre" } }]);
    let p = tone_palette(theme, tone, None);
    let mut want = vec![format!("path fill {}", p.bg), format!("use fill {}", p.accent), format!("use fill {}", p.ink)];
    want.dedup();
    asserting(&format!("{theme} {tone}")).that(&marks(&render(theme, &slides, None).remove(0))).is_equal_to(want);
}

#[rstest]
fn bar_fill_reads_on_its_track(#[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str) {
    // The fill the theme's `component.base.bar.fill` resolves to: the render must draw it on the track.
    let (fill, track) = (component_color(theme, "base", &["bar", "fill"]), theme_color(Some(theme), "surface"));
    let mut failing: Vec<String> = Vec::new();
    if contrast(&fill, &track) < MARK {
        failing.push(format!("{fill} on {track} is {:.2}, below {MARK}", contrast(&fill, &track)));
    }
    // Progress at 30 % and full: the fill sits on the track in both.
    for value in [3, 10] {
        let bar =
            json!({ "mode": "progress", "target": 10, "segments": [{ "id": "a", "label": "A", "value": value }] });
        let slides = json!([{ "id": "s", "kind": essentiel::CONTENT,
            "params": { "blocks": [{ "id": "w", "kind": base::BAR, "params": bar }] } }]);
        let got = marks(&render(theme, &slides, None).remove(0));
        let pair = [format!("path fill {track}"), format!("path fill {fill}")];
        if !got.windows(2).any(|w| w == pair) {
            failing.push(format!("value {value}: no {fill} fill on the {track} track in {got:?}"));
        }
    }
    asserting(theme).that(&failing.join("; ")).is_empty();
}

#[rstest]
fn light_slide_colours_are_unchanged(#[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str) {
    let rich = |t: &str| json!([{ "runs": [{ "t": t }] }]);
    let widgets = [
        (base::CALLOUT, json!({ "tone": "accent", "icon": "info", "text": rich("Accent") })),
        (base::CALLOUT, json!({ "tone": "dark", "icon": "check", "text": rich("Dark") })),
        (base::CALLOUT, json!({ "tone": "soft", "icon": "star", "text": rich("Soft") })),
        (
            base::STAT,
            json!({ "figures": [{ "id": "a", "value": "92", "unit": "%", "label": "Clients",
            "delta": "+4 pts", "context": "Survey" }] }),
        ),
        (
            base::BAR,
            json!({ "mode": "progress", "target": 10, "unit": "k", "segments": [
            { "id": "a", "label": "A", "value": 3 }, { "id": "b", "label": "B", "value": 1 }] }),
        ),
        (
            base::COMPARE,
            json!({ "options": [{ "id": "o0", "name": "A", "recommended": true }, { "id": "o1", "name": "B" }],
            "criteria": [{ "id": "c0", "label": "Price",
                "cells": [{ "id": "x0", "value": "✓" }, { "id": "x1", "value": "✗" }] }] }),
        ),
        (base::DEVICE, json!({ "frame": "laptop", "caption": "App" })),
    ];
    let slides: Vec<Value> = widgets
        .iter()
        .enumerate()
        .map(|(i, (kind, params))| {
            json!({ "id": format!("s{i}"), "kind": essentiel::CONTENT, "params": { "title": "Titre",
                "kicker": "Surtitre", "blocks": [{ "id": format!("w{i}"), "kind": kind, "params": params }] } })
        })
        .collect();
    let pages: Vec<String> = render(theme, &Value::from(slides), None)
        .iter()
        .enumerate()
        .flat_map(|(i, svg)| std::iter::once(format!("page {i}")).chain(marks(svg)))
        .collect();
    insta::assert_snapshot!(format!("light_{theme}"), pages.join("\n"));
}

#[rstest]
fn surface_panels_are_edged_in_the_page_ink(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
    #[values("flow", "process", "before-after", "chart", "callout-accent", "callout-dark")] widget: &str,
) {
    let rich = |t: &str| json!([{ "runs": [{ "t": t }] }]);
    let (kind, params) = match widget {
        "flow" => (base::FLOW, flow()),
        "process" => (base::PROCESS, json!({ "steps": [{ "id": "a", "title": "A", "detail": "d" }] })),
        "before-after" => (
            base::BEFORE_AFTER,
            json!({ "before-label": "B", "before": rich("x"), "after-label": "A", "after": rich("y") }),
        ),
        "chart" => (base::CHART, json!({ "option": { "series": [] } })),
        "callout-accent" => (base::CALLOUT, json!({ "tone": "accent", "text": rich("Note") })),
        _ => (base::CALLOUT, json!({ "tone": "dark", "text": rich("Note") })),
    };
    let ink = tone_palette(theme, tone, None).ink;
    asserting(&format!("{theme} {tone} {widget}")).that(&drawn(theme, tone, (kind, &params), "stroke")).contains(ink);
}

#[rstest]
fn the_before_after_arrow_takes_the_page_ink(
    #[values("neutre", "papier", "pro", "editorial", "nocturne")] theme: &str,
    #[values("dark", "accent")] tone: &str,
) {
    let rich = |t: &str| json!([{ "runs": [{ "t": t }] }]);
    let params = json!({ "before-label": "B", "before": rich("x"), "after-label": "A", "after": rich("y") });
    let ink = tone_palette(theme, tone, None).ink;
    assert_that!(drawn(theme, tone, (base::BEFORE_AFTER, &params), "fill")).contains(ink);
}

/// The chevron between two steps of a process takes the page ink. Dark slides of pro, whose page ink no
/// other fill of the widget shares (a step's circle and number take the accent and on-accent): a single step,
/// without chevron, draws none, so the ink found with two steps is the chevron's.
#[test]
fn process_chevrons_take_the_page_ink() {
    let ink = tone_palette("pro", "dark", None).ink;
    let one = json!({ "steps": [{ "id": "a", "title": "A", "detail": "d" }] });
    let two =
        json!({ "steps": [{ "id": "a", "title": "A", "detail": "d" }, { "id": "b", "title": "B", "detail": "d" }] });
    assert_that!(drawn("pro", "dark", (base::PROCESS, &one), "fill").contains(&ink)).is_false();
    assert_that!(drawn("pro", "dark", (base::PROCESS, &two), "fill")).contains(ink);
}
