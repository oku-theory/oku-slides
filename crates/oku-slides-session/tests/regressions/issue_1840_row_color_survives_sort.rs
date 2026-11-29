//! t-1840: a waterfall's row colors are keyed by row id, so they follow their row when it moves,
//! and a deleted row's color stays in the option until the cap, so undoing the delete (or redoing
//! the color) gets it back.

use oku_slides_session::Session;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{ok, req, session};

/// A new deck whose second slide shows a waterfall of data `d9` (rows `r1`, `r2`, `r3`); `r2` is colored.
fn waterfall(s: &mut Session) -> String {
    ok(s.new_deck());
    let slide = s.snapshot().slides[1].id.to_string();
    let rows: Vec<Value> = (1..=3).map(|i| json!({ "id": format!("r{i}"), "cells": [format!("m{i}"), 5] })).collect();
    let table = json!({ "generation": "g1", "columns": [{ "id": "c1", "name": "Item", "type": "text" },
        { "id": "c2", "name": "Amount", "type": "number" }], "rows": rows });
    let add = json!({ "op": "add_data", "id": "d9", "name": "ventes", "table": table });
    let chart = json!({ "op": "add_element", "slot": { "owner": { "slide": slide }, "param": "blocks" },
        "element": { "id": "g", "kind": "base/chart", "params": { "option": {
            "data": "d9", "series": [{ "type": "waterfall" }] } } } });
    ok(s.handle(req(json!({ "cmd": "apply", "label": "setup", "ops": [add, chart] }))));
    ok(s.handle(req(json!({ "cmd": "data_edit", "slide": slide, "element": "g",
        "edit": { "edit": "row_color", "row": "r2", "color": "#112233" } }))));
    slide
}

fn cells(s: &mut Session, change: &Value) {
    let action = json!({ "action": "cells", "data": "d9", "change": change });
    ok(s.handle(req(json!({ "cmd": "data_action", "action": action }))));
}

/// The pane's row colors of the chart: (row, own color).
fn pane(s: &mut Session, slide: &str) -> Vec<(String, Option<String>)> {
    let text = ok(s.handle(req(json!({ "cmd": "data_panel", "slide": slide, "element": "g" }))));
    let surface: Value = ok(serde_json::from_str(&text));
    let messages = surface["messages"].as_array().cloned().unwrap_or_default();
    let chart = messages
        .iter()
        .find_map(|m| {
            m["updateComponents"]["components"].as_array()?.iter().find(|c| c["component"] == "ChartData").cloned()
        })
        .unwrap_or(Value::Null);
    let rows = chart["row_colors"].as_array().cloned().unwrap_or_default();
    rows.iter()
        .map(|r| (r["row"].as_str().unwrap_or_default().to_owned(), r["color"].as_str().map(str::to_owned)))
        .collect()
}

/// `waterfall.rowColors` of the chart's option.
fn stored(s: &mut Session, slide: &str) -> Value {
    let text = ok(s.handle(req(json!({ "cmd": "slide", "id": slide }))));
    let json: Value = ok(serde_json::from_str(&text));
    let blocks = json["slide"]["params"]["blocks"].as_array().cloned().unwrap_or_default();
    blocks
        .into_iter()
        .find(|b| b["id"] == "g")
        .map_or(Value::Null, |g| g["params"]["option"]["waterfall"]["rowColors"].clone())
}

fn colored(rows: &[(String, Option<String>)]) -> Vec<&str> {
    rows.iter().filter(|(_, c)| c.is_some()).map(|(r, _)| r.as_str()).collect()
}

/// The data model has no sort or move operation: a row moves by `remove_row` then `insert_row`
/// with the same id, which is how a reorder reaches the table.
#[test]
fn issue_1840_row_color_follows_its_row_when_it_moves() {
    let mut s = session();
    let slide = waterfall(&mut s);
    cells(&mut s, &json!({ "op": "remove_row", "row": "r1" }));
    cells(&mut s, &json!({ "op": "insert_row", "id": "r1", "after": "r3", "cells": {} }));
    let rows = pane(&mut s, &slide);
    let order: Vec<_> = rows.iter().map(|(r, _)| r.as_str()).collect();
    assert_that!(order).is_equal_to(vec!["r2", "r3", "r1"]);
    assert_that!(colored(&rows)).is_equal_to(vec!["r2"]);
    assert_that!(rows[0].1.clone()).is_equal_to(Some("#112233".to_owned()));
}

#[test]
fn issue_1840_delete_then_undo_gives_the_row_its_color_back() {
    let mut s = session();
    let slide = waterfall(&mut s);
    cells(&mut s, &json!({ "op": "remove_row", "row": "r2" }));
    assert_that!(pane(&mut s, &slide).iter().any(|(r, _)| r == "r2")).is_false();
    ok(s.undo());
    let rows = pane(&mut s, &slide);
    let found = rows.iter().find(|(r, _)| r == "r2").cloned();
    assert_that!(found).is_equal_to(Some(("r2".to_owned(), Some("#112233".to_owned()))));
}

#[test]
fn issue_1840_delete_then_redo_of_the_color_shows_the_stale_key_kept() {
    let mut s = session();
    let slide = waterfall(&mut s);
    cells(&mut s, &json!({ "op": "remove_row", "row": "r2" }));
    ok(s.undo());
    ok(s.undo());
    assert_that!(stored(&mut s, &slide)).is_equal_to(Value::Null);
    ok(s.redo());
    assert_that!(colored(&pane(&mut s, &slide))).is_equal_to(vec!["r2"]);
    ok(s.redo());
    assert_that!(pane(&mut s, &slide).iter().any(|(r, _)| r == "r2")).is_false();
    assert_that!(stored(&mut s, &slide)).is_equal_to(json!({ "r2": "#112233" }));
}
