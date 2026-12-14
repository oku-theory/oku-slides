//! Synthetic decks for the tests of the review's text checks (`deck_text`, `gone_text`,
//! `replaced_text`): content slides with a title, a kicker and bullets, a byline in the params.

use oku_slides_core::Deck;
use serde_json::{Value, json};

use super::deck_text::DeckText;
use crate::test_support::registry;

/// A content slide: id, title, kicker (empty: none) and bullets.
pub(super) struct Page<'a>(pub &'a str, pub &'a str, pub &'a str, pub &'a [&'a str]);

fn slide(Page(id, title, kicker, bullets): &Page<'_>) -> Value {
    let body: Vec<Value> = bullets.iter().map(|b| json!({ "list": "bullet", "runs": [{ "t": b }] })).collect();
    let blocks = json!([{ "id": format!("{id}-body"), "kind": "base/text", "params": { "body": body } }]);
    let mut params = json!({ "title": title, "blocks": blocks });
    if !kicker.is_empty() {
        params["kicker"] = json!(kicker);
    }
    json!({ "id": id, "kind": "essentiel/content", "params": params })
}

/// A deck with `author` in its params and `pages`.
pub(super) fn deck(author: &str, pages: &[Page<'_>]) -> Deck {
    let slides: Vec<Value> = pages.iter().map(slide).collect();
    let json = json!({ "params": { "title": "Review", "author": author }, "slides": slides });
    Deck::from_json(&json.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

/// The text of `deck`.
pub(super) fn text(deck: &Deck) -> DeckText {
    DeckText::of(deck, &registry())
}
