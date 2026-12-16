//! The judge asked for a share of a whole or a progress toward a target and got a table or a
//! row of cards: `base/bar` draws one horizontal bar, split by share (`parts`) or filled
//! toward a `target` (`progress`). A bar that cannot be drawn honestly (a zero total, a
//! negative value, a missing or non-positive target) draws an empty bar of the same height,
//! never a Typst error, and the render lint rule reports it.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::{DECK_VERSION, Deck, ParamType};
use oku_slides_render::{
    Compiled, Finding, FindingKind, Fonts, ItemBox, LintThresholds, ParamFault, builtin_registry, lint,
};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, deck_with_data, pixels, renderer};

/// A content slide `s` whose only block is the bar `w` with `params`.
fn deck(params: &Value) -> Deck {
    deck_with_data(json!({
        "version": DECK_VERSION, "params": { "title": "T" },
        "slides": [{ "id": "s", "kind": essentiel::CONTENT,
            "params": { "blocks": [{ "id": "w", "kind": base::BAR, "params": params }] } }]
    }))
}

fn compile(deck: &Deck) -> Compiled {
    renderer().render(deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"))
}

fn segments(values: &[(&str, f64)]) -> Value {
    Value::Array(
        values
            .iter()
            .enumerate()
            .map(|(i, (label, value))| json!({ "id": format!("s{i}"), "label": label, "value": value }))
            .collect(),
    )
}

/// The param findings of the bar `w`.
fn param_findings(params: &Value) -> Vec<Finding> {
    let d = deck(params);
    let mut r = renderer();
    let c = r.render(&d, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    lint(&d, r.lists(), c.layout(), r.registry(), &LintThresholds::DEFAULT, None)
        .into_iter()
        .filter(|f| matches!(f.kind, FindingKind::Param { .. }))
        .collect()
}

fn finding(param: &str, fault: ParamFault) -> Finding {
    Finding {
        slide: "s".into(),
        element: Some("w".into()),
        kind: FindingKind::Param { param: param.to_owned(), fault },
    }
}

/// The runs of one colour along the row `y` of the bar (past the antialiased ends), as
/// `(colour, length)`; neighbours of one colour merge.
fn runs(c: &Compiled, y: f64) -> Vec<([u8; 4], usize)> {
    let b = box_of(c.layout(), "w");
    let (px, width) = pixels(c);
    let row = oku_slides_core::num::trunc_usize(y.round()) * width;
    let (x0, x1) =
        (oku_slides_core::num::trunc_usize(b.x.round()), oku_slides_core::num::trunc_usize((b.x + b.w).round()));
    let mut out: Vec<([u8; 4], usize)> = Vec::new();
    for p in &px[row + x0 + 2..row + x1 - 2] {
        match out.last_mut() {
            Some((c, n)) if c.iter().zip(p).all(|(a, b)| a.abs_diff(*b) < 6) => *n += 1,
            _ => out.push((*p, 1)),
        }
    }
    // A run of a few pixels is a boundary's antialiasing.
    let mut kept: Vec<([u8; 4], usize)> = Vec::new();
    for (p, n) in out.into_iter().filter(|(_, n)| *n > 3) {
        match kept.last_mut() {
            Some((c, m)) if c.iter().zip(p).all(|(a, b)| a.abs_diff(b) < 6) => *m += n,
            _ => kept.push((p, n)),
        }
    }
    kept
}

/// The bar of a `parts` widget sits at the top of its box, that of a `progress` one at the bottom.
fn top_runs(c: &Compiled) -> Vec<([u8; 4], usize)> {
    runs(c, box_of(c.layout(), "w").y + 6.0)
}

fn bottom_runs(c: &Compiled) -> Vec<([u8; 4], usize)> {
    let b = box_of(c.layout(), "w");
    runs(c, b.y + b.h - 6.0)
}

fn height(params: &Value) -> f64 {
    box_of(compile(&deck(params)).layout(), "w").h
}

fn items(c: &Compiled) -> Vec<&ItemBox> {
    c.layout().items.iter().filter(|i| i.owner == "w" && i.list == "segments").collect()
}

fn has_field(c: &Compiled, name: &str) -> bool {
    c.layout().fields.iter().any(|f| f.owner == "w" && f.field == name)
}

#[test]
fn parts_split_the_bar_by_share_in_palette_colors() {
    let c = compile(&deck(&json!({ "segments": segments(&[("A", 3.0), ("B", 1.0)]) })));
    let r = top_runs(&c);
    assert_that!(r.len()).is_equal_to(2);
    assert_that!(r[0].0).is_not_equal_to(r[1].0);
    assert_that!((px(r[0].1) / px(r[1].1) - 3.0).abs()).is_less_than(0.1);
    assert_that!(items(&c).len()).is_equal_to(2);
    for f in ["segments/s0/label", "segments/s1/label"] {
        asserting(f).that(&has_field(&c, f)).is_true();
    }
}

#[test]
fn one_segment_fills_the_whole_bar() {
    let c = compile(&deck(&json!({ "segments": segments(&[("All", 5.0)]) })));
    let r = top_runs(&c);
    assert_that!(r.len()).is_equal_to(1);
    assert_that!(px(r[0].1)).is_greater_than(box_of(c.layout(), "w").w - 8.0);
}

#[test]
fn eight_segments_draw_eight_runs_and_eight_legend_items() {
    let labels = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let values: Vec<(&str, f64)> = labels.iter().map(|l| (*l, 1.0)).collect();
    let c = compile(&deck(&json!({ "segments": segments(&values) })));
    let r = top_runs(&c);
    assert_that!(r.len()).is_equal_to(8);
    assert_that!((px(r[0].1) - px(r[7].1)).abs()).is_less_than(3.0);
    assert_that!(items(&c).len()).is_equal_to(8);
}

#[test]
fn a_zero_value_segment_takes_no_width() {
    let c = compile(&deck(&json!({ "segments": segments(&[("A", 1.0), ("B", 0.0), ("C", 1.0)]) })));
    assert_that!(top_runs(&c).len()).is_equal_to(2);
}

#[rstest]
#[case::zero_total(json!({ "segments": segments(&[("A", 0.0), ("B", 0.0)]) }), "segments", ParamFault::ZeroTotal)]
#[case::negative(json!({ "segments": segments(&[("A", 3.0), ("B", -1.0)]) }), "segments", ParamFault::NegativeValue)]
fn an_undrawable_parts_bar_is_an_empty_bar_of_the_same_height_and_a_finding(
    #[case] params: Value,
    #[case] param: &str,
    #[case] fault: ParamFault,
) {
    let valid = json!({ "segments": segments(&[("A", 3.0), ("B", 1.0)]) });
    let c = compile(&deck(&params));
    let r = top_runs(&c);
    assert_that!(r.len()).is_equal_to(1);
    assert_that!(px(r[0].1)).is_greater_than(box_of(c.layout(), "w").w - 8.0);
    assert_that!(r[0].0).is_not_equal_to(top_runs(&compile(&deck(&valid)))[0].0);
    assert_that!((height(&params) - height(&valid)).abs()).is_less_than(1.0);
    assert_that!(param_findings(&params)).is_equal_to(vec![finding(param, fault)]);
}

#[test]
fn a_valid_bar_has_no_finding() {
    assert_that!(param_findings(&json!({ "segments": segments(&[("A", 3.0), ("B", 1.0)]) }))).is_empty();
    let progress = json!({ "mode": "progress", "target": 10, "segments": segments(&[("A", 4.0)]) });
    assert_that!(param_findings(&progress)).is_empty();
}

#[test]
fn progress_fills_the_ratio_of_the_target_in_the_accent() {
    let c = compile(&deck(&json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", 5.0)]) })));
    let r = bottom_runs(&c);
    assert_that!(r.len()).is_equal_to(2);
    assert_that!((px(r[0].1) / px(r[0].1 + r[1].1) - 0.5).abs()).is_less_than(0.02);
    assert_that!(has_field(&c, "segments/s0/label")).is_true();
}

#[test]
fn progress_over_the_target_is_a_full_bar() {
    let over = compile(&deck(&json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", 25.0)]) })));
    let full = compile(&deck(&json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", 10.0)]) })));
    let (r_over, r_full) = (bottom_runs(&over), bottom_runs(&full));
    assert_that!(r_over.len()).is_equal_to(1);
    assert_that!(r_over).is_equal_to(r_full.clone());
    let half = bottom_runs(&compile(&deck(
        &json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", 5.0)]) }),
    )));
    assert_that!(r_over[0].0).is_equal_to(half[0].0);
}

#[rstest]
#[case::missing_target(json!({ "mode": "progress", "segments": segments(&[("Sold", 5.0)]) }), "target", ParamFault::MissingTarget)]
#[case::zero_target(json!({ "mode": "progress", "target": 0, "segments": segments(&[("Sold", 5.0)]) }), "target", ParamFault::TargetNotPositive)]
#[case::negative_target(json!({ "mode": "progress", "target": -4, "segments": segments(&[("Sold", 5.0)]) }), "target", ParamFault::TargetNotPositive)]
#[case::negative_value(json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", -5.0)]) }), "segments", ParamFault::NegativeValue)]
fn an_undrawable_progress_bar_is_an_empty_bar_of_the_same_height_and_a_finding(
    #[case] params: Value,
    #[case] param: &str,
    #[case] fault: ParamFault,
) {
    let valid = json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", 5.0)]) });
    let c = compile(&deck(&params));
    let r = bottom_runs(&c);
    assert_that!(r.len()).is_equal_to(1);
    // The empty bar is the rest of a valid one, not its filled part.
    assert_that!(r[0].0).is_equal_to(bottom_runs(&compile(&deck(&valid)))[1].0);
    assert_that!((height(&params) - height(&valid)).abs()).is_less_than(1.0);
    assert_that!(param_findings(&params)).is_equal_to(vec![finding(param, fault)]);
}

#[test]
fn progress_reads_only_the_first_segment() {
    let params = json!({ "mode": "progress", "target": 10,
        "segments": segments(&[("Sold", 5.0), ("Ignored", -3.0)]) });
    assert_that!(param_findings(&params)).is_empty();
    assert_that!(bottom_runs(&compile(&deck(&params))).len()).is_equal_to(2);
}

#[test]
fn empty_labels_and_an_empty_list_keep_the_layout() {
    let full = height(&json!({ "segments": segments(&[("A", 3.0), ("B", 1.0)]) }));
    let blank = height(&json!({ "segments": segments(&[("", 3.0), ("", 1.0)]) }));
    assert_that!((full - blank).abs()).is_less_than(1.0);
    let c = compile(&deck(&json!({ "segments": segments(&[("", 3.0)]) })));
    assert_that!(has_field(&c, "segments/s0/label")).is_true();
    assert_that!(height(&json!({ "segments": [] }))).is_greater_than(10.0);
    assert_that!(height(&json!({}))).is_greater_than(10.0);
}

/// The width of the field `path` of the bar `w` in `c`.
fn width_of(c: &Compiled, path: &str) -> f64 {
    c.layout().fields.iter().find(|f| f.owner == "w" && f.field == path).map_or_else(|| panic!("no {path}"), |f| f.w)
}

/// The width of the label or unit field `name` of a progress bar labelled `label` with unit `unit`.
fn field_width(name: &str, label: &str, unit: &str) -> f64 {
    let c = compile(&deck(
        &json!({ "mode": "progress", "target": 10, "unit": unit, "segments": segments(&[(label, 4.0)]) }),
    ));
    width_of(&c, if name == "unit" { "unit" } else { "segments/s0/label" })
}

/// Each special character is drawn as text in every plain field: it widens its field past the plain text's.
#[rstest]
#[case::hash("#")]
#[case::bracket("]")]
#[case::dollar("$")]
#[case::backtick("`")]
#[case::backslash("\\")]
#[case::asterisk("*")]
fn typst_special_characters_render_as_text(#[case] special: &str) {
    for name in ["label", "unit"] {
        let with =
            |text: &str| if name == "unit" { field_width(name, "Sold", text) } else { field_width(name, text, "k") };
        let plain = if name == "unit" { "pts" } else { "Sold" };
        let (plain_w, odd_w) = (with(plain), with(&format!("{plain}{special}")));
        asserting(&format!("{name} + {special:?}: {odd_w} past {plain_w}")).that(&odd_w).is_greater_than(plain_w + 1.0);
    }
    // In parts mode the label is a field of its own, widened the same way, and both segments still draw.
    let parts = |label: &str| {
        let c = compile(&deck(&json!({ "segments": segments(&[(label, 2.0), ("B", 1.0)]) })));
        assert_that!(top_runs(&c).len()).is_equal_to(2);
        width_of(&c, "segments/s0/label")
    };
    let (plain_w, odd_w) = (parts("Alpha"), parts(&format!("Alpha{special}")));
    asserting(&format!("parts label + {special:?}: {odd_w} past {plain_w}"))
        .that(&odd_w)
        .is_greater_than(plain_w + 1.0);
}

#[test]
fn unit_is_an_editable_field_in_progress_mode_even_empty() {
    let c = compile(&deck(&json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", 4.0)]) })));
    assert_that!(has_field(&c, "unit")).is_true();
}

/// An empty unit takes no width: its field starts at the right edge of the head line, as an
/// absent one does, and stays an empty, editable field.
#[rstest]
#[case::absent(None)]
#[case::empty(Some(""))]
fn an_empty_unit_takes_no_width(#[case] unit: Option<&str>) {
    let mut params = json!({ "mode": "progress", "target": 10, "segments": segments(&[("Sold", 4.0)]) });
    if let Some(u) = unit {
        params["unit"] = json!(u);
    }
    let c = compile(&deck(&params));
    let field = c.layout().fields.iter().find(|f| f.owner == "w" && f.field == "unit");
    let field = field.unwrap_or_else(|| panic!("no unit field"));
    let head = items(&c)[0];
    assert_that!(field.empty).is_true();
    assert_that!((field.x - (head.x + head.w)).abs()).is_less_than(0.5);
}

#[test]
fn the_schema_declares_mode_segments_target_unit_and_grows_fixed() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let bar = registry.get(base::BAR).unwrap_or_else(|| panic!("no {}", base::BAR));
    let param = |name: &str| bar.param(name).unwrap_or_else(|| panic!("no {name}"));
    match &param("mode").ty {
        ParamType::Choice { values } => {
            assert_that!(values.clone()).is_equal_to(vec!["parts".to_string(), "progress".into()]);
        }
        other => panic!("mode is {other:?}"),
    }
    assert_that!(param("mode").default.clone()).is_equal_to(Some(json!("parts")));
    match &param("segments").ty {
        ParamType::List { min, max, .. } => assert_that!((*min, *max)).is_equal_to((1, Some(8))),
        other => panic!("segments is {other:?}"),
    }
    assert_that!(matches!(param("target").ty, ParamType::Number { .. })).is_true();
    assert_that!(matches!(param("unit").ty, ParamType::Plain)).is_true();
    assert_that!(bar.grow).is_equal_to(oku_slides_core::Grow::Fixed);
}

/// A pixel count as a float (counts here are far below `u32::MAX`).
fn px(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}
