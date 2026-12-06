use std::collections::BTreeMap;

use oku_slides_core::kinds::essentiel;
use oku_slides_core::tokens::theme_layer;
use oku_slides_core::{DECK_VERSION, Deck};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::fonts::Fonts;
use crate::{Compiled, Renderer};

fn deck(tokens: &Value, first_title: &str) -> Deck {
    let json = json!({
        "version": DECK_VERSION,
        "tokens": tokens,
        "slides": [
            { "id": "a", "kind": essentiel::CHAPTER, "params": { "title": first_title } },
            { "id": "b", "kind": essentiel::CHAPTER, "params": { "title": "Second" } }
        ]
    });
    Deck::from_json(&json.to_string()).unwrap()
}

fn render(deck: &Deck) -> Compiled {
    let mut r = Renderer::with_builtins(Fonts::default()).unwrap();
    let packs = crate::builtin_component_defaults().unwrap();
    r.set_theme(Some(theme_layer(packs.iter().map(|(ns, d)| (ns, d.clone())), None))).unwrap();
    r.render(deck, &BTreeMap::new()).unwrap()
}

fn looks(c: &Compiled) -> Vec<u128> {
    c.page_looks()
}

#[test]
fn page_look_unused_token_keeps_every_page() {
    let before = render(&deck(&json!({}), "First"));
    let after = render(&deck(&json!({ "unused_key": 1 }), "First"));
    assert_that!(looks(&after)).is_equal_to(looks(&before));
}

#[test]
fn page_look_title_change_changes_its_page_only() {
    let before = looks(&render(&deck(&json!({}), "First")));
    let after = looks(&render(&deck(&json!({}), "Other, longer title")));
    assert_that!(after[0]).is_not_equal_to(before[0]);
    assert_that!(after[1]).is_equal_to(before[1]);
}

#[test]
fn page_looks_one_per_page() {
    let c = render(&deck(&json!({}), "First"));
    assert_that!(c.page_looks()).has_length(c.page_count());
    assert_that!(c.page_hashes()).has_length(c.page_count());
}

#[test]
fn page_look_link_url_change_changes_its_page() {
    let before = looks(&render(&deck(&json!({}), "[First](https://a.example)")));
    let after = looks(&render(&deck(&json!({}), "[First](https://b.example)")));
    assert_that!(after[0]).is_not_equal_to(before[0]);
    assert_that!(after[1]).is_equal_to(before[1]);
}
