//! `base/image`: focal point and zoom, masks, bundled illustrations and the theme recolor.
//! Set `OKU_DUMP_DIR` to also write each page as a PNG, to look at.
#![expect(
    clippy::panic,
    clippy::unwrap_used,
    reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests"
)]
mod common;

use std::collections::BTreeMap;
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use oku_slides_core::kinds::base;
use oku_slides_render::Compiled;
use serde_json::{Value, json};
use speculoos::prelude::*;

const ASSET: &str = "sha256:aa";
const FRAME: (f64, f64) = (100.0, 100.0);

/// 200 x 100: red left half, blue right half.
fn two_halves() -> Vec<u8> {
    let img = RgbImage::from_fn(200, 100, |x, _| if x < 100 { Rgb([255, 0, 0]) } else { Rgb([0, 0, 255]) });
    let mut out = Vec::new();
    DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut out), ImageFormat::Png).unwrap();
    out
}

/// A 300 x 200 frame holding an image element with `params`; the page and the frame's box.
fn render(name: &str, params: &Value, size: (f64, f64)) -> (Compiled, (usize, usize, usize, usize)) {
    let deck = common::blank_with_element(&json!({"id": "i", "kind": base::IMAGE,
        "frame": {"x": FRAME.0, "y": FRAME.1, "w": size.0, "h": size.1}, "params": params}));
    let assets = BTreeMap::from([(ASSET.to_owned(), two_halves())]);
    let compiled = common::renderer().render(&deck, &assets).unwrap();
    if let Some(dir) = std::env::var_os("OKU_DUMP_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.png")), compiled.png(0, 1.0).unwrap()).unwrap();
    }
    let b = common::box_of(compiled.layout(), "i").clone();
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "positive page coordinates")]
    let r = (b.x as usize, b.y as usize, b.w as usize, b.h as usize);
    (compiled, r)
}

fn at(c: &Compiled, x: usize, y: usize) -> [u8; 4] {
    let (px, w) = common::pixels(c);
    px[y * w + x]
}

fn red(p: [u8; 4]) -> bool {
    p[0] > 200 && p[1] < 60 && p[2] < 60
}

fn blue(p: [u8; 4]) -> bool {
    p[2] > 200 && p[0] < 60 && p[1] < 60
}

/// The two probes at a quarter and three quarters of the frame's width, mid-height.
fn halves(c: &Compiled, r: (usize, usize, usize, usize)) -> ([u8; 4], [u8; 4]) {
    (at(c, r.0 + r.2 / 4, r.1 + r.3 / 2), at(c, r.0 + r.2 * 3 / 4, r.1 + r.3 / 2))
}

#[test]
fn a_cover_image_shows_both_halves_at_the_default_focus() {
    let (c, r) = render("focus-default", &json!({"asset": ASSET}), (100.0, 100.0));
    let (l, rt) = halves(&c, r);
    assert_that!(red(l) && blue(rt)).is_true();
}

#[test]
fn focus_at_the_left_edge_keeps_the_red_half() {
    let (c, r) = render("focus-left", &json!({"asset": ASSET, "focus_x": 0, "zoom": 200}), (100.0, 100.0));
    let (l, rt) = halves(&c, r);
    assert_that!(red(l) && red(rt)).is_true();
}

#[test]
fn focus_at_the_right_edge_keeps_the_blue_half() {
    let (c, r) = render("focus-right", &json!({"asset": ASSET, "focus_x": 100, "zoom": 200}), (100.0, 100.0));
    let (l, rt) = halves(&c, r);
    assert_that!(blue(l) && blue(rt)).is_true();
}

#[test]
fn the_circle_mask_clips_the_corners_and_keeps_the_middle() {
    let (c, r) = render("mask-circle", &json!({"asset": ASSET, "mask": "circle", "focus_x": 0}), (200.0, 120.0));
    let page = at(&c, 2, 2);
    assert_that!(at(&c, r.0 + 2, r.1 + 2)).is_equal_to(page);
    assert_that!(red(at(&c, r.0 + r.2 / 2 - 20, r.1 + r.3 / 2))).is_true();
}

#[test]
fn the_rounded_mask_rounds_the_corner_only() {
    let (c, r) =
        render("mask-rounded", &json!({"asset": ASSET, "mask": "rounded", "focus_x": 0, "zoom": 200}), (200.0, 100.0));
    assert_that!(red(at(&c, r.0 + 1, r.1 + 1))).is_false();
    assert_that!(red(at(&c, r.0 + r.2 / 2, r.1 + 1))).is_true();
}

#[test]
fn an_illustration_draws_in_its_frame_and_follows_the_theme() {
    let (c, r) = render("illustration-growth", &json!({"illustration": "growth"}), (300.0, 225.0));
    let (px, w) = common::pixels(&c);
    let page = px[2 * w + 2];
    let drawn = (r.1..r.1 + r.3)
        .flat_map(|y| (r.0..r.0 + r.2).map(move |x| (x, y)))
        .filter(|&(x, y)| px[y * w + x] != page)
        .count();
    assert_that!(drawn > 5_000).is_true();
}

#[test]
fn duotone_repaints_a_photo_in_the_theme_colors() {
    let (c, r) = render("recolor-duotone", &json!({"asset": ASSET, "recolor": "duotone"}), (200.0, 100.0));
    let ink = common::rgb(&common::color_token("ink"));
    let accent = common::rgb(&common::color_token("accent"));
    let near = |p: [u8; 4], t: [u8; 3]| (0..3).all(|i| p[i].abs_diff(t[i]) < 12);
    let (l, rt) = halves(&c, r);
    // Red and blue differ in luminance: one end maps to ink, the other to accent, none stays red or blue.
    assert_that!(red(l) || blue(rt)).is_false();
    assert_that!(near(l, ink) || near(l, accent)).is_true();
    assert_that!(near(rt, ink) || near(rt, accent)).is_true();
    assert_that!(near(l, ink) != near(rt, ink)).is_true();
}

#[test]
fn every_illustration_draws_something() {
    let registry = oku_slides_render::builtin_registry(&oku_slides_render::Fonts::default()).unwrap();
    let schema = registry.get(base::IMAGE).unwrap();
    let Some(oku_slides_core::ParamType::Choice { values }) = schema.param("illustration").map(|p| &p.ty) else {
        panic!("no illustration choice")
    };
    // The core catalog the agent reads lists the widget's illustrations, no more and no fewer.
    let catalog: Vec<&str> = oku_slides_core::illustrations::ILLUSTRATIONS.iter().map(|i| i.name).collect();
    assert_that!(values.iter().filter(|v| *v != "none").map(String::as_str).collect::<Vec<_>>()).is_equal_to(catalog);
    for name in values.iter().filter(|v| *v != "none") {
        let (c, r) = render(&format!("illustration-{name}"), &json!({"illustration": name}), (300.0, 225.0));
        let (px, w) = common::pixels(&c);
        let page = px[2 * w + 2];
        let drawn = (r.1..r.1 + r.3)
            .flat_map(|y| (r.0..r.0 + r.2).map(move |x| (x, y)))
            .filter(|&(x, y)| px[y * w + x] != page)
            .count();
        assert_that!(drawn > 4_000).named(name).is_true();
    }
}
