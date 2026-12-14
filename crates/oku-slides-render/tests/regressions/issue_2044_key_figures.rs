//! The judge kept asking for key figures where the agent had written a big number in a text
//! block, with no room for its unit, its change or its context. `base/stat` lays one to four
//! figures side by side, each value a key figure the agent cannot fill with a word; a `+` or
//! `-` change draws an arrow, and every field stays editable, even empty.

use oku_slides_core::kinds::base;
use oku_slides_core::{
    ChartLabels, DataFaultKind, Deck, Op, OpErrorKind, Origin, ParamType, PrepareCtx, apply_all, fresh_ids,
    prepare_ops, validate,
};
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_render::{Compiled, FieldBox, Fonts, ItemBox, Layout, builtin_registry};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, color_token, compile_with_packs, fills, pixels, render_with_packs};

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
fn value_is_drawn_at_least_at_the_display_size() {
    // Alone on a slide the value grows to fill the body (t-2190), never below the display size.
    let layout = render_stat(&json!([figure("a")]));
    let display = crate::common::token_size("display");
    let size = field(&layout, "figures/a/value").style.as_ref().map_or(0.0, |s| s.size);
    assert_that!(size).is_greater_than_or_equal_to(display);
}

#[test]
fn empty_value_keeps_its_field_and_the_label_height() {
    let full = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams" }]));
    let empty = render_stat(&json!([{ "id": "a", "value": "", "label": "Teams" }]));
    assert_that!(has_field(&empty, "figures/a/value")).is_true();
    let (y_full, y_empty) = (field(&full, "figures/a/label").y, field(&empty, "figures/a/label").y);
    assert_that!((y_full - y_empty).abs()).is_less_than(0.5);
}

/// The figure box of figure `a` and every field box of block `w`, as `(name, x, y, w, h)` rounded
/// to a tenth of a point.
fn geometry(layout: &Layout) -> Vec<(String, f64, f64, f64, f64)> {
    let r = |v: f64| (v * 10.0).round() / 10.0;
    let mut out: Vec<_> = items(layout).iter().map(|i| ("item".to_owned(), r(i.x), r(i.y), r(i.w), r(i.h))).collect();
    out.extend(
        layout
            .fields
            .iter()
            .filter(|f| f.owner == "w" && !f.empty)
            .map(|f| (f.field.clone(), r(f.x), r(f.y), r(f.w), r(f.h))),
    );
    out
}

#[test]
fn empty_unit_delta_and_context_lay_out_like_absent_ones() {
    let absent = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams" }]));
    let empty = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams", "unit": "", "delta": "",
        "context": "" }]));
    // The figure box and every drawn field sit exactly where they do without the empty fields.
    assert_that!(geometry(&empty)).is_equal_to(geometry(&absent));
    for name in ["unit", "delta", "context"] {
        let name = format!("figures/a/{name}");
        asserting(&name).that(&field(&empty, &name).empty).is_true();
    }
    // Filled, the same fields take room: the figure grows and its label rises (it is centered).
    let full = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams", "unit": "%", "delta": "+4 pts",
        "context": "Survey" }]));
    let (e, f) = (items(&empty)[0], items(&full)[0]);
    assert_that!(f.h).is_greater_than(e.h + 20.0);
    assert_that!(field(&full, "figures/a/label").y).is_less_than(field(&empty, "figures/a/label").y - 10.0);
}

#[test]
fn empty_label_lays_out_like_an_absent_one_and_stays_editable() {
    let absent = render_stat(&json!([{ "id": "a", "value": "42", "delta": "+4 pts" }]));
    let empty = render_stat(&json!([{ "id": "a", "value": "42", "label": "", "delta": "+4 pts" }]));
    assert_that!(geometry(&empty)).is_equal_to(geometry(&absent));
    assert_that!(field(&empty, "figures/a/label").empty).is_true();
}

#[test]
fn value_without_unit_stays_centered_in_its_cell() {
    let center = |f: &FieldBox| f.x + f.w / 2.0;
    let solo = render_stat(&json!([{ "id": "a", "value": "42", "label": "Teams" }]));
    let frame = box_of(&solo, "w");
    let value = field(&solo, "figures/a/value");
    asserting("one figure, against the block")
        .that(&(center(value) - (frame.x + frame.w / 2.0)).abs())
        .is_less_than(1.0);
    // Four figures: every value sits in the middle of its own cell.
    let four = render_stat(&json!([
        { "id": "a", "value": "1", "label": "A" }, { "id": "b", "value": "22", "label": "B" },
        { "id": "c", "value": "333", "label": "C" }, { "id": "d", "value": "4444", "label": "D" }
    ]));
    let gap = crate::common::space_token("lg");
    let cell_w = (frame.w - 3.0 * gap) / 4.0;
    for (id, i) in [("a", 0.0), ("b", 1.0), ("c", 2.0), ("d", 3.0)] {
        let cell_center = frame.x + i * (cell_w + gap) + cell_w / 2.0;
        let value = field(&four, &format!("figures/{id}/value"));
        asserting(id).that(&(center(value) - cell_center).abs()).is_less_than(1.0);
    }
    // With a unit the pair is centered, so the value alone sits left of the middle.
    let unit = render_stat(&json!([{ "id": "a", "value": "42", "unit": "%", "label": "Teams" }]));
    let value = field(&unit, "figures/a/value");
    assert_that!(center(value)).is_less_than(frame.x + frame.w / 2.0 - 5.0);
}

#[test]
fn value_and_unit_are_painted_the_theme_accent_and_the_label_the_ink() {
    let (accent, ink) = (color_token("accent"), color_token("ink"));
    assert_that!(accent.clone()).is_not_equal_to(ink.clone());
    let blocks = |label: Option<&str>| {
        let mut figure = json!({ "id": "a", "value": "42", "unit": "%" });
        if let Some(label) = label {
            figure["label"] = json!(label);
        }
        json!([{ "id": "w", "kind": base::STAT, "params": { "figures": [figure] } }])
    };
    let bare = fills(&compile_with_packs(&[], &blocks(None)).svg(0).unwrap_or_else(|e| panic!("{e}")));
    assert_that!(bare.contains(&accent)).is_true();
    asserting("no ink without a label").that(&bare.contains(&ink)).is_false();
    let labeled = fills(&compile_with_packs(&[], &blocks(Some("Teams"))).svg(0).unwrap_or_else(|e| panic!("{e}")));
    assert_that!(labeled.contains(&accent)).is_true();
    asserting("the label takes the ink").that(&labeled.contains(&ink)).is_true();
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

/// The width of field `name` of figure `a` once `suffix` follows its plain text `plain`.
fn width_with(name: &str, plain: &str, suffix: &str) -> f64 {
    let text = format!("{plain}{suffix}");
    let layout = render_stat(&json!([{ "id": "a", "value": if name == "value" { &text } else { "42" },
        "unit": if name == "unit" { &text } else { "%" }, "label": if name == "label" { &text } else { "Teams" },
        "delta": if name == "delta" { &text } else { "stable" },
        "context": if name == "context" { &text } else { "Survey" } }]));
    field(&layout, &format!("figures/a/{name}")).w
}

/// Each special character is drawn as text in every field: it widens its field past the plain text's.
#[rstest::rstest]
#[case::hash("#")]
#[case::bracket("]")]
#[case::dollar("$")]
#[case::backtick("`")]
#[case::backslash("\\")]
#[case::asterisk("*")]
fn typst_special_characters_render_as_text(#[case] special: &str) {
    for (name, plain) in
        [("value", "42"), ("unit", "pts"), ("label", "Teams"), ("delta", "stable"), ("context", "Survey")]
    {
        let (plain_w, odd_w) = (width_with(name, plain, ""), width_with(name, plain, special));
        asserting(&format!("{name} + {special:?}: {odd_w} past {plain_w}")).that(&odd_w).is_greater_than(plain_w + 1.0);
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

/// The deck of one slide holding an empty `base/stat` `f`.
fn stat_deck() -> Deck {
    let deck = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "f", "kind": base::STAT, "params": {} }
    ] } }] });
    Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

fn five_figures() -> Vec<Value> {
    (0..5).map(|i| json!({ "id": format!("f{i}"), "value": "1", "label": "Teams" })).collect()
}

#[test]
fn five_figures_are_refused_by_the_set_param_op() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let mut deck = stat_deck();
    let set = json!({ "op": "set_param", "target": { "slide": "s", "element": "f" }, "param": "figures",
        "value": five_figures() });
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
    let Err(refused) = prepare_ops(vec![op], &mut ctx) else { panic!("five figures must be refused") };
    assert_that!(refused.kind()).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::ListTooLarge));
    let say = |l: &str| refused.localize(&Localizer::new(Some(l))).replace(['\u{2068}', '\u{2069}'], "");
    assert_that!(say("fr")).is_equal_to("La liste en ligne dépasse 4 items".to_owned());
}

#[test]
fn a_deck_loaded_with_five_figures_is_reported_with_the_bounds_issue() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let issues_of = |figures: Vec<Value>| {
        let deck = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
            { "id": "f", "kind": base::STAT, "params": { "figures": figures } }
        ] } }] });
        let deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"));
        validate(&deck, &registry, None)
    };
    assert_that!(issues_of(five_figures()[..4].to_vec()).iter().map(|i| i.message.id()).collect::<Vec<_>>()).is_empty();
    let issues = issues_of(five_figures());
    assert_that!(issues.iter().map(|i| i.message.id()).collect::<Vec<_>>()).is_equal_to(vec!["issue-list-bounds"]);
    assert_that!(issues[0].element.clone()).is_equal_to(Some("f".to_owned()));
    let fr = issues[0].localize(&Localizer::new(Some("fr"))).replace(['\u{2068}', '\u{2069}'], "");
    assert_that!(fr).is_equal_to("[s/f] la liste figures a trop peu ou trop d'items".to_owned());
}
