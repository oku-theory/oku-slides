//! Loro 1.17.1 characterization probe for t-1880: two peers that each create the `deck.data`
//! map of a format-8 replica (upgraded separately) put two containers under one key; the
//! merge keeps one. These tests pin the library behavior the merge salvage relies on: the
//! losing container stays readable, with its children and the edits made in them, through
//! `get_map` with its id recorded before the import.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

use loro::{ContainerID, ContainerTrait, ExportMode, LoroDoc, LoroMap, LoroValue, ValueOrContainer};
use speculoos::prelude::*;

/// `unwrap` outside test functions, refused by clippy.
trait Must<T> {
    fn must(self) -> T;
}

impl<T, E: std::fmt::Display> Must<T> for Result<T, E> {
    fn must(self) -> T {
        self.unwrap_or_else(|e| panic!("loro: {e}"))
    }
}

/// A deterministic peer, set up like `replica::configure`.
fn peer(id: u64) -> LoroDoc {
    let doc = LoroDoc::new();
    doc.set_peer_id(id).must();
    doc.set_record_timestamp(false);
    doc.set_change_merge_interval(-1);
    doc
}

fn fork(a: &LoroDoc, id: u64) -> LoroDoc {
    let b = peer(id);
    b.import(&a.export(ExportMode::Snapshot).must()).must();
    b
}

fn map_in(map: &LoroMap, key: &str) -> Option<LoroMap> {
    match map.get(key) {
        Some(ValueOrContainer::Container(loro::Container::Map(m))) => Some(m),
        _ => None,
    }
}

/// The `deck.data` map, created with one entry `id` holding a `table` whose `cells` hold
/// `r1:c1` = `value`, as each separate upgrade does.
fn upgrade(doc: &LoroDoc, id: &str, value: i64) -> LoroMap {
    let data = doc.get_map("deck").insert_container("data", LoroMap::new()).must();
    let entry = data.insert_container(id, LoroMap::new()).must();
    entry.insert("name", id).must();
    let table = entry.insert_container("table", LoroMap::new()).must();
    table.insert_container("cells", LoroMap::new()).must().insert("r1:c1", value).must();
    doc.commit();
    data
}

fn cell(data: &LoroMap, id: &str) -> Option<LoroValue> {
    let cells = map_in(&map_in(&map_in(data, id)?, "table")?, "cells")?;
    cells.get("r1:c1").and_then(|v| v.into_value().ok())
}

/// Two copies of a format-8 deck, upgraded separately, `b` then editing its cell.
fn upgraded_apart() -> (LoroDoc, LoroDoc, ContainerID, ContainerID) {
    let base = peer(1);
    base.get_map("deck").insert("title", "Deck").must();
    base.commit();
    let (a, b) = (fork(&base, 2), fork(&base, 3));
    let (da, db) = (upgrade(&a, "a1", 1), upgrade(&b, "b1", 2));
    // An edit after the upgrade, in the copy that may lose.
    let cells = map_in(&map_in(&map_in(&db, "b1").must_some(), "table").must_some(), "cells").must_some();
    cells.insert("r1:c1", 77).must();
    b.commit();
    (a, b, da.id(), db.id())
}

trait MustSome<T> {
    fn must_some(self) -> T;
}

impl<T> MustSome<T> for Option<T> {
    fn must_some(self) -> T {
        self.unwrap_or_else(|| panic!("missing"))
    }
}

#[test]
fn losing_data_container_stays_readable_with_its_edits_after_import() {
    for into_a in [true, false] {
        let (a, b, ida, idb) = upgraded_apart();
        let (into, from) = if into_a { (&a, &b) } else { (&b, &a) };
        into.import(&from.export(ExportMode::all_updates()).must()).must();
        let winner = map_in(&into.get_map("deck"), "data").must_some().id();
        let loser = if winner == ida { idb.clone() } else { ida.clone() };
        assert_that!(winner == ida || winner == idb).is_true();
        // The loser is detached, yet its state, children and later edits are all there.
        let lost = into.get_map(loser.clone());
        assert_that!(lost.is_deleted()).is_true();
        let (id, value) = if loser == idb { ("b1", 77) } else { ("a1", 1) };
        assert_that!(cell(&lost, id)).is_equal_to(Some(LoroValue::I64(value)));
    }
}

#[test]
fn both_peers_keep_the_same_data_container() {
    let (a, b, _, _) = upgraded_apart();
    a.import(&b.export(ExportMode::all_updates()).must()).must();
    b.import(&a.export(ExportMode::all_updates()).must()).must();
    let (wa, wb) = (map_in(&a.get_map("deck"), "data").must_some(), map_in(&b.get_map("deck"), "data").must_some());
    assert_that!(wa.id()).is_equal_to(wb.id());
}
