//! The judge kept asking for a closing band where the agent had put its takeaway in a card or
//! a text block. `base/callout` is a full-width band with one message, in one of three tones
//! (accent, dark, soft with a left rule) and an optional icon of the shared Lucide set. The
//! text field stays editable when empty, and an empty text keeps the band's height.

use oku_slides_core::ParamType;
use oku_slides_core::kinds::base;
use oku_slides_render::{FieldBox, Fonts, Layout, builtin_registry};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use base64::Engine;

use crate::common::{box_of, color_token, compile_with_packs, fills, pixels, render_with_packs, stroke_token};

const ICONS: [&str; 8] = ["info", "check", "lightbulb", "target", "flag", "triangle-alert", "arrow-right", "star"];

/// One paragraph of one run: the shape of a rich param.
fn rich(text: &str) -> Value {
    json!([{ "runs": [{ "t": text }] }])
}

/// A content slide whose only block is a `base/callout` with `params`, laid out.
fn render_callout(params: &Value) -> Layout {
    render_with_packs(&[], &json!([{ "id": "w", "kind": base::CALLOUT, "params": params }]))
}

/// The text field of block `w`.
fn text_field(layout: &Layout) -> &FieldBox {
    layout.fields.iter().find(|f| f.owner == "w" && f.field == "text").unwrap_or_else(|| panic!("no text field"))
}

/// A pixel of the band's fill (near its right end, past the text) and one of its left edge, for `params`.
fn band_pixels(params: &Value) -> ([u8; 4], [u8; 4], [u8; 4]) {
    let blocks = json!([{ "id": "w", "kind": base::CALLOUT, "params": params }]);
    let c = compile_with_packs(&[], &blocks);
    let b = box_of(c.layout(), "w").clone();
    let (px, width) = pixels(&c);
    let at = |x: f64, y: f64| {
        px[oku_slides_core::num::trunc_usize(y.round()) * width + oku_slides_core::num::trunc_usize(x.round())]
    };
    let y = b.y + b.h / 2.0;
    (at(b.x + b.w - 6.0, y), at(b.x + 1.0, y), px[0])
}

/// The SVG of the callout with `params` (case kept: it embeds base64).
fn svg_of(params: &Value) -> String {
    let blocks = json!([{ "id": "w", "kind": base::CALLOUT, "params": params }]);
    compile_with_packs(&[], &blocks).svg(0).unwrap_or_else(|e| panic!("{e}"))
}

/// The icon images of the SVG, each decoded from its data URL.
fn icons_in(svg: &str) -> Vec<String> {
    const PREFIX: &str = "data:image/svg+xml;base64,";
    svg.match_indices(PREFIX)
        .map(|(i, _)| {
            let rest = &svg[i + PREFIX.len()..];
            let data = rest.split('"').next().unwrap_or_default();
            let bytes = base64::engine::general_purpose::STANDARD.decode(data).unwrap_or_else(|e| panic!("{e}"));
            String::from_utf8(bytes).unwrap_or_else(|e| panic!("{e}")).to_lowercase()
        })
        .collect()
}

/// The `d` of every path the SVG fills with `color`.
fn paths_filled(svg: &str, color: &str) -> Vec<String> {
    let key = format!("<path fill=\"{color}\"");
    svg.match_indices(&key)
        .filter_map(|(i, _)| svg[i..].split(" d=\"").nth(1).and_then(|r| r.split('"').next()).map(str::to_owned))
        .collect()
}

/// The (min x, max x, min y, max y) of the points a path of `m`, `M`, `c`, `l`, `h`, `v` commands passes through.
fn extent(d: &str) -> (f64, f64, f64, f64) {
    let (mut x, mut y) = (0.0_f64, 0.0_f64);
    let (mut lo_x, mut hi_x, mut lo_y, mut hi_y) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    let mut rest = d.trim();
    while let Some(cmd) = rest.chars().next() {
        let end = rest[1..].find(|c: char| c.is_ascii_alphabetic()).map_or(rest.len(), |i| i + 1);
        let nums: Vec<f64> =
            rest[1..end].split_whitespace().map(|n| n.parse().unwrap_or_else(|e| panic!("{n}: {e}"))).collect();
        match cmd {
            'M' => (x, y) = (nums[0], nums[1]),
            'm' | 'l' => (x, y) = (x + nums[0], y + nums[1]),
            'c' => (x, y) = (x + nums[4], y + nums[5]),
            'h' => x += nums[0],
            'v' => y += nums[0],
            'Z' => {}
            other => panic!("unexpected path command {other}"),
        }
        (lo_x, hi_x, lo_y, hi_y) = (lo_x.min(x), hi_x.max(x), lo_y.min(y), hi_y.max(y));
        rest = rest[end..].trim_start();
    }
    (lo_x, hi_x, lo_y, hi_y)
}

#[test]
fn text_field_is_emitted_inside_a_full_width_band() {
    let layout = render_callout(&json!({ "text": rich("Ship it in March.") }));
    let (band, text) = (box_of(&layout, "w"), text_field(&layout));
    assert_that!(band.w).is_greater_than(1000.0);
    assert_that!(text.w).is_greater_than(1.0);
    assert_that!(text.x).is_greater_than(band.x + 8.0);
    assert_that!(text.y).is_greater_than(band.y + 8.0);
}

#[test]
fn empty_text_keeps_the_field_and_the_band_height() {
    let full = render_callout(&json!({ "text": rich("Ship it in March.") }));
    for params in [json!({}), json!({ "text": [] }), json!({ "text": rich("") })] {
        let empty = render_callout(&params);
        assert_that!(empty.fields.iter().any(|f| f.owner == "w" && f.field == "text")).is_true();
        assert_that!((box_of(&empty, "w").h - box_of(&full, "w").h).abs()).is_less_than(1.0);
    }
}

#[test]
fn long_text_wraps_onto_a_second_line_and_grows_the_band() {
    let one = render_callout(&json!({ "text": rich("Short message.") }));
    let two = render_callout(&json!({ "text": rich("A message that is long enough to take a second line in the band, \
        because the whole sentence cannot fit on one line of a slide even at this width.") }));
    assert_that!(box_of(&two, "w").h).is_greater_than(box_of(&one, "w").h + 20.0);
}

#[rstest]
#[case::info("info")]
#[case::check("check")]
#[case::lightbulb("lightbulb")]
#[case::target("target")]
#[case::flag("flag")]
#[case::alert("triangle-alert")]
#[case::arrow("arrow-right")]
#[case::star("star")]
fn an_icon_pushes_the_text_to_the_right(#[case] icon: &str) {
    let bare = render_callout(&json!({ "text": rich("Ship it.") }));
    let with = render_callout(&json!({ "text": rich("Ship it."), "icon": icon }));
    assert_that!(text_field(&with).x).is_greater_than(text_field(&bare).x + 20.0);
    // The pictogram is taller than one line of text: the band grows to hold it, never shrinks.
    assert_that!(box_of(&with, "w").h).is_greater_than_or_equal_to(box_of(&bare, "w").h);
}

#[test]
fn icon_none_is_the_default_and_draws_nothing() {
    let default = render_callout(&json!({ "text": rich("Ship it.") }));
    let none = render_callout(&json!({ "text": rich("Ship it."), "icon": "none" }));
    assert_that!(text_field(&none).x).is_equal_to(text_field(&default).x);
    for params in [json!({ "text": rich("Ship it.") }), json!({ "text": rich("Ship it."), "icon": "none" })] {
        assert_that!(icons_in(&svg_of(&params))).is_empty();
    }
    // The same message with an icon does draw exactly one pictogram.
    assert_that!(icons_in(&svg_of(&json!({ "text": rich("Ship it."), "icon": "star" }))).len()).is_equal_to(1);
}

#[rstest]
#[case::accent("accent", "on-accent")]
#[case::dark("dark", "surface")]
#[case::soft("soft", "accent")]
fn the_icon_takes_the_ink_its_tone_gives_marks(#[case] tone: &str, #[case] token: &str) {
    let icons = icons_in(&svg_of(&json!({ "text": rich("Ship it."), "tone": tone, "icon": "star" })));
    assert_that!(icons.len()).is_equal_to(1);
    assert_that!(icons[0].contains(&format!("stroke=\"{}\"", color_token(token)))).is_true();
    assert_that!(icons[0].contains("currentcolor")).is_false();
}

#[test]
fn tone_paints_the_band() {
    let (accent, accent_edge, page) = band_pixels(&json!({ "text": rich("Ship it.") }));
    let (explicit, _, _) = band_pixels(&json!({ "text": rich("Ship it."), "tone": "accent" }));
    let (dark, dark_edge, _) = band_pixels(&json!({ "text": rich("Ship it."), "tone": "dark" }));
    let (soft, soft_edge, _) = band_pixels(&json!({ "text": rich("Ship it."), "tone": "soft" }));
    assert_that!(explicit).is_equal_to(accent);
    assert_that!(accent).is_not_equal_to(page);
    assert_that!(dark).is_not_equal_to(accent);
    assert_that!(dark).is_not_equal_to(page);
    assert_that!(soft).is_not_equal_to(accent);
    assert_that!(soft).is_not_equal_to(dark);
    // Only the soft band carries a rule along its left, in the accent.
    assert_that!(accent_edge).is_equal_to(accent);
    assert_that!(dark_edge).is_equal_to(dark);
    assert_that!(soft_edge).is_not_equal_to(soft);
    assert_that!(soft_edge).is_equal_to(accent);
}

#[test]
fn soft_tone_draws_one_accent_rule_along_the_left_edge_only() {
    let blocks = json!([{ "id": "w", "kind": base::CALLOUT, "params": { "text": rich("Ship it."), "tone": "soft" } }]);
    let compiled = compile_with_packs(&[], &blocks);
    let band = box_of(compiled.layout(), "w").clone();
    let svg = compiled.svg(0).unwrap_or_else(|e| panic!("{e}"));
    // Typst paints a one-sided stroke as a filled path of its own: exactly one, in the accent.
    let rules = paths_filled(&svg, &color_token("accent"));
    assert_that!(rules.len()).is_equal_to(1);
    let (lo_x, hi_x, lo_y, hi_y) = extent(&rules[0]);
    // Its outer side is the accent stroke's half-thickness left of the band's edge; its corners follow
    // the band's rounding, so it stays under twice the thickness, and it runs the band's height.
    let stroke = stroke_token("accent");
    assert_that!(lo_x).is_close_to(-stroke / 2.0, 0.5);
    assert_that!(hi_x - lo_x).is_greater_than(stroke - 0.5);
    assert_that!(hi_x - lo_x).is_less_than(2.0 * stroke);
    assert_that!(hi_y - lo_y).is_close_to(band.h, 1.0);
    // No stroke is painted anywhere else, and the band's own fill is the surface.
    assert_that!(svg.contains("stroke=\"#")).is_false();
    assert_that!(fills(&svg).contains(&color_token("surface"))).is_true();
    // The other tones draw no rule: their band is the only path of its fill.
    for (tone, token) in [("accent", "accent"), ("dark", "ink")] {
        let svg = svg_of(&json!({ "text": rich("Ship it."), "tone": tone }));
        assert_that!(paths_filled(&svg, &color_token(token)).len()).is_equal_to(1);
        assert_that!(svg.contains("stroke=\"#")).is_false();
    }
}

/// The width of the text field once `suffix` follows `plain`.
fn width_with(plain: &str, suffix: &str) -> f64 {
    text_field(&render_callout(&json!({ "text": rich(&format!("{plain}{suffix}")) }))).w
}

/// Each special character is drawn as text: it widens the field past the plain text's.
#[rstest]
#[case::hash("#")]
#[case::bracket("]")]
#[case::dollar("$")]
#[case::backtick("`")]
#[case::backslash("\\")]
#[case::asterisk("*")]
fn typst_special_characters_render_as_text(#[case] special: &str) {
    let (plain, odd) = (width_with("Ship it", ""), width_with("Ship it", special));
    asserting(&format!("{special:?}: {odd} past {plain}")).that(&odd).is_greater_than(plain + 1.0);
}

#[test]
fn text_is_rich_tone_and_icon_are_choices_and_the_widget_is_fixed() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let callout = registry.get(base::CALLOUT).unwrap_or_else(|| panic!("no {}", base::CALLOUT));
    let param = |name: &str| callout.param(name).unwrap_or_else(|| panic!("no {name}"));
    assert_that!(matches!(param("text").ty, ParamType::Rich)).is_true();
    let choice = |name: &str| match &param(name).ty {
        ParamType::Choice { values } => (values.clone(), param(name).default.clone()),
        other => panic!("{name} is {other:?}, not a choice"),
    };
    let (values, default) = choice("tone");
    assert_that!(values).is_equal_to(vec!["accent".to_string(), "dark".into(), "soft".into()]);
    assert_that!(default).is_equal_to(Some(json!("accent")));
    let (values, default) = choice("icon");
    let mut want = vec!["none".to_string()];
    want.extend(ICONS.map(String::from));
    assert_that!(values).is_equal_to(want);
    assert_that!(default).is_equal_to(Some(json!("none")));
    assert_that!(callout.grow).is_equal_to(oku_slides_core::Grow::Fixed);
}
