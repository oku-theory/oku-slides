//! t-1954: `series[].rowColors` on a chart bound to deck data was always refused.
//!
//! A stored chart names its data (`"data": "d"`) and carries no `dataset`, so the chart's own
//! check found no row ids and refused every key, even the ids `data_read` lists. The core checks
//! them against the data's rows instead, and a refusal names the valid ids.

use oku_slides_core::*;
use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{data_deck, registry};

fn g() -> Target {
    Target { slide: "s".into(), element: Some("g".into()) }
}

fn deck_with_bound_bars() -> Deck {
    deck_with_bars_on(data_deck(), "d")
}

fn deck_with_bars_on(mut deck: Deck, data: &str) -> Deck {
    let element = serde_json::from_value(json!({
        "id": "g", "kind": "base/chart",
        "params": { "option": { "data": data, "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } }
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    let slot = SlotRef { owner: Target { slide: "s".into(), element: None }, param: "blocks".into() };
    Op::AddElement { slot, index: None, defaults: false, element }
        .apply(&mut deck, &registry())
        .unwrap_or_else(|e| panic!("{e}"));
    deck
}

fn emphasize(rows: &Value) -> Op {
    let patch = json!({ "series": [{ "type": "bar", "itemStyle": { "color": "#bdbdbd" }, "rowColors": rows }] });
    Op::SetChartOption { target: g(), param: "option".into(), patch }
}

#[test]
fn issue_1954_row_colors_naming_a_row_of_the_bound_data_are_kept() {
    let mut deck = deck_with_bound_bars();
    emphasize(&json!({ "r2": "#3f6b5e" })).apply(&mut deck, &registry()).unwrap_or_else(|e| panic!("{e}"));
    let e = deck.slides[0].locate("g").unwrap_or_else(|| panic!("no chart g")).element;
    let rows = e.params.value("option").and_then(|o| o.pointer("/series/0/rowColors")).cloned();
    assert_that!(rows).is_equal_to(Some(json!({ "r2": "#3f6b5e" })));
}

#[test]
fn issue_1954_row_colors_naming_no_row_list_the_row_ids_in_french() {
    let mut deck = deck_with_bound_bars();
    let before = deck.clone();
    let err = emphasize(&json!({ "T2": "#3f6b5e" })).apply(&mut deck, &registry()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::InvalidChart);
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains("« T2 »");
    assert_that!(fr.as_str()).contains("r1, r2");
    assert_that!(deck).is_equal_to(before);
}

#[test]
fn issue_1954_row_colors_key_that_is_no_id_ask_for_the_row_ids_in_german() {
    let mut deck = deck_with_bound_bars();
    let err = emphasize(&json!({ "r 2": "#3f6b5e" })).apply(&mut deck, &registry()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::InvalidChart);
    let en = err.localize(&Localizer::new(Some("en")));
    let de = err.localize(&Localizer::new(Some("de")));
    assert_that!(de.as_str()).contains("data_read");
    assert_that!(de).is_not_equal_to(en);
}

#[test]
fn issue_1954_row_colors_on_a_query_data_are_refused_as_derived() {
    let mut deck = data_deck();
    let query: Op =
        serde_json::from_value(json!({ "op": "add_data", "id": "q", "name": "q", "sql": "SELECT * FROM sales" }))
            .unwrap_or_else(|e| panic!("{e}"));
    query.apply(&mut deck, &registry()).unwrap_or_else(|e| panic!("{e}"));
    let mut deck = deck_with_bars_on(deck, "q");
    let err = emphasize(&json!({ "r1": "#3f6b5e" })).apply(&mut deck, &registry()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::Derived));
}

/// A key a removed row left stale does not block an unrelated edit; a new stale key is refused.
#[test]
fn issue_1954_row_removed_after_its_color_lets_the_chart_be_edited() {
    let mut deck = deck_with_bound_bars();
    emphasize(&json!({ "r2": "#3f6b5e" })).apply(&mut deck, &registry()).unwrap_or_else(|e| panic!("{e}"));
    let remove: Op = serde_json::from_value(
        json!({ "op": "edit_data", "data": "d", "change": { "op": "remove_row", "row": "r2" } }),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    remove.apply(&mut deck, &registry()).unwrap_or_else(|e| panic!("{e}"));
    let title =
        Op::SetChartOption { target: g(), param: "option".into(), patch: json!({ "yAxis": { "name": "k EUR" } }) };
    assert_that!(title.apply(&mut deck, &registry())).is_ok();
    let err = emphasize(&json!({ "r2": "#3f6b5e", "r9": "#3f6b5e" })).apply(&mut deck, &registry()).unwrap_err();
    assert_that!(err.localize(&Localizer::new(Some("fr"))).as_str()).contains("« r9 »");
}
