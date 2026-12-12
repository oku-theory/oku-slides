//! The add grid showed `base/device` as a blank frame: its example has no asset, and an empty
//! asset left the screen a plain surface. An empty screen now draws a muted image pictogram,
//! a third of the screen's shorter side, centered; the layout stays the one with an asset.

use std::collections::BTreeMap;

use oku_slides_core::DECK_VERSION;
use oku_slides_core::kinds::{base, essentiel};
use oku_slides_render::Compiled;
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, color_token, deck_with_data, is_red, pixels, renderer, rgb};

const ASSET: &str = "sha256:2152";

/// A red square that fills the screen with the default `cover`.
const RED_SQUARE: &[u8] =
    br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100" fill="#ff0000"/></svg>"##;

fn compile(params: &Value) -> Compiled {
    let deck = deck_with_data(json!({
        "version": DECK_VERSION, "params": { "title": "T" },
        "slides": [{ "id": "s", "kind": essentiel::CONTENT,
            "params": { "blocks": [{ "id": "w", "kind": base::DEVICE, "params": params }] } }]
    }));
    let assets = BTreeMap::from([(ASSET.to_owned(), RED_SQUARE.to_vec())]);
    renderer().render(&deck, &assets).unwrap_or_else(|e| panic!("{e}"))
}

/// The pixels of page 1 inside (x0, y0, x1, y1), in pt.
fn region(c: &Compiled, (x0, y0, x1, y1): (usize, usize, usize, usize)) -> Vec<[u8; 4]> {
    let (px, width) = pixels(c);
    let px = &px;
    (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| px[y * width + x])).collect()
}

/// The red screen's bounding box with an asset, in pt.
fn screen(c: &Compiled) -> (usize, usize, usize, usize) {
    let (px, width) = pixels(c);
    let red: Vec<(usize, usize)> =
        px.iter().enumerate().filter(|(_, p)| is_red(**p)).map(|(i, _)| (i % width, i / width)).collect();
    assert_that!(red.is_empty()).is_false();
    red.iter()
        .fold((usize::MAX, usize::MAX, 0, 0), |(x0, y0, x1, y1), &(x, y)| (x0.min(x), y0.min(y), x1.max(x), y1.max(y)))
}

fn near(p: [u8; 4], c: [u8; 3]) -> bool {
    (0..3).all(|i| p[i].abs_diff(c[i]) <= 12)
}

#[rstest]
#[case::phone("phone")]
#[case::laptop("laptop")]
#[case::browser("browser")]
fn empty_device_screen_draws_a_muted_image_pictogram_in_its_middle(#[case] frame: &str) {
    let full = compile(&json!({ "frame": frame, "asset": ASSET }));
    let (x0, y0, x1, y1) = screen(&full);
    let empty = compile(&json!({ "frame": frame }));
    let muted = rgb(&color_token("ink-muted"));
    // The pictogram spans a third of the shorter side, centered.
    let (w, h) = (x1 - x0, y1 - y0);
    let s = w.min(h) / 3;
    let (cx, cy) = (x0 + w / 2, y0 + h / 2);
    let middle = region(&empty, (cx - s / 2, cy - s / 2, cx + s / 2, cy + s / 2));
    let inked = middle.iter().filter(|p| near(**p, muted)).count();
    asserting(frame).that(&inked).is_greater_than(s);
    // Away from the pictogram, the screen's corner quarters stay plain.
    let (qw, qh) = (w / 4, h / 4);
    for corner in [(x0 + 2, y0 + 2), (x1 - qw, y0 + 2), (x0 + 2, y1 - qh), (x1 - qw, y1 - qh)] {
        let quarter = region(&empty, (corner.0, corner.1, corner.0 + qw - 2, corner.1 + qh - 2));
        asserting(frame).that(&quarter.iter().any(|p| near(*p, muted))).is_false();
    }
    let (a, b) = (box_of(full.layout(), "w"), box_of(empty.layout(), "w"));
    asserting(frame).that(&((a.w - b.w).abs() < 0.5 && (a.h - b.h).abs() < 0.5)).is_true();
}
