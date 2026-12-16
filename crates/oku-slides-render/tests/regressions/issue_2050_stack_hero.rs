//! The judge asked for a bento: one card larger than its neighbours in a grid. `base/stack`
//! drew only equal cells. In grid mode, `hero` now makes the first child span two columns
//! (`wide`), two rows (`tall`) or both (`big`), the other children flowing around it; `wide`
//! and `big` on a single column draw it one cell large and raise a lint finding. A deck
//! without `hero` keeps the equal-cell grid
//! (`deck_without_hero_keeps_the_equal_cell_grid`).

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::num::count_f64;
use oku_slides_core::{DECK_VERSION, Deck};
use oku_slides_render::{Compiled, ElementBox, Finding, FindingKind, LintThresholds, ParamFault, lint};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, deck_with_data, renderer, space_token};

const LOREM: &str = "Teams ship weekly, measure adoption per feature and retire what nobody uses within a quarter.";

/// A card `id` whose body holds `paragraphs` copies of a long sentence.
fn card(id: &str, paragraphs: usize) -> Value {
    let body: Vec<Value> = (0..paragraphs).map(|_| json!({ "runs": [{ "t": LOREM }] })).collect();
    json!({ "id": id, "kind": base::CARD, "params": { "title": format!("Card {id}"), "body": body } })
}

/// Cards `c0`… of `paragraphs` each.
fn cards(paragraphs: &[usize]) -> Vec<Value> {
    paragraphs.iter().enumerate().map(|(i, p)| card(&format!("c{i}"), *p)).collect()
}

fn ids(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("c{i}")).collect()
}

/// A stack `st` of `children` with `params`.
fn stack(params: &Value, children: Vec<Value>) -> Value {
    let mut p = params.clone();
    p["children"] = Value::Array(children);
    json!({ "id": "st", "kind": base::STACK, "params": p })
}

/// `inner` alone in a rows stack: it sits outside a region of fixed height.
fn nested(inner: &Value) -> Value {
    json!({ "id": "out", "kind": base::STACK, "params": { "layout": "rows", "children": [inner] } })
}

/// A content slide `s` whose blocks are `blocks`.
fn deck(blocks: &Value) -> Deck {
    deck_with_data(json!({
        "version": DECK_VERSION, "params": { "title": "T" },
        "slides": [{ "id": "s", "kind": essentiel::CONTENT, "params": { "title": "Title", "blocks": blocks } }]
    }))
}

fn compile(deck: &Deck) -> Compiled {
    renderer().render(deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"))
}

/// The boxes of the first `n` cards once `blocks` are laid out.
fn boxes(blocks: &Value, n: usize) -> Vec<ElementBox> {
    let c = compile(&deck(blocks));
    ids(n).iter().map(|id| box_of(c.layout(), id).clone()).collect()
}

/// The param findings of `blocks`.
fn param_findings(blocks: &Value) -> Vec<Finding> {
    let d = deck(blocks);
    let mut r = renderer();
    let c = r.render(&d, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    lint(&d, r.lists(), c.layout(), r.registry(), &LintThresholds::DEFAULT, None)
        .into_iter()
        .filter(|f| matches!(f.kind, FindingKind::Param { .. }))
        .collect()
}

fn span_finding(columns: usize) -> Finding {
    Finding {
        slide: "s".into(),
        element: Some("st".into()),
        kind: FindingKind::Param { param: "hero".into(), fault: ParamFault::SpanColumns { span: 2, columns } },
    }
}

fn describe(b: &[ElementBox]) -> String {
    b.iter().map(|b| format!("({:.1},{:.1} {:.1}x{:.1})", b.x, b.y, b.w, b.h)).collect::<Vec<_>>().join(" ")
}

/// Bottom and right edges of a box.
fn bottom(b: &ElementBox) -> f64 {
    b.y + b.h
}
fn right(b: &ElementBox) -> f64 {
    b.x + b.w
}

/// The bento: a `big` first card and four cards in a three-column grid. The hero takes the
/// top-left 2x2 block, two cards fill the third column beside it, two the row under it.
#[test]
fn bento_big_hero_spans_two_columns_and_two_rows() {
    let blocks = json!([stack(&json!({ "layout": "grid", "count": 3, "hero": "big" }), cards(&[0, 0, 0, 0, 0]))]);
    let b = boxes(&blocks, 5);
    let at = describe(&b);
    let (hero, c1, c2, c3, c4) = (&b[0], &b[1], &b[2], &b[3], &b[4]);
    // Beside the hero, one above the other.
    asserting(&at).that(&c1.x).is_greater_than(right(hero));
    asserting(&at).that(&c1.y).is_close_to(hero.y, 0.5);
    asserting(&at).that(&c2.x).is_close_to(c1.x, 0.5);
    asserting(&at).that(&c2.y).is_greater_than(bottom(c1));
    asserting(&at).that(&bottom(c2)).is_close_to(bottom(hero), 0.5);
    // Under it, side by side, spanning its width.
    asserting(&at).that(&c3.y).is_greater_than(bottom(hero));
    asserting(&at).that(&c3.x).is_close_to(hero.x, 0.5);
    asserting(&at).that(&c4.y).is_close_to(c3.y, 0.5);
    asserting(&at).that(&right(c4)).is_close_to(right(hero), 0.5);
    // Three equal rows and columns: every small cell is one share.
    for c in [c2, c3, c4] {
        asserting(&at).that(&c.w).is_close_to(c1.w, 0.5);
        asserting(&at).that(&c.h).is_close_to(c1.h, 0.5);
    }
    assert_that!(param_findings(&blocks)).is_empty();
}

#[test]
fn wide_hero_takes_the_first_row_of_two_columns() {
    let blocks = json!([stack(&json!({ "layout": "grid", "count": 2, "hero": "wide" }), cards(&[0, 0, 0]))]);
    let b = boxes(&blocks, 3);
    let at = describe(&b);
    let (hero, c1, c2) = (&b[0], &b[1], &b[2]);
    asserting(&at).that(&hero.x).is_close_to(c1.x, 0.5);
    asserting(&at).that(&right(hero)).is_close_to(right(c2), 0.5);
    asserting(&at).that(&c1.y).is_greater_than(bottom(hero));
    asserting(&at).that(&c2.y).is_close_to(c1.y, 0.5);
    asserting(&at).that(&hero.h).is_close_to(c1.h, 0.5);
    assert_that!(param_findings(&blocks)).is_empty();
}

#[test]
fn tall_hero_takes_the_first_column_of_two_rows() {
    let blocks = json!([stack(&json!({ "layout": "grid", "count": 2, "hero": "tall" }), cards(&[0, 0, 0]))]);
    let b = boxes(&blocks, 3);
    let at = describe(&b);
    let (hero, c1, c2) = (&b[0], &b[1], &b[2]);
    asserting(&at).that(&hero.y).is_close_to(c1.y, 0.5);
    asserting(&at).that(&bottom(hero)).is_close_to(bottom(c2), 0.5);
    asserting(&at).that(&c1.x).is_greater_than(right(hero));
    asserting(&at).that(&c2.x).is_close_to(c1.x, 0.5);
    asserting(&at).that(&c2.y).is_greater_than(bottom(c1));
    asserting(&at).that(&hero.w).is_close_to(c1.w, 0.5);
    assert_that!(param_findings(&blocks)).is_empty();
}

/// `tall` needs no second column: on one, the hero spans the first two rows.
#[test]
fn tall_hero_on_one_column_spans_two_rows_without_a_finding() {
    let blocks = json!([stack(&json!({ "layout": "grid", "count": 1, "hero": "tall" }), cards(&[0, 0]))]);
    let b = boxes(&blocks, 2);
    let at = describe(&b);
    asserting(&at).that(&b[1].y).is_greater_than(bottom(&b[0]));
    asserting(&at).that(&b[0].h).is_greater_than(1.9 * b[1].h);
    assert_that!(param_findings(&blocks)).is_empty();
}

/// Shared case of the Typst fallback and the Rust rule: `big` (and `wide`) with `count: 1`
/// draws the first child one cell large, as `none` does, and raises a finding.
#[test]
fn big_or_wide_on_one_column_draws_one_cell_and_a_finding() {
    let none = boxes(&json!([stack(&json!({ "layout": "grid", "count": 1 }), cards(&[0, 0, 0]))]), 3);
    for hero in ["big", "wide"] {
        let blocks = json!([stack(&json!({ "layout": "grid", "count": 1, "hero": hero }), cards(&[0, 0, 0]))]);
        asserting(hero).that(&boxes(&blocks, 3)).is_equal_to(none.clone());
        asserting(hero).that(&param_findings(&blocks)).is_equal_to(vec![span_finding(1)]);
    }
}

/// The hero is the first child: removing another one never moves it.
#[test]
fn removing_another_child_keeps_the_hero_in_place() {
    let params = json!({ "layout": "grid", "count": 3, "hero": "big" });
    let five = boxes(&json!([stack(&params, cards(&[0, 0, 0, 0, 0]))]), 1);
    let mut children = cards(&[0, 0, 0, 0, 0]);
    children.remove(2);
    let four = boxes(&json!([stack(&params, children)]), 1);
    assert_that!(four[0]).is_equal_to(five[0].clone());
}

/// Outside a region of fixed height the rows keep their tallest card's height; a tall hero
/// longer than its two rows grows the second one, and the next row starts under it.
#[test]
fn nested_tall_hero_keeps_the_next_row_under_it() {
    for align in ["auto", "stretch", "start", "center"] {
        let inner =
            stack(&json!({ "layout": "grid", "count": 2, "hero": "tall", "align": align }), cards(&[6, 0, 0, 0]));
        let b = boxes(&json!([nested(&inner)]), 4);
        let at = format!("{align}: {}", describe(&b));
        let (hero, c1, c2, c3) = (&b[0], &b[1], &b[2], &b[3]);
        asserting(&at).that(&c1.x).is_greater_than(right(hero));
        asserting(&at).that(&c2.y).is_greater_than(bottom(c1));
        asserting(&at).that(&c3.x).is_close_to(hero.x, 0.5);
        asserting(&at).that(&c3.y).is_greater_than(bottom(hero));
        asserting(&at).that(&c3.y).is_greater_than(bottom(c2));
    }
}

#[test]
fn hero_outside_grid_mode_is_ignored_without_a_finding() {
    for layout in ["columns", "rows"] {
        let with = json!([stack(&json!({ "layout": layout, "hero": "big" }), cards(&[1, 2, 0]))]);
        let without = json!([stack(&json!({ "layout": layout }), cards(&[1, 2, 0]))]);
        asserting(layout).that(&boxes(&with, 3)).is_equal_to(boxes(&without, 3));
        asserting(layout).that(&param_findings(&with)).is_empty();
    }
}

/// The own height of each card of `paragraphs`: a columns row of `count` of them, outside a
/// region of fixed height, laid out one row at a time.
fn own_heights(paragraphs: &[usize], count: usize) -> Vec<f64> {
    let mut out = Vec::new();
    for row in paragraphs.chunks(count) {
        // A short last row is padded so its cards keep the width of a grid column.
        let mut padded = row.to_vec();
        padded.resize(count, 0);
        let inner = stack(&json!({ "layout": "columns" }), cards(&padded));
        out.extend(boxes(&json!([nested(&inner)]), row.len()).iter().map(|b| b.h));
    }
    out
}

/// A deck saved before `hero` existed draws the equal-cell grid, with `hero` absent and set
/// to `none`, for cards of unequal heights: each sits at the column `count` equal widths and
/// the stack's gap give it. Where every row fits an equal share of a region of fixed height,
/// the rows take those shares; otherwise (and outside such a region) each row is its
/// tallest card's height, the next one a gap under it, and cards keep their own height.
#[test]
fn deck_without_hero_keeps_the_equal_cell_grid() {
    let gap = space_token("lg");
    // Paragraphs per card: the first case overflows an equal row share, the second fits it.
    for (count, paragraphs) in [(2usize, vec![1, 2, 4, 1]), (3, vec![0, 1, 0, 1, 0])] {
        let n = paragraphs.len();
        let own = own_heights(&paragraphs[..n], count);
        let row_h: Vec<f64> = own.chunks(count).map(|r| r.iter().fold(0.0, |m: f64, h| m.max(*h))).collect();
        asserting(&format!("{own:?}")).that(&(row_h[0] > own[0] + 20.0)).is_true();
        for hero in [None, Some("none")] {
            for wrap in [false, true] {
                let mut params = json!({ "layout": "grid", "count": count });
                if let Some(h) = hero {
                    params["hero"] = json!(h);
                }
                let st = stack(&params, cards(&paragraphs[..n]));
                let blocks = if wrap { json!([nested(&st)]) } else { json!([st]) };
                let c = compile(&deck(&blocks));
                let whole = box_of(c.layout(), "st").clone();
                let b: Vec<ElementBox> = ids(n).iter().map(|id| box_of(c.layout(), id).clone()).collect();
                let at = format!("count {count} hero {hero:?} nested {wrap}: {}", describe(&b));
                let cell = (whole.w - gap * count_f64(count - 1)) / count_f64(count);
                let rows = n.div_ceil(count);
                let share = (whole.h - gap * count_f64(rows - 1)) / count_f64(rows);
                let fits = !wrap && row_h.iter().all(|h| *h <= share);
                let mut top = whole.y;
                for (r, row) in b.chunks(count).enumerate() {
                    for (k, bx) in row.iter().enumerate() {
                        let i = r * count + k;
                        asserting(&at).that(&bx.w).is_close_to(cell, 0.5);
                        asserting(&at).that(&bx.x).is_close_to(whole.x + count_f64(k) * (cell + gap), 0.5);
                        asserting(&at).that(&bx.y).is_close_to(top, 0.5);
                        asserting(&at).that(&bx.h).is_close_to(if fits { share } else { own[i] }, 0.5);
                    }
                    top += if fits { share } else { row_h[r] } + gap;
                }
            }
        }
    }
}
