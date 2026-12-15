use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use oku_slides_core::WidgetRegistry;
use serde_json::json;
use speculoos::prelude::*;
use typst::foundations::Bytes;

use super::{Colors, TINT_FIELD, Tints, key, recolor, rgb};
use crate::world::file_id;

const COLORS: Colors = Colors { ink: [10, 20, 30], accent: [200, 40, 40], accent_soft: [250, 220, 220] };

fn png_of(img: RgbImage) -> Bytes {
    let mut out = Vec::new();
    DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut out), ImageFormat::Png).unwrap();
    Bytes::new(out)
}

/// A horizontal ramp from black to white.
fn ramp() -> Bytes {
    png_of(RgbImage::from_fn(64, 8, |x, _| {
        let v = u8::try_from(x * 255 / 63).unwrap();
        Rgb([v, v, v])
    }))
}

fn decode(png: &[u8]) -> RgbImage {
    image::load_from_memory(png).unwrap().to_rgb8()
}

fn registry() -> WidgetRegistry {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/widgets/builtin-registry.json");
    WidgetRegistry::from_probe(serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()).unwrap()
}

fn deck(recolor: &str, asset: &str) -> serde_json::Value {
    json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "img", "kind": "base/image", "params": { "asset": asset, "recolor": recolor } }] } }] })
}

fn field(deck: &serde_json::Value) -> Option<String> {
    deck["slides"][0]["params"]["blocks"][0][TINT_FIELD].as_str().map(str::to_owned)
}

#[test]
fn duotone_maps_black_to_ink_and_white_to_accent() {
    let out = decode(&recolor(&ramp(), "duotone", COLORS).unwrap());
    assert_that!(out.get_pixel(0, 0).0).is_equal_to(COLORS.ink);
    assert_that!(out.get_pixel(63, 0).0).is_equal_to(COLORS.accent);
}

#[test]
fn soft_maps_the_tones_from_accent_to_accent_soft() {
    let out = decode(&recolor(&ramp(), "soft", COLORS).unwrap());
    assert_that!(out.get_pixel(0, 0).0).is_equal_to(COLORS.accent);
    assert_that!(out.get_pixel(63, 0).0).is_equal_to(COLORS.accent_soft);
}

#[test]
fn duotone_stretches_a_flat_low_contrast_image() {
    let dull = png_of(RgbImage::from_fn(64, 8, |x, _| Rgb([100 + u8::try_from(x / 8).unwrap(); 3])));
    let out = decode(&recolor(&dull, "duotone", COLORS).unwrap());
    assert_that!(out.get_pixel(0, 0).0).is_equal_to(COLORS.ink);
    assert_that!(out.get_pixel(63, 0).0).is_equal_to(COLORS.accent);
}

#[test]
fn a_large_image_is_scaled_down_to_the_bound() {
    let big = png_of(RgbImage::new(3000, 40));
    let out = decode(&recolor(&big, "duotone", COLORS).unwrap());
    assert_that!(out.dimensions()).is_equal_to((2400, 32));
}

#[test]
fn bytes_that_are_not_an_image_are_refused() {
    assert_that!(
        recolor(&Bytes::new(b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec()), "duotone", COLORS).is_err()
    )
    .is_true();
}

#[test]
fn an_unknown_mode_is_refused() {
    assert_that!(recolor(&ramp(), "sepia", COLORS).is_err()).is_true();
}

#[test]
fn the_key_follows_the_asset_the_mode_and_the_colors() {
    let base = key("ab", "duotone", COLORS);
    assert_that!(key("ab", "duotone", COLORS)).is_equal_to(base.clone());
    assert_that!(key("cd", "duotone", COLORS)).is_not_equal_to(base.clone());
    assert_that!(key("ab", "soft", COLORS)).is_not_equal_to(base.clone());
    assert_that!(key("ab", "duotone", Colors { accent: [1, 2, 3], ..COLORS })).is_not_equal_to(base);
}

#[test]
fn colors_come_from_resolved_tokens() {
    let tokens =
        json!({ "color": { "ink": "#0a141e", "accent": "brand", "brand": "#c82828", "accent-soft": "#fadcdc" } });
    assert_that!(Colors::of_tokens(&tokens)).is_equal_to(Some(COLORS));
    assert_that!(Colors::of_tokens(&json!({ "color": { "ink": "#000" } }))).is_none();
    assert_that!(rgb("#fff")).is_equal_to(Some([255, 255, 255]));
    assert_that!(rgb("red")).is_none();
}

#[test]
fn an_element_asking_for_a_recolor_gets_its_copy() {
    let mut tints = Tints::default();
    tints.set_colors(Some(COLORS));
    let bytes = ramp();
    let mut d = deck("duotone", "sha256:ab");
    tints.attach(&mut d, &registry(), |hex| (hex == "ab").then_some(&bytes)).unwrap();
    let key = field(&d).expect("tint field");
    assert_that!(tints.file(file_id(&format!("/tints/{key}.png")).unwrap()).is_some()).is_true();
}

#[test]
fn no_recolor_no_copy_and_a_stale_field_goes() {
    let mut tints = Tints::default();
    tints.set_colors(Some(COLORS));
    let bytes = ramp();
    let mut d = deck("none", "sha256:ab");
    d["slides"][0]["params"]["blocks"][0][TINT_FIELD] = json!("stale");
    tints.attach(&mut d, &registry(), |_| Some(&bytes)).unwrap();
    assert_that!(field(&d)).is_none();
}

#[test]
fn an_undecodable_asset_is_left_as_it_is() {
    let mut tints = Tints::default();
    tints.set_colors(Some(COLORS));
    let bytes = Bytes::new(b"not an image".to_vec());
    let mut d = deck("duotone", "sha256:ab");
    tints.attach(&mut d, &registry(), |_| Some(&bytes)).unwrap();
    assert_that!(field(&d)).is_none();
}

#[test]
fn a_copy_nobody_asks_for_any_more_is_dropped() {
    let mut tints = Tints::default();
    tints.set_colors(Some(COLORS));
    let bytes = ramp();
    let mut d = deck("duotone", "sha256:ab");
    tints.attach(&mut d, &registry(), |_| Some(&bytes)).unwrap();
    let key = field(&d).unwrap();
    let mut d = deck("none", "sha256:ab");
    tints.attach(&mut d, &registry(), |_| Some(&bytes)).unwrap();
    assert_that!(tints.file(file_id(&format!("/tints/{key}.png")).unwrap()).is_none()).is_true();
}

#[test]
fn a_failed_copy_is_remembered_and_forgotten_with_its_element() {
    let mut tints = Tints::default();
    tints.set_colors(Some(COLORS));
    let bytes = Bytes::new(b"not an image".to_vec());
    let mut d = deck("duotone", "sha256:ab");
    tints.attach(&mut d, &registry(), |_| Some(&bytes)).unwrap();
    assert_that!(tints.failed.len()).is_equal_to(1);
    let mut d = deck("none", "sha256:ab");
    tints.attach(&mut d, &registry(), |_| Some(&bytes)).unwrap();
    assert_that!(tints.failed.is_empty()).is_true();
}

/// A JPEG of a 2x1 image carrying the EXIF orientation 6 (rotate 90 degrees clockwise).
fn rotated_jpeg() -> Bytes {
    let mut jpeg = Vec::new();
    let img = RgbImage::from_fn(2, 1, |x, _| if x == 0 { Rgb([0, 0, 0]) } else { Rgb([255, 255, 255]) });
    DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg).unwrap();
    let exif: Vec<u8> = [
        b"Exif\0\0".as_slice(),
        &[b'M', b'M', 0, 42, 0, 0, 0, 8],
        &[0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0],
    ]
    .concat();
    let len = u16::try_from(exif.len() + 2).unwrap().to_be_bytes();
    let mut out = jpeg[..2].to_vec();
    out.extend([0xFF, 0xE1, len[0], len[1]]);
    out.extend(exif);
    out.extend(&jpeg[2..]);
    Bytes::new(out)
}

#[test]
fn a_jpeg_is_turned_upright_by_its_exif_orientation() {
    let png = recolor(&rotated_jpeg(), "duotone", COLORS).unwrap();
    let out = decode(&png);
    assert_that!((out.width(), out.height())).is_equal_to((1, 2));
}

#[test]
fn a_decode_failing_after_the_header_is_reported_for_its_element_at_each_attach() {
    let full = ramp();
    let bytes = Bytes::new(full.as_slice()[..full.len() * 2 / 3].to_vec());
    let mut tints = Tints::default();
    tints.set_colors(Some(COLORS));
    for _ in 0..2 {
        let mut d = deck("duotone", "sha256:ab");
        tints.attach(&mut d, &registry(), |_| Some(&bytes)).unwrap();
        assert_that!(field(&d)).is_none();
        let causes: Vec<_> = tints.diagnostics().into_iter().filter_map(|d| d.cause).collect();
        assert_that!(causes.len()).is_equal_to(1);
        assert_that!(causes[0].element().is_empty()).is_false();
    }
}
