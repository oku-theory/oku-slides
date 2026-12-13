//! Synthetic decks and layouts for the lint unit tests: a 960 × 540 page, 40 pt margins.

use oku_slides_core::{Deck, ResolvedLists};
use serde_json::{Value, json};

use crate::{ElementBox, FieldBox, Layout, SlidePage, ZoneBox};

/// A deck from its slides, as JSON.
pub fn deck(slides: Value) -> Deck {
    serde_json::from_value(Value::Object([("slides".to_owned(), slides)].into_iter().collect())).unwrap()
}

/// No bound list: the render read none.
pub fn no_lists() -> ResolvedLists {
    ResolvedLists::new()
}

/// A body slide `id` with text elements `elements` (ids), and extra `params`. Without elements
/// it is a blank slide: a content slide with no body is an `empty_body` finding of its own.
pub fn slide(id: &str, elements: &[&str], params: Value) -> Value {
    let mut p = params;
    let body: Vec<Value> =
        elements.iter().map(|e| json!({ "id": e, "kind": "base/text", "params": { "text": "x" } })).collect();
    if !body.is_empty() {
        p["body"] = Value::Array(body);
    }
    let kind = if elements.is_empty() { "essentiel/blank" } else { "essentiel/content" };
    json!({ "id": id, "kind": kind, "params": p })
}

/// A layout with the slide markers `marks` (slide, page), on a 960 × 540 page.
pub fn layout(marks: &[(&str, usize)]) -> Layout {
    Layout {
        slides: marks.iter().map(|(s, p)| SlidePage { slide: (*s).to_owned(), page: *p }).collect(),
        tokens: Some(json!({ "page": { "width": 960, "height": 540, "margin-x": 40, "margin-bottom": 40 } })),
        ..Layout::default()
    }
}

/// The body zone of `page`: x 40, y 100, 880 × 400 (bottom 500, right 920).
pub fn zone(page: usize) -> ZoneBox {
    ZoneBox { page, x: 40.0, y: 100.0, w: 880.0, h: 400.0, grid: None }
}

/// An element box.
pub fn elem(id: &str, page: usize, (x, y, w, h): (f64, f64, f64, f64)) -> ElementBox {
    serde_json::from_value(json!({ "id": id, "page": page, "x": x, "y": y, "w": w, "h": h })).unwrap()
}

/// A non-empty text field `field` of `owner`.
pub fn field(owner: &str, field: &str, page: usize, (x, y, w, h): (f64, f64, f64, f64)) -> FieldBox {
    serde_json::from_value(json!({ "owner": owner, "field": field, "page": page, "x": x, "y": y, "w": w, "h": h }))
        .unwrap()
}
