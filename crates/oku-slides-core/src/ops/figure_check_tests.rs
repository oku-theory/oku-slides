use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::error::{OpError, OpErrorKind};
use crate::model::Deck;
use crate::ops::Op;
use crate::params::ParamValue;
use crate::test_registry::with_kpi;

/// Slide `s` holding element `k` of `kind`, whose `value` is `value`.
fn deck(kind: &str, value: &str) -> Deck {
    let deck = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "k", "kind": kind, "params": { "value": value, "label": "Growth" } }
    ] } }] });
    Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

fn apply(deck: &mut Deck, op: Value) -> Result<(), OpError> {
    let op: Op = serde_json::from_value(op).unwrap_or_else(|e| panic!("invalid op: {e}"));
    op.apply(deck, &with_kpi())
}

fn set_value(value: &str) -> Value {
    json!({ "op": "set_param", "target": { "slide": "s", "element": "k" }, "param": "value", "value": value })
}

fn value_of(deck: &Deck) -> Option<ParamValue> {
    deck.slides[0].walk().find(|l| l.element.id == "k").and_then(|l| l.element.params.get("value").cloned())
}

#[test]
fn set_param_word_on_figure_returns_not_a_figure_and_keeps_the_slide() {
    let mut deck = deck("test-fig/kpi", "12 %");
    let before = deck.clone();
    let err = apply(&mut deck, set_value("Domain")).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(err.subject()).is_equal_to(Some("k"));
    assert_that!(deck).is_equal_to(before);
}

#[test]
fn set_param_number_on_figure_is_applied() {
    let mut deck = deck("test-fig/kpi", "12 %");
    assert_that!(apply(&mut deck, set_value("€1.2M"))).is_ok();
    assert_that!(value_of(&deck)).is_equal_to(Some(ParamValue::Text("€1.2M".into())));
}

#[test]
fn set_param_word_on_unflagged_plain_is_applied() {
    let mut deck = deck("test-fig/stat", "12 %");
    assert_that!(apply(&mut deck, set_value("Domain"))).is_ok();
}

#[test]
fn not_a_figure_localized_names_the_value_in_french_and_japanese() {
    let mut deck = deck("test-fig/kpi", "12 %");
    let err = apply(&mut deck, set_value("1st")).unwrap_err();
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains("« 1st »");
    assert_that!(fr.as_str()).contains("k");
    let ja = err.localize(&Localizer::new(Some("ja")));
    assert_that!(ja.as_str()).contains("「1st」");
}

#[test]
fn not_a_figure_value_drops_bidi_controls() {
    let mut deck = deck("test-fig/kpi", "12 %");
    let err = apply(&mut deck, set_value("\u{202e}Domain")).unwrap_err();
    let en = err.localize(&Localizer::new(Some("en")));
    assert_that!(en.contains('\u{202e}')).is_false();
    assert_that!(en.as_str()).contains("Domain");
}

#[test]
fn unchanged_invalid_figure_does_not_block_another_edit() {
    let mut deck = deck("test-fig/kpi", "Domain");
    let label =
        json!({ "op": "set_param", "target": { "slide": "s", "element": "k" }, "param": "label", "value": "Scope" });
    assert_that!(apply(&mut deck, label)).is_ok();
}

#[test]
fn set_kind_turning_a_word_into_a_figure_returns_not_a_figure() {
    let mut deck = deck("test-fig/stat", "CI/CD");
    let before = deck.clone();
    let op = json!({ "op": "set_kind", "target": { "slide": "s", "element": "k" }, "kind": "test-fig/kpi" });
    let err = apply(&mut deck, op).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(deck).is_equal_to(before);
}

#[test]
fn replace_element_with_a_word_figure_returns_not_a_figure() {
    let mut deck = deck("test-fig/kpi", "12 %");
    let before = deck.clone();
    let op = json!({ "op": "replace_element", "slide": "s",
        "element": { "id": "k", "kind": "test-fig/kpi", "params": { "value": "Q3" } } });
    assert_that!(apply(&mut deck, op).map_err(|e| e.kind())).is_equal_to(Err(OpErrorKind::NotAFigure));
    assert_that!(deck).is_equal_to(before);
}

#[test]
fn add_element_with_a_word_figure_returns_not_a_figure_and_adds_nothing() {
    let mut deck = deck("test-fig/kpi", "12 %");
    let before = deck.clone();
    let op = json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "blocks" },
        "element": { "id": "k2", "kind": "test-fig/kpi", "params": { "value": "0" } } });
    assert_that!(apply(&mut deck, op).map_err(|e| e.kind())).is_equal_to(Err(OpErrorKind::NotAFigure));
    assert_that!(deck).is_equal_to(before);
}

#[test]
fn add_element_without_a_figure_value_is_applied() {
    let mut deck = deck("test-fig/kpi", "12 %");
    let op = json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "blocks" },
        "element": { "id": "k2", "kind": "test-fig/kpi" } });
    assert_that!(apply(&mut deck, op)).is_ok();
}
