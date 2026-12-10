//! The judge kept asking for key figures where the agent had written a big number in a text
//! block, with no room for its unit, its change or its context. `base/stat` lays one to four
//! figures side by side, each value a key figure the agent cannot fill with a word; a `+` or
//! `-` change draws an arrow, and every field stays editable, even empty.

use oku_slides_core::kinds::base;
use oku_slides_core::{
    ChartLabels, Deck, Op, OpErrorKind, Origin, ParamType, PrepareCtx, apply_all, fresh_ids, prepare_ops,
};
use oku_slides_render::{Compiled, FieldBox, Fonts, ItemBox, Layout, builtin_registry};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, compile_with_packs, pixels, render_with_packs};

/// A content slide whose only block is a `base/stat` with `figures`, laid out.
fn render_stat(figures: &Value) -> Layout {
    render_with_packs(&[], &json!([{ "id": "w", "kind": base::STAT, "params": { "figures": figures } }]))
}

/// The item boxes of the figures of block `w`, in order.
fn items(layout: &Layout) -> Vec<&ItemBox> {
    layout.items.iter().filter(|i| i.owner == "w" && i.list == "figures").collect()
}

/// Field `name` of block `w`.
fn field<'a>(layout: &'a Layout, name: &str) -> &'a FieldBox {
    layout.fields.iter().find(|f| f.owner == "w" && f.field == name).unwrap_or_else(|| panic!("no field {name}"))
}

/// Whether block `w` emits field `name`.
fn has_field(layout: &Layout, name: &str) -> bool {
    layout.fields.iter().any(|f| f.owner == "w" && f.field == name)
}

/// One full figure `id`.
fn figure(id: &str) -> Value {
    json!({ "id": id, "value": "92", "unit": "%", "label": "Satisfied customers", "delta": "+4 pts",
        "context": "Survey of 1,200 clients" })
}

#[test]
fn one_figure_emits_every_field() {
    let layout = render_stat(&json!([figure("a")]));
    assert_that!(items(&layout).len()).is_equal_to(1);
    for name in ["value", "unit", "label", "delta", "context"] {
        let name = format!("figures/a/{name}");
        asserting(&name).that(&has_field(&layout, &name)).is_true();
    }
}

#[test]
fn four_figures_sit_left_to_right_in_equal_columns() {
    let layout = render_stat(&json!([figure("a"), figure("b"), figure("c"), figure("d")]));
    let boxes = items(&layout);
    let ids: Vec<&str> = boxes.iter().map(|i| i.item.as_str()).collect();
    assert_that!(ids).is_equal_to(vec!["a", "b", "c", "d"]);
    assert_that!(boxes.windows(2).all(|w| w[1].x > w[0].x + w[0].w - 0.5 && (w[1].y - w[0].y).abs() < 0.5)).is_true();
    assert_that!(boxes.windows(2).all(|w| (w[1].w - w[0].w).abs() < 0.5)).is_true();
}

#[test]
fn value_is_drawn_at_the_display_size() {
    let layout = render_stat(&json!([figure("a")]));
    let display = crate::common::token_size("display");
    let size = field(&layout, "figures/a/value").style.as_ref().map(|s| s.size);
    assert_that!(size).is_equal_to(Some(display));
}

#[test]
fn empty_value_keeps_its_field_and_the_label_height() {
    let full = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams" }]));
    let empty = render_stat(&json!([{ "id": "a", "value": "", "label": "Teams" }]));
    assert_that!(has_field(&empty, "figures/a/value")).is_true();
    let (y_full, y_empty) = (field(&full, "figures/a/label").y, field(&empty, "figures/a/label").y);
    assert_that!((y_full - y_empty).abs()).is_less_than(0.5);
}

#[test]
fn empty_unit_delta_and_context_lay_out_like_absent_ones() {
    let absent = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams" }]));
    let empty = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams", "unit": "", "delta": "",
        "context": "" }]));
    for name in ["figures/a/value", "figures/a/label"] {
        let (a, e) = (field(&absent, name), field(&empty, name));
        asserting(name).that(&((a.x - e.x).abs() + (a.y - e.y).abs())).is_less_than(0.5);
    }
    for name in ["unit", "delta", "context"] {
        let name = format!("figures/a/{name}");
        asserting(&name).that(&has_field(&empty, &name)).is_true();
    }
}

#[test]
fn delta_and_context_do_not_move_the_value_row() {
    let bare = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams" }, figure("b")]));
    let (a, b) = (field(&bare, "figures/a/label"), field(&bare, "figures/b/label"));
    assert_that!((a.y - b.y).abs()).is_less_than(0.5);
}

/// Where the arrow left of the delta of figure `a` points, from its ink rows.
#[derive(Debug, PartialEq)]
enum Arrow {
    Up,
    Down,
    Missing,
}

/// The arrow drawn just left of the delta field of figure `a`, read from page 1's pixels.
fn arrow_of(c: &Compiled) -> Arrow {
    let f = field(c.layout(), "figures/a/delta");
    let px_of = |v: f64| oku_slides_core::num::trunc_usize(v.round());
    let (right, top, bottom) = (px_of(f.x).saturating_sub(1), px_of(f.y), px_of(f.y + f.h));
    let (px, width) = pixels(c);
    let bg = px[0];
    let inked = |p: [u8; 4]| p.iter().zip(bg).any(|(channel, page)| channel.abs_diff(page) > 40);
    let widths: Vec<usize> = (top..bottom)
        .map(|y| (right.saturating_sub(40)..right).filter(|&x| inked(px[y * width + x])).count())
        .filter(|&n| n > 0)
        .collect();
    match (widths.first(), widths.last()) {
        (Some(first), Some(last)) if last > first => Arrow::Up,
        (Some(first), Some(last)) if first > last => Arrow::Down,
        (Some(_), Some(_)) => panic!("an arrow with no point: {widths:?}"),
        _ => Arrow::Missing,
    }
}

#[rstest::rstest]
#[case::plus("+4 pts", Arrow::Up)]
#[case::plus_after_spaces("  +12 %", Arrow::Up)]
#[case::hyphen("-6 min", Arrow::Down)]
#[case::minus_sign("−6 min", Arrow::Down)]
#[case::plain("stable", Arrow::Missing)]
#[case::number("4 %", Arrow::Missing)]
fn delta_sign_draws_its_arrow(#[case] delta: &str, #[case] arrow: Arrow) {
    let c = compile_with_packs(
        &[],
        &json!([{ "id": "w", "kind": base::STAT, "params": { "figures": [
            { "id": "a", "value": "18", "label": "Response time", "delta": delta }
        ] } }]),
    );
    assert_that!(arrow_of(&c)).is_equal_to(arrow);
}

#[test]
fn typst_special_characters_render_as_text() {
    let odd = "#x ] $y `z` \\";
    let layout = render_stat(&json!([{ "id": "a", "value": format!("12 {odd}"), "unit": odd, "label": odd,
        "delta": odd, "context": odd }]));
    for name in ["value", "unit", "label", "delta", "context"] {
        let name = format!("figures/a/{name}");
        asserting(&name).that(&field(&layout, &name).w).is_greater_than(1.0);
    }
}

#[test]
fn stat_alone_on_a_slide_grows_and_centers_its_figures() {
    let layout = render_stat(&json!([figure("a")]));
    let frame = box_of(&layout, "w");
    assert_that!(frame.h).is_greater_than(300.0);
    let (value, context) = (field(&layout, "figures/a/value"), field(&layout, "figures/a/context"));
    let (above, below) = (value.y - frame.y, frame.y + frame.h - (context.y + context.h));
    asserting(&format!("{above} above, {below} below")).that(&(above - below).abs()).is_less_than(2.0);
}

#[test]
fn empty_figure_list_keeps_a_height() {
    let layout = render_stat(&json!([]));
    assert_that!(box_of(&layout, "w").h).is_greater_than(50.0);
}

#[test]
fn value_column_is_a_key_figure() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let stat = registry.get(base::STAT).unwrap_or_else(|| panic!("no {}", base::STAT));
    let figures = stat.param("figures").unwrap_or_else(|| panic!("no figures"));
    let ParamType::List { item, min, max, .. } = &figures.ty else { panic!("figures is not a list") };
    let flagged: Vec<&str> = item.iter().filter(|c| c.figure).map(|c| c.name.as_str()).collect();
    assert_that!(flagged).is_equal_to(vec!["value"]);
    assert_that!((*min, *max)).is_equal_to((1, Some(4)));
}

#[rstest::rstest]
#[case::word("Domain")]
#[case::label_as_value("Satisfied customers")]
fn invented_value_is_refused_as_not_a_figure(#[case] value: &str) {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let deck = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "f", "kind": base::STAT, "params": {} }
    ] } }] });
    let mut deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let set = json!({ "op": "set_param", "target": { "slide": "s", "element": "f" }, "param": "figures",
        "value": [{ "id": "a", "value": value, "label": "Teams" }] });
    let op: Op = serde_json::from_value(set).unwrap_or_else(|e| panic!("op: {e}"));
    let labels = ChartLabels::default();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck: &mut deck,
        registry: &registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::External,
        frontier: None,
        now: time::OffsetDateTime::UNIX_EPOCH,
    };
    let prepared = prepare_ops(vec![op], &mut ctx).unwrap_or_else(|e| panic!("prepare: {e:?}"));
    let err = apply_all(&mut deck, prepared.ops, &registry).unwrap_err();
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::NotAFigure);
}
