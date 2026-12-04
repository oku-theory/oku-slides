//! `soft-shadow` of the library: a smooth shadow or glow that keeps the body's size.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]
mod common;

use std::collections::BTreeMap;

use oku_slides_core::{DECK_VERSION, Deck, PackKind};
use oku_slides_render::{Compiled, PackSet};
use speculoos::prelude::*;

/// One slide whose layout draws `code` (code mode, `t` the tokens), its plain param `title` "Hello".
fn compile(code: &str) -> Compiled {
    let source = format!(
        "#import \"/oku-slides/lib.typ\": widget, field, blank-slide, soft-shadow, params as p\n\
         #let widget = widget(\"s\", category: \"slide\", params: (title: p.plain()), \
         (args, ctx) => blank-slide(id: ctx.id, {{\nlet t = ctx.tokens\n{code}}}))\n"
    );
    let pack = common::pack_of_kind(PackKind::Layouts, "shadow", "shadow", &[("s", &source)]);
    let mut r = common::renderer_with(&PackSet::new(vec![pack]).unwrap_or_else(|e| panic!("{e}")));
    let deck = Deck::from_json(&format!(
        r#"{{"version": {DECK_VERSION},"slides":[{{"id":"s","kind":"shadow/s","params":{{"title":"Hello"}}}}]}}"#
    ))
    .unwrap_or_else(|e| panic!("{e}"));
    r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"))
}

/// The page of [`compile`], 1 px per pt.
fn page(code: &str) -> (Vec<[u8; 4]>, usize) {
    common::pixels(&compile(code))
}

fn at(px: &(Vec<[u8; 4]>, usize), x: usize, y: usize) -> [u8; 4] {
    px.0[y * px.1 + x]
}

/// The red body's box on the page: (left, top, right, bottom), right and bottom exclusive.
fn red_box(px: &(Vec<[u8; 4]>, usize)) -> (usize, usize, usize, usize) {
    let red: Vec<(usize, usize)> =
        px.0.iter().enumerate().filter(|(_, p)| common::is_red(**p)).map(|(i, _)| (i % px.1, i / px.1)).collect();
    let xs = || red.iter().map(|(x, _)| *x);
    let ys = || red.iter().map(|(_, y)| *y);
    let min = |v: Option<usize>| v.unwrap_or_else(|| panic!("no red body on the page"));
    (min(xs().min()), min(ys().min()), min(xs().max()) + 1, min(ys().max()) + 1)
}

fn is_blue(p: [u8; 4]) -> bool {
    p[2] > 200 && p[0] < 80 && p[1] < 160
}

#[test]
fn soft_shadow_darkens_below_the_card_and_fades_without_bands() {
    let px = page(
        "place(dx: 200pt, dy: 150pt, soft-shadow(t, color: black, blur: 20pt, dy: 0pt, opacity: 40%, \
         block(width: 200pt, height: 100pt, fill: red)))\n",
    );
    let (left, top, right, bottom) = red_box(&px);
    assert_that!((right - left, bottom - top)).is_equal_to((200, 100));
    let background = at(&px, 5, 5)[0];
    // One column under the card's middle, from its bottom edge outward past the blur.
    let shade: Vec<u8> = (bottom..bottom + 25).map(|y| at(&px, usize::midpoint(left, right), y)[0]).collect();
    assert_that!(shade[0]).is_less_than(background - 40);
    assert_that!(shade[24]).is_equal_to(background);
    for pair in shade.windows(2) {
        assert_that!(pair[1]).is_greater_than_or_equal_to(pair[0]);
        assert_that!(pair[1] - pair[0]).is_less_than_or_equal_to(16);
    }
}

#[test]
fn soft_shadow_keeps_the_body_size_in_the_flow() {
    let px = page(
        "place(dx: 200pt, dy: 150pt, stack(soft-shadow(t, block(width: 200pt, height: 100pt, fill: red)), \
         block(width: 200pt, height: 20pt, fill: blue)))\n",
    );
    let (left, top, right, bottom) = red_box(&px);
    assert_that!(bottom - top).is_equal_to(100);
    assert_that!(is_blue(at(&px, usize::midpoint(left, right), bottom + 2))).is_true();
}

#[test]
fn soft_shadow_a_body_of_full_height_fills_its_row() {
    let px = page(
        "place(dx: 200pt, dy: 150pt, box(width: 200pt, height: 120pt, soft-shadow(t, \
         block(width: 100%, height: 100%, fill: red))))\n",
    );
    let (left, top, right, bottom) = red_box(&px);
    assert_that!((right - left, bottom - top)).is_equal_to((200, 120));
}

#[test]
fn soft_shadow_glows_in_a_token_color() {
    let px = page(
        "place(dx: 200pt, dy: 150pt, soft-shadow(t, color: \"accent\", blur: 20pt, dy: 0pt, opacity: 60%, \
         block(width: 200pt, height: 100pt, fill: red)))\n",
    );
    let (left, _, right, bottom) = red_box(&px);
    let background = at(&px, 5, 5);
    assert_that!(at(&px, usize::midpoint(left, right), bottom + 1)).is_not_equal_to(background);
}

#[test]
fn soft_shadow_negative_spread_renders_inside_the_body() {
    let px = page(
        "place(dx: 200pt, dy: 150pt, soft-shadow(t, color: black, spread: -8pt, blur: 4pt, radius: 4pt, dy: 0pt, \
         block(width: 200pt, height: 100pt, radius: 4pt, fill: red)))\n",
    );
    let (left, _, right, bottom) = red_box(&px);
    assert_that!(at(&px, usize::midpoint(left, right), bottom + 1)).is_equal_to(at(&px, 5, 5));
}

#[test]
fn soft_shadow_keeps_an_editable_field_of_its_body() {
    let c = compile(
        "place(dx: 200pt, dy: 150pt, soft-shadow(t, block(width: 200pt, inset: 10pt, fill: white, \
         field(ctx, \"title\", args.title))))\n",
    );
    let fields: Vec<_> = c.layout().fields.iter().filter(|f| f.field == "title").collect();
    assert_that!(fields.len()).is_equal_to(1);
    assert_that!(fields[0].x).is_greater_than(300.0);
    assert_that!(fields[0].y).is_greater_than(290.0);
}
