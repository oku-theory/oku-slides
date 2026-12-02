//! t-1937: column ids are drawn per data, so a table's data picker offered only its own data
//! (another data never holds the same column ids) and a rebind was refused. A table without
//! projection shows whatever columns its data has: it may switch to any data.

use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{ok, req, session};

/// `add_data` of `name` with `columns`, every id left for `prepare_ops` to draw but the data's.
fn add(id: &str, name: &str, columns: &[&str]) -> Value {
    let cols: Vec<Value> = columns.iter().map(|c| json!({ "name": c })).collect();
    let cells: Vec<usize> = (0..columns.len()).collect();
    json!({ "op": "add_data", "id": id, "name": name, "table": { "columns": cols, "rows": [{ "cells": cells }] } })
}

#[test]
fn table_picker_offers_and_binds_data_with_drawn_column_ids() {
    let mut s = session();
    ok(s.new_deck());
    let slide = s.snapshot().slides[1].id.to_string();
    let table = json!({ "op": "add_element", "slot": { "owner": { "slide": slide }, "param": "blocks" },
        "element": { "id": "t", "kind": "base/table", "params": { "data": { "data": "d1" } } } });
    let ops = json!([add("d1", "ventes", &["mois", "montant"]), add("d2", "budget", &["poste"]), table]);
    ok(s.handle(req(json!({ "cmd": "apply", "label": "data", "ops": ops }))));
    let text = ok(s.handle(req(json!({ "cmd": "data_panel", "slide": slide, "element": "t" }))));
    let surface: Value = ok(serde_json::from_str(&text));
    let messages = surface["messages"].as_array().cloned().unwrap_or_default();
    let components =
        messages.iter().find_map(|m| m["updateComponents"]["components"].as_array().cloned()).unwrap_or_default();
    let pane = components.into_iter().find(|c| c["component"] == "TableData").unwrap_or(Value::Null);
    let offered = pane["choices"].as_array().is_some_and(|cs| cs.iter().any(|c| c["id"] == "d2"));
    let edit = json!({ "edit": "bind", "data": "d2" });
    ok(s.handle(req(json!({ "cmd": "data_edit", "slide": slide, "element": "t", "edit": edit }))));
    let shown = ok(s.handle(req(json!({ "cmd": "slide", "id": slide }))));
    let slide_json: Value = ok(serde_json::from_str(&shown));
    let blocks = slide_json["slide"]["params"]["blocks"].as_array().cloned().unwrap_or_default();
    let bound =
        blocks.into_iter().find(|b| b["id"] == "t").map_or(Value::Null, |t| t["params"]["data"]["data"].clone());
    assert_that!((offered, bound)).is_equal_to((true, json!("d2")));
}
