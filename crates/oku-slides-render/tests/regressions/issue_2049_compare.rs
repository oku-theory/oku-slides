//! The judge asked for options set against criteria and got a table of words or loose cards:
//! `base/compare` draws a grid of options (columns) by criteria (rows). A cell holding exactly
//! `✓` or `✗` is drawn as the Lucide icon, any other text (`✓ yes` included) as plain text.
//! The recommended option's column carries the accent edge, the first one only. A missing cell
//! is drawn empty and an extra one is not drawn, never a Typst error; the render lint rule
//! reports both, and several recommended options.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::{DECK_VERSION, Deck, ParamType};
use oku_slides_render::{
    Compiled, FieldBox, Finding, FindingKind, Fonts, ItemBox, LintThresholds, ParamFault, builtin_registry, lint,
};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, color_token, deck_with_data, pixels, renderer, rgb, stroke_token};

/// A content slide `s` whose only block is the compare `w` with `params`.
fn deck(params: &Value) -> Deck {
    deck_with_data(json!({
        "version": DECK_VERSION, "params": { "title": "T" },
        "slides": [{ "id": "s", "kind": essentiel::CONTENT,
            "params": { "blocks": [{ "id": "w", "kind": base::COMPARE, "params": params }] } }]
    }))
}

fn compile(params: &Value) -> Compiled {
    renderer().render(&deck(params), &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"))
}

/// Options `o0`, `o1`… with these names; `recommended` lists the indexes flagged.
fn options(names: &[&str], recommended: &[usize]) -> Value {
    Value::Array(
        names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let mut o = json!({ "id": format!("o{i}"), "name": n });
                if recommended.contains(&i) {
                    o["recommended"] = json!(true);
                }
                o
            })
            .collect(),
    )
}

/// Criteria `c0`, `c1`… labelled and holding these cells (`k0`, `k1`… ids).
fn criteria(rows: &[(&str, &[&str])]) -> Value {
    Value::Array(
        rows.iter()
            .enumerate()
            .map(|(i, (label, cells))| {
                let cells: Vec<Value> =
                    cells.iter().enumerate().map(|(k, v)| json!({ "id": format!("k{k}"), "value": v })).collect();
                json!({ "id": format!("c{i}"), "label": label, "cells": cells })
            })
            .collect(),
    )
}

/// Two options by two criteria, nothing recommended.
fn small() -> Value {
    json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", &["10", "20"]), ("Speed", &["✓", "✗"])]) })
}

fn height(params: &Value) -> f64 {
    box_of(compile(params).layout(), "w").h
}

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

fn items<'a>(c: &'a Compiled, list: &str) -> Vec<&'a ItemBox> {
    c.layout().items.iter().filter(|i| i.owner == "w" && i.list == list).collect()
}

fn field<'a>(c: &'a Compiled, name: &str) -> Option<&'a FieldBox> {
    c.layout().fields.iter().find(|f| f.owner == "w" && f.field == name)
}

fn has_field(c: &Compiled, name: &str) -> bool {
    field(c, name).is_some()
}

/// The cell `value` field of criterion `c`, cell `k`.
fn cell(c: &Compiled, crit: usize, k: usize) -> &FieldBox {
    let name = format!("criteria/c{crit}/cells/k{k}/value");
    field(c, &name).unwrap_or_else(|| panic!("no field {name}"))
}

/// A cell field is square when it holds an icon.
fn square(f: &FieldBox) -> bool {
    (f.w - f.h).abs() < 1.0
}

/// The x range (min, max) of the accent-colored pixels along the top edge of the widget, if any.
fn accent_edge(c: &Compiled) -> Option<(usize, usize)> {
    let b = box_of(c.layout(), "w");
    let (px, width) = pixels(c);
    let accent = [47u8, 95, 179];
    let near = |p: &[u8; 4]| p.iter().zip(accent).all(|(a, b)| a.abs_diff(b) < 8);
    let y = oku_slides_core::num::trunc_usize(b.y.round());
    let mut xs = Vec::new();
    for row in y..y + 3 {
        for x in 0..width {
            if near(&px[row * width + x]) {
                xs.push(x);
            }
        }
    }
    Some((*xs.iter().min()?, *xs.iter().max()?))
}

fn column_of(c: &Compiled, option: usize) -> (f64, f64) {
    let id = format!("o{option}");
    let o = items(c, "options").into_iter().find(|i| i.item == id).unwrap_or_else(|| panic!("no option {id}"));
    (o.x, o.x + o.w)
}

#[test]
fn two_options_by_two_criteria_draw_their_items_and_fields() {
    let c = compile(&small());
    assert_that!(items(&c, "options").len()).is_equal_to(2);
    assert_that!(items(&c, "criteria").len()).is_equal_to(2);
    for f in ["options/o0/name", "options/o1/name", "criteria/c0/label", "criteria/c1/label"] {
        asserting(f).that(&has_field(&c, f)).is_true();
    }
    assert_that!(items(&c, "criteria/c0/cells").len()).is_equal_to(2);
    for (crit, k) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let f = cell(&c, crit, k);
        assert_that!(f.w).is_greater_than(0.0);
    }
}

#[test]
fn four_options_by_eight_criteria_render() {
    let cells: [&str; 4] = ["a", "b", "c", "d"];
    let labels = ["l0", "l1", "l2", "l3", "l4", "l5", "l6", "l7"];
    let rows: Vec<(&str, &[&str])> = labels.iter().map(|l| (*l, &cells[..])).collect();
    let params = json!({ "options": options(&["A", "B", "C", "D"], &[2]), "criteria": criteria(&rows) });
    let c = compile(&params);
    assert_that!(items(&c, "options").len()).is_equal_to(4);
    assert_that!(items(&c, "criteria").len()).is_equal_to(8);
    assert_that!(items(&c, "criteria/c7/cells").len()).is_equal_to(4);
    let (x0, x1, x3) = (column_of(&c, 0), column_of(&c, 1), column_of(&c, 3));
    assert_that!(x1.0 > x0.0 && x3.0 > x1.0).is_true();
    assert_that!(((x0.1 - x0.0) - (x3.1 - x3.0)).abs()).is_less_than(1.0);
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn only_an_exact_check_or_cross_is_an_icon() {
    let params = json!({ "options": options(&["A", "B"], &[]),
        "criteria": criteria(&[("Check", &["✓", "✗"]), ("Padded", &[" ✓ ", "\t✗\n"]), ("Text", &["✓ yes", "✗ no"])]) });
    let c = compile(&params);
    for (crit, k) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        asserting(&format!("criterion {crit} cell {k} is an icon")).that(&square(cell(&c, crit, k))).is_true();
    }
    for k in 0..2 {
        let f = cell(&c, 2, k);
        asserting("text cell is wider than tall").that(&(f.w > f.h + 4.0)).is_true();
    }
    // The check and the cross icons draw differently from each other.
    let (a, b) = (cell(&c, 0, 0), cell(&c, 0, 1));
    assert_that!(same_size(a, b)).is_true();
}

fn same_size(a: &FieldBox, b: &FieldBox) -> bool {
    (a.w - b.w).abs() < 0.5 && (a.h - b.h).abs() < 0.5
}

#[test]
fn a_check_and_a_cross_cell_draw_different_pixels() {
    let ticks = compile(&json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("P", &["✓", "✓"])]) }));
    let mixed = compile(&json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("P", &["✓", "✗"])]) }));
    assert_that!(pixels(&ticks).0 == pixels(&mixed).0).is_false();
}

#[test]
fn a_rule_under_the_header_and_each_criterion_row_in_the_rule_color() {
    let c = compile(&small());
    let (color, thickness) = (color_token("rule"), stroke_token("rule"));
    // One rule path per row, the header's included, and none else on the slide: the widget draws them all.
    let svg = c.svg(0).unwrap_or_else(|e| panic!("{e}")).to_lowercase();
    assert_that!(svg.matches(&format!("stroke=\"{color}\"")).count()).is_equal_to(3);
    assert_that!(svg.contains(&format!("stroke-width=\"{thickness}\""))).is_true();
    // A rule is centered on the bottom of its row: the header's on the first criterion's top, the next on the
    // second's, each fully covering the pixel rows it spans and nothing drawn between two rules.
    let b = box_of(c.layout(), "w");
    let (px, width) = pixels(&c);
    let at = |y: usize| px[y * width + oku_slides_core::num::trunc_usize(b.x.round()) + 3];
    let ruled = |p: [u8; 4]| p[..3].iter().zip(rgb(&color)).all(|(a, b)| a.abs_diff(b) < 4);
    let rows = items(&c, "criteria");
    let bottoms: Vec<f64> = rows.iter().map(|r| r.y).collect();
    assert_that!(bottoms.len()).is_equal_to(2);
    for y in &bottoms {
        let (first, last) = (
            oku_slides_core::num::trunc_usize((y - thickness / 2.0).ceil()),
            oku_slides_core::num::trunc_usize((y + thickness / 2.0).floor()),
        );
        assert_that!(last).is_greater_than(first);
        for row in first..last {
            asserting(&format!("row {row} of the rule at {y} is in the rule color")).that(&ruled(at(row))).is_true();
        }
    }
    let inside = oku_slides_core::num::trunc_usize(bottoms[0].ceil()) + 4
        ..oku_slides_core::num::trunc_usize(bottoms[1].floor()) - 3;
    for row in inside {
        asserting(&format!("row {row} between two rules is not ruled")).that(&ruled(at(row))).is_false();
    }
}

#[test]
fn short_and_long_cells_rows() {
    let short = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", &["1", "2"])]) });
    let long_text = "A long cell text that wraps over several lines in its narrow column of the comparison";
    let long = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", &[long_text, "2"])]) });
    assert_that!(height(&long)).is_greater_than(height(&short) + 10.0);
}

#[test]
fn no_recommended_option_has_no_accent_edge() {
    let c = compile(&small());
    assert_that!(accent_edge(&c)).is_none();
}

#[test]
fn the_recommended_option_has_the_accent_edge_over_its_column() {
    let mut params = small();
    params["options"] = options(&["A", "B"], &[1]);
    let c = compile(&params);
    let (lo, hi) = accent_edge(&c).unwrap_or_else(|| panic!("no accent edge"));
    let (x0, x1) = column_of(&c, 1);
    assert_that!(px(lo)).is_greater_than(x0 - 2.0);
    assert_that!(px(hi)).is_less_than(x1 + 2.0);
    assert_that!(px(hi - lo)).is_greater_than((x1 - x0) * 0.8);
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn several_recommended_options_highlight_the_first_and_are_a_finding() {
    let mut first_only = small();
    first_only["options"] = options(&["A", "B"], &[0]);
    let mut both = small();
    both["options"] = options(&["A", "B"], &[0, 1]);
    let (cf, cb) = (compile(&first_only), compile(&both));
    assert_that!(accent_edge(&cb)).is_equal_to(accent_edge(&cf));
    assert_that!(pixels(&cb).0 == pixels(&cf).0).is_true();
    assert_that!(param_findings(&both))
        .is_equal_to(vec![finding("options", ParamFault::SeveralRecommended { count: 2 })]);
    assert_that!(param_findings(&first_only)).is_empty();
}

#[rstest]
#[case::missing(&["1"], ParamFault::MissingCells { found: 1, expected: 2 })]
#[case::none(&[], ParamFault::MissingCells { found: 0, expected: 2 })]
#[case::extra(&["1", "2", "3"], ParamFault::ExtraCells { found: 3, expected: 2 })]
fn a_wrong_cell_count_is_a_finding(#[case] cells: &[&str], #[case] fault: ParamFault) {
    let params = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", cells)]) });
    assert_that!(param_findings(&params)).is_equal_to(vec![finding("criteria", fault)]);
}

#[test]
fn a_missing_cell_is_drawn_empty_and_keeps_the_layout() {
    let full = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", &["1", "2"])]) });
    let missing = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", &["1"])]) });
    assert_that!((height(&full) - height(&missing)).abs()).is_less_than(1.0);
    let c = compile(&missing);
    assert_that!(has_field(&c, "criteria/c0/cells/k0/value")).is_true();
    assert_that!(items(&c, "criteria/c0/cells").len()).is_equal_to(1);
}

#[test]
fn an_extra_cell_is_not_drawn() {
    let exact = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", &["1", "2"])]) });
    let extra = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("Price", &["1", "2", "3"])]) });
    let (ce, cx) = (compile(&exact), compile(&extra));
    assert_that!(pixels(&ce).0 == pixels(&cx).0).is_true();
    assert_that!(has_field(&cx, "criteria/c0/cells/k2/value")).is_false();
    assert_that!(items(&cx, "criteria/c0/cells").len()).is_equal_to(2);
}

#[test]
fn a_valid_compare_has_no_finding() {
    assert_that!(param_findings(&small())).is_empty();
}

#[test]
fn empty_values_keep_the_layout_and_stay_editable() {
    let full = small();
    let blank = json!({
        "options": [{ "id": "o0" }, { "id": "o1", "name": "" }],
        "criteria": [
            { "id": "c0", "cells": [{ "id": "k0" }, { "id": "k1", "value": "" }] },
            { "id": "c1", "label": "", "cells": [{ "id": "k0", "value": "" }, { "id": "k1" }] },
        ],
    });
    assert_that!((height(&full) - height(&blank)).abs()).is_less_than(1.0);
    let c = compile(&blank);
    for f in [
        "options/o0/name",
        "options/o1/name",
        "criteria/c0/label",
        "criteria/c1/label",
        "criteria/c0/cells/k0/value",
        "criteria/c1/cells/k1/value",
    ] {
        asserting(f).that(&has_field(&c, f)).is_true();
    }
}

#[test]
fn empty_lists_keep_one_item_height() {
    assert_that!(height(&json!({}))).is_greater_than(10.0);
    let no_criteria = json!({ "options": options(&["A", "B"], &[]), "criteria": [] });
    let one = json!({ "options": options(&["A", "B"], &[]), "criteria": criteria(&[("P", &["1", "2"])]) });
    assert_that!((height(&no_criteria) - height(&one)).abs()).is_less_than(1.0);
    let no_options = json!({ "options": [], "criteria": criteria(&[("P", &[])]) });
    assert_that!(height(&no_options)).is_greater_than(10.0);
}

#[test]
fn typst_special_characters_render_as_text() {
    let params = json!({
        "options": options(&["#a ] $x$ `b` \\", "c*d_e"], &[0]),
        "criteria": criteria(&[("#l ] $y `z`", &["#v $", "] ` \\"])]),
    });
    let c = compile(&params);
    for f in ["options/o0/name", "criteria/c0/label", "criteria/c0/cells/k0/value", "criteria/c0/cells/k1/value"] {
        asserting(f).that(&has_field(&c, f)).is_true();
    }
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn the_schema_declares_options_criteria_with_nested_cells_and_grows_fit() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let compare = registry.get(base::COMPARE).unwrap_or_else(|| panic!("no {}", base::COMPARE));
    let param = |name: &str| compare.param(name).unwrap_or_else(|| panic!("no {name}"));
    match &param("options").ty {
        ParamType::List { min, max, item, .. } => {
            assert_that!((*min, *max)).is_equal_to((2, Some(4)));
            let cols: Vec<(&str, bool)> =
                item.iter().map(|c| (c.name.as_str(), matches!(c.ty, ParamType::Plain))).collect();
            assert_that!(cols).is_equal_to(vec![("name", true), ("recommended", false)]);
            assert_that!(matches!(item[1].ty, ParamType::Flag)).is_true();
        }
        other => panic!("options is {other:?}"),
    }
    match &param("criteria").ty {
        ParamType::List { min, max, item, .. } => {
            assert_that!((*min, *max)).is_equal_to((1, Some(8)));
            assert_that!(item[0].name.as_str()).is_equal_to("label");
            assert_that!(matches!(item[0].ty, ParamType::Plain)).is_true();
            assert_that!(item[1].name.as_str()).is_equal_to("cells");
            match &item[1].ty {
                ParamType::List { item, .. } => {
                    assert_that!(item.len()).is_equal_to(1);
                    assert_that!(item[0].name.as_str()).is_equal_to("value");
                    assert_that!(matches!(item[0].ty, ParamType::Plain)).is_true();
                }
                other => panic!("cells is {other:?}"),
            }
        }
        other => panic!("criteria is {other:?}"),
    }
    assert_that!(compare.grow).is_equal_to(oku_slides_core::Grow::Fit);
}

/// A pixel count as a float (counts here are far below `u32::MAX`).
fn px(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}
