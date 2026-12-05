//! t-1959: a `rowColors` key on a bound chart is checked only when an op adds it. A row removed
//! from the data later, by `remove_row` or `replace`, left the key stale: the chart failed at
//! render, and the deck check said nothing. It now reports the chart and the key.

use oku_slides_core::*;
use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{data_deck, registry};

fn op(v: Value) -> Op {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("invalid op: {e}"))
}

/// `data_deck` with a bar chart `g` on data `d`, stressing the rows `rows`.
fn deck_with_stressed_rows(rows: &Value) -> Deck {
    let mut deck = data_deck();
    let element = serde_json::from_value(json!({
        "id": "g", "kind": "base/chart",
        "params": { "option": { "data": "d", "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } }
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    let slot = SlotRef { owner: Target { slide: "s".into(), element: None }, param: "blocks".into() };
    let patch = json!({ "series": [{ "type": "bar", "rowColors": rows }] });
    let stress = Op::SetChartOption {
        target: Target { slide: "s".into(), element: Some("g".into()) },
        param: "option".into(),
        patch,
    };
    apply_all(&mut deck, vec![Op::AddElement { slot, index: None, defaults: false, element }, stress], &registry())
        .unwrap_or_else(|e| panic!("{e}"));
    deck
}

fn stale(deck: &Deck) -> Vec<Issue> {
    validate(deck, &registry(), None).into_iter().filter(|i| i.message.id() == "issue-chart-row-color-stale").collect()
}

#[test]
fn issue_1959_row_removed_after_its_color_is_reported_on_the_chart() {
    let mut deck = deck_with_stressed_rows(&json!({ "r2": "#3f6b5e" }));
    assert_that!(stale(&deck)).is_empty();
    let remove = op(json!({ "op": "edit_data", "data": "d", "change": { "op": "remove_row", "row": "r2" } }));
    apply_all(&mut deck, vec![remove], &registry()).unwrap_or_else(|e| panic!("{e}"));
    let issues = stale(&deck);
    assert_that!(issues).has_length(1);
    assert_that!(issues[0].slide.as_deref()).is_equal_to(Some("s"));
    assert_that!(issues[0].element.as_deref()).is_equal_to(Some("g"));
    assert_that!(issues[0].message.text("id")).is_equal_to(Some("r2"));
    let fr = issues[0].localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains("« r2 »");
    assert_that!(fr.as_str()).contains("rowColors");
}

#[test]
fn issue_1959_rows_replaced_count_every_stale_key() {
    let mut deck = deck_with_stressed_rows(&json!({ "r1": "#3f6b5e", "r2": "#3f6b5e" }));
    let replace =
        op(json!({ "op": "edit_data", "data": "d", "change": { "op": "replace", "table": { "generation": "g2",
        "columns": [{ "id": "c1", "name": "Month" }, { "id": "c2", "name": "Sales" }, { "id": "c3", "name": "Goal" }],
        "rows": [{ "id": "n1", "cells": ["Mar", 9.0, 12.0] }]
    } } }));
    apply_all(&mut deck, vec![replace], &registry()).unwrap_or_else(|e| panic!("{e}"));
    let issues = stale(&deck);
    assert_that!(issues).has_length(1);
    assert_that!(issues[0].message.text("id")).is_equal_to(Some("r1"));
    assert_that!(issues[0].message.number("count")).is_equal_to(Some(2.0));
    let ja = issues[0].localize(&Localizer::new(Some("ja")));
    assert_that!(ja.as_str()).contains("r1");
}
