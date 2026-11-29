//! Tags pin their bases (t-1803): saves and collections keep them, the deck's budget counts
//! them, a lost one fails the read at its tag, and the results read at a tag are cached.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use oku_slides_data::limits::MAX_DECK_BASE_BYTES;
use oku_slides_data::{BaseId, DataError, DataErrorKind};
use oku_slides_i18n::{FluentValue, Localize, Localizer};
use oku_slides_platform::bases::{BaseStore, GC_GRACE};
use oku_slides_platform::storage::Storage;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::{TABS_DIR, resumed_bases};
use crate::Session;
use crate::bases::bases_tests::{compact_data_onto, entry, zip_bases};
use crate::derived::QueryState;
use crate::derived::derived_cache_tests::{cached, entries, reopened, rewrite, save, sources};
use crate::derived::derived_tests::{TOP, apply, id, ready, rows, set_b, with_query};
use crate::resume::{DECK_DIR, DocSnapshot, Resume};
use crate::test_support::fresh_dir;

fn tag(name: &str) -> Value {
    json!({ "op": "tag_version", "name": name })
}

fn remove_tag(s: &Session, name: &str) -> Value {
    let tag = s.deck().tag_named(name).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    json!({ "op": "remove_tag", "tag": tag })
}

fn remove_data(data: &str) -> Value {
    json!({ "op": "remove_data", "data": data })
}

fn add_query(data: &str, name: &str, sql: &str) -> Value {
    json!({ "op": "add_data", "id": data, "name": name, "sql": sql })
}

/// The base `data` reads from.
fn base_of(s: &Session, data: &str) -> BaseId {
    let table = s.deck().data[&id(data)].table().unwrap_or_else(|| panic!("{data} is a query"));
    table.base.as_ref().map_or_else(|| panic!("{data} has no base"), |b| b.id.clone())
}

/// Folds `data` onto a new base the worker writes; its id.
fn compact(s: &mut Session, data: &str) -> BaseId {
    let now = Instant::now();
    let job = s.compaction_job(&id(data), now, true).unwrap_or_else(|| panic!("no job"));
    let reply = job.run();
    assert_that!(s.finish_fold(job, reply, now)).is_true();
    base_of(s, data)
}

/// `ventes` compacted, tagged `T1`, edited, compacted again: the tag's base, then the current one.
fn pinned_and_current() -> (Session, tempfile::TempDir, BaseId, BaseId) {
    let (mut s, dir) = with_query(TOP);
    let pinned = compact(&mut s, "m");
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    let current = compact(&mut s, "m");
    assert_that!(current).is_not_equal_to(&pinned);
    (s, dir, pinned, current)
}

/// The roots a launch collection reads once `s` is written as the only tab of `ws`.
fn roots(s: &Session, ws: &Path) -> BTreeSet<BaseId> {
    let storage = Storage::local().unwrap_or_else(|e| panic!("{e}"));
    let resume = Resume::new(storage.clone(), ws.join(TABS_DIR).join("1"));
    let snapshot = DocSnapshot::of(&s.doc, &mut Vec::new()).unwrap_or_else(|e| panic!("{e}"));
    resume.write_snapshot(DECK_DIR, &snapshot).unwrap_or_else(|e| panic!("{e}"));
    resumed_bases(&storage, &ws.join(TABS_DIR)).unwrap_or_else(|e| panic!("{e}"))
}

/// Collects `store` as a launch does with `roots`, every base older than the grace period.
fn collect(store: &BaseStore, roots: &BTreeSet<BaseId>) {
    let past = SystemTime::now() - GC_GRACE - Duration::from_secs(60);
    for file in std::fs::read_dir(store.dir()).unwrap_or_else(|e| panic!("{e}")) {
        let path = file.unwrap_or_else(|e| panic!("{e}")).path();
        if path.extension().is_some_and(|ext| ext == "parquet") {
            let f = std::fs::File::options().write(true).open(&path).unwrap_or_else(|e| panic!("{e}"));
            f.set_modified(past).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    store.gc(roots).unwrap_or_else(|e| panic!("gc: {e}"));
}

fn stored(store: &BaseStore, base: &BaseId) -> bool {
    store.contains(base).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn tag_survives_compaction_save_gc_and_reopen() {
    let (mut s, dir, pinned, current) = pinned_and_current();
    let pdf = save(&mut s, dir.path(), "tagged");
    assert_that!(zip_bases(&pdf)).contains(entry(&pinned));
    assert_that!(zip_bases(&pdf)).contains(entry(&current));

    let ws = fresh_dir("oku-slides-tag-bases-ws-");
    let roots = roots(&s, ws.path());
    let store = s.bases.store().clone();
    drop(s);
    collect(&store, &roots);
    assert_that!(stored(&store, &pinned)).is_true();

    let (mut back, _data) = reopened(&pdf);
    apply(&mut back, vec![add_query("q3", "past", "SELECT a FROM ventes AT (VERSION => 'T1') WHERE b > 0")]);
    back.settle_queries();
    assert_that!(rows(&back, "q3")).is_equal_to(1);
}

#[test]
fn remove_tag_releases_its_bases_at_next_gc() {
    let (mut s, _dir, pinned, current) = pinned_and_current();
    let remove = remove_tag(&s, "T1");
    apply(&mut s, vec![remove]);

    let ws = fresh_dir("oku-slides-tag-bases-ws-");
    let roots = roots(&s, ws.path());
    assert_that!(roots.contains(&pinned)).is_false();
    let store = s.bases.store().clone();
    drop(s);
    collect(&store, &roots);
    assert_that!(stored(&store, &pinned)).is_false();
    assert_that!(stored(&store, &current)).is_true();
}

#[test]
fn undo_remove_tag_after_gc_still_reads_the_tag() {
    let (mut s, _dir, pinned, _) = pinned_and_current();
    let remove = remove_tag(&s, "T1");
    apply(&mut s, vec![remove]);
    let ws = fresh_dir("oku-slides-tag-bases-ws-");
    let roots = roots(&s, ws.path());
    assert_that!(roots.contains(&pinned)).is_false();
    // The live session's lease keeps the base a launch collection would drop.
    collect(&s.bases.store().clone(), &roots);
    assert_that!(stored(s.bases.store(), &pinned)).is_true();

    s.undo().unwrap_or_else(|e| panic!("undo: {}", e.one_line()));
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM ventes AT (VERSION => 'T1') WHERE b > 0")]);
    s.settle_queries();
    assert_that!(rows(&s, "q2")).is_equal_to(1);
}

#[test]
fn remove_tag_then_gc_without_the_session_lease_deletes_the_base() {
    // The control of `undo_remove_tag_after_gc_still_reads_the_tag`: the same collection, with
    // the session's lease on the tag's base released first, deletes it.
    let (mut s, _dir, pinned, _) = pinned_and_current();
    let remove = remove_tag(&s, "T1");
    apply(&mut s, vec![remove]);
    let ws = fresh_dir("oku-slides-tag-bases-ws-");
    let roots = roots(&s, ws.path());
    assert_that!(roots.contains(&pinned)).is_false();
    s.bases.forget(&BTreeSet::from([pinned.clone()]));
    collect(&s.bases.store().clone(), &roots);
    assert_that!(stored(s.bases.store(), &pinned)).is_false();
}

#[test]
fn save_leaving_a_tag_base_out_says_so() {
    let (mut s, dir, pinned, _) = pinned_and_current();
    // `T2` pins the current base, which the save keeps: only `T1` is named.
    apply(&mut s, vec![tag("T2")]);
    // Lost from the store: the save cannot copy it.
    std::fs::remove_file(s.bases.store().path(&pinned)).unwrap_or_else(|e| panic!("{e}"));
    let fr = Localizer::new(Some("fr"));
    let expected = fr.tr_with("session-tag-bases-unsaved", &[("tags", "T1".into())]);
    let en = Localizer::new(Some("en")).tr_with("session-tag-bases-unsaved", &[("tags", "T1".into())]);
    assert_that!(expected).is_not_equal_to(&en);
    s.localizer = std::sync::Arc::new(fr);
    s.doc.notice = None;

    let pdf = save(&mut s, dir.path(), "tagged");

    assert_that!(zip_bases(&pdf)).does_not_contain(entry(&pinned));
    assert_that!(s.doc.notice.clone()).is_equal_to(Some(expected));
}

#[test]
fn pinned_bases_count_toward_deck_budget() {
    let (mut s, _dir) = with_query(TOP);
    apply(
        &mut s,
        vec![json!({ "op": "add_data", "id": "m2", "name": "autres", "table": { "generation": "g1",
        "columns": [{ "id": "c1", "name": "a" }], "rows": [{ "id": "r0", "cells": ["w"] }] } })],
    );
    let big = compact_data_onto(&mut s, "m2", b"grosse base", "e1");
    // Only the size of a stored base counts: this one weighs the whole deck budget.
    let file = std::fs::File::options().write(true).open(s.bases.store().path(&big));
    file.and_then(|f| f.set_len(MAX_DECK_BASE_BYTES)).unwrap_or_else(|e| panic!("{e}"));
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![remove_data("m2")]);
    s.doc.notice = None;

    let now = Instant::now();
    let job = s.compaction_job(&id("m"), now, true).unwrap_or_else(|| panic!("no job"));
    let reply = job.run();
    assert_that!(s.finish_compaction(job, reply, now)).is_false();

    let full = s.localizer.tr_with("session-data-deck-bases-full", &[("data", "ventes".into())]);
    assert_that!(s.doc.notice.clone().unwrap_or_default()).contains(full.as_str());
    assert_that!(s.deck().data[&id("m")].table().unwrap().base.is_none()).is_true();
}

/// The error `data` failed with, once computed.
fn failed<'s>(s: &'s Session, data: &str) -> &'s DataError {
    match s.query_state(&id(data)) {
        Some(QueryState::Failed { error, .. }) => error,
        other => panic!("{data} not failed: {other:?}"),
    }
}

#[test]
fn missing_pinned_base_reports_issue_on_tag_read() {
    let (mut s, dir, pinned, _) = pinned_and_current();
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM ventes AT (VERSION => 'T1') WHERE b > 0")]);
    s.settle_queries();
    assert_that!(rows(&s, "q2")).is_equal_to(1);
    let pdf = save(&mut s, dir.path(), "lost");
    // A copy that lost the tag's base: its cached result for the tag stays.
    let kept = entries(&sources(&pdf)).into_iter().filter(|(name, _)| *name != entry(&pinned)).collect();
    rewrite(&pdf, kept);

    let (mut back, _data) = reopened(&pdf);
    back.settle_queries();

    let error = failed(&back, "q2");
    let fr = Localizer::new(Some("fr"));
    assert_that!(error.kind()).is_equal_to(DataErrorKind::QueryBaseMissing);
    assert_that!(error.message().id()).is_equal_to("data-query-base-missing");
    let text = error.localize(&fr);
    assert_that!(text).is_not_equal_to(error.localize(&Localizer::new(Some("en"))));
    assert_that!(text).contains("« ventes »");
    assert_that!(text).contains("« T1 »");
    let issues = back.query_issues();
    let keys: Vec<&str> = issues.iter().map(|i| i.message.id()).collect();
    assert_that!(keys).contains("issue-data-query-failed");
}

/// `top` tagged `T1`, `ventes` edited, then `q2` reading `top` at `T1`, all computed.
fn top_read_at_tag() -> (Session, tempfile::TempDir) {
    let (mut s, dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    apply(&mut s, vec![add_query("q2", "past", "SELECT a, b FROM top AT (VERSION => 'T1')")]);
    s.settle_queries();
    assert_that!(rows(&s, "q2")).is_equal_to(1);
    (s, dir)
}

#[test]
fn reopen_reads_tag_query_from_cache_without_a_job() {
    let (mut s, dir) = top_read_at_tag();
    let pdf = save(&mut s, dir.path(), "cached");

    let (mut back, _data) = reopened(&pdf);
    // No job: the worker runs nothing, the query at the tag included.
    assert_that!(back.query_jobs().is_empty()).is_true();
    assert_that!(rows(&back, "q2")).is_equal_to(1);
    assert_that!(rows(&back, "q")).is_equal_to(2);
}

#[test]
fn save_drops_cache_entries_of_removed_tag() {
    let (mut s, dir) = top_read_at_tag();
    // `q`, `q2`, and `top` at `T1`.
    assert_that!(cached(&save(&mut s, dir.path(), "with"))).has_length(3);

    apply(&mut s, vec![remove_data("q2")]);
    let remove = remove_tag(&s, "T1");
    apply(&mut s, vec![remove]);
    s.settle_queries();
    let key = hex::encode(ready(&s, "q").0.0);
    assert_that!(cached(&save(&mut s, dir.path(), "without"))).is_equal_to(vec![format!("data/{key}.json")]);
}

#[test]
fn every_t1803_key_formats_in_all_locales() {
    let error = DataError::query_base_missing("ventes", "T1");
    for locale in oku_slides_i18n::available() {
        let l = Localizer::new(Some(locale));
        let args: [(&str, FluentValue<'static>); 1] = [("data", "ventes".into())];
        let full = l.tr_with("session-data-deck-bases-full", &args);
        assert_that!(full.as_str()).is_not_equal_to("session-data-deck-bases-full");
        assert_that!(full.contains("ventes")).is_true();
        let text = error.localize(&l);
        assert_that!(text.contains("ventes") && text.contains("T1")).is_true();
    }
}

/// A saved deck whose tag `T1` pins a base lost from the store, its notice cleared.
fn saved_leaving_t1_out() -> (Session, tempfile::TempDir, Lost) {
    let (mut s, dir, pinned, _) = pinned_and_current();
    let lost = Lost::new(&s, &pinned);
    lost.remove();
    s.localizer = std::sync::Arc::new(Localizer::new(Some("fr")));
    save(&mut s, dir.path(), "tagged");
    assert_that!(s.doc.notice.is_some()).is_true();
    s.doc.notice = None;
    (s, dir, lost)
}

/// A base `T1` pins, which the store can lose and get back.
struct Lost {
    path: std::path::PathBuf,
    bytes: Vec<u8>,
}

impl Lost {
    fn new(s: &Session, base: &BaseId) -> Self {
        let path = s.bases.store().path(base);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{e}"));
        Self { path, bytes }
    }

    fn remove(&self) {
        std::fs::remove_file(&self.path).unwrap_or_else(|e| panic!("{e}"));
    }

    fn restore(&self) {
        std::fs::write(&self.path, &self.bytes).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// Records agent turn `turn`, then rewrites the document's file with it in the background.
fn flush_usage(s: &mut Session, turn: u128) {
    assert_that!(s.record_usage(crate::deck_usage::deck_usage_tests::record(turn))).is_true();
    s.save_pending_usage();
    assert_that!(s.doc.usage_unsaved).is_false();
}

/// The notice naming `T1`, in French.
fn t1_notice() -> String {
    let notice = Localizer::new(Some("fr")).tr_with("session-tag-bases-unsaved", &[("tags", "T1".into())]);
    assert_that!(notice.as_str()).contains("T1");
    assert_that!(notice.as_str()).does_not_contain("tagged versions");
    notice
}

#[test]
fn usage_flush_leaving_the_same_tag_base_out_says_nothing() {
    let (mut s, _dir, _) = saved_leaving_t1_out();

    flush_usage(&mut s, 1);

    assert_that!(s.doc.notice.clone()).is_none();
}

#[test]
fn usage_flush_after_the_base_came_back_then_went_again_says_so() {
    let (mut s, _dir, lost) = saved_leaving_t1_out();
    lost.restore();
    flush_usage(&mut s, 2);
    assert_that!(s.doc.notice.clone()).is_none();
    lost.remove();

    flush_usage(&mut s, 3);

    assert_that!(s.doc.notice.clone()).is_equal_to(Some(t1_notice()));
}

#[test]
fn first_usage_flush_after_opening_leaving_a_tag_base_out_says_so() {
    let (s, _dir, _) = saved_leaving_t1_out();
    let path = s.doc.path.clone().unwrap_or_else(|| panic!("saved"));
    drop(s);
    // Another data folder: its store lacks the base the file left out.
    let (mut s, _data) = reopened(&path);
    s.localizer = std::sync::Arc::new(Localizer::new(Some("fr")));
    s.doc.notice = None;

    flush_usage(&mut s, 4);

    assert_that!(s.doc.notice.clone()).is_equal_to(Some(t1_notice()));
}

#[test]
fn copy_leaving_nothing_out_keeps_what_the_file_left_out() {
    let (mut s, dir, lost) = saved_leaving_t1_out();
    lost.restore();
    ok_copy(&mut s, &dir.path().join("copie.oku-slides.pdf"));
    assert_that!(s.doc.notice.clone()).is_none();
    lost.remove();

    flush_usage(&mut s, 5);

    assert_that!(s.doc.notice.clone()).is_none();
}

fn ok_copy(s: &mut Session, path: &Path) {
    s.save_copy(path).unwrap_or_else(|e| panic!("copy: {}", e.one_line()));
}

#[test]
fn save_leaving_the_same_tag_base_out_says_so_again() {
    let (mut s, dir, _) = saved_leaving_t1_out();

    save(&mut s, dir.path(), "tagged");

    assert_that!(s.doc.notice.clone()).is_equal_to(Some(t1_notice()));
}

#[test]
fn linked_merge_trial_with_a_tag_base_lost_leaves_nothing_out() {
    use crate::test_support_packs::{LINKED_TAB, deck_layouts_pack, ok};
    let (mut s, dir, pinned, _) = pinned_and_current();
    let layouts = deck_layouts_pack(&mut s);
    save(&mut s, dir.path(), "owner");
    drop(ok(s.link_deck_pack(LINKED_TAB, "Mise en page", layouts.id), "link"));
    std::fs::remove_file(s.bases.store().path(&pinned)).unwrap_or_else(|e| panic!("{e}"));
    let (notice, left_out) = (s.doc.notice.clone(), s.doc.tag_bases_left_out.clone());

    let mut tried = None;
    let log = crate::test_support::logged(|| tried = Some(s.refuse_linked_merge(&s.doc.sources)));

    assert_that!(tried.map(|r| r.map_err(|e| e.one_line()))).is_equal_to(Some(Ok(())));
    // The zip writer's log of a base it leaves out (`sources_zip.rs`).
    assert_that!(log).does_not_contain("pinned base not saved");
    assert_that!(s.doc.notice.clone()).is_equal_to(notice);
    assert_that!(s.doc.tag_bases_left_out.clone()).is_equal_to(left_out);
}
