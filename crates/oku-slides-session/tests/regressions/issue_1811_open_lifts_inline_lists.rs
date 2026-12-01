//! t-1811: a loaded inline flat list was reported as dropped while it stayed in the deck,
//! rendered, skipped its asset and link checks, and refused every edit (`op-data-list-inline`).
//! Its pack had turned the list from nested to flat after it was written. The pin change that
//! makes it flat now lifts it into deck data, in the same step, as prepare does; the deck saved
//! then reopens with the binding and renders the same.

use oku_slides_core::{ListBinding, Op, ParamValue};
use oku_slides_session::Session;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{data_dir, fixture_path, ok, session_in};

/// The pack widget of the tests: a timeline whose steps are a flat list (`date`, `texte`).
const FLAT: &str = include_str!("../../../../fixtures/widgets/frise-test.typ");

/// The same timeline with a nested `notes` column on each step: its steps stay inline.
fn nested() -> String {
    let column = r#"texte: p.plain(label: "Étape", default: "Nouvelle étape")"#;
    assert_that!(FLAT.contains(column)).is_true();
    FLAT.replace(column, &format!(r#"{column}, notes: p.list(label: "Notes", item: (n: p.plain(label: "Note")))"#))
}

fn op(v: Value) -> Op {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("op: {e}"))
}

/// The `etapes` value of the timeline `fr` on `s-constat`.
fn etapes(s: &Session) -> Option<ParamValue> {
    let slide = s.deck().slide("s-constat");
    slide.and_then(|sl| sl.locate("fr")).and_then(|l| l.element.params.get("etapes").cloned())
}

/// The ids of `fr`'s item boxes, then the text of each of its fields, as rendered.
fn rendered(s: &Session) -> (Vec<String>, Vec<(String, String)>) {
    let view = ok(s.slide("s-constat"));
    let items = view.items.iter().filter(|i| i.owner == "fr").map(|i| i.item.to_owned()).collect();
    let fields =
        view.fields.iter().filter(|f| f.owner == "fr").map(|f| (f.field.to_string(), f.text.to_string())).collect();
    (items, fields)
}

#[test]
fn issue_1811_list_a_pack_made_flat_is_lifted_at_the_pin_change() {
    let data = data_dir();
    let mut s = session_in(data.as_ref());
    ok(s.open(&fixture_path()));
    ok(s.set_widget(None, "frise", nested()));
    let add = op(json!({ "op": "add_element", "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
        "defaults": true, "element": { "id": "fr", "kind": "deck/frise" } }));
    ok(s.apply("frise", vec![add], None));
    // Nested, its steps stay inline; the pack then makes the list flat, which lifts it.
    assert_that!(matches!(etapes(&s), Some(ParamValue::List(items)) if items.len() == 4)).is_true();
    let before = rendered(&s);
    assert_that!(before.0).is_equal_to(vec!["d0".to_owned(), "d1".into(), "d2".into(), "d3".into()]);
    ok(s.set_widget(None, "frise", FLAT.to_owned()));
    let Some(ParamValue::Value(value)) = etapes(&s) else { panic!("etapes is not a binding") };
    assert_that!(ListBinding::from_value(&value)).is_some();
    assert_that!(rendered(&s)).is_equal_to(&before);
    let saved = data.as_ref().join("frise.oku-slides.pdf");
    ok(s.save(Some(&saved)));

    let mut reopened = session_in(data.as_ref());
    ok(reopened.open(&saved));
    let Some(ParamValue::Value(value)) = etapes(&reopened) else { panic!("etapes is not a binding") };
    let binding = ListBinding::from_value(&value).unwrap_or_else(|| panic!("etapes is not a binding: {value}"));
    assert_that!(reopened.deck().data[&binding.data].name.as_str()).is_equal_to("etapes");
    assert_that!(rendered(&reopened)).is_equal_to(&before);
    // Opening is not an edit: nothing to undo.
    assert_that!(reopened.snapshot().can_undo).is_false();

    let edit = op(json!({ "op": "edit_list", "target": { "slide": "s-constat", "element": "fr" }, "param": "etapes",
        "change": { "op": "set_field", "item": "d1", "field": "texte", "value": "Premier contrat" } }));
    ok(reopened.apply("texte", vec![edit], None));
    let fields = rendered(&reopened).1.into_iter();
    let texts: Vec<String> = fields.filter(|(f, _)| f.ends_with("/texte")).map(|(_, t)| t).collect();
    assert_that!(texts).is_equal_to(vec![
        "Création".to_owned(),
        "Premier contrat".into(),
        "International".into(),
        "Série B".into(),
    ]);
}
