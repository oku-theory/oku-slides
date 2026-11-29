use oku_slides_core::Op;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::Session;
use crate::test_support::session;

fn op(v: Value) -> Op {
    let shown = v.to_string();
    serde_json::from_value(v).unwrap_or_else(|e| panic!("op {shown} : {e}"))
}

/// The data `d9` (a text and a number column) and the chart `ch1` on `s-libre` reading it,
/// its series' values taken from column `y`.
fn data_and_chart(y: usize) -> Vec<Op> {
    let table = json!({ "generation": "g1",
        "columns": [{ "id": "c1", "name": "Mois", "type": "text" }, { "id": "c2", "name": "ventes", "type": "number" }],
        "rows": [{ "id": "r1", "cells": ["Jan", 7] }, { "id": "r2", "cells": ["Fév", 41] }] });
    vec![
        op(json!({ "op": "add_data", "id": "d9", "name": "ventes", "table": table })),
        op(json!({ "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
            "element": { "id": "ch1", "frame": { "x": 0, "y": 0, "w": 400, "h": 300 }, "kind": "base/chart",
                "params": { "option": { "data": "d9", "xAxis": { "type": "category" },
                    "series": [{ "type": "bar", "encode": { "y": y } }] } } } })),
    ]
}

/// The notice the agent's snapshot carries after it applied `ops`, in turn 1.
fn notice_after(s: &mut Session, ops: Vec<Op>) -> Option<String> {
    s.begin_turn(1, "consigne");
    s.apply_by_agent("agent", ops, None).unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    s.doc.notice.take()
}

/// The agent's `set_param` of `ch1`'s option, its series reading column `y`.
fn set_option(y: usize) -> Op {
    op(json!({ "op": "set_param", "target": { "slide": "s-libre", "element": "ch1" }, "param": "option",
        "value": { "data": "d9", "xAxis": { "type": "category" }, "series": [{ "type": "bar", "encode": { "y": y } }] } }))
}

/// The notice names the chart, its slide and a localized reason, every placeholder filled.
#[test]
fn agent_apply_of_an_undrawn_chart_notices_it() {
    let mut s = session();
    let notice = notice_after(&mut s, data_and_chart(5)).unwrap_or_default();
    let reason = s.compiled.as_ref().and_then(|c| c.undrawn_charts().first()).map(|c| c.reason.clone());
    assert_that!(notice).contains("ch1");
    assert_that!(notice).contains("s-libre");
    assert_that!(notice).contains(reason.unwrap_or_default().as_str());
    assert_that!(notice).does_not_contain("session-agent-chart-undrawn");
    assert_that!(notice).does_not_contain("{ $");
}

#[test]
fn agent_apply_that_fixes_an_undrawn_chart_notices_nothing() {
    let mut s = session();
    s.apply("user", data_and_chart(5), None).unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    assert_that!(notice_after(&mut s, vec![set_option(1)])).is_none();
}

#[test]
fn agent_apply_that_touches_a_still_undrawn_chart_notices_it_again() {
    let mut s = session();
    s.apply("user", data_and_chart(5), None).unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    assert_that!(notice_after(&mut s, vec![set_option(6)]).unwrap_or_default()).contains("ch1");
}

#[test]
fn agent_apply_of_a_drawn_chart_notices_nothing() {
    let mut s = session();
    assert_that!(notice_after(&mut s, data_and_chart(1))).is_none();
}

/// Outside an agent's turn nothing is recorded, so nothing is noticed.
#[test]
fn apply_outside_a_turn_of_an_undrawn_chart_notices_nothing() {
    let mut s = session();
    s.apply("user", data_and_chart(5), None).unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    assert_that!(s.doc.notice.clone()).is_none();
}

#[test]
fn agent_apply_elsewhere_leaves_an_older_undrawn_chart_unnoticed() {
    let mut s = session();
    s.apply("user", data_and_chart(5), None).unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    let shape = op(json!({ "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
        "element": { "id": "n1", "kind": "base/shape", "frame": { "x": 0, "y": 320, "w": 100, "h": 50 } } }));
    assert_that!(notice_after(&mut s, vec![shape])).is_none();
}

#[test]
fn undrawn_in_turn_names_the_touched_undrawn_chart() {
    let mut s = session();
    let notice = notice_after(&mut s, data_and_chart(5));
    assert_that!(s.undrawn_in_turn(1).first().cloned()).is_equal_to(notice);
    assert_that!(s.undrawn_in_turn(2)).is_empty();
}
