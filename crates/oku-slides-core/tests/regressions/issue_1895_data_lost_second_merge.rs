//! t-1895: `data_lost` compared the tables each side held before a merge. Two peers replace one
//! data's generation at once; after `a.merge(b)`, `b.merge(a)` read `a`'s tables as they stood
//! after its first merge, already holding the winning table, and missed `a`'s lost edit
//! whenever `b`'s table won. Both peers must report it, merging each other's live replica.

use std::sync::Arc;

use oku_slides_core::{Deck, DeckReplica};
use oku_slides_data::{Data, DataId, Rows, Source, Table};
use speculoos::prelude::*;

use crate::common;

fn ok<T, E: std::fmt::Display>(r: Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

fn did(id: &str) -> DataId {
    ok(DataId::try_from(id.to_owned()))
}

/// A deck holding the data `d1` of generation `generation`, one row `row`.
fn deck(generation: &str, row: &str) -> Deck {
    let table = Table {
        generation: generation.to_owned(),
        epoch: String::new(),
        columns: Vec::new(),
        rows: Rows::repaired([row.to_owned()]),
        base: None,
        cells: imbl::OrdMap::default(),
    };
    let data = Data { name: "sales".to_owned(), label: None, inline: false, source: Source::Manual(table) };
    Deck { data: [(did("d1"), Arc::new(data))].into_iter().collect(), ..Deck::default() }
}

fn open(snap: &[u8]) -> DeckReplica {
    ok(DeckReplica::from_snapshot(snap, 1 << 24, common::shared())).0
}

/// `first` merges `second`, then `second` merges `first`: what each reports lost.
fn sequential(first: &mut DeckReplica, second: &mut DeckReplica) -> (Vec<DataId>, Vec<DataId>) {
    let lost_first = ok(first.merge(second)).lost;
    let lost_second = ok(second.merge(first)).lost;
    assert_that!(first.deck().0).is_equal_to(second.deck().0);
    (lost_first, lost_second)
}

#[test]
fn issue_1895_concurrent_generations_are_reported_lost_on_both_sequential_merges() {
    let snap = ok(ok(DeckReplica::new(&deck("g1", "r1"), common::shared())).snapshot());
    let (mut a, mut b) = (open(&snap), open(&snap));
    ok(a.apply(&deck("g2", "x1"), "A", None));
    ok(b.apply(&deck("g3", "y1"), "B", None));
    // Reopened copies keep the peer ids, so the same table wins both runs: run once with `a`
    // merging first, once with `b`, the winner's own side merges second in one of the two.
    let (mut a2, mut b2) = (open(&ok(a.snapshot())), open(&ok(b.snapshot())));
    let lost = vec![did("d1")];
    assert_that!(sequential(&mut a, &mut b)).is_equal_to((lost.clone(), lost.clone()));
    assert_that!(sequential(&mut b2, &mut a2)).is_equal_to((lost.clone(), lost));
}
