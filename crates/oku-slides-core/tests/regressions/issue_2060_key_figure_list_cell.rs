//! t-2060: a key figure could only be a top-level param, so a widget showing several figures
//! (one list item each) could not flag them, and the agent could fill a figure cell with a word.
//! A flat list's `plain` column now takes `figure: true`, and an agent batch that writes a word
//! in such a cell, through the list or its data, is refused like a top-level figure.

use oku_slides_chart::ChartLabels;
use oku_slides_core::{Deck, Op, OpErrorKind, Origin, PrepareCtx, apply_all, fresh_ids, prepare_ops};
use oku_slides_data::DataErrorKind;
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::kpi_registry;

/// Prepares and applies `ops` as an agent batch; the refusal's kind and its message in `locale`.
fn run_in(deck: &mut Deck, ops: Vec<Value>, locale: &str) -> Result<(), (OpErrorKind, String)> {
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
    let de = Localizer::new(Some(locale));
    let prepared = prepare_ops(ops, &mut ctx).map_err(|e| (e.kind(), e.localize(&de)))?;
    apply_all(deck, prepared.ops, &registry).map_err(|e| (e.op_error().kind(), e.op_error().localize(&de)))
}

fn run(deck: &mut Deck, ops: Vec<Value>) -> Result<(), (OpErrorKind, String)> {
    run_in(deck, ops, "de")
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

#[rstest]
#[case::word("Domain")]
#[case::ordinal("1st")]
#[case::acronym("CI/CD")]
#[case::lone_zero("0")]
fn issue_2060_refusal_names_the_value_and_the_element_in_french(#[case] value: &str) {
    let mut deck = deck();
    let edit = json!({ "op": "edit_list", "target": { "slide": "s", "element": "f" }, "param": "figures",
        "change": { "op": "set_field", "item": "b", "field": "value", "value": value } });
    let (kind, fr) = run_in(&mut deck, vec![edit], "fr").unwrap_err();
    assert_that!(kind).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(fr.as_str()).starts_with("Chiffre clé f : « ");
    assert_that!(fr.as_str()).contains(format!("« {value} » n’est pas un nombre").as_str());
}

/// Retyping the figure column of a list's data to a non-text type is refused when a cell holds
/// words (`12 %` is no number, date or flag), and the deck keeps its data and slide.
#[rstest]
#[case::number("number", "a")]
#[case::integer("integer", "a")]
#[case::bool("bool", "a, b")]
#[case::date("date", "a, b")]
fn issue_2060_retyping_a_figure_column_holding_words_is_refused_and_keeps_the_deck(
    #[case] ty: &str,
    #[case] rows: &str,
) {
    let mut deck = deck();
    let (data, column) = figure_column(&deck);
    let before = deck.clone();
    let retype = json!({ "op": "set_column_type", "data": data, "column": column, "type": ty });
    let (kind, fr) = run_in(&mut deck, vec![retype], "fr").unwrap_err();
    assert_that!(kind).is_equal_to(OpErrorKind::Data(DataErrorKind::ColumnType));
    assert_that!(fr.as_str()).starts_with("la colonne « value » ne peut pas devenir");
    assert_that!(fr.as_str()).ends_with(format!("sans perte, voir les lignes {rows}").as_str());
    assert_that!(deck).is_equal_to(before);
}

/// The id of the data holding the figures of `f` and of its `value` column.
fn figure_column(deck: &Deck) -> (String, String) {
    let (id, data) = deck.data.iter().next().unwrap_or_else(|| panic!("no data: the list was not lifted"));
    let table = data.table().unwrap_or_else(|| panic!("no table"));
    let column = table.columns.iter().find(|c| c.name == "value").unwrap_or_else(|| panic!("no value column"));
    (id.as_str().to_owned(), column.id.clone())
}
