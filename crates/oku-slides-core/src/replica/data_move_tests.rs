//! Row moves: one `mov` per moved row, so concurrent moves and edits all keep.

use std::collections::BTreeMap;

use oku_slides_data::TableOp;

use super::*;

/// `deck` with the row `row` of `d1` moved after `after` (first when `None`).
fn moved(deck: &Deck, row: &str, after: Option<&str>) -> Deck {
    edited(deck, "d1", |d| {
        let change = TableOp::MoveRow { row: row.to_owned(), after: after.map(str::to_owned) };
        d.table_mut().unwrap().apply(&change).unwrap();
    })
}

fn rows(deck: &Deck) -> Vec<String> {
    table_of(deck, "d1").rows.iter().map(str::to_owned).collect()
}

#[test]
fn concurrent_move_row_and_set_cell_both_survive() {
    let deck = sample();
    let da = moved(&deck, "r1", Some("r3"));
    let db = edited(&deck, "d1", |d| set_cell(d.table_mut().unwrap(), "r1", "c1", DataCell::Text("IT".to_owned())));
    let (a, b) = merged(&deck, &da, &db);
    let got = a.deck().0;
    assert_that!(rows(&got)).is_equal_to(vec!["r2".to_owned(), "r3".to_owned(), "r1".to_owned()]);
    assert_that!(table_of(&got, "d1").cells.get(&key("r1", "c1")).cloned())
        .is_equal_to(Some(DataCell::Text("IT".to_owned())));
    assert_that!(b.deck().0).is_equal_to(got);
}

#[test]
fn concurrent_move_row_same_row_keeps_one_row() {
    let deck = sample();
    let (a, b) = merged(&deck, &moved(&deck, "r1", Some("r3")), &moved(&deck, "r1", Some("r2")));
    let got = a.deck().0;
    let order = rows(&got);
    assert_that!(order.len()).is_equal_to(3);
    assert_that!(order.iter().filter(|r| *r == "r1").count()).is_equal_to(1);
    assert_that!(order == ["r2", "r3", "r1"] || order == ["r2", "r1", "r3"]).is_true();
    assert_that!(b.deck().0).is_equal_to(got);
}

#[test]
fn concurrent_moves_of_two_rows_keep_both() {
    let deck = sample();
    let (a, b) = merged(&deck, &moved(&deck, "r1", Some("r3")), &moved(&deck, "r3", None));
    let got = a.deck().0;
    assert_that!(rows(&got)).is_equal_to(vec!["r3".to_owned(), "r2".to_owned(), "r1".to_owned()]);
    assert_that!(b.deck().0).is_equal_to(got);
}

fn removed(deck: &Deck, row: &str) -> Deck {
    edited(deck, "d1", |d| {
        d.table_mut().unwrap().apply(&TableOp::RemoveRow { row: row.to_owned() }).unwrap();
    })
}

fn cell_of(deck: &Deck, row: &str, column: &str) -> Option<DataCell> {
    table_of(deck, "d1").cells.get(&key(row, column)).cloned()
}

/// Loro 1.17.1 keeps an entry a peer moved while another removed it: the move wins, and the
/// row comes back whole, as the removal leaves its overlay cells (hidden while it is out of
/// `rows`), in either merge order.
#[rstest::rstest]
#[case::move_first(true)]
#[case::remove_first(false)]
fn concurrent_move_and_remove_row_keeps_the_moved_row_whole(#[case] move_first: bool) {
    let deck = sample();
    let (da, db) = (moved(&deck, "r1", Some("r3")), removed(&deck, "r1"));
    let (a, b) = if move_first { merged(&deck, &da, &db) } else { merged(&deck, &db, &da) };
    for got in [a.deck().0, b.deck().0] {
        assert_that!(rows(&got)).is_equal_to(vec!["r2".to_owned(), "r3".to_owned(), "r1".to_owned()]);
        assert_that!(cell_of(&got, "r1", "c1")).is_equal_to(Some(DataCell::Text("FR".to_owned())));
        assert_that!(cell_of(&got, "r1", "c2")).is_equal_to(Some(DataCell::Number(12.5)));
    }
}

#[test]
fn removed_row_reads_without_its_kept_cells() {
    let deck = sample();
    let mut r = DeckReplica::new(&deck, registry()).unwrap();
    r.apply(&removed(&deck, "r1"), "Remove", None).unwrap();
    let got = r.deck().0;
    assert_that!(rows(&got)).is_equal_to(vec!["r2".to_owned(), "r3".to_owned()]);
    assert_that!(cell_of(&got, "r1", "c1")).is_none();
    assert_that!(got).is_equal_to(removed(&deck, "r1"));
}

#[test]
fn row_inserted_again_under_a_removed_id_starts_empty() {
    let deck = sample();
    let mut r = DeckReplica::new(&deck, registry()).unwrap();
    let gone = removed(&deck, "r1");
    r.apply(&gone, "Remove", None).unwrap();
    let back = edited(&gone, "d1", |d| {
        let change = TableOp::InsertRow { id: Some("r1".to_owned()), after: None, cells: BTreeMap::new() };
        d.table_mut().unwrap().apply(&change).unwrap();
    });
    r.apply(&back, "Insert", None).unwrap();
    let got = r.deck().0;
    assert_that!(rows(&got)).is_equal_to(vec!["r1".to_owned(), "r2".to_owned(), "r3".to_owned()]);
    assert_that!(cell_of(&got, "r1", "c1")).is_none();
    assert_that!(got).is_equal_to(back);
}

#[test]
fn undo_of_remove_row_restores_its_cells() {
    let deck = sample();
    let mut r = DeckReplica::new(&deck, registry()).unwrap();
    r.apply(&removed(&deck, "r1"), "Remove", None).unwrap();
    assert_that!(r.undo().unwrap()).is_true();
    assert_that!(r.deck().0).is_equal_to(deck);
}

#[test]
fn move_row_writes_one_mov() {
    let deck = sample();
    let mut r = DeckReplica::new(&deck, registry()).unwrap();
    let ops = r.len_ops();
    r.apply(&moved(&deck, "r1", Some("r3")), "Move", None).unwrap();
    assert_that!(r.len_ops()).is_equal_to(ops + 1);
}

#[test]
fn undo_of_move_row_restores_order() {
    let deck = sample();
    let mut r = DeckReplica::new(&deck, registry()).unwrap();
    r.apply(&moved(&deck, "r1", Some("r3")), "Move", None).unwrap();
    assert_that!(rows(&r.deck().0)).is_equal_to(vec!["r2".to_owned(), "r3".to_owned(), "r1".to_owned()]);
    assert_that!(r.undo().unwrap()).is_true();
    assert_that!(rows(&r.deck().0)).is_equal_to(vec!["r1".to_owned(), "r2".to_owned(), "r3".to_owned()]);
}

#[test]
fn compaction_drops_the_cells_a_removed_row_kept() {
    let deck = sample();
    let mut r = DeckReplica::new(&deck, registry()).unwrap();
    r.apply(&removed(&deck, "r1"), "Remove", None).unwrap();
    assert_that!(cells_map(&r, "d1").get("r1/c1")).is_some();
    let from = table_of(&r.deck().0, "d1").clone();
    assert_that!(r.compact_data(&did("d1"), &from, "e2".to_owned(), base()).unwrap()).is_true();
    let keys: Vec<String> = cells_map(&r, "d1").keys().map(|k| k.to_string()).collect();
    assert_that!(keys).is_empty();
}
