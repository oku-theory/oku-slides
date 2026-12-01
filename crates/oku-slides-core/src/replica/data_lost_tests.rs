//! Open-time lifts (`oku-lift` commits) against the loss report, the salvage, the history and the authors.

use oku_slides_data::{CellKey, DataCell, Table};
use speculoos::prelude::*;

use super::super::data::data_tests::{data, did, edited, opened, peers, replace, sample, set_cell, table};
use super::super::{DeckReplica, KnowledgeSync};
use crate::Deck;

/// `sample()` with the data `d9` a lift draws, its ids those of `table()` in another generation.
fn lifted() -> Deck {
    let mut deck = sample();
    let mut t: Table = table();
    t.generation = "g9".to_owned();
    deck.data.insert(did("d9"), data("etapes", t));
    deck
}

#[test]
fn concurrent_identical_lifts_report_nothing_lost() {
    let (mut a, mut b) = peers(&sample());
    a.apply_lifted(&lifted(), KnowledgeSync::Unchanged).unwrap();
    b.apply_lifted(&lifted(), KnowledgeSync::Unchanged).unwrap();
    assert_that!(a.merge(&b).unwrap().lost).is_empty();
    assert_that!(b.merge(&a).unwrap().lost).is_empty();
    let got = a.deck().0;
    assert_that!(b.deck().0).is_equal_to(&got);
    assert_that!(got.data.keys().filter(|id| **id == did("d9")).count()).is_equal_to(1);
    assert_that!(got).is_equal_to(lifted());
}

#[test]
fn edit_after_a_lift_is_kept_whole_by_the_salvage() {
    let (mut a, mut b) = peers(&sample());
    a.apply_lifted(&lifted(), KnowledgeSync::Unchanged).unwrap();
    b.apply_lifted(&lifted(), KnowledgeSync::Unchanged).unwrap();
    let da = edited(&lifted(), "d9", |d| set_cell(d.table_mut().unwrap(), "r2", "c2", DataCell::Number(5.0)));
    let db = edited(&lifted(), "d9", |d| replace(d.table_mut().unwrap(), "g10", &["x1"]));
    a.apply(&da, "A", None).unwrap();
    b.apply(&db, "B", None).unwrap();
    // Each peer merges the other's state from before any merge. The lift itself is no edit,
    // but both later edits are: the `d9` entry map that lost the key is kept whole, as a
    // duplicate (t-1880), never reported lost; which one wins depends on the peer ids.
    let (a0, b0) = (opened(&a.snapshot().unwrap()), opened(&b.snapshot().unwrap()));
    assert_that!(a.merge(&b0).unwrap().lost).is_empty();
    assert_that!(b.merge(&a0).unwrap().lost).is_empty();
    let got = a.deck().0;
    assert_that!(b.deck().0).is_equal_to(&got);
    let r2c2 = CellKey { row: "r2".to_owned(), column: "c2".to_owned() };
    let tables: Vec<&Table> = got.data.values().filter_map(|d| d.table()).collect();
    assert_that!(tables.len()).is_equal_to(3);
    let a_kept = tables.iter().filter(|t| t.cells.get(&r2c2) == Some(&DataCell::Number(5.0))).count();
    let b_kept = tables.iter().filter(|t| t.generation == "g10").count();
    assert_that!((a_kept, b_kept)).is_equal_to((1, 1));
}

#[test]
fn lift_commit_is_no_history_step_nor_author() {
    let (mut a, mut b) = peers(&sample());
    let versions = a.history().len();
    a.apply_lifted(&lifted(), KnowledgeSync::Unchanged).unwrap();
    assert_that!(a.history().len()).is_equal_to(versions);
    let report = b.merge(&a).unwrap();
    assert_that!((report.changes, report.authors.len(), report.anonymous)).is_equal_to((0, 0, 0));
    assert_that!(b.deck().0).is_equal_to(lifted());
}

#[test]
fn lift_commit_is_no_change_since_the_last_tag() {
    let mut r = DeckReplica::new(&sample(), crate::test_registry::shared()).unwrap();
    let frontier = r.tag_frontier();
    r.apply_lifted(&lifted(), KnowledgeSync::Unchanged).unwrap();
    assert_that!(r.changed_outside_tags_since(&frontier)).is_false();
    let edit = edited(&lifted(), "d9", |d| set_cell(d.table_mut().unwrap(), "r2", "c2", DataCell::Number(5.0)));
    r.apply(&edit, "A", None).unwrap();
    assert_that!(r.changed_outside_tags_since(&frontier)).is_true();
}
