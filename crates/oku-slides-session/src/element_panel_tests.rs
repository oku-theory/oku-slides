use oku_slides_core::{Issue, ListOp, ParamValue};
use oku_slides_i18n::{Localize, Localizer, Message};
use serde_json::{Map, Value, json};
use speculoos::prelude::*;

use super::{INVALID_TEXT_BYTES, NOTES_MAX, issue_notes};
use crate::derived::derived_tests::apply;
use crate::lib_tests_support::session_with_plan;
use crate::list_read::list_read_tests::based_frise;
use crate::session_view::session_view_tests::{LIST_LAYOUT, add_data, cut_frise};
use crate::test_support::{fresh_dir, opened_on};

/// The `key` of every field event of the surface, in order.
fn keys(s: &crate::Session) -> Vec<String> {
    let surface = s.element_panel("s-constat", "pl").expect("element surface");
    let json = serde_json::to_value(&surface).expect("surface en JSON");
    let components = json["messages"][1]["updateComponents"]["components"].as_array().cloned().unwrap_or_default();
    components.iter().filter_map(|c| c["action"]["event"]["context"]["key"].as_str().map(str::to_owned)).collect()
}

fn items(s: &crate::Session) -> usize {
    let deck = s.deck();
    let located = deck.slide("s-constat").and_then(|slide| slide.locate("pl")).expect("element pl");
    match located.element.params.get("etapes") {
        Some(ParamValue::List(items)) => items.len(),
        _ => 0,
    }
}

#[test]
fn element_panel_fields_carry_param_keys() {
    let s = session_with_plan();
    assert_that!(keys(&s)).is_equal_to(vec!["etapes".to_owned()]);
}

#[test]
fn element_list_insert_adds_one_item_and_undo_removes_it() {
    let mut s = session_with_plan();
    assert_that!(items(&s)).is_equal_to(2);
    let insert = ListOp::Insert {
        index: None,
        id: "d9".into(),
        values: Map::<String, Value>::from_iter([("titre".into(), json!("Mesurer"))]),
    };
    s.element_list("s-constat", "pl", "etapes", insert).unwrap();
    assert_that!(items(&s)).is_equal_to(3);
    s.undo().unwrap();
    assert_that!(items(&s)).is_equal_to(2);
}

#[test]
fn element_list_labels_the_undo_step_with_the_param_label() {
    let mut s = session_with_plan();
    let remove = ListOp::Remove { item: "d1".into() };
    s.element_list("s-constat", "pl", "etapes", remove).unwrap();
    assert_that!(s.snapshot().undo_label).is_equal_to(Some("Réglage : Étapes".to_owned()));
}

/// The notes of the panel of `element` on `slide`, in order (its caption components `note-<i>`).
pub(crate) fn notes(s: &crate::Session, slide: &str, element: &str) -> Vec<String> {
    let surface = s.element_panel(slide, element).expect("element surface");
    let json = serde_json::to_value(&surface).expect("surface en JSON");
    let components = json["messages"][1]["updateComponents"]["components"].as_array().cloned().unwrap_or_default();
    components
        .iter()
        .filter(|c| c["id"].as_str().is_some_and(|id| id.starts_with("note-")))
        .filter_map(|c| c["text"].as_str().map(str::to_owned))
        .collect()
}

/// `issue` of `element` on `s-constat`, an issue key and its `element` argument.
fn issue_of(key: &'static str, element: Option<&str>) -> Issue {
    let message = Message::new(key).arg("element", element.unwrap_or("x"));
    Issue { slide: Some("s-constat".to_owned()), element: element.map(str::to_owned), message }
}

/// The issue of `s` keyed `key`.
fn deck_issue(s: &crate::Session, key: &str) -> Issue {
    let issues = s.deck_issues();
    issues.iter().find(|i| i.message.id() == key).cloned().unwrap_or_else(|| panic!("no {key} in {issues:?}"))
}

#[test]
fn element_panel_cut_list_shows_the_cut_issue_as_a_note() {
    let s = cut_frise("fz");
    let cut = deck_issue(&s, "issue-list-cut");
    let fr = cut.message.localize(&Localizer::new(Some("fr")));
    let en = cut.message.localize(&Localizer::new(Some("en")));
    assert_that!(s.localizer.locale()).is_equal_to("fr");
    assert_that!(notes(&s, "s-constat", "fz")).contains(fr.clone());
    assert_that!(fr).is_not_equal_to(en);
}

#[test]
fn element_panel_truncated_view_shows_a_note() {
    let data = fresh_dir("oku-slides-element-notes-");
    let mut s = opened_on(data.path());
    apply(
        &mut s,
        vec![
            add_data("big", &["a", "b"], 120),
            json!({ "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
                "element": { "id": "tb", "kind": "base/table", "frame": { "x": 0, "y": 300, "w": 400, "h": 200 },
                    "params": { "data": { "data": "big" } } } }),
        ],
    );
    let truncated = deck_issue(&s, "issue-view-truncated");
    let text = truncated.message.localize(&s.localizer);
    assert_that!(notes(&s, "s-libre", "tb")).contains(text);
}

#[test]
fn element_panel_pending_list_shows_one_note() {
    let (_dir, mut s) = based_frise();
    s.rerender().unwrap_or_else(|e| panic!("render: {}", e.one_line()));
    s.list_cache.clear();
    let pending = s.localizer.tr_with("session-element-param-pending", &[("name", "Étapes".into())]);
    let issue = s.localizer.tr_with("issue-list-pending", &[("element", "fr".into())]);
    assert_that!(notes(&s, "s-constat", "fr")).is_equal_to(vec![pending]);
    assert_that!(s.snapshot().warnings.iter().any(|w| w.text == issue)).is_true();
}

#[test]
fn element_panel_issue_of_another_element_is_ignored() {
    let s = cut_frise("fz");
    assert_that!(notes(&s, "s-libre", "e-texte")).is_empty();
    assert_that!(notes(&s, "s-constat", "fz")).is_not_empty();
}

#[test]
fn element_panel_slide_level_issue_is_ignored() {
    let data = fresh_dir("oku-slides-element-notes-");
    let mut s = opened_on(data.path());
    // The layout also has a free slot, for an element beside the cut list.
    let layout = LIST_LAYOUT.replace("params: (items:", "params: (elements: p.slot(mode: \"free\"), items:");
    assert_that!(layout.as_str()).is_not_equal_to(LIST_LAYOUT);
    s.set_widget(None, "liste", layout).unwrap_or_else(|e| panic!("layout: {}", e.one_line()));
    apply(
        &mut s,
        vec![
            json!({ "op": "add_slide", "slide": { "id": "s-liste", "kind": "deck-layouts/liste" } }),
            add_data("d9", &["t"], 3),
            json!({ "op": "bind_data", "target": { "slide": "s-liste" }, "param": "items", "data": "d9" }),
        ],
    );
    apply(
        &mut s,
        vec![json!({ "op": "add_element", "slot": { "owner": { "slide": "s-liste" }, "param": "elements" },
            "element": { "id": "tl", "kind": "base/text", "frame": { "x": 0, "y": 0, "w": 100, "h": 50 } } })],
    );
    let cut = deck_issue(&s, "issue-list-cut");
    assert_that!((cut.slide.as_deref(), cut.element.as_deref())).is_equal_to((Some("s-liste"), None));
    let text = cut.message.localize(&s.localizer);
    assert_that!(s.deck().slide("s-liste").is_some_and(|sl| sl.locate("tl").is_some())).is_true();
    assert_that!(notes(&s, "s-liste", "tl").contains(&text)).is_false();
    assert_that!(notes(&s, "s-liste", "tl")).is_empty();
}

#[test]
fn element_panel_refused_cells_are_not_notes() {
    let issues = [issue_of("issue-list-cell-invalid", Some("fr")), issue_of("issue-list-pending", Some("fr"))];
    assert_that!(issue_notes(issues.iter(), &[], &Localizer::new(Some("fr")))).is_empty();
}

#[test]
fn issue_notes_leave_out_only_the_missing_data_already_noted() {
    let missing = |data: &str| Issue {
        slide: Some("s-constat".to_owned()),
        element: Some("fr".to_owned()),
        message: Message::new("issue-data-missing").arg("element", "fr").arg("data", data),
    };
    let issues = [missing("d7"), missing("d8")];
    let fr = Localizer::new(Some("fr"));
    assert_that!(issue_notes(issues.iter(), &["d7"], &fr)).is_equal_to(vec![issues[1].message.localize(&fr)]);
}

#[test]
fn element_panel_two_issues_show_two_notes() {
    // Built in memory: no deck raises a cut and a missing column on one element (a bind to a
    // data lacking a column is refused, a query's missing column is its chart's alone).
    let issues = [issue_of("issue-list-cut", Some("fr")), issue_of("issue-view-column-missing", Some("fr"))];
    let fr = Localizer::new(Some("fr"));
    let notes = issue_notes(issues.iter(), &[], &fr);
    assert_that!(notes).is_equal_to(issues.iter().map(|i| i.message.localize(&fr)).collect::<Vec<_>>());
}

#[test]
fn element_panel_unknown_element_is_none() {
    let s = cut_frise("fz");
    assert_that!(s.element_panel("s-constat", "nope").is_none()).is_true();
    assert_that!(s.element_panel("s-none", "fz").is_none()).is_true();
}

#[test]
fn issue_notes_past_notes_max_end_with_a_count() {
    let issues: Vec<Issue> = (0..20).map(|_| issue_of("issue-list-cut", Some("fr"))).collect();
    let (fr, en) = (Localizer::new(Some("fr")), Localizer::new(Some("en")));
    let more = |l: &Localizer, n: usize| l.tr_with("session-element-notes-more", &[("count", n.into())]);
    let notes = issue_notes(issues.iter(), &[], &en);
    assert_that!(notes.len()).is_equal_to(NOTES_MAX + 1);
    assert_that!(notes[NOTES_MAX].clone()).is_equal_to(more(&en, 4));
    let notes_fr = issue_notes(issues.iter(), &[], &fr);
    assert_that!(notes_fr[NOTES_MAX].clone()).is_equal_to(more(&fr, 4));
    assert_that!(more(&fr, 4)).is_not_equal_to(more(&en, 4));
    assert_that!(issue_notes(issues[..17].iter(), &[], &en).last().cloned()).is_equal_to(Some(more(&en, 1)));
    assert_that!(more(&en, 1)).is_not_equal_to(more(&en, 4));
}

/// A pack widget whose list `lignes` has a plain `t`, a rich `r` and a number `n` (0 to 10).
const FICHE: &str = r#"#import "/oku-slides/lib.typ": widget, list-item, params as p
#let widget = widget("fiche", label: "Fiche",
  params: (lignes: p.list(label: "Lignes", item: (t: p.plain(label: "T"), r: p.rich(label: "R"),
    n: p.number(label: "N", min: 0, max: 10)))),
  (args, ctx) => stack(..args.lignes.map(e => list-item(ctx, "lignes", e, c => [#e.at("t", default: "")]))))
"#;

/// Markdown the rich field refuses: `head`, then more paragraphs than a rich value holds.
fn refused_rich(head: &str) -> String {
    format!("{head}{}", "\np".repeat(oku_slides_core::RICH_PARAGRAPHS_MAX))
}

/// The data `id` (`t`, `r`, `n` as columns `c1` to `c3`), one row `r<i>` per `(r, n)`.
fn fiche_data(id: &str, rows: &[(&str, f64)]) -> Value {
    let rows: Vec<Value> =
        rows.iter().enumerate().map(|(i, (r, n))| json!({ "id": format!("r{i}"), "cells": ["a", r, n] })).collect();
    let columns = json!([{ "id": "c1", "name": "t" }, { "id": "c2", "name": "r" },
        { "id": "c3", "name": "n", "type": "number" }]);
    json!({ "op": "add_data", "id": id, "name": format!("n_{id}"),
        "table": { "generation": "g1", "columns": columns, "rows": rows } })
}

/// A `fiche` element `element` on `s-constat`, its list bound to the data `data`.
fn fiche_on(element: &str, data: &str) -> Vec<Value> {
    vec![
        json!({ "op": "add_element", "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
            "element": { "id": element, "kind": "deck/fiche" } }),
        json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": element }, "param": "lignes",
            "data": data }),
    ]
}

/// The roadmap deck with a `fiche` element `fi` bound to the data `d5` holding `rows`.
fn fiche(rows: &[(&str, f64)]) -> (tempfile::TempDir, crate::Session) {
    let dir = fresh_dir("oku-slides-element-refused-");
    let mut s = opened_on(dir.path());
    s.set_widget(None, "fiche", FICHE.into()).unwrap_or_else(|e| panic!("fiche: {}", e.one_line()));
    let mut ops = vec![fiche_data("d5", rows)];
    ops.extend(fiche_on("fi", "d5"));
    apply(&mut s, ops);
    (dir, s)
}

/// The list table of the panel of `element` and its `markdown` map.
fn refused_panel(s: &crate::Session, element: &str) -> (Value, Value) {
    let surface = s.element_panel("s-constat", element).unwrap_or_else(|| panic!("no panel"));
    let json = serde_json::to_value(&surface).unwrap_or_else(|e| panic!("{e}"));
    let components = json["messages"][1]["updateComponents"]["components"].as_array().cloned().unwrap_or_default();
    let table = components.into_iter().find(|c| c["component"] == "ListTable").unwrap_or_else(|| panic!("no list"));
    let path = table["markdown"]["path"].as_str().unwrap_or_default().trim_start_matches('/').to_owned();
    let markdown = json["messages"][2]["updateDataModel"]["value"][path].clone();
    (table, markdown)
}

/// Sets the cell `column` of row `row` of the data `data` to `value`.
fn set_cell(data: &str, row: &str, column: &str, value: &Value) -> Value {
    json!({ "op": "edit_data", "data": data,
        "change": { "op": "set_cell", "row": row, "column": column, "value": value } })
}

/// Compacts the data `id` of `s` onto a base, then renders: the list cache holds its cells.
fn compact(s: &mut crate::Session, id: &str) {
    let id = oku_slides_data::DataId::try_from(id.to_owned()).unwrap_or_else(|e| panic!("{e}"));
    let now = std::time::Instant::now();
    let job = s.compaction_job(&id, now, true).unwrap_or_else(|| panic!("no job"));
    let reply = job.run();
    assert_that!(s.finish_compaction(job, reply, now)).is_true();
    s.rerender().unwrap_or_else(|e| panic!("render: {}", e.one_line()));
}

#[test]
fn element_panel_refused_rich_cell_reaches_list_data_and_markdown() {
    let hostile = refused_rich("<img src=x onerror=alert(1)> [x](javascript:alert(1))");
    let (_dir, s) = fiche(&[("ok", 1.0), (&hostile, 2.0)]);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"]).is_equal_to(json!([{ "row": "r1", "column": "r" }]));
    assert_that!(table["data"]["invalid_count"]).is_equal_to(json!(1));
    assert_that!(markdown["r1"]["r"].as_str()).is_equal_to(Some(hostile.as_str()));
    assert_that!(markdown["r0"]["r"].as_str()).is_equal_to(Some("ok"));
}

#[test]
fn element_panel_refused_overlay_cell_text_comes_from_the_overlay() {
    let (_dir, mut s) = fiche(&[("ok", 1.0), (&refused_rich("base"), 2.0)]);
    compact(&mut s, "d5");
    let overlay = refused_rich("overlay");
    apply(&mut s, vec![set_cell("d5", "r1", "c2", &json!(overlay))]);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"]).is_equal_to(json!([{ "row": "r1", "column": "r" }]));
    assert_that!(markdown["r1"]["r"].as_str()).is_equal_to(Some(overlay.as_str()));
}

#[test]
fn element_panel_refused_base_cell_text_comes_from_the_cache() {
    let base = refused_rich("base");
    let (_dir, mut s) = fiche(&[("ok", 1.0), (&base, 2.0)]);
    compact(&mut s, "d5");
    let table = s
        .deck()
        .data
        .values()
        .find_map(|d| d.table().filter(|t| t.base.is_some()).map(oku_slides_data::Table::overlay_len));
    assert_that!(table).is_equal_to(Some(0));
    let (_, markdown) = refused_panel(&s, "fi");
    assert_that!(markdown["r1"]["r"].as_str()).is_equal_to(Some(base.as_str()));
}

#[test]
fn element_panel_other_element_refused_text_is_absent() {
    let (_dir, mut s) = fiche(&[("ok", 1.0)]);
    let other = refused_rich("other");
    let mut ops = vec![fiche_data("d6", &[(&other, 1.0)])];
    ops.extend(fiche_on("fb", "d6"));
    apply(&mut s, ops);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"]).is_equal_to(json!([]));
    assert_that!(markdown.to_string().contains("other")).is_false();
    assert_that!(refused_panel(&s, "fb").1["r0"]["r"].as_str()).is_equal_to(Some(other.as_str()));
}

#[test]
fn element_panel_refused_number_cell_is_listed_without_text() {
    let (_dir, s) = fiche(&[("ok", 1.0), ("ok", 11.0)]);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"]).is_equal_to(json!([{ "row": "r1", "column": "n" }]));
    assert_that!(markdown["r1"].get("n")).is_none();
}

#[test]
fn element_panel_query_list_refused_cell_has_no_text() {
    let (_dir, mut s) = fiche(&[("ok", 1.0), (&refused_rich("query"), 2.0)]);
    let add = json!({ "op": "add_data", "id": "q", "name": "top", "sql": "SELECT t, r, n FROM n_d5" });
    apply(&mut s, vec![add]);
    s.settle_queries();
    apply(
        &mut s,
        vec![json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": "fi" },
        "param": "lignes", "data": "q" })],
    );
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["read_only"]).is_equal_to(json!(true));
    // A query row's id is its rank.
    assert_that!(table["data"]["invalid"]).is_equal_to(json!([{ "row": "1", "column": "r" }]));
    assert_that!(markdown.to_string().contains("query")).is_false();
}

#[test]
fn element_panel_refused_text_past_the_budget_is_left_out() {
    // A stored cell holds at most `MAX_TEXT_BYTES`: the budget is spent over many cells.
    let cell =
        refused_rich(&"x".repeat(oku_slides_data::limits::MAX_TEXT_BYTES - 2 * oku_slides_core::RICH_PARAGRAPHS_MAX));
    let fit = INVALID_TEXT_BYTES / cell.len();
    let rows: Vec<(&str, f64)> = (0..=fit).map(|_| (cell.as_str(), 1.0)).collect();
    let (_dir, s) = fiche(&rows);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"].as_array().map(Vec::len)).is_equal_to(Some(fit + 1));
    assert_that!(markdown[format!("r{}", fit - 1)]["r"].as_str()).is_equal_to(Some(cell.as_str()));
    assert_that!(markdown[format!("r{fit}")].get("r")).is_none();
}

#[test]
fn element_panel_refused_text_too_big_is_skipped_and_a_later_smaller_one_kept() {
    // Rich text of `bytes` bytes the field refuses.
    let sized = |bytes: usize| refused_rich(&"x".repeat(bytes - oku_slides_core::RICH_PARAGRAPHS_MAX * 2));
    let (big, medium) = (sized(oku_slides_data::limits::MAX_TEXT_BYTES), sized(10_000));
    let small = refused_rich("s");
    // Fifteen big cells, then a medium one, leave less than a big cell but more than a small one.
    let fit = INVALID_TEXT_BYTES / big.len() - 1;
    assert_that!(INVALID_TEXT_BYTES - fit * big.len() - medium.len()).is_less_than(big.len());
    let mut rows: Vec<(&str, f64)> = (0..fit).map(|_| (big.as_str(), 1.0)).collect();
    rows.extend([(medium.as_str(), 1.0), (big.as_str(), 1.0), (small.as_str(), 1.0)]);
    let (_dir, s) = fiche(&rows);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"].as_array().map(Vec::len)).is_equal_to(Some(fit + 3));
    assert_that!(markdown[format!("r{fit}")]["r"].as_str()).is_equal_to(Some(medium.as_str()));
    assert_that!(markdown[format!("r{}", fit + 1)].get("r")).is_none();
    assert_that!(markdown[format!("r{}", fit + 2)]["r"].as_str()).is_equal_to(Some(small.as_str()));
}

#[test]
fn element_panel_edited_refused_cell_is_no_longer_listed() {
    let (_dir, mut s) = fiche(&[("ok", 1.0), (&refused_rich("bad"), 2.0)]);
    apply(&mut s, vec![set_cell("d5", "r1", "c2", &json!("**fixed**"))]);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"]).is_equal_to(json!([]));
    assert_that!(table["data"]["invalid_count"]).is_equal_to(json!(0));
    assert_that!(markdown["r1"]["r"].as_str()).is_equal_to(Some("**fixed**"));
}

#[test]
fn element_panel_edit_still_refused_stays_listed() {
    let (_dir, mut s) = fiche(&[("ok", 1.0), (&refused_rich("bad"), 2.0)]);
    let again = refused_rich("still bad");
    apply(&mut s, vec![set_cell("d5", "r1", "c2", &json!(again))]);
    let (table, markdown) = refused_panel(&s, "fi");
    assert_that!(table["data"]["invalid"]).is_equal_to(json!([{ "row": "r1", "column": "r" }]));
    assert_that!(markdown["r1"]["r"].as_str()).is_equal_to(Some(again.as_str()));
}

#[test]
fn list_data_invalid_max_equals_core_cap() {
    assert_that!(oku_slides_a2ui::ListData::INVALID_MAX).is_equal_to(oku_slides_core::LIST_INVALID_MAX);
}

#[test]
fn refused_cell_ids_fit_the_cell_ref_cap() {
    // A refused cell names a list field (a param name) and a row id: both always fit a `CellRef`.
    assert_that!(oku_slides_core::PARAM_NAME_MAX).is_less_than_or_equal_to(oku_slides_a2ui::CellRef::ID_MAX);
    assert_that!(oku_slides_data::limits::MAX_ID_CHARS).is_less_than_or_equal_to(oku_slides_a2ui::CellRef::ID_MAX);
}
