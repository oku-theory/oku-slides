//! Since t-2090 the body fill reaches only the element directly in a region, so
//! `clear-body-fill()` is a library no-op. `base/stack` stopped calling it in a new
//! base version; its stacks must fill their region exactly as the previous version,
//! still shipped and trusted for the decks that pin it.

use std::collections::BTreeMap;
use std::sync::Arc;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::{DECK_VERSION, Deck, PackFiles, PackKind, WidgetFile};
use oku_slides_render::{BuiltinPack, Fonts, PackSet, PackWidgets, Renderer, is_trusted_pack, load_registry};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{deck_with_data, pixels_of, theme_tokens};

/// The previous shipped base, as kept in `fixtures/packs`.
const PREVIOUS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/packs/base-3cb9ae1d");

/// The previous shipped base, read from its fixture.
fn previous_base() -> PackWidgets {
    let read = |rel: &str| std::fs::read(format!("{PREVIOUS_DIR}/{rel}")).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let dir = std::fs::read_dir(format!("{PREVIOUS_DIR}/widgets")).unwrap_or_else(|e| panic!("{e}"));
    let sources: Vec<(WidgetFile, Vec<u8>)> = dir
        .map(|e| e.unwrap_or_else(|e| panic!("{e}")).file_name().to_string_lossy().into_owned())
        .map(|n| {
            let name = n.strip_suffix(".typ").unwrap_or_else(|| panic!("not a widget file: {n}"));
            (WidgetFile::parse(name).unwrap_or_else(|| panic!("{n}")), read(&format!("widgets/{n}")))
        })
        .collect();
    let widgets = sources.iter().map(|(f, b)| (f.clone(), b.as_slice()));
    let files = PackFiles::from_bytes(PackKind::Widgets, &read("widgets.json"), widgets)
        .unwrap_or_else(|| panic!("unreadable fixture"));
    assert_that!(files.widgets()[&WidgetFile::parse("stack").unwrap_or_else(|| panic!("stack"))].as_str())
        .contains("clear-body-fill()");
    PackWidgets::from_files(base::namespace(), &files).unwrap_or_else(|e| panic!("{e}"))
}

/// A renderer over `base` and the built-in essentiel, on the built-in defaults layer.
fn renderer_on(base: PackWidgets) -> Renderer {
    let essentiel = BuiltinPack::Essentiel.widgets().unwrap_or_else(|e| panic!("{e}"));
    let set = PackSet::new(vec![base, essentiel]).unwrap_or_else(|e| panic!("{e}"));
    let registry = Arc::new(load_registry(&Fonts::default(), &set).unwrap_or_else(|e| panic!("{e}")));
    let mut r = Renderer::new(Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    r.set_widgets(&set, registry).unwrap_or_else(|e| panic!("{e}"));
    r.set_theme(Some(theme_tokens(None))).unwrap_or_else(|e| panic!("{e}"));
    r
}

fn card(id: &str, paragraphs: usize) -> Value {
    let body: Vec<Value> = (0..paragraphs)
        .map(|_| json!({ "runs": [{ "t": "Teams ship weekly and retire what nobody uses." }] }))
        .collect();
    json!({ "id": id, "kind": base::CARD, "params": { "title": format!("Card {id}"), "body": body } })
}

/// A content slide `s{i}` holding one stack of three uneven cards with `params`, then a text.
fn slide(i: usize, params: &Value) -> Value {
    let mut p = params.clone();
    p["children"] = json!([card(&format!("a{i}"), 1), card(&format!("b{i}"), 3), card(&format!("c{i}"), 2)]);
    json!({ "id": format!("s{i}"), "kind": essentiel::CONTENT, "params": {
        "title": format!("Slide {i}"),
        "blocks": [
            { "id": format!("k{i}"), "kind": base::STACK, "params": p },
            { "id": format!("t{i}"), "kind": base::TEXT, "params": { "body": [{ "runs": [{ "t": "A note." }] }] } }
        ]
    } })
}

/// Slides covering each way a stack meets a fixed-height region.
fn deck() -> Deck {
    let stacks = [
        json!({ "layout": "columns" }),
        json!({ "layout": "columns", "weights": "1:2:1", "align": "stretch" }),
        json!({ "layout": "columns", "align": "center" }),
        json!({ "layout": "grid", "count": 2, "hero": "tall" }),
        json!({ "layout": "rows", "gap": "sm" }),
    ];
    let slides: Vec<Value> = stacks.iter().enumerate().map(|(i, p)| slide(i, p)).collect();
    deck_with_data(json!({ "version": DECK_VERSION, "params": { "title": "T" }, "slides": slides }))
}

#[test]
fn previous_base_is_the_version_before_the_current_one_and_stays_trusted() {
    let previous = previous_base();
    let shipped: Vec<&str> = BuiltinPack::Base.shipped_versions().collect();
    let current = BuiltinPack::Base.widgets().unwrap_or_else(|e| panic!("{e}"));
    assert_that!((previous.id(), current.id())).is_equal_to((shipped[shipped.len() - 2], shipped[shipped.len() - 1]));
    assert_that!(is_trusted_pack(&previous)).is_true();
    let stack = WidgetFile::parse("stack").unwrap_or_else(|| panic!("stack"));
    assert_that!(current.files()[&stack].contains("clear-body-fill")).is_false();
}

#[test]
fn stack_fills_render_as_with_the_previous_base() {
    let deck = deck();
    let current = BuiltinPack::Base.widgets().unwrap_or_else(|e| panic!("{e}"));
    let now = renderer_on(current).render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let before = renderer_on(previous_base()).render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    assert_that!((now.page_count(), before.page_count())).is_equal_to((5, 5));
    for page in 0..now.page_count() {
        asserting(&format!("page {page}")).that(&(pixels_of(&now, page) == pixels_of(&before, page))).is_true();
    }
}
