//! Opening a deck lifts the inline items of its flat lists into deck data, as prepare does; a
//! list that does not lift stays inline, read-only, and is reported (t-1811).

use std::path::{Path, PathBuf};

use oku_slides_core::{Deck, Element, Issue, ListBinding, Op, ParamValue};
use oku_slides_i18n::{Localize, Localizer, Message};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::lift_stored_deck;
use crate::lib_tests_support::{Data, add_frise_to, data_dir, fixture_path, session_in};
use crate::session_view::session_view_tests::LIST_LAYOUT;
use crate::test_support::FRISE_TEST;
use crate::{Session, Warning};

/// The timeline `fr` of `deck` on `slide`.
fn frise_mut<'a>(deck: &'a mut Deck, slide: &str) -> &'a mut Element {
    let slide = deck.slide_mut(slide).unwrap_or_else(|| panic!("no {slide}"));
    let blocks = slide.params.slots_mut().find(|(name, _)| *name == "blocks").map(|(_, children)| children);
    let blocks = blocks.unwrap_or_else(|| panic!("no blocks"));
    blocks.iter_mut().find(|e| e.id == "fr").unwrap_or_else(|| panic!("no fr"))
}

/// A deck file holding the fixture with a `frise` element `fr` (widget `source`) whose
/// `etapes` are the inline `items`, as a hand-written deck or an older pack leaves them.
fn saved_with_inline(data: &Data, source: &str, items: &Value) -> PathBuf {
    saved_with(data, source, |deck| {
        frise_mut(deck, "s-constat").params.set("etapes".to_owned(), list(items));
    })
}

/// The inline list `items`.
fn list(items: &Value) -> ParamValue {
    ParamValue::List(serde_json::from_value(items.clone()).unwrap_or_else(|e| panic!("items: {e}")))
}

/// A deck file holding the fixture with a `frise` element `fr` (widget `source`) on
/// `s-constat`, then `edit` applied to the deck without its data.
fn saved_with(data: &Data, source: &str, edit: impl FnOnce(&mut Deck)) -> PathBuf {
    let mut s = session_in(&data.0);
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("open: {}", e.one_line()));
    s.set_widget(None, "frise", source.to_owned()).unwrap_or_else(|e| panic!("frise: {}", e.one_line()));
    add_frise_to(&mut s);
    let mut deck = s.deck().clone();
    edit(&mut deck);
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
    let lifted = lift_stored_deck(&mut deck, &s.chart_labels, &s.registry);
    assert_that!((lifted.dropped, lifted.warnings)).is_equal_to((Vec::new(), Vec::new()));
    assert_that!(&deck).is_equal_to(s.deck());
}

/// Opens a deck whose `etapes` are the inline `items`, which lift tolerantly, and checks they
/// became a binding, render the same `texte` fields and leave no `issue-list-inline-kept`.
fn assert_lifted(items: &Value, texts: &[&str]) {
    let data = data_dir();
    let path = saved_with_inline(&data, FRISE_TEST, items);
    let s = reopen(&data, &path);
    let Some(ParamValue::Value(value)) = etapes(&s) else { panic!("etapes is not a binding: {:?}", etapes(&s)) };
    assert_that!(ListBinding::from_value(&value)).is_some();
    let rendered: Vec<String> = fields(&s).into_iter().filter(|(f, _)| f.ends_with("/texte")).map(|(_, t)| t).collect();
    assert_that!(rendered).is_equal_to(texts.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>());
    let kept = s.deck_issues().into_iter().filter(|i| i.message.id() == "issue-list-inline-kept").count();
    assert_that!(kept).is_equal_to(0);
}

#[test]
fn open_lifts_an_inline_flat_list_with_a_stale_nested_column() {
    // A step written while its pack still had a nested `notes` column: the flat schema no
    // longer knows it, so the lift keeps it as an unmapped column of the data.
    let items = json!([
        { "id": "a", "date": "2019", "texte": "Création", "notes": [{ "id": "n1", "n": "Une note" }] },
        { "id": "b", "date": "2021", "texte": "Client" },
    ]);
    assert_lifted(&items, &["Création", "Client"]);
}

#[test]
fn open_lifts_an_inline_flat_list_with_an_invalid_row_id() {
    // `étape-1` is a list item id, never a row id: the lift draws another one.
    let items = json!([{ "id": "étape-1", "texte": "Création" }, { "id": "b", "texte": "Client" }]);
    assert_lifted(&items, &["Création", "Client"]);
}

#[test]
fn open_keeps_and_reports_an_inline_flat_list_with_a_cell_past_the_data_cap() {
    // A data cell holds at most `MAX_TEXT_BYTES`: the lift refuses the list, which stays inline.
    let long = "x".repeat(oku_slides_data::limits::MAX_TEXT_BYTES + 1);
    let items = json!([{ "id": "a", "texte": long }, { "id": "b", "texte": "Client" }]);
    assert_kept_inline(FRISE_TEST, &items, &[("a", &long), ("b", "Client")]);
}

#[test]
fn open_that_lifts_leaves_the_tab_clean() {
    let data = data_dir();
    let items = json!([{ "id": "étape-1", "texte": "Création" }, { "id": "b", "texte": "Client" }]);
    let path = saved_with_inline(&data, FRISE_TEST, &items);
    let s = reopen(&data, &path);
    assert_that!(matches!(etapes(&s), Some(ParamValue::Value(_)))).is_true();
    assert_that!(s.dirty_revision()).is_none();
    assert_that!((s.snapshot().can_undo, s.doc.notice.clone())).is_equal_to((false, None));
}

/// The test timeline as the widget `jalons`, with a nested `notes` column on each step: its
/// steps stay inline (as in `issue_1811`).
fn nested_jalons() -> String {
    let column = r#"texte: p.plain(label: "Étape", default: "Nouvelle étape")"#;
    assert_that!(FRISE_TEST.contains(column)).is_true();
    let nested = format!(r#"{column}, notes: p.list(label: "Notes", item: (n: p.plain(label: "Note")))"#);
    FRISE_TEST.replace(column, &nested).replace(r#"widget("frise""#, r#"widget("jalons""#)
}

#[test]
fn open_raises_no_inline_kept_for_nested_empty_or_slide_lists() {
    let data = data_dir();
    let mut s = session_in(&data.0);
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("open: {}", e.one_line()));
    for (name, source) in [("frise", FRISE_TEST.to_owned()), ("jalons", nested_jalons()), ("liste", LIST_LAYOUT.into())]
    {
        s.set_widget(None, name, source).unwrap_or_else(|e| panic!("{name}: {}", e.one_line()));
    }
    let add = |id: &str, kind: &str, defaults: bool| {
        op(json!({ "op": "add_element", "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
            "defaults": defaults, "element": { "id": id, "kind": kind } }))
    };
    let slide = op(json!({ "op": "add_slide", "slide": { "id": "s-liste", "kind": "deck-layouts/liste" } }));
    let ops = vec![add("fr", "deck/frise", false), add("jl", "deck/jalons", true), slide];
    s.apply("listes", ops, None).unwrap_or_else(|e| panic!("add: {}", e.one_line()));
    let mut deck = s.deck().clone();
    let liste = deck.slide_mut("s-liste").unwrap_or_else(|| panic!("no s-liste"));
    liste.params.set("items".to_owned(), list(&json!([{ "id": "a", "t": "un" }])));
    s.doc.sources.apply_silent(deck).unwrap_or_else(|e| panic!("silent: {e:?}"));
    let path = data.0.join("listes.oku-slides.pdf");
    s.save(Some(&path)).unwrap_or_else(|e| panic!("save: {}", e.one_line()));

    let s = reopen(&data, &path);
    let jalons = s.deck().slide("s-constat").and_then(|sl| sl.locate("jl")).map(|l| l.element.params.clone());
    let nested = jalons.and_then(|p| p.get("etapes").cloned());
    assert_that!(matches!(nested, Some(ParamValue::List(items)) if !items.is_empty())).is_true();
    let kept = s.deck_issues().into_iter().filter(|i| i.message.id() == "issue-list-inline-kept").count();
    assert_that!(kept).is_equal_to(0);
    let items = s.deck().slide("s-liste").and_then(|sl| sl.params.get("items").cloned());
    let Some(ParamValue::Value(value)) = items else { panic!("items is not a binding: {items:?}") };
    assert_that!(ListBinding::from_value(&value)).is_some();
    // A replica stores no empty list (the view would differ from its read): an empty `etapes`
    // reaches the lift only from a deck in memory, which it leaves with no list kept.
    let mut deck = s.deck().clone();
    frise_mut(&mut deck, "s-constat").params.set("etapes".to_owned(), list(&json!([])));
    let lifted = lift_stored_deck(&mut deck, &s.chart_labels, &s.registry);
    assert_that!((lifted.dropped, lifted.warnings)).is_equal_to((Vec::new(), Vec::new()));
    assert_that!(super::inline_lists(&deck, &s.registry)).is_empty();
}

/// A slide layout `nombres` whose list `items` holds numbers.
const NUMBER_LAYOUT: &str = r#"#import "/oku-slides/lib.typ": widget, params as p
#let widget = widget("nombres", category: "slide", params: (items: p.list(item: (n: p.number()), default: ())),
  (args, ctx) => [#args.items.len()])
"#;

#[test]
fn open_lift_of_a_mistyped_number_still_reads_the_valid_ones() {
    let data = data_dir();
    let mut s = session_in(&data.0);
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("open: {}", e.one_line()));
    s.set_widget(None, "nombres", NUMBER_LAYOUT.into()).unwrap_or_else(|e| panic!("layout: {}", e.one_line()));
    let slide = op(json!({ "op": "add_slide", "slide": { "id": "s-nombres", "kind": "deck-layouts/nombres" } }));
    s.apply("nombres", vec![slide], None).unwrap_or_else(|e| panic!("add: {}", e.one_line()));
    let mut deck = s.deck().clone();
    let nombres = deck.slide_mut("s-nombres").unwrap_or_else(|| panic!("no s-nombres"));
    nombres.params.set("items".to_owned(), list(&json!([{ "id": "a", "n": "abc" }, { "id": "b", "n": 4 }])));
    s.doc.sources.apply_silent(deck).unwrap_or_else(|e| panic!("silent: {e:?}"));
    let path = data.0.join("nombres.oku-slides.pdf");
    s.save(Some(&path)).unwrap_or_else(|e| panic!("save: {}", e.one_line()));

    let s = reopen(&data, &path);
    let stored = s.deck().slide("s-nombres").and_then(|sl| sl.params.get("items").cloned());
    let Some(ParamValue::Value(value)) = stored else { panic!("items is not a binding: {stored:?}") };
    assert_that!(ListBinding::from_value(&value).map(|b| b.fields.contains_key("n"))).is_equal_to(Some(true));
    let read = s.list_read();
    let items = read.deck.slide("s-nombres").and_then(|sl| sl.params.get("items").cloned());
    let Some(ParamValue::List(items)) = items else { panic!("items are not read: {items:?}") };
    let numbers: Vec<(String, Option<f64>)> = items
        .iter()
        .map(|i| {
            let n = match i.values.get("n") {
                Some(ParamValue::Value(v)) => v.as_f64(),
                _ => None,
            };
            (i.id.clone(), n)
        })
        .collect();
    assert_that!(numbers).is_equal_to(vec![("a".to_owned(), None), ("b".to_owned(), Some(4.0))]);
}

/// Each data of `s` with its name, column ids and row ids.
fn lifted_ids(s: &Session) -> Vec<(String, String, Vec<String>, Vec<String>)> {
    let data = s.deck().data.iter();
    data.map(|(id, d)| {
        let t = d.table().unwrap_or_else(|| panic!("{} has no table", id.as_str()));
        let columns = t.columns.iter().map(|c| c.id.clone()).collect();
        (id.as_str().to_owned(), d.name.clone(), columns, t.rows.iter().map(str::to_owned).collect())
    })
    .collect()
}

#[test]
fn open_lift_ids_are_the_same_on_two_reopens() {
    let data = data_dir();
    let path = saved_with_inline(&data, FRISE_TEST, &steps());
    let first = lifted_ids(&reopen(&data, &path));
    assert_that!(first.len()).is_equal_to(1);
    assert_that!(lifted_ids(&reopen(&data, &path))).is_equal_to(&first);
}

#[test]
fn open_lift_of_same_element_id_on_two_slides_draws_two_data() {
    let data = data_dir();
    let other = json!([{ "id": "a", "date": "2020", "texte": "Équipe" }]);
    let path = saved_with(&data, FRISE_TEST, |deck| {
        let mut copy = frise_mut(deck, "s-constat").clone();
        copy.params.set("etapes".to_owned(), list(&other));
        frise_mut(deck, "s-constat").params.set("etapes".to_owned(), list(&steps()));
        let slide = deck.slide_mut("s-priorites").unwrap_or_else(|| panic!("no s-priorites"));
        let blocks = slide.params.slots_mut().find(|(name, _)| *name == "blocks").map(|(_, children)| children);
        blocks.unwrap_or_else(|| panic!("no blocks")).push(copy);
    });
    let s = reopen(&data, &path);
    let bound = |slide: &str| {
        let located = s.deck().slide(slide).and_then(|sl| sl.locate("fr"));
        let Some(ParamValue::Value(v)) = located.and_then(|l| l.element.params.get("etapes").cloned()) else {
            panic!("etapes of {slide} is not a binding")
        };
        ListBinding::from_value(&v).unwrap_or_else(|| panic!("etapes of {slide} is not a binding: {v}")).data
    };
    let (constat, priorites) = (bound("s-constat"), bound("s-priorites"));
    assert_that!(constat).is_not_equal_to(&priorites);
    let mut names = vec![s.deck().data[&constat].name.clone(), s.deck().data[&priorites].name.clone()];
    names.sort();
    assert_that!(names).is_equal_to(vec!["etapes".to_owned(), "etapes_2".to_owned()]);
    assert_that!(s.deck().data.len()).is_equal_to(2);
}
