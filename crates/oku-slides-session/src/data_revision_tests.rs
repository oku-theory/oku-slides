use std::sync::Arc;

use oku_slides_core::SourceBundle;
use serde_json::json;
use speculoos::prelude::*;

use super::DataRevision;
use crate::derived::derived_tests::{TOP, apply, id, set_b, with_query};
use crate::pack::ESSENTIEL_PACK;
use crate::test_support::{fresh_dir, session_on};
use crate::theme::PAPIER_THEME;
use crate::{Session, TabInfo};

/// The data revision of `s`'s tab, which a deck tab always has.
fn revision(s: &Session) -> DataRevision {
    s.tab_info().data.unwrap_or_else(|| panic!("a deck tab without a data revision"))
}

/// A deck with a manual data and a query over it, its results computed.
fn settled() -> (Session, tempfile::TempDir) {
    let (mut s, dir) = with_query(TOP);
    s.settle_queries();
    (s, dir)
}

/// An independent copy of `s`'s bundle, through the zip, its bases in `s`'s store.
fn copy(s: &Session) -> SourceBundle {
    let files = s.bases.files();
    let zip = s.doc.sources.to_zip_bases(false, Some(&files)).unwrap_or_else(|e| panic!("zip: {e:?}"));
    SourceBundle::from_zip_bases(&zip, s.source_limits, s.registry.clone(), Some(&files))
        .unwrap_or_else(|e| panic!("unzip: {e:?}"))
        .0
}

#[test]
fn edit_data_changes_data_revision() {
    let (mut s, _dir) = settled();
    let before = revision(&s);

    apply(&mut s, vec![set_b(1, 5.0)]);

    assert_that!(revision(&s).graph).is_not_equal_to(before.graph);
}

#[test]
fn slide_text_edit_keeps_data_revision() {
    let (mut s, _dir) = settled();
    let before = revision(&s);

    apply(
        &mut s,
        vec![
            json!({ "op": "set_param", "target": { "slide": "s-libre" }, "param": "kicker", "value": "Autre" }),
            json!({ "op": "set_param", "target": { "slide": "s-constat" }, "param": "title", "value": "Autre" }),
        ],
    );

    assert_that!(revision(&s)).is_equal_to(before);
}

#[test]
fn title_of_slide_showing_data_changes_data_revision() {
    let (mut s, _dir) = settled();
    let before = revision(&s);

    apply(
        &mut s,
        vec![json!({ "op": "set_param", "target": { "slide": "s-libre" }, "param": "title", "value": "Autre" })],
    );

    assert_that!(revision(&s).graph).is_not_equal_to(before.graph);
}

#[test]
fn show_as_table_changes_data_revision() {
    let (mut s, _dir) = settled();
    let chart = json!({ "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
        "element": { "id": "cm", "kind": "base/chart", "frame": { "x": 0, "y": 240, "w": 400, "h": 240 },
            "params": { "option": { "data": "m", "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } } } });
    apply(&mut s, vec![chart]);
    let before = revision(&s);

    // Same element, same data: only the view's kind moves, chart to table.
    s.show_as("table", "s-libre".to_owned(), "cm", crate::View::Table)
        .unwrap_or_else(|e| panic!("show_as: {}", e.one_line()));

    assert_that!(revision(&s).graph).is_not_equal_to(before.graph);
}

#[test]
fn deck_lang_changes_data_revision() {
    let (mut s, _dir) = settled();
    let before = revision(&s);

    apply(&mut s, vec![json!({ "op": "set_deck_param", "key": "lang", "value": "de" })]);

    assert_that!(revision(&s).graph).is_not_equal_to(before.graph);
}

#[test]
fn undo_changes_data_revision() {
    let (mut s, _dir) = settled();
    let original = revision(&s);
    apply(&mut s, vec![set_b(1, 5.0)]);
    let edited = revision(&s);

    s.undo().unwrap_or_else(|e| panic!("undo: {}", e.one_line()));

    let undone = revision(&s);
    assert_that!(undone.graph).is_not_equal_to(edited.graph);
    // A content hash: the deck as it was, the revision as it was.
    assert_that!(undone).is_equal_to(original);
}

#[test]
fn results_not_finished_keeps_revision() {
    let (mut s, _dir) = with_query(TOP);
    let jobs = s.query_jobs();
    assert_that!(jobs).has_length(1);
    // The input moves while the job runs: its result no longer lands.
    apply(&mut s, vec![set_b(1, 5.0)]);
    let before = revision(&s);

    for job in jobs {
        let reply = job.run();
        assert_that!(s.finish_query(job, reply)).is_false();
    }

    assert_that!(revision(&s)).is_equal_to(before);
}

#[test]
fn history_mode_sets_in_history() {
    let (mut s, _dir) = settled();
    let live = revision(&s);
    assert_that!(live.in_history).is_false();

    s.history_open().unwrap_or_else(|e| panic!("history: {}", e.one_line()));

    let past = revision(&s);
    assert_that!(past.in_history).is_true();
    // It reads the deck the tab edits, set aside meanwhile.
    assert_that!(past.graph).is_equal_to(live.graph);
}

#[test]
fn history_exit_clears_in_history() {
    let (mut s, _dir) = settled();
    let live = revision(&s);
    s.history_open().unwrap_or_else(|e| panic!("history: {}", e.one_line()));

    s.history_close().unwrap_or_else(|e| panic!("history: {}", e.one_line()));

    assert_that!(revision(&s)).is_equal_to(live);
}

#[test]
fn peer_import_changes_data_revision() {
    let (mut s, _dir) = settled();
    let before = revision(&s);
    let mut theirs = copy(&s);
    let mut deck = theirs.deck().clone();
    let data = deck.data.get_mut(&id("m")).unwrap_or_else(|| panic!("no data m"));
    Arc::make_mut(data).name = "ventes2".to_owned();
    theirs.apply(deck, "rename", None).unwrap_or_else(|e| panic!("apply: {e:?}"));

    s.absorb(theirs, "theirs.oku-slides.pdf", false).unwrap_or_else(|e| panic!("merge: {}", e.one_line()));

    assert_that!(revision(&s).graph).is_not_equal_to(before.graph);
}

#[test]
fn help_tab_has_no_data_revision() {
    let data = fresh_dir("oku-slides-data-revision-tabs-");
    let mut help = session_on(data.path());
    help.open_help("fr", None).unwrap_or_else(|e| panic!("help: {}", e.one_line()));
    let mut pack = session_on(data.path());
    pack.open_pack_tab_here(ESSENTIEL_PACK, None).unwrap_or_else(|e| panic!("pack: {}", e.one_line()));
    let mut theme = session_on(data.path());
    theme.open_theme_here(PAPIER_THEME).unwrap_or_else(|e| panic!("theme: {}", e.one_line()));

    for s in [&help, &pack, &theme] {
        assert_that!(s.tab_info().data).is_none();
    }
    assert_that!(session_on(data.path()).tab_info().data).is_some();
}

#[test]
fn same_layout_ignores_data_revision() {
    let (s, _dir) = settled();
    let info = s.tab_info();
    let moved = DataRevision { graph: revision(&s).graph.wrapping_add(1), in_history: true };

    let other = TabInfo { data: Some(moved), ..info.clone() };

    assert_that!(info.same_layout(&other)).is_true();
    assert_that!(info.same_layout(&TabInfo { data: None, ..info.clone() })).is_true();
}

#[test]
fn data_revision_serializes_graph_as_decimal_string() {
    let revision = DataRevision { graph: u64::MAX, in_history: false };

    let json = serde_json::to_value(revision).unwrap_or_else(|e| panic!("{e}"));

    assert_that!(json).is_equal_to(json!({ "graph": "18446744073709551615", "in_history": false }));
}

#[test]
fn data_revision_memoized_until_replica_or_results_change() {
    let (mut s, _dir) = with_query(TOP);
    let first = revision(&s);
    let computed = s.data_revision.computed();
    assert_that!(revision(&s)).is_equal_to(first);
    assert_that!(s.data_revision.computed()).is_equal_to(computed);

    s.settle_queries();
    let landed = revision(&s);

    assert_that!(landed.graph).is_not_equal_to(first.graph);
    assert_that!(s.data_revision.computed()).is_equal_to(computed + 1);
}
