//! Decks written by past releases (`fixtures/compat`, never regenerated) open in this core.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

mod common;

use std::sync::Arc;

use oku_slides_core::kinds::base;
use oku_slides_core::{Deck, Issue, SourceBundle, SourceLimits};
use oku_slides_data::{CellRead, DataCell, DataId, Dataset, Table};
use serde_json::Value;
use speculoos::prelude::*;

const MIB: usize = 1024 * 1024;
const LIMITS: SourceLimits = SourceLimits { replica_bytes: 64 * MIB, total_bytes: 256 * MIB, compact_after_secs: 0 };

/// The bytes of the frozen sources zip `fixtures/compat/<name>.zip`.
fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../fixtures/compat/{name}.zip", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(name: &str) -> SourceBundle {
    open_with_issues(name).0
}

/// The bundle of fixture `name` and the issues of its read.
fn open_with_issues(name: &str) -> (SourceBundle, Vec<Issue>) {
    let registry = Arc::new(common::list_registry());
    SourceBundle::from_zip(&fixture(name), LIMITS, registry).unwrap_or_else(|e| panic!("{name} refused: {e}"))
}

/// The param `param` of element `id`, wherever it sits in `deck`.
fn param<'d>(deck: &'d Deck, id: &str, param: &str) -> &'d Value {
    let located = deck.slides.iter().flat_map(|s| s.walk()).find(|l| l.element.id == id);
    let element = located.unwrap_or_else(|| panic!("no element {id}")).element;
    element.params.value(param).unwrap_or_else(|| panic!("element {id} has no value param {param}"))
}

/// The inline `dataset` of the host option `option`, as the chart and table views read it.
fn dataset(option: &Value) -> Dataset {
    let raw = option.get("dataset").unwrap_or_else(|| panic!("no inline dataset in {option}"));
    serde_json::from_value(raw.clone()).unwrap_or_else(|e| panic!("dataset {raw}: {e}"))
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|&v| v.to_owned()).collect()
}

/// The data id each `base/chart` of `deck` is bound to, in slide order.
fn chart_refs(deck: &Deck) -> Vec<Option<String>> {
    let charts = deck.slides.iter().flat_map(|s| s.walk()).filter(|l| l.element.kind == base::CHART);
    charts.map(|l| l.element.params.value("option").and_then(|o| o["data"].as_str()).map(str::to_owned)).collect()
}

fn table<'d>(deck: &'d Deck, id: &str) -> &'d Table {
    let did = DataId::try_from(id.to_owned()).unwrap_or_else(|e| panic!("data id {id}: {e}"));
    deck.data.get(&did).and_then(|d| d.table()).unwrap_or_else(|| panic!("no table for data {id}"))
}

fn column_names<'d>(deck: &'d Deck, id: &str) -> Vec<&'d str> {
    table(deck, id).columns.iter().map(|c| c.name.as_str()).collect()
}

/// The cells of the data `id`, row by row in its column order.
fn cells(deck: &Deck, id: &str) -> Vec<Vec<DataCell>> {
    let table = table(deck, id);
    let read = |row: &str, column: &str| match table.cell(row, column) {
        CellRead::Overlay(c) => c.clone(),
        CellRead::Null | CellRead::Cleared => DataCell::Null,
        CellRead::Base => panic!("base cell in a hand-made data"),
    };
    table.rows.iter().map(|row| table.columns.iter().map(|c| read(row, &c.id)).collect()).collect()
}

fn text(s: &str) -> DataCell {
    DataCell::Text(s.to_owned())
}

fn num(n: f64) -> DataCell {
    DataCell::Number(n)
}

#[test]
fn compat_v13_0_1_opens_unchanged() {
    let bundle = open("v13.0.1");
    assert_that!(bundle.needs_upgrade()).is_false();
    assert_that!(bundle.history().versions().len()).is_greater_than_or_equal_to(5);
    let refs = chart_refs(bundle.deck());
    assert_that!(refs.len()).is_equal_to(1);
    let Some(Some(data)) = refs.first() else { panic!("the chart is not bound to data: {refs:?}") };
    assert_that!(column_names(bundle.deck(), data)).is_equal_to(vec!["Month", "Sales", "Cost"]);
    // The generator's cells: 15 significant digits on Jan, Feb's cost empty, Mar's cost edited.
    assert_that!(cells(bundle.deck(), data)).is_equal_to(vec![
        vec![text("Jan"), num(1_234.567_890_123_45), num(800.0)],
        vec![text("Feb"), num(1_500.0), DataCell::Null],
        vec![text("Mar"), num(1_720.5), num(975.0)],
        vec![text("Apr"), num(1_810.0), num(1_020.0)],
    ]);
}

#[test]
fn compat_v12_3_0_opens_with_inline_data() {
    let (bundle, issues) = open_with_issues("v12.3.0");
    assert_that!(bundle.needs_upgrade()).is_true();
    assert_that!(bundle.replica().needs_upgrade()).is_true();
    // Read whole: no field reset, no row set aside.
    assert_that!(issues).is_empty();
    let deck = bundle.deck();
    assert_that!(deck.version).is_equal_to(oku_slides_core::DECK_VERSION);
    assert_that!(deck.data.is_empty()).is_true();

    // The generator's chart source: 15 significant digits on Jan, Feb's cost empty.
    let chart = dataset(param(deck, "g1", "option"));
    assert_that!(chart.source).is_equal_to(vec![
        vec![text("Month"), text("Sales"), text("Cost")],
        vec![text("Jan"), num(1_234.567_890_123_45), num(800.0)],
        vec![text("Feb"), num(1_500.0), DataCell::Null],
        vec![text("Mar"), num(1_720.5), num(950.0)],
        vec![text("Apr"), num(1_810.0), num(1_020.0)],
    ]);
    assert_that!(chart.columns).is_equal_to(strings(&["59a4a68e", "0d253291", "a108b41a"]));
    assert_that!(chart.ids).is_equal_to(strings(&["d7749518", "4ac88d07", "a988eab3", "777a93f7", "b997e23e"]));
    let table = dataset(param(deck, "tb1", "data"));
    assert_that!(table.source).is_equal_to(vec![
        vec![text("City"), text("Country"), text("Note")],
        vec![text("Paris"), text("France"), text("**Capital** city")],
        vec![text("Lyon"), text("France"), text("Second city")],
        vec![text("Nantes"), text("France"), text("West")],
    ]);
    // v12 drew these ids when the generator wrote the frozen fixture; the read keeps each one.
    assert_that!(table.columns).is_equal_to(strings(&["31c43e54", "ceb72665", "c787652d"]));
    assert_that!(table.ids).is_equal_to(strings(&["1cd5b02d", "6ad7c142", "99b23a38", "5c0e2593"]));

    // The flat list stays inline, items in order.
    let list = deck.slides.iter().flat_map(|s| s.walk()).find(|l| l.element.id == "l1");
    let list = list.unwrap_or_else(|| panic!("no list l1")).element;
    let items = serde_json::to_value(list.params.get("etapes")).unwrap_or_else(|e| panic!("{e}"));
    let item_ids: Vec<&str> = items.as_array().into_iter().flatten().filter_map(|i| i["id"].as_str()).collect();
    assert_that!(item_ids).is_equal_to(vec!["a", "b", "c"]);
    assert_that!(items[1]["texte"]).is_equal_to(Value::from("Pilot"));

    let history = bundle.history();
    assert_that!(history.versions().len()).is_greater_than_or_equal_to(5);
    let authors: Vec<Option<&str>> = history.versions().iter().map(|v| v.author.as_deref()).collect();
    assert_that!(authors).contains(Some("Alice"));
    assert_that!(authors).contains(Some("Bob"));
}

/// `deck` without any inline `dataset`, standing for the session's lift (the test is about
/// the migrate commit, not the lift): `apply` refuses inline data.
fn without_inline_data(deck: &Deck) -> Deck {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(map) => {
                map.remove("dataset");
                map.values_mut().for_each(strip);
            }
            Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut json = serde_json::to_value(deck).unwrap_or_else(|e| panic!("deck json: {e}"));
    strip(&mut json);
    serde_json::from_value(json).unwrap_or_else(|e| panic!("deck back: {e}"))
}

#[test]
fn migrate_sets_current_format_without_history_step() {
    let mut bundle = open("v12.3.0");
    assert_that!(bundle.needs_upgrade()).is_true();
    let versions = bundle.history().versions().len();
    let authors = bundle.history().versions().iter().map(|v| v.author.clone()).collect::<Vec<_>>();
    let peer = bundle.replica().peer_id();
    assert_that!(bundle.replica().author_of(peer)).is_none();
    let lifted = without_inline_data(bundle.deck());
    bundle.migrate(lifted.clone()).unwrap_or_else(|e| panic!("migrate: {e}"));
    assert_that!(bundle.needs_upgrade()).is_false();
    assert_that!(bundle.deck()).is_equal_to(&lifted);
    // SourceBundle has no undo-stack accessor: no History version and no new author show that
    // the commits took the silent path of `apply_silent`.
    assert_that!(bundle.history().versions().len()).is_equal_to(versions);
    assert_that!(bundle.history().versions().iter().map(|v| v.author.clone()).collect::<Vec<_>>()).is_equal_to(authors);
    assert_that!(bundle.replica().author_of(peer)).is_none();
    assert_that!(bundle.undo().unwrap_or_else(|e| panic!("undo: {e}"))).is_false();
    // Already current: nothing more to write.
    let before = bundle.replica().tag_frontier();
    bundle.migrate(lifted).unwrap_or_else(|e| panic!("migrate again: {e}"));
    assert_that!(bundle.replica().tag_frontier()).is_equal_to(before);
}

#[test]
fn migrate_of_a_current_replica_keeps_its_format_and_history() {
    let mut bundle = open("v12.3.0");
    let lifted = without_inline_data(bundle.deck());
    bundle.migrate(lifted.clone()).unwrap_or_else(|e| panic!("migrate: {e}"));
    let versions = bundle.history().versions().to_vec();
    let frontier = bundle.replica().tag_frontier();
    // A later lift (the deck's own registry, a merge) on the now current replica.
    let mut next = lifted;
    next.slides[0].notes = "Lifted later".into();
    bundle.migrate(next.clone()).unwrap_or_else(|e| panic!("migrate again: {e}"));
    assert_that!(bundle.deck()).is_equal_to(&next);
    assert_that!(bundle.needs_upgrade()).is_false();
    assert_that!(bundle.history().versions()).is_equal_to(versions.as_slice());
    assert_that!(bundle.replica().changed_outside_tags_since(&frontier)).is_false();
}

#[test]
fn migrate_leaves_a_tag_unchanged() {
    use oku_slides_core::{ChartLabels, Op, Origin, PrepareCtx, apply_all, fresh_ids, prepare_ops};
    let mut bundle = open("v12.3.0");
    let registry = Arc::new(common::list_registry());
    // The lift's content change comes first, as its own silent commit: a tag then follows it.
    bundle.apply_silent(without_inline_data(bundle.deck())).unwrap_or_else(|e| panic!("lift: {e}"));
    let mut next = bundle.deck().clone();
    let frontier = bundle.replica().tag_frontier();
    let labels = ChartLabels::default();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck: &next,
        registry: &registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::External,
        frontier: Some(&frontier),
        now: time::macros::datetime!(2026-11-29 10:00 UTC),
    };
    let ops = prepare_ops(vec![Op::TagVersion { name: "Q1".into(), stamp: None }], &mut ctx)
        .unwrap_or_else(|e| panic!("prepare: {e}"))
        .ops;
    apply_all(&mut next, ops, &registry).unwrap_or_else(|e| panic!("apply: {e}"));
    bundle.apply(next.clone(), "Tag", None).unwrap_or_else(|e| panic!("tag: {e}"));
    let tag = bundle.deck().tag_named("Q1").unwrap_or_else(|e| panic!("Q1: {e:?}"));
    let frontier = bundle.deck().tags[tag].frontier.clone();
    assert_that!(bundle.replica().changed_outside_tags_since(&frontier)).is_false();
    bundle.migrate(next).unwrap_or_else(|e| panic!("migrate: {e}"));
    assert_that!(bundle.needs_upgrade()).is_false();
    assert_that!(bundle.replica().changed_outside_tags_since(&frontier)).is_false();
}

#[test]
fn migrate_then_save_reopens_current_format() {
    let mut bundle = open("v12.3.0");
    let lifted = without_inline_data(bundle.deck());
    bundle.migrate(lifted.clone()).unwrap_or_else(|e| panic!("migrate: {e}"));
    let zip = bundle.to_zip().unwrap_or_else(|e| panic!("zip: {e}"));
    let registry = Arc::new(common::list_registry());
    let (reopened, issues) = SourceBundle::from_zip(&zip, LIMITS, registry).unwrap_or_else(|e| panic!("reopen: {e}"));
    assert_that!(issues).is_empty();
    assert_that!(reopened.needs_upgrade()).is_false();
    assert_that!(reopened.deck()).is_equal_to(&lifted);
}

/// The v12.3.0 fixture upgraded on its own, the lift standing as a data `id` (cells 3, 4 in
/// rows `q1`, `q2` of column `k1`) that `migrate` writes: the first data of the replica, so
/// each copy creates its own `deck.data` container.
fn upgraded_copy(id: &str) -> SourceBundle {
    use oku_slides_core::{Op, apply_all};
    let mut bundle = open("v12.3.0");
    let mut lifted = without_inline_data(bundle.deck());
    let add = serde_json::json!({ "op": "add_data", "id": id, "name": format!("costs_{id}"), "table": {
        "generation": "g1", "columns": [{ "id": "k1", "name": "Cost" }],
        "rows": [{ "id": "q1", "cells": [3] }, { "id": "q2", "cells": [4] }] } });
    let add: Op = serde_json::from_value(add).unwrap_or_else(|e| panic!("op: {e}"));
    apply_all(&mut lifted, vec![add], &common::list_registry()).unwrap_or_else(|e| panic!("add: {e}"));
    bundle.migrate(lifted).unwrap_or_else(|e| panic!("migrate: {e}"));
    bundle
}

/// `bundle` with the cell `q2` × `k1` of data `id` set to 77, as one undoable edit.
fn edit_cell(bundle: &mut SourceBundle, id: &str) {
    set_cell(bundle, id, 77);
}

/// `bundle` with the cell `q2` × `k1` of data `id` set to `value`, as one undoable edit.
fn set_cell(bundle: &mut SourceBundle, id: &str, value: i32) {
    use oku_slides_core::{Op, apply_all};
    let edit = serde_json::json!({ "op": "edit_data", "data": id,
        "change": { "op": "set_cell", "row": "q2", "column": "k1", "value": value } });
    let edit: Op = serde_json::from_value(edit).unwrap_or_else(|e| panic!("op: {e}"));
    let mut next = bundle.deck().clone();
    apply_all(&mut next, vec![edit], &common::list_registry()).unwrap_or_else(|e| panic!("edit: {e}"));
    bundle.apply(next, "Edit", None).unwrap_or_else(|e| panic!("apply: {e}"));
}

fn reopened(bundle: &SourceBundle) -> SourceBundle {
    let zip = bundle.to_zip().unwrap_or_else(|e| panic!("zip: {e}"));
    let registry = Arc::new(common::list_registry());
    SourceBundle::from_zip(&zip, LIMITS, registry).unwrap_or_else(|e| panic!("reopen: {e}")).0
}

#[test]
fn merge_of_two_separate_upgrades_keeps_every_data_and_edit() {
    for b_into_a in [true, false] {
        let (a, mut b) = (upgraded_copy("da"), upgraded_copy("db"));
        edit_cell(&mut b, "db");
        let versions = a.history().versions().len() + 1;
        let (mut into, from) = if b_into_a { (a, reopened(&b)) } else { (reopened(&b), a) };
        let (_, issues) = into.merge(from).unwrap_or_else(|e| panic!("merge: {e}"));
        assert_that!(issues).is_empty();
        let deck = into.deck();
        assert_that!(cells(deck, "da")).is_equal_to(vec![vec![num(3.0)], vec![num(4.0)]]);
        assert_that!(cells(deck, "db")).is_equal_to(vec![vec![num(3.0)], vec![num(77.0)]]);
        // The salvage is a maintenance commit: no History version, no undo step of its own.
        assert_that!(into.history().versions().len()).is_equal_to(versions);
        // Saved and reopened, the salvaged data stay.
        let again = reopened(&into);
        assert_that!(again.deck().data.len()).is_equal_to(2);
        assert_that!(cells(again.deck(), "db")).is_equal_to(vec![vec![num(3.0)], vec![num(77.0)]]);
    }
}

/// Merges `from` (saved and reopened) into `into`, which must raise no issue.
fn merge_clean(into: &mut SourceBundle, from: &SourceBundle) {
    let (_, issues) = into.merge(reopened(from)).unwrap_or_else(|e| panic!("merge: {e}"));
    assert_that!(issues).is_empty();
}

/// The cells of every data of `deck`, sorted.
fn all_cells(deck: &Deck) -> Vec<Vec<Vec<DataCell>>> {
    let mut out: Vec<_> = deck.data.keys().map(|id| cells(deck, id.as_str())).collect();
    out.sort_by_key(|c| format!("{c:?}"));
    out
}

#[test]
fn crosswise_merges_of_two_upgrades_raise_no_issue() {
    let (mut a, mut b) = (upgraded_copy("da"), upgraded_copy("db"));
    let (a_file, b_file) = (reopened(&a), reopened(&b));
    // Each merges the other's file before seeing the other's merge: both salvage.
    merge_clean(&mut a, &b_file);
    merge_clean(&mut b, &a_file);
    merge_clean(&mut a, &b);
    merge_clean(&mut b, &a);
    let both = vec![vec![num(3.0)], vec![num(4.0)]];
    for deck in [a.deck(), b.deck()] {
        assert_that!(cells(deck, "da")).is_equal_to(&both);
        assert_that!(cells(deck, "db")).is_equal_to(&both);
        assert_that!(deck.data.len()).is_equal_to(2);
    }
    assert_that!(a.deck()).is_equal_to(b.deck());
}

#[test]
fn crosswise_merges_keep_an_edit_to_a_salvaged_data() {
    for (edited, value) in [("da", 77_i32), ("db", 78)] {
        let (mut a, mut b) = (upgraded_copy("da"), upgraded_copy("db"));
        let (a_file, b_file) = (reopened(&a), reopened(&b));
        merge_clean(&mut a, &b_file);
        merge_clean(&mut b, &a_file);
        // B edits a data before it sees A's merge: in its own salvaged copy, or in its own data.
        set_cell(&mut b, edited, value);
        merge_clean(&mut a, &b);
        merge_clean(&mut b, &a);
        let kept = vec![vec![num(3.0)], vec![num(f64::from(value))]];
        for deck in [a.deck(), b.deck()] {
            // The edit survives, under its id or in a duplicate no view names.
            assert_that!(all_cells(deck).contains(&kept)).is_true();
        }
        assert_that!(a.deck()).is_equal_to(b.deck());
    }
}
