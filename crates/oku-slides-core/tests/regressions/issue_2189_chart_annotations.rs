//! t-2189: `series[].annotations` on a chart bound to deck data name rows like `rowColors` do.
//!
//! A stored chart carries no `dataset`: the core checks each new annotation key against the
//! bound data's rows, and refuses one that names none, listing nothing it cannot know.

use oku_slides_core::*;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{data_deck, registry};

fn g() -> Target {
    Target { slide: "s".into(), element: Some("g".into()) }
}

fn deck_with_bound_bars() -> Deck {
    let mut deck = data_deck();
    let element = serde_json::from_value(json!({
        "id": "g", "kind": "base/chart",
        "params": { "option": { "data": "d", "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } }
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    let slot = SlotRef { owner: Target { slide: "s".into(), element: None }, param: "blocks".into() };
    Op::AddElement { slot, index: None, defaults: false, element }
        .apply(&mut deck, &registry())
        .unwrap_or_else(|e| panic!("{e}"));
    deck
}

fn annotate(notes: &Value) -> Op {
    let patch = json!({ "series": [{ "type": "bar", "annotations": notes }] });
    Op::SetChartOption { target: g(), param: "option".into(), patch }
}

#[test]
fn issue_2189_an_annotation_naming_a_row_of_the_bound_data_is_kept() {
    let mut deck = deck_with_bound_bars();
    annotate(&json!({ "r2": "Peak" })).apply(&mut deck, &registry()).unwrap_or_else(|e| panic!("{e}"));
    let e = deck.slides[0].locate("g").unwrap_or_else(|| panic!("no chart g")).element;
    let notes = e.params.value("option").and_then(|o| o.pointer("/series/0/annotations")).cloned();
    assert_that!(notes).is_equal_to(Some(json!({ "r2": "Peak" })));
}

#[test]
fn issue_2189_an_annotation_naming_no_row_is_refused_and_leaves_the_deck_alone() {
    let mut deck = deck_with_bound_bars();
    let before = deck.clone();
    let err = annotate(&json!({ "T2": "Peak" })).apply(&mut deck, &registry()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::InvalidChart);
    assert_that!(deck).is_equal_to(before);
}
