//! Opening a deck lifts the inline items of its flat lists into deck data, as prepare does; a
//! list that does not lift stays inline, read-only, and is reported (t-1811).

use std::path::{Path, PathBuf};

use oku_slides_core::{Deck, Element, Issue, ListBinding, ListItem, Op, ParamValue};
use oku_slides_i18n::{Localize, Localizer, Message};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::lift_inline_data;
use crate::lib_tests_support::{Data, add_frise_to, data_dir, fixture_path, session_in};
use crate::test_support::FRISE_TEST;
use crate::{Session, Warning};

/// The timeline `fr` of `deck` on `s-constat`.
fn frise_mut(deck: &mut Deck) -> &mut Element {
    let slide = deck.slide_mut("s-constat").unwrap_or_else(|| panic!("no s-constat"));
    let blocks = slide.params.slots_mut().find(|(name, _)| *name == "blocks").map(|(_, children)| children);
    let blocks = blocks.unwrap_or_else(|| panic!("no blocks"));
    blocks.iter_mut().find(|e| e.id == "fr").unwrap_or_else(|| panic!("no fr"))
}

/// A deck file holding the fixture with a `frise` element `fr` (widget `source`) whose
/// `etapes` are the inline `items`, as a hand-written deck or an older pack leaves them.
fn saved_with_inline(data: &Data, source: &str, items: &Value) -> PathBuf {
    let mut s = session_in(&data.0);
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("open: {}", e.one_line()));
    s.set_widget(None, "frise", source.to_owned()).unwrap_or_else(|e| panic!("frise: {}", e.one_line()));
    add_frise_to(&mut s);
    let mut deck = s.deck().clone();
    let items: Vec<ListItem> = serde_json::from_value(items.clone()).unwrap_or_else(|e| panic!("items: {e}"));
    frise_mut(&mut deck).params.set("etapes".to_owned(), ParamValue::List(items));
    // The data the default steps were lifted into: no view reads it any more.
    deck.data.clear();
    s.doc.sources.apply_silent(deck).unwrap_or_else(|e| panic!("silent: {e:?}"));
    let path = data.0.join("frise.oku-slides.pdf");
    s.save(Some(&path)).unwrap_or_else(|e| panic!("save: {}", e.one_line()));
    path
}

fn reopen(data: &Data, path: &Path) -> Session {
    let mut s = session_in(&data.0);
    s.open(path).unwrap_or_else(|e| panic!("reopen: {}", e.one_line()));
    s
}

fn etapes(s: &Session) -> Option<ParamValue> {
    let located = s.deck().slide("s-constat").and_then(|sl| sl.locate("fr"));
    located.and_then(|l| l.element.params.get("etapes").cloned())
}

/// The `(field, text)` of each field of `fr`, as rendered.
fn fields(s: &Session) -> Vec<(String, String)> {
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    view.fields.iter().filter(|f| f.owner == "fr").map(|f| (f.field.to_string(), f.text.to_string())).collect()
}

fn op(v: Value) -> Op {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("op: {e}"))
}

fn steps() -> Value {
    json!([{ "id": "a", "date": "2019", "texte": "Création" }, { "id": "b", "date": "2021", "texte": "Client" }])
}

#[test]
fn open_lifts_an_inline_flat_list_into_a_data_view() {
    let data = data_dir();
    let path = saved_with_inline(&data, FRISE_TEST, &steps());
    let mut s = reopen(&data, &path);
    let Some(ParamValue::Value(value)) = etapes(&s) else { panic!("etapes is not a binding") };
    let binding = ListBinding::from_value(&value).unwrap_or_else(|| panic!("etapes is not a binding: {value}"));
    assert_that!(s.deck().data[&binding.data].name.as_str()).is_equal_to("etapes");
    assert_that!(fields(&s)).is_equal_to(vec![
        ("etapes/a/date".to_owned(), "2019".to_owned()),
        ("etapes/a/texte".into(), "Création".into()),
        ("etapes/b/date".into(), "2021".into()),
        ("etapes/b/texte".into(), "Client".into()),
    ]);
    // Lifting is not an edit: no undo step, no notice.
    assert_that!((s.snapshot().can_undo, s.doc.notice.clone())).is_equal_to((false, None));

    let edit = op(json!({ "op": "edit_list", "target": { "slide": "s-constat", "element": "fr" },
        "param": "etapes", "change": { "op": "set_field", "item": "b", "field": "texte", "value": "Premier client" } }));
    s.apply("texte", vec![edit], None).unwrap_or_else(|e| panic!("edit: {}", e.one_line()));
    assert_that!(fields(&s)[3]).is_equal_to(("etapes/b/texte".to_owned(), "Premier client".to_owned()));
}

#[test]
fn open_checks_the_assets_of_a_lifted_list_as_data_cells() {
    let source =
        FRISE_TEST.replace(r#"date: p.plain(label: "Date")"#, r#"date: p.plain(label: "Date"), img: p.asset()"#);
    assert_that!(source.as_str()).is_not_equal_to(FRISE_TEST);
    let missing = format!("sha256:{}", "0".repeat(64));
    let data = data_dir();
    let path = saved_with_inline(&data, &source, &json!([{ "id": "a", "texte": "Création", "img": missing }]));
    let s = reopen(&data, &path);
    let issues: Vec<String> = s.deck_issues().iter().map(|i| i.message.id().to_owned()).collect();
    assert_that!(issues).is_equal_to(vec!["issue-list-cell-invalid".to_owned()]);
}

/// Opens a deck whose `etapes` are the inline `items`, which do not lift, and checks they stay
/// inline with their text, render, cause no notice and are warned of in the snapshot, by key and in fr.
fn assert_kept_inline(source: &str, items: &Value, texts: &[(&str, &str)]) {
    let data = data_dir();
    let path = saved_with_inline(&data, source, items);
    let s = reopen(&data, &path);
    let Some(ParamValue::List(kept)) = etapes(&s) else { panic!("etapes is not inline: {:?}", etapes(&s)) };
    let kept: Vec<(String, String)> = kept
        .iter()
        .map(|i| match i.values.get("texte") {
            Some(ParamValue::Text(t)) => (i.id.clone(), t.clone()),
            other => panic!("texte of {}: {other:?}", i.id),
        })
        .collect();
    let want: Vec<(String, String)> = texts.iter().map(|(id, t)| ((*id).to_owned(), (*t).to_owned())).collect();
    assert_that!(kept).is_equal_to(&want);
    let rendered: Vec<String> = fields(&s).into_iter().filter(|(f, _)| f.ends_with("/texte")).map(|(_, t)| t).collect();
    assert_that!(rendered).is_equal_to(want.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>());
    // Nothing was set aside: no notice, no undo step.
    assert_that!((s.snapshot().can_undo, s.doc.notice.clone())).is_equal_to((false, None));

    // The snapshot warns that the list is kept inline, read-only, for as long as it stays so.
    let kept = Issue {
        slide: Some("s-constat".to_owned()),
        element: Some("fr".to_owned()),
        message: Message::new("issue-list-inline-kept").arg("param", "etapes"),
    };
    assert_that!(s.deck_issues()).is_equal_to(vec![kept.clone()]);
    let fr = kept.localize(&Localizer::new(Some("fr")));
    assert_that!((fr.contains("etapes"), fr.contains("lecture seule"))).is_equal_to((true, true));
    let text = kept.message.localize(&Localizer::new(Some("fr")));
    let warning = Warning { slide: kept.slide.clone(), element: kept.element.clone(), text };
    assert_that!(s.snapshot().warnings).contains(&warning);
    // The element's panel shows it as a note.
    assert_that!(crate::element_panel::element_panel_tests::notes(&s, "s-constat", "fr")).contains(&warning.text);
    // Re-lifting changes nothing and sets nothing aside.
    let mut deck = s.deck().clone();
    assert_that!(lift_inline_data(&mut deck, &s.chart_labels, &s.registry)).is_empty();
    assert_that!(&deck).is_equal_to(s.deck());
}

#[test]
fn open_keeps_and_reports_an_inline_flat_list_with_a_stale_nested_column() {
    // A step written while its pack still had a nested `notes` column: the flat schema no
    // longer knows it, so the lift refuses the list.
    let items = json!([
        { "id": "a", "date": "2019", "texte": "Création", "notes": [{ "id": "n1", "n": "Une note" }] },
        { "id": "b", "date": "2021", "texte": "Client" },
    ]);
    assert_kept_inline(FRISE_TEST, &items, &[("a", "Création"), ("b", "Client")]);
}

#[test]
fn open_keeps_and_reports_an_inline_flat_list_with_an_invalid_row_id() {
    // `étape-1` is a list item id, never a row id: the lift refuses the list.
    let items = json!([{ "id": "étape-1", "texte": "Création" }, { "id": "b", "texte": "Client" }]);
    assert_kept_inline(FRISE_TEST, &items, &[("étape-1", "Création"), ("b", "Client")]);
}
