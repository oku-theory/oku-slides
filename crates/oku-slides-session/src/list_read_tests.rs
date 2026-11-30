//! The session reads a bound list's items from its data: fields, item boxes, list handles,
//! the element panel and the data tab; writes stay ops on the deck (t-1814).

use std::time::Instant;

use oku_slides_core::{ListOp, Op};
use oku_slides_data::{CellRead, DataCell, DataId};
use oku_slides_i18n::Localizer;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::lib_tests_support::{add_frise_to, fixture_path, session_in, session_with_bound_frise};
use crate::test_support::fresh_dir;
use crate::{Session, SessionErrorKind};

fn op(v: Value) -> Op {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("op: {e}"))
}

fn id(s: &str) -> DataId {
    DataId::try_from(s.to_owned()).unwrap_or_else(|e| panic!("{e}"))
}

/// The `edit_list` op of `change` on the frise `fr`'s `etapes`.
fn edit_list(change: &Value) -> Op {
    op(json!({ "op": "edit_list", "target": { "slide": "s-constat", "element": "fr" }, "param": "etapes",
        "change": change }))
}

/// The `texte` of step `row` set to `value`, as the canvas sends it.
fn set_texte(row: &str, value: &str) -> Op {
    edit_list(&json!({ "op": "set_field", "item": row, "field": "texte", "value": value }))
}

/// The text of the field `field` of `fr` on `s-constat`, if the slide shows it.
fn field_text(s: &Session, field: &str) -> Option<String> {
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    view.fields.iter().find(|f| f.owner == "fr" && f.field == field).map(|f| f.text.to_string())
}

/// The ids of `fr`'s item boxes on `s-constat`, in box order.
fn item_ids(s: &Session) -> Vec<String> {
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    view.items.iter().filter(|i| i.owner == "fr").map(|i| i.item.to_owned()).collect()
}

/// The overlay cell `row`/`column` of the data `data`.
fn cell(s: &Session, data: &str, row: &str, column: &str) -> Option<DataCell> {
    let table = s.deck().data[&id(data)].table().unwrap_or_else(|| panic!("{data} is no table")).clone();
    match table.cell(row, column) {
        CellRead::Overlay(c) => Some(c.clone()),
        _ => None,
    }
}

#[test]
fn canvas_edit_of_bound_list_field_sets_cell() {
    let mut s = session_with_bound_frise();
    s.apply("texte", vec![set_texte("r1", "Lancement")], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(cell(&s, "d7", "r1", "c2")).is_equal_to(Some(DataCell::Text("Lancement".into())));
    assert_that!(field_text(&s, "etapes/r1/texte")).is_equal_to(Some("Lancement".to_owned()));
}

#[test]
fn canvas_edit_of_row_added_since_last_render_applies() {
    let mut s = session_with_bound_frise();
    // A row comes in with no render in between (a peer's change, or a render still running).
    let mut next = s.deck().clone();
    let insert = op(json!({ "op": "edit_data", "data": "d7", "change":
        { "op": "insert_row", "id": "r3", "cells": { "c1": "2024", "c2": "Neuve" } } }));
    oku_slides_core::apply_all(&mut next, vec![insert], &s.registry).unwrap_or_else(|e| panic!("{e:?}"));
    s.doc.sources.apply_silent(next).unwrap_or_else(|e| panic!("silent: {e:?}"));
    s.apply("texte", vec![set_texte("r3", "Renommée")], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(cell(&s, "d7", "r3", "c2")).is_equal_to(Some(DataCell::Text("Renommée".into())));
}

#[test]
fn bound_list_reads_after_failed_render() {
    let mut s = session_with_bound_frise();
    let mut next = s.deck().clone();
    let edit = op(json!({ "op": "edit_data", "data": "d7", "change":
        { "op": "set_cell", "row": "r1", "column": "c2", "value": "Fraîche" } }));
    let bad = Op::SetToken { path: vec!["size".into(), "body".into()], value: json!(true) };
    oku_slides_core::apply_all(&mut next, vec![edit, bad], &s.registry).unwrap_or_else(|e| panic!("{e:?}"));
    s.doc.sources.apply_silent(next).unwrap_or_else(|e| panic!("silent: {e:?}"));
    assert_that!(s.rerender().is_err()).is_true();
    // The layout is the last one rendered; the text is the deck's, never the render's.
    assert_that!(field_text(&s, "etapes/r1/texte")).is_equal_to(Some("Fraîche".to_owned()));
}

/// The bound frise over a session whose data folder `dir` outlives it (a worker's bases).
fn bound_frise_in(dir: &tempfile::TempDir) -> Session {
    let mut s = session_in(dir.path());
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("open: {}", e.one_line()));
    crate::test_support::set_frise_widget(&mut s);
    add_frise_to(&mut s);
    let table = json!({ "generation": "g1", "columns": [{ "id": "c1", "name": "date" }, { "id": "c2", "name": "texte" }],
        "rows": [{ "id": "r1", "cells": ["2019", "Création"] }, { "id": "r2", "cells": ["2021", "Client"] }] });
    let ops = vec![
        op(json!({ "op": "add_data", "id": "d7", "name": "steps", "table": table })),
        op(json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": "fr" }, "param": "etapes",
            "data": "d7" })),
    ];
    s.apply("bind", ops, None).unwrap_or_else(|e| panic!("bind: {}", e.one_line()));
    s
}

/// [`bound_frise_in`] a fresh folder, `d7` folded onto a base.
pub(crate) fn based_frise() -> (tempfile::TempDir, Session) {
    let dir = fresh_dir("oku-slides-list-read-");
    let mut s = bound_frise_in(&dir);
    let now = Instant::now();
    let job = s.compaction_job(&id("d7"), now, true).unwrap_or_else(|| panic!("no job"));
    let reply = job.run();
    assert_that!(s.finish_compaction(job, reply, now)).is_true();
    assert_that!(s.deck().data[&id("d7")].table().and_then(|t| t.base.as_ref()).is_some()).is_true();
    (dir, s)
}

#[test]
fn based_list_reads_the_cells_the_render_read() {
    let (_dir, mut s) = based_frise();
    s.rerender().unwrap_or_else(|e| panic!("render: {}", e.one_line()));
    assert_that!(field_text(&s, "etapes/r2/texte")).is_equal_to(Some("Client".to_owned()));
    assert_that!(s.deck_issues()).is_empty();
}

#[test]
fn based_list_without_cached_cells_is_pending_with_issue() {
    let (_dir, mut s) = based_frise();
    s.rerender().unwrap_or_else(|e| panic!("render: {}", e.one_line()));
    s.list_cache.clear();
    assert_that!(item_ids(&s)).is_empty();
    assert_that!(field_text(&s, "etapes/r2/texte")).is_none();
    let issues = s.deck_issues();
    assert_that!(issues.iter().map(|i| i.message.id()).collect::<Vec<_>>()).is_equal_to(vec!["issue-list-pending"]);
    let fr = Localizer::new(Some("fr"));
    let expected = fr.tr_with("issue-list-pending", &[("element", "fr".into())]);
    assert_that!(oku_slides_i18n::Localize::localize(&issues[0].message, &fr)).is_equal_to(expected);
}

#[test]
fn item_boxes_of_bound_list_carry_row_ids() {
    let s = session_with_bound_frise();
    assert_that!(item_ids(&s)).is_equal_to(vec!["r1".to_owned(), "r2".to_owned()]);
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    let list = view.lists.iter().find(|l| l.owner == "fr" && l.list == "etapes").unwrap_or_else(|| panic!("no list"));
    assert_that!(list.len).is_equal_to(2);
}

#[test]
fn element_list_insert_on_bound_list_adds_row() {
    let mut s = session_with_bound_frise();
    let insert = ListOp::Insert { index: None, id: "n".into(), values: serde_json::Map::new() };
    s.element_list("s-constat", "fr", "etapes", insert).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let rows = s.deck().data[&id("d7")].table().map(|t| t.rows.iter().map(str::to_owned).collect::<Vec<_>>());
    assert_that!(rows).is_equal_to(Some(vec!["r1".to_owned(), "r2".to_owned(), "n".to_owned()]));
    assert_that!(item_ids(&s)).is_equal_to(vec!["r1".to_owned(), "r2".to_owned(), "n".to_owned()]);
}

#[test]
fn based_list_pending_offers_no_list_and_warns() {
    let (_dir, mut s) = based_frise();
    s.rerender().unwrap_or_else(|e| panic!("render: {}", e.one_line()));
    s.list_cache.clear();
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    assert_that!(view.lists.iter().any(|l| l.owner == "fr")).is_false();
    let panel = s.element_panel("s-constat", "fr").unwrap_or_else(|| panic!("no panel"));
    let pending = s.localizer.tr_with("session-element-param-pending", &[("name", "Étapes".into())]);
    assert_that!(serde_json::to_string(&panel).unwrap_or_default()).contains(pending.as_str());
    // The session speaks French: the note is the French one, not the English reference.
    let en = Localizer::new(Some("en")).tr_with("session-element-param-pending", &[("name", "Étapes".into())]);
    assert_that!(s.localizer.locale()).is_equal_to("fr");
    assert_that!(pending.as_str()).is_not_equal_to(en.as_str());
    let issue = s.localizer.tr_with("issue-list-pending", &[("element", "fr".into())]);
    assert_that!(s.snapshot().warnings.iter().any(|w| w.text == issue)).is_true();
}

#[test]
fn search_finds_a_word_only_in_a_bound_list_cell() {
    let mut s = session_with_bound_frise();
    s.apply("texte", vec![set_texte("r1", "Zéphyrine")], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let hits: Vec<&str> = s.search("zephyrine").iter().map(|h| h.slide).collect();
    assert_that!(hits).is_equal_to(vec!["s-constat"]);
}

#[test]
fn element_panel_of_bound_list_shows_its_rows() {
    let s = session_with_bound_frise();
    let panel = s.element_panel("s-constat", "fr").unwrap_or_else(|| panic!("no panel"));
    let text = serde_json::to_string(&panel).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(text).contains("Client");
    // The frise's defaults are not its items.
    assert_that!(text).does_not_contain("Premier client");
}

#[test]
fn undo_of_list_edit_restores_cell() {
    let mut s = session_with_bound_frise();
    s.apply("texte", vec![set_texte("r1", "Lancement")], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    s.undo().unwrap_or_else(|e| panic!("undo: {}", e.one_line()));
    assert_that!(field_text(&s, "etapes/r1/texte")).is_equal_to(Some("Création".to_owned()));
}

#[test]
fn data_tab_lists_list_views_as_users() {
    let s = session_with_bound_frise();
    let rows = crate::data_list::data_list(s.deck(), &s.query_statuses(), &Localizer::new(Some("fr")));
    let row = rows.iter().find(|r| r.id == "d7").unwrap_or_else(|| panic!("no d7"));
    let users: Vec<(&str, &str)> = row.users.iter().map(|u| (u.slide.as_str(), u.element.as_str())).collect();
    assert_that!(users).is_equal_to(vec![("s-constat", "fr")]);
}

#[test]
fn pack_example_with_inline_list_is_lifted_on_add() {
    let mut s = session_with_bound_frise();
    let add = op(json!({ "op": "add_element", "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
        "element": { "id": "fr2", "kind": "deck/frise", "params": { "etapes": [
            { "id": "a", "date": "1990", "texte": "Exemple" }] } } }));
    s.apply("exemple", vec![add], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let deck = s.deck();
    let element = deck.slide("s-constat").and_then(|sl| sl.locate("fr2")).map(|l| l.element.clone());
    let stored = element.and_then(|e| e.params.get("etapes").cloned());
    let binding = match stored {
        Some(oku_slides_core::ParamValue::Value(v)) => oku_slides_core::ListBinding::from_value(&v),
        other => panic!("no binding: {other:?}"),
    };
    let data = binding.unwrap_or_else(|| panic!("not a binding")).data;
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    let texts: Vec<&str> = view.fields.iter().filter(|f| f.owner == "fr2").map(|f| f.text.as_ref()).collect();
    assert_that!(texts).contains("Exemple");
    assert_that!(s.deck().data.contains_key(&data)).is_true();
}

/// The bound frise, then rebound to the query `q` over `steps`, its result ready.
fn query_frise() -> (tempfile::TempDir, Session) {
    let dir = fresh_dir("oku-slides-list-read-");
    let mut s = bound_frise_in(&dir);
    let add = op(json!({ "op": "add_data", "id": "q", "name": "top", "sql": "SELECT date, texte FROM steps" }));
    s.apply("requête", vec![add], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    s.settle_queries();
    let bind = op(json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": "fr" }, "param": "etapes",
        "data": "q" }));
    s.apply("lier", vec![bind], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    (dir, s)
}

#[test]
fn query_list_fields_are_read_only() {
    let (_dir, mut s) = query_frise();
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    assert_that!(view.fields.iter().any(|f| f.owner == "fr" && f.list.is_some())).is_false();
    assert_that!(view.items.iter().any(|i| i.owner == "fr")).is_false();
    assert_that!(view.lists.iter().any(|l| l.owner == "fr")).is_false();
    let err = s.apply("texte", vec![set_texte("r1", "Non")], None).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::Op);
}

#[test]
fn bind_list_to_query_without_result_is_refused() {
    let mut s = session_with_bound_frise();
    let add = op(json!({ "op": "add_data", "id": "q", "name": "top", "sql": "SELECT date, texte FROM steps" }));
    s.apply("requête", vec![add], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let before = s.deck().clone();
    let bind = op(json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": "fr" }, "param": "etapes",
        "data": "q" }));
    let err = s.apply("lier", vec![bind], None).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::QueryNoResult);
    let fr = Localizer::new(Some("fr"));
    let refusal = fr.tr_with("session-data-query-no-result", &[("data", "top".into())]);
    assert_that!(oku_slides_i18n::Localize::localize(&err, &fr)).is_equal_to(refusal);
    assert_that!(*s.deck()).is_equal_to(&before);
}

/// The `ListTable` of `fr`'s panel and the panel's data model.
fn list_panel(s: &Session) -> (Value, Value) {
    let panel = s.element_panel("s-constat", "fr").unwrap_or_else(|| panic!("no panel"));
    let json = serde_json::to_value(&panel).unwrap_or_else(|e| panic!("{e}"));
    let components = json["messages"][1]["updateComponents"]["components"].as_array().cloned().unwrap_or_default();
    let table = components.into_iter().find(|c| c["component"] == "ListTable").unwrap_or_else(|| panic!("no list"));
    (table, json["messages"][2]["updateDataModel"]["value"].clone())
}

/// A manual data `d8` named `other`, with the frise's columns.
fn add_other_data(s: &mut Session) {
    let table = json!({ "generation": "g1",
        "columns": [{ "id": "c1", "name": "date" }, { "id": "c2", "name": "texte" }],
        "rows": [{ "id": "r9", "cells": ["2024", "Autre"] }] });
    let add = op(json!({ "op": "add_data", "id": "d8", "name": "other", "table": table }));
    s.apply("autre", vec![add], None).unwrap_or_else(|e| panic!("{}", e.one_line()));
}

#[test]
fn list_panel_shows_data_header_and_choices() {
    let mut s = session_with_bound_frise();
    add_other_data(&mut s);
    let (table, _) = list_panel(&s);
    let number = s.deck().slides.iter().position(|sl| sl.id == "s-constat").map_or(0, |i| i + 1);
    let view = s.localizer.tr_with("session-data-user", &[("slide", number.into()), ("element", "fr".into())]);
    assert_that!(table["data"]["name"]).is_equal_to(json!("steps"));
    assert_that!(table["data"]["views"]).is_equal_to(json!([view]));
    // The deck also holds the data its other lists were lifted to: only the frise's columns count.
    let choices = table["data"]["choices"].as_array().cloned().unwrap_or_default();
    assert_that!(choices).contains(json!({ "id": "d7", "name": "steps" }));
    assert_that!(choices).contains(json!({ "id": "d8", "name": "other" }));
    assert_that!(table["data"]["read_only"]).is_equal_to(json!(false));
    let bind = &table["data"]["bind_action"]["event"];
    assert_that!(bind["name"]).is_equal_to(json!("bind"));
    assert_that!(bind["context"]["key"]).is_equal_to(json!("etapes"));
    assert_that!(bind["context"]["data"]).is_equal_to(json!({ "path": "/f0-change" }));
    assert_that!(table["action"]["event"]["name"]).is_equal_to(json!("param"));
}

#[test]
fn list_panel_bind_event_binds_data() {
    let mut s = session_with_bound_frise();
    add_other_data(&mut s);
    s.element_bind("s-constat", "fr", "etapes", "d8").unwrap_or_else(|e| panic!("bind: {}", e.one_line()));
    assert_that!(field_text(&s, "etapes/r9/texte")).is_equal_to(Some("Autre".to_owned()));
    let (table, model) = list_panel(&s);
    assert_that!(table["data"]["name"]).is_equal_to(json!("other"));
    assert_that!(model["f0"].as_array().map(Vec::len)).is_equal_to(Some(1));
    assert_that!(s.snapshot().undo_label).is_equal_to(Some(s.localizer.tr("session-undo-data-bind")));
    s.undo().unwrap_or_else(|e| panic!("undo: {}", e.one_line()));
    assert_that!(list_panel(&s).0["data"]["name"]).is_equal_to(json!("steps"));
}

#[test]
fn list_panel_over_query_is_read_only() {
    let (_dir, s) = query_frise();
    let (table, model) = list_panel(&s);
    assert_that!(table["data"]["name"]).is_equal_to(json!("top"));
    assert_that!(table["data"]["read_only"]).is_equal_to(json!(true));
    assert_that!(table.get("action")).is_none();
    assert_that!(model["f0"].as_array().map(Vec::len)).is_equal_to(Some(2));
    let fixed = s.localizer.tr_with("session-element-param-fixed", &[("name", "Étapes".into())]);
    let json = serde_json::to_string(&s.element_panel("s-constat", "fr")).unwrap_or_default();
    assert_that!(json.contains(fixed.as_str())).is_false();
}

#[test]
fn list_panel_shared_past_the_cap_counts_every_view() {
    let mut s = session_with_bound_frise();
    let extra = oku_slides_a2ui::ListData::VIEWS_MAX;
    let ops = (0..extra)
        .flat_map(|i| {
            let id = format!("fr{i}");
            [
                op(json!({ "op": "add_element", "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
                    "defaults": true, "element": { "id": id, "kind": "deck/frise" } })),
                op(json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": id }, "param": "etapes",
                    "data": "d7" })),
            ]
        })
        .collect();
    s.apply("frises", ops, None).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let (table, _) = list_panel(&s);
    assert_that!(table["data"]["views"].as_array().map(Vec::len)).is_equal_to(Some(extra));
    assert_that!(table["data"]["view_count"]).is_equal_to(json!(extra + 1));
}

#[test]
fn list_panel_of_a_list_whose_data_is_missing_is_a_note() {
    let mut s = session_with_bound_frise();
    // A merge can leave a binding without its data; no op removes a data a view shows.
    let mut deck = s.deck().clone();
    deck.data.remove(&id("d7"));
    s.doc.sources.apply_silent(deck).unwrap_or_else(|e| panic!("{e}"));
    let panel = s.element_panel("s-constat", "fr").unwrap_or_else(|| panic!("no panel"));
    let json = serde_json::to_value(&panel).unwrap_or_else(|e| panic!("{e}"));
    let components = json["messages"][1]["updateComponents"]["components"].as_array().cloned().unwrap_or_default();
    assert_that!(components.iter().any(|c| c["component"] == "ListTable")).is_false();
    let note = s.localizer.tr_with("session-element-param-data-missing", &[("name", "Étapes".into())]);
    // One note: the plan's `issue-data-missing` for that binding says it again, left out.
    let notes: Vec<&str> = components
        .iter()
        .filter(|c| c["id"].as_str().is_some_and(|id| id.starts_with("note-")))
        .filter_map(|c| c["text"].as_str())
        .collect();
    assert_that!(notes).is_equal_to(vec![note.as_str()]);
    assert_that!(s.deck_issues().iter().any(|i| i.message.id() == "issue-data-missing")).is_true();
    let fr = Localizer::new(Some("fr"));
    assert_that!(fr.tr_with("session-element-param-data-missing", &[("name", "Étapes".into())]))
        .contains("donnée manque");
}
