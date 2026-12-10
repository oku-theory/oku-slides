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

use crate::common::{box_of, compile_with_packs, pixels, render_with_packs};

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
fn typst_special_characters_render_as_text() {
    let layout = render_callout(&json!({ "text": rich("#x ] $y `z` \\") }));
    assert_that!(text_field(&layout).w).is_greater_than(1.0);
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
