//! The judge asked for a flow with branches (two sources feeding one step, one step feeding
//! two) and got a linear process or loose cards: `base/flow` draws nodes and arrows. Depth is
//! the longest path from the sources, columns by depth, nodes in declaration order within a
//! column, every box the same size on a uniform grid. A link it cannot draw honestly (an
//! unknown endpoint, a self-link, a duplicate, one closing a cycle) and a repeated node key
//! are left out, never a Typst error, and the render lint rule reports each one: both apply
//! the same rule, so a rendering with a dropped link equals the one without it.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::{DECK_VERSION, Deck, ParamType};
use oku_slides_render::{
    Compiled, Finding, FindingKind, Fonts, ItemBox, LintThresholds, ParamFault, builtin_registry, lint,
};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{
    blank_with_element, box_of, color_columns, color_token, deck_with_data, pixels, renderer, space_token, token_size,
};

/// A content slide `s` whose only block is the flow `w` with `params`.
fn deck(params: &Value) -> Deck {
    deck_with_data(json!({
        "version": DECK_VERSION, "params": { "title": "T" },
        "slides": [{ "id": "s", "kind": essentiel::CONTENT,
            "params": { "blocks": [{ "id": "w", "kind": base::FLOW, "params": params }] } }]
    }))
}

fn compile(params: &Value) -> Compiled {
    renderer().render(&deck(params), &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"))
}

/// Nodes `n0`, `n1`… with these keys, titled by their key.
fn nodes(keys: &[&str]) -> Value {
    Value::Array(
        keys.iter()
            .enumerate()
            .map(|(i, k)| json!({ "id": format!("n{i}"), "key": k, "title": k.to_uppercase() }))
            .collect(),
    )
}

/// Links `l0`, `l1`… between these keys.
fn links(pairs: &[(&str, &str)]) -> Value {
    Value::Array(
        pairs.iter().enumerate().map(|(i, (f, t))| json!({ "id": format!("l{i}"), "from": f, "to": t })).collect(),
    )
}

fn flow(keys: &[&str], pairs: &[(&str, &str)]) -> Value {
    json!({ "nodes": nodes(keys), "links": links(pairs) })
}

/// The param findings of the flow `w`, sorted as `lint` sorts them.
fn param_findings(params: &Value) -> Vec<Finding> {
    let d = deck(params);
    let mut r = renderer();
    let c = r.render(&d, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    lint(&d, r.lists(), c.layout(), &LintThresholds::DEFAULT, None)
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

fn link_fault(fault: ParamFault) -> Finding {
    finding("links", fault)
}

fn pair(from: &str, to: &str) -> (String, String) {
    (from.to_owned(), to.to_owned())
}

/// The node item boxes of `w`, by item id.
fn items(c: &Compiled) -> BTreeMap<String, ItemBox> {
    c.layout()
        .items
        .iter()
        .filter(|i| i.owner == "w" && i.list == "nodes")
        .map(|i| (i.item.clone(), i.clone()))
        .collect()
}

fn has_field(c: &Compiled, name: &str) -> bool {
    c.layout().fields.iter().any(|f| f.owner == "w" && f.field == name)
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.5
}

/// The node boxes all have one size.
fn uniform(c: &Compiled) -> bool {
    let boxes: Vec<ItemBox> = items(c).into_values().collect();
    boxes.windows(2).all(|w| same(w[0].w, w[1].w) && same(w[0].h, w[1].h))
}

#[test]
fn a_chain_draws_one_row_left_to_right_with_equal_steps() {
    let params = flow(&["a", "b", "c"], &[("a", "b"), ("b", "c")]);
    let c = compile(&params);
    let it = items(&c);
    let (a, b, cc) = (&it["n0"], &it["n1"], &it["n2"]);
    assert_that!(it.len()).is_equal_to(3);
    assert_that!(same(a.y, b.y) && same(b.y, cc.y)).is_true();
    assert_that!(a.x < b.x && b.x < cc.x).is_true();
    assert_that!(same(b.x - a.x, cc.x - b.x)).is_true();
    assert_that!(uniform(&c)).is_true();
    // The arrows fill the gaps between the boxes.
    assert_that!(pixels(&c).0).is_not_equal_to(pixels(&compile(&flow(&["a", "b", "c"], &[]))).0);
    assert_that!(param_findings(&params)).is_empty();
    for f in ["nodes/n0/title", "nodes/n0/detail", "nodes/n2/title"] {
        asserting(f).that(&has_field(&c, f)).is_true();
    }
}

#[test]
fn a_convergence_puts_both_sources_in_the_first_column_and_draws_both_arrows() {
    let params = flow(&["a", "b", "c"], &[("a", "c"), ("b", "c")]);
    let c = compile(&params);
    let it = items(&c);
    let (a, b, cc) = (&it["n0"], &it["n1"], &it["n2"]);
    assert_that!(same(a.x, b.x) && b.y > a.y).is_true();
    assert_that!(cc.x > a.x && same(cc.y, a.y)).is_true();
    assert_that!(uniform(&c)).is_true();
    for kept in [[("a", "c")], [("b", "c")]] {
        assert_that!(pixels(&c).0).is_not_equal_to(pixels(&compile(&flow(&["a", "b", "c"], &kept))).0);
    }
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn a_split_puts_both_targets_in_the_second_column_and_draws_both_arrows() {
    let params = flow(&["a", "b", "c"], &[("a", "b"), ("a", "c")]);
    let c = compile(&params);
    let it = items(&c);
    let (a, b, cc) = (&it["n0"], &it["n1"], &it["n2"]);
    assert_that!(b.x > a.x && same(b.x, cc.x)).is_true();
    assert_that!(same(b.y, a.y) && cc.y > b.y).is_true();
    for kept in [[("a", "b")], [("a", "c")]] {
        assert_that!(pixels(&c).0).is_not_equal_to(pixels(&compile(&flow(&["a", "b", "c"], &kept))).0);
    }
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn a_skip_level_link_draws_and_its_target_takes_the_longest_path_column() {
    let keys = ["a", "x", "b", "c"];
    let params = flow(&keys, &[("a", "b"), ("b", "c"), ("x", "c")]);
    let c = compile(&params);
    let it = items(&c);
    let (a, x, b, cc) = (&it["n0"], &it["n1"], &it["n2"], &it["n3"]);
    assert_that!(same(a.x, x.x) && x.y > a.y).is_true();
    assert_that!(b.x > a.x && cc.x > b.x).is_true();
    assert_that!(same(cc.x - b.x, b.x - a.x)).is_true();
    let without = compile(&flow(&keys, &[("a", "b"), ("b", "c")]));
    assert_that!(pixels(&c).0).is_not_equal_to(pixels(&without).0);
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn a_same_row_skip_link_is_routed_above_the_boxes_and_shows() {
    // Straight, `a→c` would lie on `a→b→c` and under `b`: it runs in a lane above the row.
    let keys = ["a", "b", "c"];
    let params = flow(&keys, &[("a", "b"), ("b", "c"), ("a", "c")]);
    let c = compile(&params);
    let chain = compile(&flow(&keys, &[("a", "b"), ("b", "c")]));
    assert_that!(pixels(&c).0).is_not_equal_to(pixels(&chain).0);
    let (it, ic) = (items(&c), items(&chain));
    assert_that!(same(it["n0"].y, it["n1"].y) && same(it["n1"].y, it["n2"].y)).is_true();
    // The lane reserved above the row moves the row down (pixels alone differ by anti-aliasing).
    assert_that!(it["n0"].y).is_greater_than(ic["n0"].y + 5.0);
    for n in ["n0", "n1", "n2"] {
        asserting(n).that(&same(it[n].x, ic[n].x)).is_true();
    }
    assert_that!(uniform(&c)).is_true();
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn routed_skip_links_from_one_source_and_across_rows_render() {
    let keys = ["a", "b", "c", "d", "x"];
    let base = [("a", "b"), ("b", "c"), ("c", "d"), ("x", "b")];
    let params = flow(&keys, &[base.as_slice(), &[("a", "c"), ("a", "d"), ("x", "d")]].concat());
    let c = compile(&params);
    assert_that!(items(&c).len()).is_equal_to(5);
    assert_that!(pixels(&c).0).is_not_equal_to(pixels(&compile(&flow(&keys, &base))).0);
    assert_that!(param_findings(&params)).is_empty();
}

/// The middles, in pt from the page's left edge, of the accent lines crossing the rectangle
/// `x` × `y` of the page.
fn accent_lines(c: &Compiled, x: (f64, f64), y: (f64, f64)) -> Vec<f64> {
    let middle = |(first, last): (usize, usize)| oku_slides_core::num::count_f64(first + last + 1) / 2.0;
    color_columns(c, &color_token("accent"), x, y).into_iter().map(middle).collect()
}

/// Half the height of an arrowhead (0.6 × the `small` size), in pt.
fn half_head() -> f64 {
    0.3 * token_size("small")
}

/// The accent lines in the column gap left of `right`, along the top half of the row of `top`
/// (above its middle and the arrowheads there, where only routed links climb or drop).
fn gap_lines(c: &Compiled, right: &ItemBox, top: &ItemBox) -> Vec<f64> {
    let gx = space_token("lg");
    accent_lines(c, (right.x - gx, right.x), (top.y + 2.0, top.y + top.h / 2.0 - half_head() - 2.0))
}

/// The lines lie strictly inside the column gap left of `right`, one at its middle and the
/// others, shifted by their slot, left of it.
fn inside_gap_one_at_middle(lines: &[f64], right: &ItemBox) -> bool {
    let (gx, mid) = (space_token("lg"), right.x - space_token("lg") / 2.0);
    let at_mid = |l: f64| (l - mid).abs() <= 1.5;
    lines.iter().all(|&l| l > right.x - gx + 1.0 && (at_mid(l) || l < mid - 1.5))
        && lines.iter().filter(|&&l| at_mid(l)).count() == 1
}

#[test]
fn a_routed_link_to_a_lower_row_leaves_its_source_top_and_drops_in_the_gap_before_its_target() {
    // a→t skips b's column and lands a row lower: up from two thirds of a's top edge, across
    // the lane above row 0, down the middle of the gap before t's column to t's middle, and
    // into t's left edge (where u→t arrives too), never onto its top edge.
    let keys = ["a", "b", "c", "u", "t"];
    let pairs = [("a", "b"), ("b", "c"), ("a", "u"), ("u", "t"), ("a", "t")];
    let c = compile(&flow(&keys, &pairs));
    let it = items(&c);
    let (a, b, cc, t) = (&it["n0"], &it["n1"], &it["n2"], &it["n4"]);
    assert_that!(same(t.x, cc.x) && t.y > cc.y && same(it["n3"].y, t.y)).is_true();
    let (gx, stem) = (space_token("lg"), space_token("md") / 2.0);
    // Below its track, above a: one climb, at two thirds of a's width.
    let climb = accent_lines(&c, (a.x, a.x + a.w), (a.y - stem, a.y - 2.0));
    assert_that!(climb.len()).is_equal_to(1);
    assert_that!((climb[0] - (a.x + 2.0 * a.w / 3.0)).abs()).is_less_than_or_equal_to(1.5);
    // In the gap before t's column, beside row 0 and on down to the arrowheads at t's middle:
    // one drop, at the gap's middle.
    let drop = gap_lines(&c, t, b);
    assert_that!(drop.len()).is_equal_to(1);
    assert_that!(inside_gap_one_at_middle(&drop, t)).is_true();
    let lower = accent_lines(&c, (t.x - gx, t.x), (b.y + b.h + 2.0, t.y + t.h / 2.0 - half_head() - 2.0));
    assert_that!(lower).is_equal_to(drop);
    // Nothing comes down onto t's top edge.
    assert_that!(accent_lines(&c, (t.x, t.x + t.w), (cc.y + cc.h + 2.0, t.y - 2.0))).is_empty();
    assert_that!(param_findings(&flow(&keys, &pairs))).is_empty();
}

#[test]
fn two_routed_links_dropping_in_one_gap_on_different_slots_keep_apart() {
    // a→t and a→u share lane 0 over overlapping spans, so they take slots 0 and 1, and both
    // drop in the gap before column 2: their drops must not merge into one line.
    let keys = ["a", "b", "c", "t", "u"];
    let pairs = [("a", "b"), ("b", "c"), ("b", "t"), ("b", "u"), ("a", "t"), ("a", "u")];
    let c = compile(&flow(&keys, &pairs));
    let it = items(&c);
    let (b, t, u) = (&it["n1"], &it["n3"], &it["n4"]);
    assert_that!(same(t.x, u.x) && u.y > t.y).is_true();
    let drops = gap_lines(&c, t, b);
    assert_that!(drops.len()).is_equal_to(2);
    assert_that!(inside_gap_one_at_middle(&drops, t)).is_true();
}

#[test]
fn routed_links_touching_in_one_gap_take_different_slots_and_keep_apart() {
    // a→t drops in the gap before column 2 where u→d climbs: their lane-0 spans touch there.
    // They take different slots, and their vertical lines stay apart, inside the gap.
    let keys = ["a", "b", "c", "d", "u", "t"];
    let base = [("a", "b"), ("b", "c"), ("c", "d"), ("a", "u"), ("b", "t")];
    let both = [base.as_slice(), &[("a", "t"), ("u", "d")]].concat();
    let c = compile(&flow(&keys, &both));
    let it = items(&c);
    let (b, cc, u, t) = (&it["n1"], &it["n2"], &it["n4"], &it["n5"]);
    assert_that!(same(u.x, b.x) && u.y > b.y && same(t.x, cc.x) && t.y > cc.y).is_true();
    let lines = gap_lines(&c, cc, b);
    assert_that!(lines.len()).is_equal_to(2);
    assert_that!(inside_gap_one_at_middle(&lines, cc)).is_true();
    assert_that!(param_findings(&flow(&keys, &both))).is_empty();
}

#[test]
fn touching_spans_whose_gap_middles_round_apart_still_take_different_slots() {
    // b→t drops before column 3 where u→e climbs out of column 2. At 1683 pt wide, computing the
    // drop's end as `x(t) - gx/2` and the climb's as `x(u) + w + gx/2` rounds the climb's one ulp
    // past the drop's in Typst: the spans must still count as touching, so the lines stay apart.
    let keys = ["a", "b", "c", "d", "e", "u", "t"];
    let pairs = [("a", "b"), ("b", "c"), ("c", "d"), ("d", "e"), ("b", "u"), ("c", "t"), ("b", "t"), ("u", "e")];
    let element = json!({ "id": "w", "kind": base::FLOW, "frame": { "x": 0, "y": 0, "w": 1683, "h": 900 },
        "params": flow(&keys, &pairs) });
    let page = renderer().render(&blank_with_element(&element), &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let it = items(&page);
    let (b, cc, d, u, t) = (&it["n1"], &it["n2"], &it["n3"], &it["n5"], &it["n6"]);
    assert_that!(same(u.x, cc.x) && u.y > cc.y && same(t.x, d.x) && t.y > d.y).is_true();
    assert_that!(same(box_of(page.layout(), "w").w, 1683.0)).is_true();
    let lines = gap_lines(&page, d, b);
    assert_that!(lines.len()).is_equal_to(2);
    assert_that!(inside_gap_one_at_middle(&lines, d)).is_true();
}

#[test]
fn a_link_back_is_dropped_as_a_cycle() {
    let params = flow(&["a", "b"], &[("a", "b"), ("b", "a")]);
    let c = compile(&params);
    let it = items(&c);
    assert_that!(it["n1"].x > it["n0"].x).is_true();
    assert_that!(pixels(&c).0).is_equal_to(pixels(&compile(&flow(&["a", "b"], &[("a", "b")]))).0);
    let (from, to) = pair("b", "a");
    assert_that!(param_findings(&params)).is_equal_to(vec![link_fault(ParamFault::Cycle { from, to })]);
}

#[test]
fn the_link_closing_a_cycle_is_the_last_declared_one() {
    // Typst and Rust keep links in declaration order: c→a closes the loop, so a, b, c stay a chain.
    let params = flow(&["a", "b", "c"], &[("a", "b"), ("b", "c"), ("c", "a")]);
    let c = compile(&params);
    let it = items(&c);
    assert_that!(it["n0"].x < it["n1"].x && it["n1"].x < it["n2"].x).is_true();
    let chain = compile(&flow(&["a", "b", "c"], &[("a", "b"), ("b", "c")]));
    assert_that!(pixels(&c).0).is_equal_to(pixels(&chain).0);
    let (from, to) = pair("c", "a");
    assert_that!(param_findings(&params)).is_equal_to(vec![link_fault(ParamFault::Cycle { from, to })]);
}

#[test]
fn a_self_link_is_dropped() {
    let params = flow(&["a", "b"], &[("a", "a"), ("a", "b")]);
    let c = compile(&params);
    assert_that!(pixels(&c).0).is_equal_to(pixels(&compile(&flow(&["a", "b"], &[("a", "b")]))).0);
    assert_that!(param_findings(&params)).is_equal_to(vec![link_fault(ParamFault::SelfLink { key: "a".into() })]);
}

#[test]
fn a_link_to_an_unknown_or_empty_key_is_dropped() {
    let params = flow(&["a", "b"], &[("a", "z"), ("", "b"), ("a", "b")]);
    let c = compile(&params);
    assert_that!(pixels(&c).0).is_equal_to(pixels(&compile(&flow(&["a", "b"], &[("a", "b")]))).0);
    let mut want = vec![
        link_fault(ParamFault::UnknownEndpoint { from: "a".into(), to: "z".into() }),
        link_fault(ParamFault::UnknownEndpoint { from: String::new(), to: "b".into() }),
    ];
    want.sort();
    assert_that!(param_findings(&params)).is_equal_to(want);
}

#[test]
fn a_duplicate_key_keeps_the_first_node_and_links_resolve_to_it() {
    let mut params = flow(&["a", "b", "a"], &[("a", "b")]);
    params["nodes"][2]["title"] = json!("Other");
    let c = compile(&params);
    let it = items(&c);
    assert_that!(it.keys().cloned().collect::<Vec<_>>()).is_equal_to(vec!["n0".to_string(), "n1".into()]);
    assert_that!(it["n1"].x > it["n0"].x).is_true();
    assert_that!(pixels(&c).0).is_equal_to(pixels(&compile(&flow(&["a", "b"], &[("a", "b")]))).0);
    assert_that!(param_findings(&params))
        .is_equal_to(vec![finding("nodes", ParamFault::DuplicateKey { key: "a".into() })]);
}

#[test]
fn a_duplicate_link_draws_once() {
    let params = flow(&["a", "b"], &[("a", "b"), ("a", "b")]);
    let c = compile(&params);
    assert_that!(pixels(&c).0).is_equal_to(pixels(&compile(&flow(&["a", "b"], &[("a", "b")]))).0);
    let (from, to) = pair("a", "b");
    assert_that!(param_findings(&params)).is_equal_to(vec![link_fault(ParamFault::DuplicateLink { from, to })]);
}

#[test]
fn a_repeated_back_link_is_a_cycle_then_a_duplicate() {
    // The first pass drops the copy of b→a; the cycle pass then drops the first b→a.
    let params = flow(&["a", "b"], &[("a", "b"), ("b", "a"), ("b", "a")]);
    let c = compile(&params);
    assert_that!(pixels(&c).0).is_equal_to(pixels(&compile(&flow(&["a", "b"], &[("a", "b")]))).0);
    let (from, to) = pair("b", "a");
    let mut want = vec![
        link_fault(ParamFault::Cycle { from: from.clone(), to: to.clone() }),
        link_fault(ParamFault::DuplicateLink { from, to }),
    ];
    want.sort();
    assert_that!(param_findings(&params)).is_equal_to(want);
}

#[test]
fn an_isolated_node_sits_in_the_first_column_under_the_sources() {
    let params = flow(&["a", "b", "z"], &[("a", "b")]);
    let c = compile(&params);
    let it = items(&c);
    let (a, z) = (&it["n0"], &it["n2"]);
    assert_that!(same(z.x, a.x) && z.y > a.y).is_true();
    assert_that!(uniform(&c)).is_true();
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn nodes_without_links_stack_in_one_column() {
    let c = compile(&flow(&["a", "b"], &[]));
    let it = items(&c);
    assert_that!(same(it["n0"].x, it["n1"].x) && it["n1"].y > it["n0"].y).is_true();
}

#[test]
fn every_box_takes_the_tallest_ones_size() {
    let mut params = flow(&["a", "b", "c"], &[("a", "b"), ("a", "c")]);
    params["nodes"][1]["detail"] = json!("A longer detail that wraps over several lines in its narrow box");
    let c = compile(&params);
    assert_that!(uniform(&c)).is_true();
}

#[test]
fn empty_titles_and_details_keep_the_layout_and_stay_editable() {
    let full = flow(&["a", "b"], &[("a", "b")]);
    let blank = json!({ "nodes": [{ "id": "n0", "key": "a" }, { "id": "n1", "key": "b", "title": "", "detail": "" }],
        "links": links(&[("a", "b")]) });
    let (cf, cb) = (compile(&full), compile(&blank));
    assert_that!((box_of(cf.layout(), "w").h - box_of(cb.layout(), "w").h).abs()).is_less_than(1.0);
    for f in ["nodes/n0/title", "nodes/n0/detail", "nodes/n1/title", "nodes/n1/detail"] {
        asserting(f).that(&has_field(&cb, f)).is_true();
    }
}

#[test]
fn an_empty_node_list_keeps_one_box_height_and_its_links_are_unknown() {
    let c = compile(&json!({ "nodes": [] }));
    assert_that!(box_of(c.layout(), "w").h).is_greater_than(10.0);
    assert_that!(box_of(compile(&json!({})).layout(), "w").h).is_greater_than(10.0);
    let params = json!({ "nodes": [], "links": links(&[("a", "b")]) });
    assert_that!(param_findings(&params))
        .is_equal_to(vec![link_fault(ParamFault::UnknownEndpoint { from: "a".into(), to: "b".into() })]);
}

#[test]
fn typst_special_characters_render_as_text_and_link_by_key() {
    let key = "#k ] $ `x` \\";
    let params = json!({
        "nodes": [
            { "id": "n0", "key": key, "title": "#title ] $y$ `z`", "detail": "a*b_c #d ]" },
            { "id": "n1", "key": "b", "title": "B" },
        ],
        "links": links(&[(key, "b")]),
    });
    let c = compile(&params);
    let it = items(&c);
    assert_that!(it["n1"].x > it["n0"].x).is_true();
    for f in ["nodes/n0/title", "nodes/n0/detail"] {
        asserting(f).that(&has_field(&c, f)).is_true();
    }
    assert_that!(param_findings(&params)).is_empty();
}

#[test]
fn ten_nodes_in_a_chain_and_sixteen_links_render() {
    let keys = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let chain: Vec<(&str, &str)> = keys.windows(2).map(|w| (w[0], w[1])).collect();
    let c = compile(&flow(&keys, &chain));
    let it = items(&c);
    assert_that!(it.len()).is_equal_to(10);
    assert_that!(it["n9"].x > it["n8"].x).is_true();
    let mut many = chain.clone();
    many.extend([("a", "c"), ("a", "d"), ("a", "e"), ("a", "f"), ("a", "g"), ("a", "h"), ("a", "i")]);
    assert_that!(many.len()).is_equal_to(16);
    assert_that!(param_findings(&flow(&keys, &many))).is_empty();
}

#[test]
fn the_schema_declares_nodes_and_links_and_grows() {
    let registry = builtin_registry(&Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    let flow = registry.get(base::FLOW).unwrap_or_else(|| panic!("no {}", base::FLOW));
    let param = |name: &str| flow.param(name).unwrap_or_else(|| panic!("no {name}"));
    let columns = |name: &str| match &param(name).ty {
        ParamType::List { min, max, item, .. } => {
            let cols: Vec<(String, bool)> =
                item.iter().map(|c| (c.name.clone(), matches!(c.ty, ParamType::Plain))).collect();
            (*min, *max, cols)
        }
        other => panic!("{name} is {other:?}"),
    };
    let plain = |names: &[&str]| names.iter().map(|n| ((*n).to_owned(), true)).collect::<Vec<_>>();
    assert_that!(columns("nodes")).is_equal_to((1, Some(10), plain(&["key", "title", "detail"])));
    assert_that!(columns("links")).is_equal_to((0, Some(16), plain(&["from", "to"])));
    assert_that!(flow.grow).is_equal_to(oku_slides_core::Grow::Fill);
}
