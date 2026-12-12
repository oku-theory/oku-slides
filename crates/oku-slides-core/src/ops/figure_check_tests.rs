use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::error::{OpError, OpErrorKind};
use crate::list_binding::ListBinding;
use crate::model::Deck;
use crate::ops::{Op, Seal, apply_all};
use crate::params::ParamValue;
use crate::prepare::{Origin, PrepareCtx, prepare_ops};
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

// ---- List columns: a `plain(figure: true)` column of a flat list, its cells in deck data ----

/// A counter drawing `d1`, `d2`… and skipping taken ids.
fn counter() -> impl FnMut(&dyn Fn(&str) -> bool) -> String {
    let mut n = 0;
    move |taken| loop {
        n += 1;
        let id = format!("d{n}");
        if !taken(&id) {
            return id;
        }
    }
}

/// Prepares then applies `ops` as an outside batch: the refusal's kind and subject.
fn run(deck: &mut Deck, ops: Vec<Value>) -> Result<(), (OpErrorKind, Option<String>)> {
    run_from(deck, ops, Origin::External)
}

fn run_from(deck: &mut Deck, ops: Vec<Value>, origin: Origin) -> Result<(), (OpErrorKind, Option<String>)> {
    let registry = with_kpi();
    let labels = oku_slides_chart::ChartLabels::default();
    let mut ids = counter();
    let mut ctx = PrepareCtx {
        deck,
        registry: &registry,
        labels: &labels,
        ids: &mut ids,
        origin,
        frontier: None,
        now: time::OffsetDateTime::UNIX_EPOCH,
    };
    let ops = ops.into_iter().map(|v| serde_json::from_value(v).unwrap_or_else(|e| panic!("invalid op: {e}")));
    let prepared = prepare_ops(ops.collect(), &mut ctx).map_err(|e| (e.kind(), e.subject().map(str::to_owned)))?;
    apply_all(deck, prepared.ops, &registry)
        .map_err(|e| (e.op_error().kind(), e.op_error().subject().map(str::to_owned)))
}

/// Refused as an invented key figure of element `f`, the deck unchanged.
fn refused(deck: &mut Deck, ops: Vec<Value>) {
    let before = deck.clone();
    assert_that!(run(deck, ops)).is_equal_to(Err((OpErrorKind::NotAFigure, Some("f".to_owned()))));
    assert_that!(*deck).is_equal_to(before);
}

fn items(rows: &[(&str, &str, &str)]) -> Value {
    rows.iter().map(|(id, value, label)| json!({ "id": id, "value": value, "label": label })).collect()
}

fn set_figures(rows: &[(&str, &str, &str)]) -> Value {
    json!({ "op": "set_param", "target": { "slide": "s", "element": "f" }, "param": "figures", "value": items(rows) })
}

fn edit_figures(change: &Value) -> Value {
    json!({ "op": "edit_list", "target": { "slide": "s", "element": "f" }, "param": "figures", "change": change })
}

/// Slide `s` holding a `test-fig/kpi` element `k` and a `test-fig/kpis` element `f` whose
/// `figures` list is bound to a data: items `a` (`12 %`, Growth) and `b` (`3`, Teams).
fn listed() -> Deck {
    let mut deck = deck("test-fig/kpi", "12 %");
    let add = json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "blocks" },
        "element": { "id": "f", "kind": "test-fig/kpis" } });
    run(&mut deck, vec![add, set_figures(&[("a", "12 %", "Growth"), ("b", "3", "Teams")])])
        .unwrap_or_else(|e| panic!("refused: {e:?}"));
    deck
}

/// The data and the `value` column id the `figures` list of `f` is bound to.
fn figures_binding(deck: &Deck) -> ListBinding {
    let params = &deck.slides[0].locate("f").unwrap_or_else(|| panic!("no element f")).element.params;
    match params.get("figures") {
        Some(ParamValue::Value(v)) => ListBinding::from_value(v).unwrap_or_else(|| panic!("not a binding: {v}")),
        other => panic!("not a binding: {other:?}"),
    }
}

fn set_cell(deck: &Deck, row: &str, value: &str) -> Value {
    let b = figures_binding(deck);
    json!({ "op": "edit_data", "data": b.data, "change": { "op": "set_cell", "row": row, "column": b.fields["value"], "value": value } })
}

#[test]
fn set_param_list_with_figure_cells_is_applied() {
    let deck = listed();
    let b = figures_binding(&deck);
    assert_that!(deck.data[&b.data].table().map(|t| t.rows.len())).is_equal_to(Some(2));
}

#[test]
fn set_param_list_with_a_word_in_a_figure_cell_returns_not_a_figure() {
    let mut deck = listed();
    refused(&mut deck, vec![set_figures(&[("a", "12 %", "Growth"), ("b", "Domain", "Teams")])]);
}

#[test]
fn add_element_with_an_ordinal_in_a_figure_cell_returns_not_a_figure() {
    let mut deck = deck("test-fig/kpi", "12 %");
    let add = json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "blocks" },
        "element": { "id": "f", "kind": "test-fig/kpis", "params": { "figures": items(&[("a", "1st", "Rank")]) } } });
    refused(&mut deck, vec![add]);
}

#[test]
fn edit_list_set_field_word_on_a_figure_column_returns_not_a_figure() {
    let mut deck = listed();
    refused(
        &mut deck,
        vec![edit_figures(&json!({ "op": "set_field", "item": "b", "field": "value", "value": "CI/CD" }))],
    );
}

#[test]
fn edit_list_insert_lone_zero_on_a_figure_column_returns_not_a_figure() {
    let mut deck = listed();
    let insert = json!({ "op": "insert", "id": "c", "values": { "value": "0", "label": "Bugs" } });
    refused(&mut deck, vec![edit_figures(&insert)]);
}

#[test]
fn edit_list_number_on_a_figure_column_and_word_on_another_are_applied() {
    let mut deck = listed();
    let value = edit_figures(&json!({ "op": "set_field", "item": "b", "field": "value", "value": "€1.2M" }));
    let label = edit_figures(&json!({ "op": "set_field", "item": "b", "field": "label", "value": "Domain" }));
    assert_that!(run(&mut deck, vec![value, label])).is_ok();
}

#[test]
fn edit_data_word_on_a_figure_column_returns_not_a_figure_and_keeps_the_data() {
    let mut deck = listed();
    let before = deck.clone();
    let op: Op = serde_json::from_value(set_cell(&deck, "a", "Domain")).unwrap_or_else(|e| panic!("{e}"));
    let err = op.apply(&mut deck, &with_kpi()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(err.subject()).is_equal_to(Some("f"));
    assert_that!(deck).is_equal_to(before);
}

#[test]
fn unchanged_invalid_figure_cell_does_not_block_another_edit_of_its_item() {
    let mut deck = listed();
    // Written before the rule: without the `test-fig` pack, no figure is known.
    let stale: Op = serde_json::from_value(set_cell(&deck, "a", "Domain")).unwrap_or_else(|e| panic!("{e}"));
    stale.apply(&mut deck, &crate::test_registry::registry()).unwrap_or_else(|e| panic!("{e}"));
    let label = edit_figures(&json!({ "op": "set_field", "item": "a", "field": "label", "value": "Scope" }));
    assert_that!(run(&mut deck, vec![label])).is_ok();
}

#[test]
fn bind_data_list_to_a_word_figure_column_returns_not_a_figure() {
    let mut deck = listed();
    let add = json!({ "op": "add_data", "id": "w", "name": "words", "table": {
        "generation": "g1",
        "columns": [{ "id": "c1", "name": "value" }, { "id": "c2", "name": "label" }],
        "rows": [{ "id": "r1", "cells": ["Domain", "Scope"] }]
    } });
    run(&mut deck, vec![add]).unwrap_or_else(|e| panic!("refused: {e:?}"));
    let bind =
        json!({ "op": "bind_data", "target": { "slide": "s", "element": "f" }, "param": "figures", "data": "w" });
    refused(&mut deck, vec![bind]);
}

#[test]
fn not_a_figure_in_a_list_cell_localized_names_the_value_in_french() {
    let mut deck = listed();
    let op: Op = serde_json::from_value(set_cell(&deck, "b", "1st")).unwrap_or_else(|e| panic!("{e}"));
    let err = op.apply(&mut deck, &with_kpi()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::NotAFigure);
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains("« 1st »");
}

#[test]
fn replace_element_with_a_word_in_a_figure_cell_returns_not_a_figure() {
    let mut deck = listed();
    // Its data is the list's own: the lift rewrites it in place, before the replace.
    let replace = json!({ "op": "replace_element", "slide": "s", "element": { "id": "f", "kind": "test-fig/kpis",
        "params": { "figures": items(&[("a", "12 %", "Growth"), ("b", "Q3", "Teams")]) } } });
    refused(&mut deck, vec![replace]);
}

#[test]
fn stored_inline_list_with_a_word_figure_lifts_unchanged() {
    // Stored inline, as before data views; the session lifts it as it reads it.
    let stored = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "f", "kind": "test-fig/kpis", "params": { "figures": items(&[("a", "Domain", "Scope")]) } }
    ] } }] });
    let mut deck = Deck::from_json(&stored.to_string()).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(run_from(&mut deck, vec![set_figures(&[("a", "Domain", "Scope")])], Origin::Stored)).is_ok();
    let b = figures_binding(&deck);
    assert_that!(deck.data[&b.data].table().map(|t| t.rows.len())).is_equal_to(Some(1));
}

#[test]
fn set_param_list_bound_to_another_data_with_a_word_figure_returns_not_a_figure() {
    let mut deck = listed();
    let add = json!({ "op": "add_data", "id": "w", "name": "shared", "table": {
        "generation": "g1",
        "columns": [{ "id": "c1", "name": "value" }, { "id": "c2", "name": "label" }],
        "rows": [{ "id": "r1", "cells": ["5", "Scope"] }]
    } });
    let bind =
        json!({ "op": "bind_data", "target": { "slide": "s", "element": "f" }, "param": "figures", "data": "w" });
    run(&mut deck, vec![add, bind]).unwrap_or_else(|e| panic!("refused: {e:?}"));
    // Not its own data: the lift draws a new data and points the list at it in the same op.
    refused(&mut deck, vec![set_figures(&[("a", "Domain", "Scope")])]);
}

/// `listed()` with its list rebound to a data `w` whose `value` column holds `5` and `7`.
fn listed_on_text_figures() -> (Deck, ListBinding) {
    let mut deck = listed();
    let add = json!({ "op": "add_data", "id": "w", "name": "plain_figures", "table": {
        "generation": "g1",
        "columns": [{ "id": "c1", "name": "value" }, { "id": "c2", "name": "label" }],
        "rows": [{ "id": "r1", "cells": ["5", "Scope"] }, { "id": "r2", "cells": ["7", "Teams"] }]
    } });
    let bind =
        json!({ "op": "bind_data", "target": { "slide": "s", "element": "f" }, "param": "figures", "data": "w" });
    run(&mut deck, vec![add, bind]).unwrap_or_else(|e| panic!("refused: {e:?}"));
    let binding = figures_binding(&deck);
    (deck, binding)
}

fn retype(binding: &ListBinding, ty: &str) -> Value {
    json!({ "op": "set_column_type", "data": binding.data, "column": binding.fields["value"], "type": ty })
}

#[test]
fn set_column_type_number_to_text_under_a_figure_column_is_refused() {
    let (mut deck, binding) = listed_on_text_figures();
    run(&mut deck, vec![retype(&binding, "number")]).unwrap_or_else(|e| panic!("refused: {e:?}"));
    let zero = json!({ "op": "edit_data", "data": binding.data,
        "change": { "op": "set_cell", "row": "r1", "column": binding.fields["value"], "value": 0 } });
    run(&mut deck, vec![zero]).unwrap_or_else(|e| panic!("refused: {e:?}"));
    refused(&mut deck, vec![retype(&binding, "text")]);
}

#[test]
fn put_view_data_refusal_restores_the_view_slide() {
    let mut deck = listed();
    let before = deck.clone();
    // No figure list shows data `p`: only the target slide is saved.
    let put = json!({ "op": "put_view_data", "target": { "slide": "s", "element": "f" }, "param": "figures",
        "id": "p", "name": "put", "table": {
            "generation": "g1",
            "columns": [{ "id": "c1", "name": "value" }, { "id": "c2", "name": "label" }],
            "rows": [{ "id": "r1", "cells": ["Domain", "Scope"] }]
        } });
    let mut op: Op = serde_json::from_value(put).unwrap_or_else(|e| panic!("{e}"));
    let Op::PutViewData { seal, .. } = &mut op else { panic!("not a put_view_data") };
    *seal = Seal::sealed();
    let err = op.apply(&mut deck, &with_kpi()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(deck).is_equal_to(before);
}

/// Pins the gate and the restore of data and slides for `edit_data`, which saves no slide.
#[test]
fn edit_data_refusal_still_restores_the_data() {
    let mut deck = listed();
    let before = deck.clone();
    let op: Op = serde_json::from_value(set_cell(&deck, "b", "Domain")).unwrap_or_else(|e| panic!("{e}"));
    let err = op.apply(&mut deck, &with_kpi()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(deck.data).is_equal_to(before.data);
    assert_that!(deck.truncated).is_equal_to(before.truncated);
    assert_that!(deck.slides).is_equal_to(before.slides);
}

#[test]
fn bind_data_on_a_missing_slide_takes_no_guard() {
    let mut deck = listed();
    let data = figures_binding(&deck).data;
    let bind =
        json!({ "op": "bind_data", "target": { "slide": "gone", "element": "f" }, "param": "figures", "data": data });
    let op: Op = serde_json::from_value(bind).unwrap_or_else(|e| panic!("{e}"));
    let unchecked = op.clone().apply_unchecked(&mut deck.clone(), &with_kpi()).map_err(|e| e.kind());
    assert_that!(unchecked).is_equal_to(Err(OpErrorKind::SlideNotFound));
    let got = op.apply(&mut deck, &with_kpi()).map_err(|e| e.kind());
    assert_that!(got).is_equal_to(Err(OpErrorKind::SlideNotFound));
}
