//! t-2060: a key figure could only be a top-level param, so a widget showing several figures
//! (one list item each) could not flag them, and the agent could fill a figure cell with a word.
//! A flat list's `plain` column now takes `figure: true`, and an agent batch that writes a word
//! in such a cell, through the list or its data, is refused like a top-level figure.

use oku_slides_chart::ChartLabels;
use oku_slides_core::{Deck, Op, OpErrorKind, Origin, PrepareCtx, apply_all, fresh_ids, prepare_ops};
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::kpi_registry;

/// Prepares and applies `ops` as an agent batch; the refusal's kind and German message.
fn run(deck: &mut Deck, ops: Vec<Value>) -> Result<(), (OpErrorKind, String)> {
    let registry = kpi_registry();
    let labels = ChartLabels::default();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck,
        registry: &registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::External,
        frontier: None,
        now: time::OffsetDateTime::UNIX_EPOCH,
    };
    let ops: Vec<Op> =
        ops.into_iter().map(|v| serde_json::from_value(v).unwrap_or_else(|e| panic!("op: {e}"))).collect();
    let de = Localizer::new(Some("de"));
    let prepared = prepare_ops(ops, &mut ctx).map_err(|e| (e.kind(), e.localize(&de)))?;
    apply_all(deck, prepared.ops, &registry).map_err(|e| (e.op_error().kind(), e.op_error().localize(&de)))
}

/// Slide `s` holding a `test-fig/kpis` element `f` whose figures are `12 %` and `3`.
fn deck() -> Deck {
    let deck = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "f", "kind": "test-fig/kpis", "params": {} }
    ] } }] });
    let mut deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let items =
        json!([{ "id": "a", "value": "12 %", "label": "Growth" }, { "id": "b", "value": "3", "label": "Teams" }]);
    let set =
        json!({ "op": "set_param", "target": { "slide": "s", "element": "f" }, "param": "figures", "value": items });
    run(&mut deck, vec![set]).unwrap_or_else(|e| panic!("refused: {e:?}"));
    deck
}

#[rstest]
#[case::word("Domain")]
#[case::ordinal("1st")]
#[case::acronym("CI/CD")]
#[case::lone_zero("0")]
fn issue_2060_word_in_a_key_figure_list_cell_is_refused(#[case] value: &str) {
    let mut deck = deck();
    let before = deck.clone();
    let edit = json!({ "op": "edit_list", "target": { "slide": "s", "element": "f" }, "param": "figures",
        "change": { "op": "set_field", "item": "b", "field": "value", "value": value } });
    let (kind, de) = run(&mut deck, vec![edit]).unwrap_err();
    assert_that!(kind).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(de.as_str()).contains(value);
    assert_that!(deck).is_equal_to(before);
}
