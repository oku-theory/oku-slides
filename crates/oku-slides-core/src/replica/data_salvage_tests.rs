use std::sync::Arc;

use loro::{Container, ContainerTrait, LoroMap, LoroValue, ValueOrContainer};
use oku_slides_data::{CellKey, Column, ColumnType, Data, DataCell, DataId, Rows, Source, Table};
use rstest::rstest;
use speculoos::prelude::*;

use super::ROOT;
use super::data::{DATA, sync_data};
use super::data_salvage::entries;
use crate::{Deck, DeckReplica};

fn peers() -> (DeckReplica, DeckReplica) {
    let a = DeckReplica::new(&Deck::default(), crate::test_registry::shared()).unwrap();
    let b = DeckReplica::from_snapshot(&a.snapshot().unwrap(), 1 << 24, crate::test_registry::shared()).unwrap().0;
    (a, b)
}

/// A fresh `deck.data` map in `replica`, as an upgrade of a format-8 replica creates; `times`
/// inserts, the last one kept, raise its Lamport clock so it wins the merge.
fn new_data_map(replica: &DeckReplica, times: usize) -> LoroMap {
    let mut map = None;
    for _ in 0..times {
        map = Some(replica.doc.get_map(ROOT).insert_container(DATA, LoroMap::new()).unwrap());
    }
    replica.doc.commit();
    map.unwrap()
}

#[test]
fn salvage_reports_a_data_of_unknown_kind_as_lost() {
    let (mut a, b) = peers();
    new_data_map(&a, 2);
    let theirs = new_data_map(&b, 1);
    let entry = theirs.insert_container("fx", LoroMap::new()).unwrap();
    entry.insert("name", "future").unwrap();
    entry.insert("kind", LoroValue::from("future")).unwrap();
    b.doc.commit();

    let report = a.merge(&b).unwrap();
    assert_that!(entries(&a.doc).0).is_not_equal_to(Some(theirs.id()));
    assert_that!(report.lost).is_equal_to(vec![DataId::try_from("fx".to_owned()).unwrap()]);
    assert_that!(a.deck().0.data.is_empty()).is_true();
}

#[test]
fn salvage_without_a_replaced_map_writes_nothing() {
    let (mut a, mut b) = peers();
    let frontier = a.doc.oplog_frontiers();
    b.merge(&a).unwrap();
    a.merge(&b).unwrap();
    assert_that!(a.doc.oplog_frontiers()).is_equal_to(frontier);
}

/// Inserts an entry `fx` of an unknown kind into `map`, `times` times, the last one kept.
fn future_entry(replica: &DeckReplica, map: &LoroMap, times: usize) -> LoroMap {
    let mut entry = None;
    for _ in 0..times {
        let e = map.insert_container("fx", LoroMap::new()).unwrap();
        e.insert("name", "future").unwrap();
        e.insert("kind", LoroValue::from("future")).unwrap();
        entry = Some(e);
    }
    replica.doc.commit();
    entry.unwrap()
}

#[test]
fn salvage_reports_a_replaced_entry_of_unknown_kind_as_lost() {
    let (mut a, mut b) = peers();
    let ours = new_data_map(&a, 1);
    b.merge(&a).unwrap();
    let theirs = b.doc.get_map(ours.id());
    future_entry(&a, &ours, 2);
    let replaced = future_entry(&b, &theirs, 1);

    let report = a.merge(&b).unwrap();
    assert_that!(entries(&a.doc).1.get("fx").map(|r| &r.entry.0)).is_not_equal_to(Some(&replaced.id()));
    assert_that!(report.lost).is_equal_to(vec![DataId::try_from("fx".to_owned()).unwrap()]);
}

fn did(id: &str) -> DataId {
    DataId::try_from(id.to_owned()).unwrap()
}

/// Data `costs`: column `k1` (number), rows `q1` = 3 and `q2` = `q2`.
fn costs(q2: f64) -> Arc<Data> {
    let cell = |row: &str, v: f64| (CellKey { row: row.to_owned(), column: "k1".to_owned() }, DataCell::Number(v));
    Arc::new(Data {
        name: "costs".to_owned(),
        label: None,
        inline: false,
        source: Source::Manual(Table {
            generation: "g1".to_owned(),
            epoch: String::new(),
            columns: vec![Column { id: "k1".to_owned(), name: "Cost".to_owned(), ty: ColumnType::Number }],
            rows: Rows::repaired(["q1", "q2"].map(str::to_owned)),
            base: None,
            cells: [cell("q1", 3.0), cell("q2", q2)].into_iter().collect(),
        }),
    })
}

/// A deck holding `d1` = [`costs`]`(q2)`, or nothing.
fn deck(q2: Option<f64>) -> Deck {
    Deck { data: q2.map(|q| (did("d1"), costs(q))).into_iter().collect(), ..Deck::default() }
}

/// Replicas of one deck holding `d1`, with the peer ids `peers`.
fn pinned<const N: usize>(peers: [u64; N]) -> [DeckReplica; N] {
    let base = DeckReplica::new(&deck(Some(4.0)), crate::test_registry::shared()).unwrap();
    let snapshot = base.snapshot().unwrap();
    peers.map(|peer| {
        let r = DeckReplica::from_snapshot(&snapshot, 1 << 24, crate::test_registry::shared()).unwrap().0;
        r.doc.set_peer_id(peer).unwrap();
        r
    })
}

/// `replica` with `d1` = `q2` written as one edit.
fn edit(replica: &mut DeckReplica, q2: Option<f64>) {
    replica.apply(&deck(q2), "Edit", None).unwrap();
}

/// `d1` written into a fresh entry map of the current `deck.data` map, as a salvage does.
fn recreate(replica: &DeckReplica, q2: f64) {
    let Some(ValueOrContainer::Container(Container::Map(map))) = replica.doc.get_map(ROOT).get(DATA) else {
        panic!("no deck.data")
    };
    sync_data(&map.insert_container("d1", LoroMap::new()).unwrap(), &costs(q2), None).unwrap();
    replica.doc.commit();
}

/// Merges `from` into `into`, which must lose nothing.
fn merge_clean(into: &mut DeckReplica, from: &DeckReplica) {
    let report = into.merge(from).unwrap();
    assert_that!(report.lost).is_empty();
}

/// The `q2` values of every data of `replica`, sorted.
fn q2s(replica: &DeckReplica) -> Vec<f64> {
    let key = CellKey { row: "q2".to_owned(), column: "k1".to_owned() };
    let mut out: Vec<f64> = replica
        .deck()
        .0
        .data
        .values()
        .filter_map(|d| match d.table()?.cells.get(&key)? {
            DataCell::Number(v) => Some(*v),
            _ => None,
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

/// The `q2` value of `d1` in `replica`, if it holds it.
fn d1_q2(replica: &DeckReplica) -> Option<f64> {
    let key = CellKey { row: "q2".to_owned(), column: "k1".to_owned() };
    match replica.deck().0.data.get(&did("d1"))?.table()?.cells.get(&key)? {
        DataCell::Number(v) => Some(*v),
        _ => None,
    }
}

// Two peers salvage `d1` at once; B edits its copy. The higher peer id's entry wins the key.
#[rstest]
#[case::edited_entry_wins(1, 2)]
#[case::edited_entry_loses(2, 1)]
fn salvage_race_keeps_the_edited_entry(#[case] a_peer: u64, #[case] b_peer: u64) {
    let [mut a, mut b] = pinned([a_peer, b_peer]);
    recreate(&a, 4.0);
    recreate(&b, 4.0);
    edit(&mut b, Some(77.0));
    merge_clean(&mut a, &b);
    merge_clean(&mut b, &a);
    // The losing entry differs from the winner: kept as a duplicate either way, B's edit
    // under `d1` when B's entry wins, in the duplicate when it loses.
    let d1 = if b_peer > a_peer { 77.0 } else { 4.0 };
    for r in [&a, &b] {
        assert_that!(d1_q2(r)).is_equal_to(Some(d1));
        assert_that!(q2s(r)).is_equal_to(vec![4.0, 77.0]);
    }
    assert_that!(a.deck().0).is_equal_to(b.deck().0);
}

#[rstest]
#[case(1, 2)]
#[case(2, 1)]
fn salvage_race_of_equal_entries_writes_no_duplicate(#[case] a_peer: u64, #[case] b_peer: u64) {
    let [mut a, mut b] = pinned([a_peer, b_peer]);
    recreate(&a, 4.0);
    recreate(&b, 4.0);
    merge_clean(&mut a, &b);
    merge_clean(&mut b, &a);
    for r in [&a, &b] {
        assert_that!(q2s(r)).is_equal_to(vec![4.0]);
    }
}

// A: removes `d1` and restores it (a fresh entry); B edits the old entry, which A marked.
#[rstest]
#[case(1, 2)]
#[case(2, 1)]
fn restore_after_removal_keeps_a_concurrent_edit(#[case] a_peer: u64, #[case] b_peer: u64) {
    let [mut a, mut b] = pinned([a_peer, b_peer]);
    edit(&mut a, None);
    edit(&mut a, Some(4.0));
    edit(&mut b, Some(77.0));
    merge_clean(&mut a, &b);
    merge_clean(&mut b, &a);
    for r in [&a, &b] {
        assert_that!(d1_q2(r)).is_equal_to(Some(4.0));
        assert_that!(q2s(r)).is_equal_to(vec![4.0, 77.0]);
    }
    assert_that!(a.deck().0).is_equal_to(b.deck().0);
}

// A: removes, restores and removes `d1` again: the winning entry is marked removed.
#[rstest]
#[case(1, 2)]
#[case(2, 1)]
fn removal_winning_the_key_keeps_a_concurrent_edit(#[case] a_peer: u64, #[case] b_peer: u64) {
    let [mut a, mut b] = pinned([a_peer, b_peer]);
    edit(&mut a, None);
    edit(&mut a, Some(4.0));
    edit(&mut a, None);
    edit(&mut b, Some(77.0));
    merge_clean(&mut a, &b);
    merge_clean(&mut b, &a);
    for r in [&a, &b] {
        assert_that!(d1_q2(r)).is_none();
        assert_that!(q2s(r)).is_equal_to(vec![77.0]);
    }
}

#[test]
fn restore_after_removal_without_concurrent_edit_writes_no_duplicate() {
    let [mut a, mut b] = pinned([1, 2]);
    edit(&mut a, None);
    edit(&mut a, Some(4.0));
    merge_clean(&mut b, &a);
    merge_clean(&mut a, &b);
    for r in [&a, &b] {
        assert_that!(q2s(r)).is_equal_to(vec![4.0]);
    }
}

// Three copies each create `deck.data`: C's map wins, holding `d1` salvaged from B's original
// map, which A edited after merging B.
#[rstest]
#[case([1, 2, 3])]
#[case([3, 2, 1])]
fn third_map_keeps_an_edit_to_a_salvaged_data(#[case] peers: [u64; 3]) {
    let [mut a, b, mut c] = pinned(peers);
    let ours = new_data_map(&b, 1);
    sync_data(&ours.insert_container("d1", LoroMap::new()).unwrap(), &costs(4.0), None).unwrap();
    b.doc.commit();
    merge_clean(&mut a, &b);
    edit(&mut a, Some(77.0));
    new_data_map(&c, 3);
    merge_clean(&mut c, &b);
    merge_clean(&mut a, &c);
    merge_clean(&mut c, &a);
    for r in [&a, &c] {
        assert_that!(d1_q2(r)).is_equal_to(Some(4.0));
        assert_that!(q2s(r)).is_equal_to(vec![4.0, 77.0]);
    }
    assert_that!(a.deck().0).is_equal_to(c.deck().0);
}

// B's entry loses to A's and is kept as a duplicate at 77; B, not yet seeing it, edits on to 78.
#[test]
fn stale_duplicate_gets_a_new_one_for_later_edits() {
    let [mut a, mut b] = pinned([2, 1]);
    recreate(&a, 4.0);
    recreate(&b, 4.0);
    edit(&mut b, Some(77.0));
    merge_clean(&mut a, &b);
    edit(&mut b, Some(78.0));
    merge_clean(&mut b, &a);
    merge_clean(&mut a, &b);
    for r in [&a, &b] {
        assert_that!(d1_q2(r)).is_equal_to(Some(4.0));
        assert_that!(q2s(r)).is_equal_to(vec![4.0, 77.0, 78.0]);
    }
    assert_that!(a.deck().0).is_equal_to(b.deck().0);
}
