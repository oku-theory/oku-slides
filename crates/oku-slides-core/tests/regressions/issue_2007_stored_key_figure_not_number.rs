//! t-2007: t-1972 refuses a key figure that an op sets to a non-number, but a deck stored before
//! the rule, a pack swap or a merge can hold one. `validate` reports each stored one, with the
//! cell it sits in, so the agent and the judge see it, with the localized message of the op
//! refusal.

use oku_slides_core::*;
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::kpi_registry;

const FIGURE: &str = "issue-key-figure-not-number";
const MORE: &str = "issue-key-figure-not-number-more";

/// A deck whose slide `s` holds `blocks`.
fn deck_of(blocks: &Value) -> Deck {
    let deck = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": blocks } }] });
    Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

/// Slide `s` holding `test-fig/kpi` `k` at `value` and `test-fig/kpis` `l` with figures `12 %`
/// and `value`.
fn deck(value: &str) -> Deck {
    deck_of(&json!([
        { "id": "k", "kind": "test-fig/kpi", "params": { "value": value, "label": "Growth" } },
        { "id": "l", "kind": "test-fig/kpis", "params": { "figures": [
            { "id": "a", "value": "12 %", "label": "Growth" },
            { "id": "b", "value": value, "label": "Churn" }
        ] } }
    ]))
}

/// The stored-figure issues of `deck`, `-more` ones included.
fn found(deck: &Deck) -> Vec<Issue> {
    let all = validate(deck, &kpi_registry(), None);
    all.into_iter().filter(|i| i.message.id().starts_with(FIGURE)).collect()
}

fn at(issue: &Issue) -> (Option<&str>, Option<&str>) {
    (issue.slide.as_deref(), issue.element.as_deref())
}

#[rstest]
#[case::word("Domain")]
#[case::ordinal("1st")]
#[case::lone_zero("0")]
fn issue_2007_stored_non_number_is_reported_with_its_cell(#[case] value: &str) {
    let found = found(&deck(value));
    assert_that!(found.iter().map(at).collect::<Vec<_>>())
        .is_equal_to(vec![(Some("s"), Some("k")), (Some("s"), Some("l"))]);
    let de = found[0].localize(&Localizer::new(Some("de")));
    assert_that!(de.as_str()).contains(value);
    assert_that!(de.as_str()).contains("Kennzahl");
    let fr = found[1].localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains("n’est pas un nombre");
    assert_that!(fr.as_str()).contains("(b / value)");
}

#[test]
fn issue_2007_stored_numbers_and_whitespace_are_not_reported() {
    let deck = deck_of(&json!([
        { "id": "k", "kind": "test-fig/kpi", "params": { "value": "  " } },
        { "id": "l", "kind": "test-fig/kpis", "params": { "figures": [
            { "id": "a", "value": "12 %" }, { "id": "b", "value": "  " }, { "id": "c", "value": "Domain" }
        ] } }
    ]));
    let found = found(&deck);
    assert_that!(found.iter().map(at).collect::<Vec<_>>()).is_equal_to(vec![(Some("s"), Some("l"))]);
    assert_that!(found[0].localize(&Localizer::new(Some("de"))).as_str()).contains("(c / value)");
}

#[test]
fn issue_2007_two_bad_cells_give_two_issues() {
    let deck = deck_of(&json!([{ "id": "l", "kind": "test-fig/kpis", "params": { "figures": [
        { "id": "a", "value": "Domain" }, { "id": "b", "value": "Rank" }
    ] } }]));
    let texts: Vec<_> = found(&deck).iter().map(|i| i.localize(&Localizer::new(Some("de")))).collect();
    assert_that!(texts.len()).is_equal_to(2);
    assert_that!(texts[0].as_str()).contains("Domain");
    assert_that!(texts[0].as_str()).contains("(a / value)");
    assert_that!(texts[1].as_str()).contains("Rank");
    assert_that!(texts[1].as_str()).contains("(b / value)");
}

#[test]
fn issue_2007_nested_element_is_reported_in_slot_order() {
    let deck = deck_of(&json!([
        { "id": "k0", "kind": "test-fig/kpi", "params": { "value": "Domain" } },
        { "id": "box", "kind": "test/frame-box", "params": { "children": [
            { "id": "k1", "kind": "test-fig/kpi", "params": { "value": "Rank" } }
        ] } }
    ]));
    let issues = validate(&deck, &kpi_registry(), None);
    let order: Vec<_> =
        issues.iter().filter(|i| i.message.id() == FIGURE).map(|i| i.element.as_deref().unwrap_or("")).collect();
    assert_that!(order).is_equal_to(vec!["k0", "k1"]);
}

#[test]
fn issue_2007_slide_level_figure_is_reported_on_the_slide() {
    let deck = Deck::from_json(
        &json!({ "slides": [{ "id": "s", "kind": "test-fig-slide/kpi-slide", "params": { "value": "Domain" } }] })
            .to_string(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let found = found(&deck);
    assert_that!(found.iter().map(at).collect::<Vec<_>>()).is_equal_to(vec![(Some("s"), None)]);
}

#[test]
fn issue_2007_bound_cell_names_the_data_table() {
    let deck = json!({
        "version": 13, "params": {},
        "data": { "d": { "name": "figures", "inline": true, "kind": "manual", "table": {
            "generation": "g", "columns": [{ "id": "cv", "name": "value", "type": "text" }],
            "rows": ["a", "b"], "cells": { "a/cv": "12 %", "b/cv": "Domain" }
        } } },
        "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
            { "id": "f", "kind": "test-fig/kpis", "params": { "figures": { "data": "d", "fields": { "value": "cv" } } } }
        ] } }]
    });
    let deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let found = found(&deck);
    assert_that!(found.iter().map(at).collect::<Vec<_>>()).is_equal_to(vec![(Some("s"), Some("f"))]);
    let de = found[0].localize(&Localizer::new(Some("de")));
    assert_that!(de.as_str()).contains("Datentabelle: b / value");
    assert_that!(de.as_str()).contains("Domain");
}

#[test]
fn issue_2007_a_flood_of_bad_cells_is_capped_with_a_count() {
    let extra = 44;
    let items: Vec<_> =
        (0..LIST_INVALID_MAX + extra).map(|i| json!({ "id": format!("i{i}"), "value": "Domain" })).collect();
    let deck = deck_of(&json!([{ "id": "l", "kind": "test-fig/kpis", "params": { "figures": items } }]));
    let found = found(&deck);
    assert_that!(found.len()).is_equal_to(LIST_INVALID_MAX + 1);
    let last = &found[LIST_INVALID_MAX];
    assert_that!(last.message.id()).is_equal_to(MORE);
    assert_that!(last.localize(&Localizer::new(Some("fr"))).as_str()).contains(extra.to_string());
}

#[rstest]
#[case::de("de", "1 weiterer Wert ist keine Zahl")]
#[case::ru("ru", "ещё 1 значение не является числом")]
fn issue_2007_one_unlisted_cell_takes_the_singular(#[case] locale: &str, #[case] text: &str) {
    let items: Vec<_> = (0..=LIST_INVALID_MAX).map(|i| json!({ "id": format!("i{i}"), "value": "Domain" })).collect();
    let deck = deck_of(&json!([{ "id": "l", "kind": "test-fig/kpis", "params": { "figures": items } }]));
    let found = found(&deck);
    assert_that!(found.len()).is_equal_to(LIST_INVALID_MAX + 1);
    assert_that!(found[LIST_INVALID_MAX].message.id()).is_equal_to(MORE);
    assert_that!(found[LIST_INVALID_MAX].localize(&Localizer::new(Some(locale))).as_str()).contains(text);
}
