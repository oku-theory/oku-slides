//! The judge asked for a product screenshot shown in context and got a bare image: `base/device`
//! draws a phone, laptop or browser frame with shapes from the theme tokens around an asset.
//! The screen keeps the device's aspect ratio (phone 9:19.5, laptop and browser 16:10), the
//! browser has a top bar with three dots and the laptop a base. The image is loaded by the host
//! exactly as `base/image` loads it, so a missing asset file draws the host's missing-image frame
//! in the screen and is reported by the deck validation, as for `base/image`. An empty asset
//! draws a muted pictogram (t-2152) and keeps the layout; the caption field stays editable when empty.

use std::collections::{BTreeMap, HashSet};

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::{DECK_VERSION, Deck, Grow, ParamType, validate};
use oku_slides_render::{Compiled, ElementBox, Fonts, builtin_registry};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, deck_with_data, is_red, pixels, renderer, theme_pins, theme_tokens};

/// The asset id the tests give the device.
const ASSET: &str = "sha256:2051";

/// A red square: with `cover` it fills the screen, with `contain` it stays square.
const RED_SQUARE: &[u8] =
    br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100" fill="#ff0000"/></svg>"##;

/// A content slide `s` whose only block is the widget `kind` `w` with `params`.
fn deck_of(kind: &str, params: &Value) -> Deck {
    deck_with_data(json!({
        "version": DECK_VERSION, "params": { "title": "T" },
        "slides": [{ "id": "s", "kind": essentiel::CONTENT,
            "params": { "blocks": [{ "id": "w", "kind": kind, "params": params }] } }]
    }))
}

/// The slide with the device `w` and `params`, compiled with the red square as [`ASSET`] when
/// `with_file`, else with no asset file at all.
fn compile_kind(kind: &str, params: &Value, with_file: bool) -> Compiled {
    let assets = if with_file { BTreeMap::from([(ASSET.to_owned(), RED_SQUARE.to_vec())]) } else { BTreeMap::new() };
    renderer().render(&deck_of(kind, params), &assets).unwrap_or_else(|e| panic!("{e}"))
}

fn compile(params: &Value) -> Compiled {
    compile_kind(base::DEVICE, params, true)
}

/// Page 1's pixels and a reader of the pixel at (x, y), in pt.
struct Page {
    px: Vec<[u8; 4]>,
    width: usize,
}

impl Page {
    fn of(c: &Compiled) -> Self {
        let (px, width) = pixels(c);
        Self { px, width }
    }

    fn at(&self, x: f64, y: f64) -> [u8; 4] {
        let at = |v: f64| oku_slides_core::num::trunc_usize(v.round());
        self.px[at(y) * self.width + at(x)]
    }

    fn bg(&self) -> [u8; 4] {
        self.px[0]
    }
}

/// The red screen's bounding box inside the element box `b`: (x0, y0, x1, y1), in pt.
fn red_box(page: &Page, b: &ElementBox) -> Option<(f64, f64, f64, f64)> {
    let mut found: Option<(f64, f64, f64, f64)> = None;
    let (mut y, bottom, right) = (b.y.ceil(), b.y + b.h, b.x + b.w);
    while y < bottom {
        let mut x = b.x.ceil();
        while x < right {
            if is_red(page.at(x, y)) {
                found =
                    Some(found.map_or((x, y, x, y), |(x0, y0, x1, y1)| (x0.min(x), y0.min(y), x1.max(x), y1.max(y))));
            }
            x += 1.0;
        }
        y += 1.0;
    }
    found
}

/// The device's screen box with a covering red image, for `frame` (none: the default).
fn screen(frame: Option<&str>) -> (Compiled, (f64, f64, f64, f64)) {
    let mut params = json!({ "asset": ASSET });
    if let Some(f) = frame {
        params["frame"] = json!(f);
    }
    let c = compile(&params);
    let found = red_box(&Page::of(&c), box_of(c.layout(), "w"));
    (c, found.unwrap_or_else(|| panic!("no screen drawn for {frame:?}")))
}

/// Height over width of a box.
fn ratio((x0, y0, x1, y1): (f64, f64, f64, f64)) -> f64 {
    (y1 - y0 + 1.0) / (x1 - x0 + 1.0)
}

/// From the point (x, y), how many pt to walk by `step` before reaching the page background.
fn walk_to_bg(page: &Page, (mut x, mut y): (f64, f64), step: (f64, f64)) -> f64 {
    let mut n = 0.0;
    while page.at(x, y) != page.bg() {
        x += step.0;
        y += step.1;
        n += 1.0;
    }
    n
}

#[rstest]
#[case::phone(None, 19.5 / 9.0)]
#[case::laptop(Some("laptop"), 10.0 / 16.0)]
#[case::browser(Some("browser"), 10.0 / 16.0)]
fn the_screen_keeps_the_device_aspect_ratio(#[case] frame: Option<&str>, #[case] want: f64) {
    let (_, s) = screen(frame);
    assert_that!(s.2 - s.0).is_greater_than(50.0);
    assert_that!((ratio(s) - want).abs() / want).is_less_than(0.03);
}

#[rstest]
#[case::phone(None)]
#[case::laptop(Some("laptop"))]
#[case::browser(Some("browser"))]
fn the_frame_draws_an_ink_body_around_the_screen(#[case] frame: Option<&str>) {
    let (c, s) = screen(frame);
    let page = Page::of(&c);
    let mid = f64::midpoint(s.1, s.3);
    let side = page.at(s.0 - 2.0, mid);
    assert_that!(side).is_not_equal_to(page.bg());
    assert_that!(is_red(side)).is_false();
    // Every frame has a bezel on its left, right and bottom.
    assert_that!(walk_to_bg(&page, (s.0 - 1.0, mid), (-1.0, 0.0))).is_greater_than(4.0);
    assert_that!(walk_to_bg(&page, (s.2 + 1.0, mid), (1.0, 0.0))).is_greater_than(4.0);
    assert_that!(walk_to_bg(&page, (f64::midpoint(s.0, s.2), s.3 + 1.0), (0.0, 1.0))).is_greater_than(4.0);
}

#[test]
fn the_browser_has_a_top_bar_with_three_dots() {
    let (c, s) = screen(Some("browser"));
    let page = Page::of(&c);
    let x = f64::midpoint(s.0, s.2);
    let side = walk_to_bg(&page, (s.0 - 1.0, f64::midpoint(s.1, s.3)), (-1.0, 0.0));
    let top = walk_to_bg(&page, (x, s.1 - 1.0), (0.0, -1.0));
    // The bar above the screen is much taller than the side bezel.
    assert_that!(top).is_greater_than(2.0 * side);
    // Along the bar's middle, from the body's left edge, three dots break the body color.
    let y = s.1 - top / 2.0;
    let body = page.at(s.0 - side / 2.0, y);
    let (mut dots, mut inside, mut px) = (0, false, s.0 - side + 1.0);
    while px < x {
        let dot = page.at(px, y) != body;
        if dot && !inside {
            dots += 1;
        }
        inside = dot;
        px += 1.0;
    }
    assert_that!(dots).is_equal_to(3);
}

#[test]
fn the_phone_bezel_is_even_and_has_no_bar() {
    let (c, s) = screen(None);
    let page = Page::of(&c);
    let side = walk_to_bg(&page, (s.0 - 1.0, f64::midpoint(s.1, s.3)), (-1.0, 0.0));
    let top = walk_to_bg(&page, (f64::midpoint(s.0, s.2), s.1 - 1.0), (0.0, -1.0));
    assert_that!((top - side).abs()).is_less_than(2.0);
}

#[test]
fn the_laptop_base_is_wider_than_its_lid() {
    let (c, s) = screen(Some("laptop"));
    let page = Page::of(&c);
    let lid = walk_to_bg(&page, (s.0 - 1.0, f64::midpoint(s.1, s.3)), (-1.0, 0.0));
    // Under the lid's bezel the base sticks out on both sides.
    let below = s.3 + lid + 2.0;
    let left = walk_to_bg(&page, (f64::midpoint(s.0, s.2), below), (-1.0, 0.0));
    let right = walk_to_bg(&page, (f64::midpoint(s.0, s.2), below), (1.0, 0.0));
    let half_lid = (s.2 - s.0) / 2.0 + lid;
    assert_that!(left).is_greater_than(half_lid + 4.0);
    assert_that!(right).is_greater_than(half_lid + 4.0);
}

#[rstest]
#[case::phone(None)]
#[case::laptop(Some("laptop"))]
#[case::browser(Some("browser"))]
fn contain_keeps_the_image_proportions_inside_the_screen(#[case] frame: Option<&str>) {
    let (_, cover) = screen(frame);
    let mut params = json!({ "asset": ASSET, "fit": "contain" });
    if let Some(f) = frame {
        params["frame"] = json!(f);
    }
    let c = compile(&params);
    let red = red_box(&Page::of(&c), box_of(c.layout(), "w")).unwrap_or_else(|| panic!("no image"));
    // The square stays square, inside the screen the cover image fills.
    assert_that!((ratio(red) - 1.0).abs()).is_less_than(0.03);
    assert_that!(red.0).is_greater_than_or_equal_to(cover.0 - 1.0);
    assert_that!(red.2).is_less_than_or_equal_to(cover.2 + 1.0);
    assert_that!(red.1).is_greater_than_or_equal_to(cover.1 - 1.0);
    assert_that!(red.3).is_less_than_or_equal_to(cover.3 + 1.0);
}

#[test]
fn cover_is_the_default_fit() {
    let (_, default) = screen(None);
    let c = compile(&json!({ "asset": ASSET, "fit": "cover" }));
    let cover = red_box(&Page::of(&c), box_of(c.layout(), "w")).unwrap_or_else(|| panic!("no image"));
    assert_that!(cover).is_equal_to(default);
}

#[rstest]
#[case::phone(None)]
#[case::laptop(Some("laptop"))]
#[case::browser(Some("browser"))]
fn an_empty_asset_shows_the_empty_screen_and_keeps_the_layout(#[case] frame: Option<&str>) {
    let (full, s) = screen(frame);
    let params = frame.map_or_else(|| json!({}), |f| json!({ "frame": f }));
    let empty = compile(&params);
    let page = Page::of(&empty);
    let center = page.at(f64::midpoint(s.0, s.2), f64::midpoint(s.1, s.3));
    // The screen is drawn in the surface color, not the body's nor the page's.
    let body = page.at(s.0 - 2.0, f64::midpoint(s.1, s.3));
    assert_that!(is_red(center)).is_false();
    assert_that!(center).is_not_equal_to(page.bg());
    assert_that!(center).is_not_equal_to(body);
    let (a, b) = (box_of(full.layout(), "w"), box_of(empty.layout(), "w"));
    assert_that!((a.h - b.h).abs()).is_less_than(0.5);
    assert_that!((a.w - b.w).abs()).is_less_than(0.5);
    assert_that!(empty.layout().fields.iter().any(|f| f.owner == "w" && f.field == "caption")).is_true();
}

#[test]
fn a_missing_asset_file_draws_the_host_frame_as_base_image_does() {
    let (full, s) = screen(None);
    let missing = compile_kind(base::DEVICE, &json!({ "asset": ASSET }), false);
    let page = Page::of(&missing);
    let in_screen = page.at(f64::midpoint(s.0, s.2), s.1 + 10.0);
    // base/image with the same missing file draws the host's missing-image frame.
    let image = compile_kind(base::IMAGE, &json!({ "asset": ASSET }), false);
    let b = box_of(image.layout(), "w");
    let image_px = Page::of(&image).at(b.x + b.w / 2.0, b.y + 10.0);
    assert_that!(in_screen).is_equal_to(image_px);
    assert_that!(in_screen).is_not_equal_to(page.bg());
    // The layout stays the one with the file.
    assert_that!((box_of(missing.layout(), "w").h - box_of(full.layout(), "w").h).abs()).is_less_than(0.5);
}

#[test]
fn a_missing_asset_file_is_reported_by_the_validation_as_for_base_image() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let ids = |kind: &str| -> Vec<String> {
        validate(&deck_of(kind, &json!({ "asset": ASSET })), &registry, Some(&HashSet::new()))
            .into_iter()
            .map(|i| i.message.id().to_owned())
            .collect()
    };
    assert_that!(ids(base::DEVICE)).is_equal_to(vec!["issue-missing-asset".to_owned()]);
    assert_that!(ids(base::DEVICE)).is_equal_to(ids(base::IMAGE));
}

#[test]
fn an_asset_id_with_a_quote_does_not_inject_typst() {
    let c = renderer()
        .render(
            &deck_of(base::DEVICE, &json!({ "asset": r#"sha256:ab",panic("injected"),""# })),
            &BTreeMap::from([(r#"sha256:ab",panic("injected"),""#.to_owned(), RED_SQUARE.to_vec())]),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.page_count()).is_equal_to(1);
}

#[test]
fn the_caption_sits_under_the_device_and_an_empty_one_keeps_the_layout() {
    let with = compile(&json!({ "asset": ASSET, "caption": "The new checkout" }));
    let without = compile(&json!({ "asset": ASSET }));
    let s = red_box(&Page::of(&with), box_of(with.layout(), "w")).unwrap_or_else(|| panic!("no screen"));
    let caption = with.layout().fields.iter().find(|f| f.owner == "w" && f.field == "caption").unwrap();
    assert_that!(caption.w).is_greater_than(20.0);
    assert_that!(caption.y).is_greater_than(s.3);
    let (a, b) = (box_of(with.layout(), "w"), box_of(without.layout(), "w"));
    assert_that!((a.h - b.h).abs()).is_less_than(0.5);
    let t = red_box(&Page::of(&without), b).unwrap_or_else(|| panic!("no screen"));
    assert_that!(t).is_equal_to(s);
}

#[test]
fn typst_special_characters_in_the_caption_render_as_text() {
    let c = compile(&json!({ "asset": ASSET, "caption": "#x ] $y `z` \\" }));
    let caption = c.layout().fields.iter().find(|f| f.owner == "w" && f.field == "caption").unwrap();
    assert_that!(caption.w).is_greater_than(1.0);
}

#[test]
fn the_device_fills_the_height_left_in_the_slide() {
    let c = compile(&json!({ "asset": ASSET }));
    let layout = c.layout();
    let zone = layout.zone_on(1).unwrap_or_else(|| panic!("no zone"));
    let b = box_of(layout, "w");
    assert_that!(b.y + b.h).is_less_than_or_equal_to(zone.y + zone.h + 0.5);
    // A phone is tall: it takes the zone's whole height.
    assert_that!((zone.y + zone.h) - (b.y + b.h)).is_less_than(1.0);
}

#[test]
fn params_are_frame_asset_fit_and_caption_and_the_widget_fills() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let device = registry.get(base::DEVICE).unwrap_or_else(|| panic!("no {}", base::DEVICE));
    let param = |name: &str| device.param(name).unwrap_or_else(|| panic!("no {name}"));
    let choice = |name: &str| match &param(name).ty {
        ParamType::Choice { values } => (values.clone(), param(name).default.clone()),
        other => panic!("{name} is {other:?}, not a choice"),
    };
    assert_that!(choice("frame"))
        .is_equal_to((vec!["phone".to_string(), "laptop".into(), "browser".into()], Some(json!("phone"))));
    assert_that!(choice("fit")).is_equal_to((vec!["cover".to_string(), "contain".into()], Some(json!("cover"))));
    assert_that!(matches!(param("asset").ty, ParamType::Asset)).is_true();
    assert_that!(matches!(param("caption").ty, ParamType::Plain)).is_true();
    assert_that!(device.grow).is_equal_to(Grow::Fill);
}

/// Luminance of a pixel, 0 to 255.
fn luma(p: [u8; 4]) -> i32 {
    (299 * i32::from(p[0]) + 587 * i32::from(p[1]) + 114 * i32::from(p[2])) / 1000
}

// Guard: Papier and Neutre paint a dark slide in their ink, the device body's own color. The
// body and the caption must still stand out from the page there.
#[rstest]
fn on_a_dark_slide_the_body_and_caption_stand_out_from_the_page(
    #[values("papier", "neutre", "pro")] theme: &str,
    #[values("phone", "laptop", "browser")] frame: &str,
) {
    let slide = json!({ "id": "s", "kind": essentiel::CONTENT, "params": { "title": "T", "tone": "dark",
        "blocks": [{ "id": "w", "kind": base::DEVICE, "params": { "frame": frame, "asset": ASSET, "caption": "App" } }] } });
    let deck = deck_with_data(json!({ "version": DECK_VERSION, "theme": theme, "themes": theme_pins(theme),
        "params": { "title": "T" }, "slides": [slide] }));
    let mut r = renderer();
    r.set_theme(Some(theme_tokens(Some(theme)))).unwrap_or_else(|e| panic!("{e}"));
    let c =
        r.render(&deck, &BTreeMap::from([(ASSET.to_owned(), RED_SQUARE.to_vec())])).unwrap_or_else(|e| panic!("{e}"));
    let page = Page::of(&c);
    let s = red_box(&page, box_of(c.layout(), "w")).unwrap_or_else(|| panic!("{theme} {frame}: no screen"));
    let bg = luma(page.bg());
    // Just left of the screen, on its middle row: the body's bezel.
    let body = luma(page.at(s.0 - 2.0, f64::midpoint(s.1, s.3)));
    asserting(&format!("{theme} {frame}: body against the page")).that(&(body - bg).abs()).is_greater_than(60);
    let f = c.layout().fields.iter().find(|f| f.owner == "w" && f.field == "caption").unwrap();
    let mut caption = 0;
    let mut y = f.y.ceil();
    while y < f.y + f.h {
        let mut x = f.x.ceil();
        while x < f.x + f.w {
            caption = caption.max((luma(page.at(x, y)) - bg).abs());
            x += 1.0;
        }
        y += 1.0;
    }
    asserting(&format!("{theme} {frame}: caption against the page")).that(&caption).is_greater_than(120);
}
