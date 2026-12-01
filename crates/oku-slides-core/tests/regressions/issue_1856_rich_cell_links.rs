//! t-1856: validation checked the links and highlights of a rich list column only where the deck
//! holds the items inline; the same column bound to a data read its cells unchecked, so a
//! `javascript:` link typed in a cell passed.

use oku_slides_core::{Deck, validate};
use oku_slides_data::{Data, DataId};
use serde_json::json;
use speculoos::prelude::*;

use crate::common;

/// The issues of a deck whose `etapes` list is bound to a manual data, its `note` column holding
/// `cell`, as (slide, element, id).
fn issues_of(cell: &str) -> Vec<(Option<String>, Option<String>, String)> {
    let deck = json!({ "version": 13, "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "n", "kind": "test-el/liste", "params": { "etapes": {
            "data": "d", "fields": { "date": "c1", "texte": "c2", "note": "c3" }
        } } }
    ] } }] });
    let mut deck = Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("deck: {e}"));
    let data: Data = serde_json::from_value(json!({ "name": "steps", "kind": "manual", "table": {
        "generation": "g",
        "columns": [
            { "id": "c1", "name": "date", "type": "text" },
            { "id": "c2", "name": "texte", "type": "text" },
            { "id": "c3", "name": "note", "type": "text" }
        ],
        "rows": ["r1"],
        "cells": { "r1/c1": "2019", "r1/c2": "Start", "r1/c3": cell }
    } }))
    .unwrap_or_else(|e| panic!("data: {e}"));
    let id = DataId::try_from("d".to_owned()).unwrap_or_else(|e| panic!("id: {e}"));
    deck.data.insert(id, std::sync::Arc::new(data));
    validate(&deck, &common::list_registry(), None)
        .into_iter()
        .map(|i| (i.slide.clone(), i.element.clone(), i.message.id().to_owned()))
        .collect()
}

#[test]
fn issue_1856_javascript_link_in_a_bound_rich_cell_is_reported_on_its_element() {
    assert_that!(issues_of("[x](javascript:alert)")).is_equal_to(vec![(
        Some("s".to_owned()),
        Some("n".to_owned()),
        "issue-unsupported-link".to_owned(),
    )]);
}

#[test]
fn issue_1856_web_and_mail_links_in_a_bound_rich_cell_pass() {
    assert_that!(issues_of("[a](https://oku.test) and [b](mailto:hi@oku.test)")).is_empty();
}

#[test]
fn issue_1856_zero_highlight_in_a_bound_rich_cell_is_reported() {
    assert_that!(issues_of("==x=={0}")).is_equal_to(vec![(
        Some("s".to_owned()),
        Some("n".to_owned()),
        "issue-highlight-zero".to_owned(),
    )]);
}
