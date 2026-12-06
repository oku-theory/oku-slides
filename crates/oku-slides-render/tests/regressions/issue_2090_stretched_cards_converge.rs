//! Adopting the packs that stretch the body (t-1970) made a deck of card
//! columns exceed the render worker's memory limit: a stack of cards in columns
//! followed by a text block did not settle within Typst's five passes ("document
//! did not converge", "a measured element did not stabilize"), the body fill
//! being a state read inside layouts and the box positions fed back into the
//! layout. A deck of such slides must settle.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{deck_with_data, renderer};

fn para(t: &str) -> Value {
    json!({ "runs": [{ "t": t }] })
}

fn card(id: &str, t: &str) -> Value {
    json!({ "id": id, "kind": base::CARD, "params": { "title": format!("Card {id}"), "body": [para(t)] } })
}

fn slide(i: usize, cards: usize) -> Value {
    let children: Vec<Value> =
        (0..cards).map(|c| card(&format!("c{i}-{c}"), "Teams ship weekly and retire what nobody uses.")).collect();
    json!({ "id": format!("s{i}"), "kind": essentiel::CONTENT, "params": {
        "title": format!("Slide {i}"),
        "blocks": [
            { "id": format!("k{i}"), "kind": base::STACK,
              "params": { "layout": "columns", "gap": "md", "children": children } },
            { "id": format!("t{i}"), "kind": base::TEXT, "params": { "body": [para("A closing note.")] } }
        ]
    } })
}

/// Typst's warnings that the layout did not settle (font fallbacks are left out).
fn unsettled(slides: &[Value]) -> Vec<String> {
    let deck = deck_with_data(json!({ "slides": slides }));
    let compiled = renderer().render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    compiled
        .warnings
        .iter()
        .map(|w| w.message.clone())
        .filter(|m| m.contains("converge") || m.contains("stabilize"))
        .collect()
}

#[test]
fn card_columns_above_a_text_settle() {
    let slides: Vec<Value> = (0..3).map(|i| slide(i, 2 + i)).collect();
    let warnings = unsettled(&slides);
    asserting(&format!("warnings {warnings:?}")).that(&warnings).is_empty();
}
