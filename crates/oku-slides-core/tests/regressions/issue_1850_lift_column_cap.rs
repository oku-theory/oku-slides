//! t-1850: the tolerant lift of a stored list gave each unknown item key its own text column and
//! every row a cell per column before any bound was checked: N items with N distinct keys
//! allocated N*N cells. A stale key that is no valid column name also reached a warning, then the
//! CLI's stderr, verbatim.

use std::time::{Duration, Instant};

use oku_slides_chart::ChartLabels;
use oku_slides_core::{Deck, Op, OpError, OpErrorKind, Origin, PrepareCtx, Prepared, fresh_ids, prepare_ops};
use oku_slides_data::limits::{MAX_COLUMNS, MAX_OVERLAY};
use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common;

/// The tolerant lift of `items` as the stored `etapes` of a `test-el/liste` element.
fn lift(items: &[Value]) -> Result<Prepared, OpError> {
    let deck = json!({ "version": 13, "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "n", "kind": "test-el/liste", "params": {} }
    ] } }] });
    let deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("deck: {e}"));
    let op: Op = serde_json::from_value(json!({
        "op": "set_param", "target": { "slide": "s", "element": "n" }, "param": "etapes", "value": items
    }))
    .unwrap_or_else(|e| panic!("op: {e}"));
    let registry = common::list_registry();
    let labels = ChartLabels::default();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck: &deck,
        registry: &registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::Stored,
        frontier: None,
        now: time::OffsetDateTime::UNIX_EPOCH,
    };
    prepare_ops(vec![op], &mut ctx)
}

/// The refusal of the lift of `items`: its kind and French message.
fn refused(items: &[Value]) -> (OpErrorKind, String) {
    let Err(e) = lift(items) else { panic!("the lift should be refused") };
    (e.kind(), e.localize(&Localizer::new(Some("fr"))))
}

#[test]
fn issue_1850_thousands_of_distinct_stale_keys_are_refused_quickly() {
    let items: Vec<Value> = (0..2_000).map(|i| json!({ "id": format!("i{i}"), format!("k{i}"): "x" })).collect();
    let start = Instant::now();
    let (kind, message) = refused(&items);
    assert_that!(start.elapsed()).is_less_than(Duration::from_secs(5));
    assert_that!(kind).is_equal_to(OpErrorKind::ListBound);
    // 2,000 rows hold `MAX_OVERLAY / 2_000` cells each at most.
    assert_that!(message).is_equal_to(too_many_fields(MAX_OVERLAY / 2_000));
}

/// One item with `stale` keys the schema of `etapes` (three columns) lacks.
fn one_item(stale: usize) -> Vec<Value> {
    let mut item = serde_json::Map::new();
    item.insert("id".to_owned(), json!("a"));
    for k in 0..stale {
        item.insert(format!("k{k}"), json!("x"));
    }
    vec![Value::Object(item)]
}

/// `op-list-too-many-fields` of `etapes`, in French.
fn too_many_fields(max: usize) -> String {
    Localizer::new(Some("fr")).tr_with("op-list-too-many-fields", &[("subject", "etapes".into()), ("max", max.into())])
}

#[test]
fn issue_1850_columns_up_to_the_cap_still_lift() {
    // Three schema columns and `MAX_COLUMNS - 3` stale keys fill the data exactly.
    let prepared = lift(&one_item(MAX_COLUMNS - 3)).unwrap_or_else(|e| panic!("lift: {e}"));
    assert_that!(prepared.warnings.len()).is_equal_to(MAX_COLUMNS - 3);
}

#[test]
fn issue_1850_one_column_past_the_cap_is_refused() {
    let (kind, message) = refused(&one_item(MAX_COLUMNS - 2));
    assert_that!(kind).is_equal_to(OpErrorKind::ListBound);
    assert_that!(message).is_equal_to(too_many_fields(MAX_COLUMNS));
}

#[test]
fn issue_1850_control_character_key_is_refused_unnamed() {
    let (kind, message) = refused(&[json!({ "id": "a", "texte": "Un", "bad\u{1b}[31mkey": "x" })]);
    assert_that!(kind).is_equal_to(OpErrorKind::ListBound);
    let expected = Localizer::new(Some("fr")).tr_with("op-list-field-name-invalid", &[("subject", "etapes".into())]);
    assert_that!(message).is_equal_to(expected);
    assert_that!(message).does_not_contain("bad");
}

#[test]
fn issue_1850_key_past_the_column_name_length_is_refused() {
    let long = "k".repeat(oku_slides_data::limits::MAX_LABEL_CHARS + 1);
    let (kind, _) = refused(&[json!({ "id": "a", long: "x" })]);
    assert_that!(kind).is_equal_to(OpErrorKind::ListBound);
}
