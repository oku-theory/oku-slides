use std::sync::Arc;

use oku_slides_core::{DataFaultKind, OpError, OpErrorKind, SourceBundle, Tag, TagId};
use oku_slides_data::sql::VersionRef;
use oku_slides_data::{Data, DataCell, DataError, DataErrorKind, Source};
use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::Session;
use crate::derived::QueryState;
use crate::derived::derived_tests::{TOP, apply, id, ready, rows, set_b, with_query};

pub(crate) fn tag(name: &str) -> Value {
    json!({ "op": "tag_version", "name": name })
}

pub(crate) fn add_query(data: &str, name: &str, sql: &str) -> Value {
    json!({ "op": "add_data", "id": data, "name": name, "sql": sql })
}

/// A manual data `data` named `name`, one text column `a` and one row.
fn add_manual(data: &str, name: &str) -> Value {
    json!({ "op": "add_data", "id": data, "name": name, "table": { "generation": "g1",
        "columns": [{ "id": "c1", "name": "a" }], "rows": [{ "id": "r0", "cells": ["w"] }] } })
}

/// The error `data` failed with, once computed.
pub(crate) fn failed<'s>(s: &'s Session, data: &str) -> &'s DataError {
    match s.query_state(&id(data)) {
        Some(QueryState::Failed { error, .. }) => error,
        other => panic!("{data} not failed: {other:?}"),
    }
}

/// `error` is of `kind` with the message `key`, and its French text quotes each of `quoted`.
pub(crate) fn assert_error_fr(error: &DataError, kind: DataErrorKind, key: &str, quoted: &[&str]) {
    let fr = Localizer::new(Some("fr"));
    assert_that!(error.kind()).is_equal_to(kind);
    assert_that!(error.message().id()).is_equal_to(key);
    let text = error.localize(&fr);
    assert_that!(text).is_not_equal_to(error.localize(&Localizer::new(Some("en"))));
    for name in quoted {
        assert_that!(text).contains(format!("« {name} »").as_str());
    }
}

/// The cells of the rows a read returned, its header row left out.
fn cells(dataset: &oku_slides_data::Dataset) -> Vec<Vec<DataCell>> {
    dataset.source.iter().skip(1).cloned().collect()
}

#[test]
fn query_at_tag_reads_rows_as_tagged() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    apply(&mut s, vec![add_query("q2", "past", "SELECT a, b FROM ventes AT (VERSION => 'T1') WHERE b > 0")]);
    s.settle_queries();

    assert_that!(rows(&s, "q")).is_equal_to(2);
    assert_that!(rows(&s, "q2")).is_equal_to(1);
}

#[test]
fn renamed_data_reads_its_old_rows_at_tag() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![json!({ "op": "rename_data", "data": "m", "name": "ventes2" }), set_b(1, 5.0)]);
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM ventes2 AT (VERSION => 'T1') WHERE b > 0")]);
    s.settle_queries();

    assert_that!(rows(&s, "q2")).is_equal_to(1);
}

#[test]
fn data_added_after_tag_is_in_error() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![add_manual("m2", "autres")]);
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM autres AT (VERSION => 'T1')")]);
    s.settle_queries();

    assert_error_fr(failed(&s, "q2"), DataErrorKind::QueryMissingAtTag, "data-query-missing-at-tag", &["autres", "T1"]);
}

/// `ventes` tagged `T1`, `q2` reading it at `PREVIOUS`, `y` turned positive, then tagged `T2`.
fn tagged_twice() -> (Session, tempfile::TempDir) {
    let (mut s, dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![add_query("q2", "delta", "SELECT a, b FROM ventes AT (VERSION => PREVIOUS) WHERE b > 0")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    apply(&mut s, vec![tag("T2")]);
    (s, dir)
}

#[test]
fn previous_skips_tag_with_no_edit_since() {
    let (mut s, _dir) = tagged_twice();
    s.settle_queries();

    // Nothing changed since `T2`: `PREVIOUS` is `T1`, with only `x` positive.
    assert_that!(rows(&s, "q2")).is_equal_to(1);
}

#[test]
fn previous_is_latest_tag_after_an_edit() {
    let (mut s, _dir) = tagged_twice();
    apply(&mut s, vec![set_b(2, 5.0)]);
    s.settle_queries();

    assert_that!(rows(&s, "q2")).is_equal_to(2);
}

#[test]
fn undo_tag_recomputes_previous_query() {
    let (mut s, _dir) = tagged_twice();
    apply(&mut s, vec![set_b(2, 5.0)]);
    s.settle_queries();
    let (at_t2, _) = ready(&s, "q2");

    // The edit undone still changed the deck since `T2`.
    s.undo().unwrap_or_else(|e| panic!("undo: {}", e.one_line()));
    s.settle_queries();
    assert_that!(ready(&s, "q2").0).is_equal_to(at_t2);
    assert_that!(rows(&s, "q2")).is_equal_to(2);

    // `T2` undone: `PREVIOUS` is `T1` again.
    s.undo().unwrap_or_else(|e| panic!("undo: {}", e.one_line()));
    s.settle_queries();
    assert_that!(s.deck().tags.len()).is_equal_to(1);
    assert_that!(ready(&s, "q2").0).is_not_equal_to(at_t2);
    assert_that!(rows(&s, "q2")).is_equal_to(1);
}

#[test]
fn derived_input_is_recomputed_at_tag() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM top AT (VERSION => 'T1')")]);
    s.settle_queries();

    // `top` reads 2 rows now, 1 as tagged: computed again over the tagged `ventes`.
    assert_that!(rows(&s, "q")).is_equal_to(2);
    assert_that!(rows(&s, "q2")).is_equal_to(1);
    assert_that!(s.derived.at_tags.len()).is_equal_to(1);
}

#[test]
fn nested_version_read_at_tag_is_in_error() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T0")]);
    apply(&mut s, vec![add_query("q3", "old", "SELECT a, b FROM ventes AT (VERSION => 'T0')")]);
    apply(&mut s, vec![tag("T")]);
    apply(&mut s, vec![add_query("q4", "older", "SELECT a FROM old AT (VERSION => 'T')")]);
    s.settle_queries();

    assert_that!(rows(&s, "q3")).is_equal_to(3);
    assert_error_fr(failed(&s, "q4"), DataErrorKind::QueryNestedVersion, "data-query-nested-version", &["old"]);
}

/// `bundle` with a tag named `name` at its current version, as another copy sets it.
fn tag_bundle(bundle: &mut SourceBundle, name: &str) {
    let mut deck = bundle.deck().clone();
    let tag = Tag {
        name: name.to_owned(),
        date: time::OffsetDateTime::now_utc(),
        frontier: bundle.replica().tag_frontier(),
        bases: std::collections::BTreeSet::new(),
    };
    let tag_id = TagId::try_from("t-theirs".to_owned()).unwrap_or_else(|e| panic!("{e:?}"));
    deck.tags.insert(tag_id, tag);
    bundle.apply(deck, "tag", None).unwrap_or_else(|e| panic!("tag: {e:?}"));
}

/// A copy of `bundle` through a file, as a merge reads one.
fn copy(s: &Session, bundle: &SourceBundle) -> SourceBundle {
    let files = s.bases.files();
    let zip = bundle.to_zip_bases(false, Some(&files)).unwrap_or_else(|e| panic!("zip: {e:?}"));
    SourceBundle::from_zip_bases(&zip, s.source_limits, s.registry.clone(), Some(&files))
        .unwrap_or_else(|e| panic!("unzip: {e:?}"))
        .0
}

#[test]
fn ambiguous_tag_after_merge_is_in_error() {
    let (mut s, _dir) = with_query(TOP);
    let mut theirs = copy(&s, &s.doc.sources);
    tag_bundle(&mut theirs, "T");
    apply(&mut s, vec![tag("T")]);
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM ventes AT (VERSION => 'T')")]);
    s.absorb(copy(&s, &theirs), "theirs.oku-slides.pdf", false).unwrap_or_else(|e| panic!("{e:?}"));
    s.settle_queries();

    assert_that!(s.deck().tags.len()).is_equal_to(2);
    let status = s.query_statuses().get(&id("q2")).cloned();
    let Some(crate::QueryStatus::Failed(message)) = status else { panic!("q2 not failed: {status:?}") };
    assert_that!(message.id()).is_equal_to("issue-data-query-ambiguous-tag");
    let at = VersionRef::Tag("T".to_owned());
    let read = s.data_rows_at(&at, "m", 2, 0..10, 100).map(|r| r.map(|_| ()));
    let Some(Err(err)) = read else { panic!("read at an ambiguous tag: {read:?}") };
    let op = std::error::Error::source(&err).and_then(|e| e.downcast_ref::<oku_slides_core::OpError>());
    assert_that!(op.map(oku_slides_core::OpError::kind))
        .is_equal_to(Some(oku_slides_core::OpErrorKind::Data(DataErrorKind::QueryTagAmbiguous)));
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(DataError::query_tag_ambiguous("T").localize(&fr));
    assert_that!(err.localize(&fr).contains("« T »")).is_true();
}

#[test]
fn result_key_changes_with_tag_frontier() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![add_query("q2", "delta", "SELECT a, b FROM ventes AT (VERSION => PREVIOUS) WHERE b > 0")]);
    s.settle_queries();
    let (at_t1, _) = ready(&s, "q2");

    // `ventes` is the same at `T2`: only the version differs.
    apply(&mut s, vec![tag("T2")]);
    apply(&mut s, vec![add_manual("m2", "autres")]);
    s.settle_queries();

    assert_that!(ready(&s, "q2").0).is_not_equal_to(at_t1);
    assert_that!(rows(&s, "q2")).is_equal_to(1);
}

#[test]
fn data_read_at_tag_returns_tagged_rows() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0)]);

    let at = VersionRef::Tag("T1".to_owned());
    let read = s.data_rows_at(&at, "m", 2, 0..10, 100).unwrap_or_else(|| panic!("no data m"));
    let (_, dataset) = read.and_then(crate::tag_rows::TagRead::run).unwrap_or_else(|e| panic!("{e}"));

    let row = |a: &str, b: f64| vec![DataCell::Text(a.into()), DataCell::Number(b)];
    assert_that!(cells(&dataset)).is_equal_to(vec![row("x", 1.0), row("y", -1.0), row("z", -1.0)]);
}

/// The read of `data` at the tag `tag` fails as `expected`, of `kind`, quoting each of `quoted`.
pub(crate) fn assert_read_fails(
    s: &Session,
    tag: &str,
    data: &str,
    kind: DataErrorKind,
    expected: &DataError,
    quoted: &[&str],
) {
    let at = VersionRef::Tag(tag.to_owned());
    let read = s.data_rows_at(&at, data, 2, 0..10, 100).unwrap_or_else(|| panic!("no data {data}"));
    let Err(err) = read.and_then(crate::tag_rows::TagRead::run) else { panic!("{data} read at {tag}") };
    let op = std::error::Error::source(&err).and_then(|e| e.downcast_ref::<oku_slides_core::OpError>());
    assert_that!(op.map(oku_slides_core::OpError::kind)).is_equal_to(Some(oku_slides_core::OpErrorKind::Data(kind)));
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(expected.localize(&fr));
    for name in quoted {
        assert_that!(err.localize(&fr)).contains(format!("« {name} »").as_str());
    }
}

#[test]
fn data_read_at_tag_computes_unread_query() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0), add_query("q2", "firsts", "SELECT a FROM top")]);
    s.settle_queries();

    // No query reads at `T1`: `top` is computed for the read, over the tagged `ventes`.
    let at = VersionRef::Tag("T1".to_owned());
    let read = s.data_rows_at(&at, "q", 2, 0..10, 100).unwrap_or_else(|| panic!("no data q"));
    let (_, dataset) = read.and_then(crate::tag_rows::TagRead::run).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(cells(&dataset)).is_equal_to(vec![vec![DataCell::Text("x".into()), DataCell::Number(1.0)]]);
    assert_that!(rows(&s, "q")).is_equal_to(2);
    assert_that!(s.derived.at_tags.len()).is_equal_to(0);

    // `firsts` did not exist at `T1`.
    let expected = DataError::query_missing_at_tag("firsts", "T1");
    assert_that!(expected.message().id()).is_equal_to("data-query-missing-at-tag");
    assert_read_fails(&s, "T1", "q2", DataErrorKind::QueryMissingAtTag, &expected, &["firsts", "T1"]);
}

#[test]
fn data_read_at_tag_computes_query_chain() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    s.settle_queries();

    // `firsts` reads `top`: both computed for the read, as tagged.
    let at = VersionRef::Tag("T1".to_owned());
    let read = s.data_rows_at(&at, "q2", 2, 0..10, 100).unwrap_or_else(|| panic!("no data q2"));
    let (_, dataset) = read.and_then(crate::tag_rows::TagRead::run).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(cells(&dataset)).is_equal_to(vec![vec![DataCell::Text("x".into())]]);
    assert_that!(rows(&s, "q2")).is_equal_to(2);
}

#[test]
fn data_read_at_tag_reports_failure_reason() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T0")]);
    apply(&mut s, vec![add_query("q3", "old", "SELECT a, b FROM ventes AT (VERSION => 'T0')")]);
    apply(&mut s, vec![tag("T")]);
    s.settle_queries();

    let expected = DataError::query_nested_version("old");
    assert_that!(expected.message().id()).is_equal_to("data-query-nested-version");
    assert_read_fails(&s, "T", "q3", DataErrorKind::QueryNestedVersion, &expected, &["old"]);
}

#[test]
fn unreadable_tag_is_in_error() {
    let (mut s, _dir) = with_query(TOP);
    // A frontier only another copy holds: an edit there, never merged here.
    let mut theirs = copy(&s, &s.doc.sources);
    tag_bundle(&mut theirs, "Y");
    let mut deck = s.deck().clone();
    let frontier = theirs.replica().tag_frontier();
    let date = time::OffsetDateTime::now_utc();
    let unread = Tag { name: "X".to_owned(), date, frontier, bases: std::collections::BTreeSet::new() };
    deck.tags.insert(TagId::try_from("t-x".to_owned()).unwrap_or_else(|e| panic!("{e:?}")), unread);
    s.doc.sources.apply(deck, "tag", None).unwrap_or_else(|e| panic!("tag: {e:?}"));
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM ventes AT (VERSION => 'X')")]);
    s.settle_queries();

    assert_error_fr(failed(&s, "q2"), DataErrorKind::QueryTagUnreadable, "data-query-tag-unreadable", &["X"]);
}

#[test]
fn previous_with_no_tag_before_is_in_error_when_computed() {
    let (mut s, _dir) = with_query(TOP);
    // Written as a merge would, no op checking it: `PREVIOUS` read before any tag.
    let mut deck = s.deck().clone();
    let sql = "SELECT a FROM ventes AT (VERSION => PREVIOUS)".to_owned();
    let data = Data { name: "delta".to_owned(), label: None, inline: false, source: Source::Query { sql } };
    deck.data.insert(id("q2"), Arc::new(data));
    s.doc.sources.apply(deck, "edit", None).unwrap_or_else(|e| panic!("edit: {e:?}"));
    // Nothing changed since `T1`, and no tag before it.
    apply(&mut s, vec![tag("T1")]);
    s.settle_queries();

    assert_error_fr(failed(&s, "q2"), DataErrorKind::QueryNoPrevious, "data-query-no-previous", &[]);
}

#[test]
fn tag_decks_replay_once_each_with_many_tags_read() {
    let (mut s, _dir) = with_query(TOP);
    for i in 1..=5 {
        apply(&mut s, vec![set_b(1, f64::from(i))]);
        apply(&mut s, vec![tag(&format!("T{i}"))]);
    }
    let read = |i: i32| {
        add_query(&format!("p{i}"), &format!("past{i}"), &format!("SELECT a FROM ventes AT (VERSION => 'T{i}')"))
    };
    apply(&mut s, (1..=5).map(read).collect());
    s.settle_queries();
    for _ in 0..3 {
        assert_that!(s.query_statuses().len()).is_equal_to(6);
        assert_that!(s.query_results(s.deck()).len()).is_equal_to(6);
    }

    // Five frontiers read, each replayed once.
    assert_that!(s.derived.replays()).is_equal_to(5);
}

#[test]
fn tags_listed_orders_causally_and_flags_previous() {
    let (mut s, _dir) = tagged_twice();
    let names =
        |s: &Session| s.tags_listed().into_iter().map(|t| (t.tag.name, t.readable, t.previous)).collect::<Vec<_>>();
    // Nothing changed since `T2`: `PREVIOUS` is `T1`, the earlier tag, listed first.
    assert_that!(names(&s)).is_equal_to(vec![("T1".to_owned(), true, true), ("T2".to_owned(), true, false)]);

    apply(&mut s, vec![set_b(2, 5.0)]);
    assert_that!(names(&s)).is_equal_to(vec![("T1".to_owned(), true, false), ("T2".to_owned(), true, true)]);
}

#[test]
fn tags_listed_flags_an_unreadable_tag() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    // A frontier only another copy holds: an edit there, never merged here.
    let mut theirs = copy(&s, &s.doc.sources);
    tag_bundle(&mut theirs, "Y");
    let mut deck = s.deck().clone();
    let frontier = theirs.replica().tag_frontier();
    let unread = Tag {
        name: "X".to_owned(),
        date: time::OffsetDateTime::now_utc(),
        frontier,
        bases: std::collections::BTreeSet::default(),
    };
    deck.tags.insert(TagId::try_from("t-x".to_owned()).unwrap_or_else(|e| panic!("{e:?}")), unread);
    s.doc.sources.apply(deck, "tag", None).unwrap_or_else(|e| panic!("tag: {e:?}"));

    let listed = s.tags_listed();
    let readable = |name: &str| listed.iter().find(|t| t.tag.name == name).map(|t| t.readable);
    assert_that!(readable("X")).is_equal_to(Some(false));
    assert_that!(readable("T1")).is_equal_to(Some(true));
}

#[test]
fn tags_listed_orders_causally_before_by_date() {
    let (mut s, _dir) = tagged_twice();
    // `T1` dated after `T2` (a clock set back there): it still comes first, as `PREVIOUS` sees it.
    let mut deck = s.deck().clone();
    for tag in deck.tags.values_mut().filter(|t| t.name == "T1") {
        tag.date += time::Duration::days(1);
    }
    s.doc.sources.apply(deck, "tag", None).unwrap_or_else(|e| panic!("tag: {e:?}"));
    let listed = s.tags_listed();
    let names: Vec<&str> = listed.iter().map(|t| t.tag.name.as_str()).collect();
    assert_that!(names).is_equal_to(vec!["T1", "T2"]);
    assert_that!(listed.iter().map(|t| t.previous).collect::<Vec<_>>()).is_equal_to(vec![true, false]);
}

#[test]
fn previous_skips_a_tag_that_claims_its_author() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![add_query("q2", "delta", "SELECT a, b FROM ventes AT (VERSION => PREVIOUS) WHERE b > 0")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    // Reopened, as from its file: a fresh peer, whose first edit, the tag, claims its author.
    s.doc.sources = copy(&s, &s.doc.sources);
    s.doc.sources.set_author(Some("Julie".to_owned()));
    s.sync_bases();
    let peer = s.doc.sources.replica().peer_id();
    assert_that!(s.doc.sources.replica().author_of(peer)).is_none();
    apply(&mut s, vec![tag("T2")]);
    assert_that!(s.doc.sources.replica().author_of(peer)).is_equal_to(Some("Julie".to_owned()));
    s.settle_queries();

    // Nothing but the tag and its author changed since `T2`: `PREVIOUS` is `T1`.
    assert_that!(rows(&s, "q2")).is_equal_to(1);
    let listed: Vec<_> = s.tags_listed().into_iter().map(|t| (t.tag.name, t.previous)).collect();
    assert_that!(listed).is_equal_to(vec![("T1".to_owned(), true), ("T2".to_owned(), false)]);
}

/// `s`'s deck with `m` copied as `m2` under its name `ventes`, as a merge may leave two data.
fn duplicate_ventes(s: &mut Session) {
    let mut deck = s.deck().clone();
    let ventes = Arc::clone(&deck.data[&id("m")]);
    deck.data.insert(id("m2"), ventes);
    s.doc.sources.apply(deck, "dup", None).unwrap_or_else(|e| panic!("dup: {e:?}"));
    s.sync_bases();
}

#[test]
fn ambiguous_name_at_tag_waits_as_a_current_read() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![add_query("q2", "past", "SELECT a FROM ventes AT (VERSION => 'T1')")]);
    duplicate_ventes(&mut s);
    s.settle_queries();

    // `top` reads `ventes` now, `past` at `T1`: neither picks one of the two data.
    let statuses = s.query_statuses();
    assert_that!(matches!(statuses.get(&id("q")), Some(crate::QueryStatus::Pending))).is_true();
    assert_that!(matches!(statuses.get(&id("q2")), Some(crate::QueryStatus::Pending))).is_true();
}

/// The preview of `sql` is refused as `expected`, of `kind`, quoting `name` in French.
fn assert_preview_refused(s: &Session, sql: &str, kind: DataFaultKind, expected: &OpError, name: &str) {
    let err = s.query_preview(sql, 10, 0..10, 100).map(|_| ()).unwrap_err();
    let op = std::error::Error::source(&err).and_then(|e| e.downcast_ref::<OpError>());
    assert_that!(op.map(OpError::kind)).is_equal_to(Some(OpErrorKind::DataRefused(kind)));
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(expected.localize(&fr));
    assert_that!(err.localize(&fr)).contains(format!("« {name} »").as_str());
}

#[test]
fn preview_at_tag_of_an_ambiguous_name_is_refused() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    duplicate_ventes(&mut s);

    let sql = "SELECT a FROM ventes AT (VERSION => 'T1')";
    let expected = OpError::data_name_ambiguous("ventes");
    assert_preview_refused(&s, sql, DataFaultKind::NameAmbiguous, &expected, "ventes");
}

#[test]
fn preview_at_tag_of_an_unknown_name_is_refused() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);

    let sql = "SELECT a FROM absente AT (VERSION => 'T1')";
    let expected = OpError::data_unknown_input("absente");
    assert_preview_refused(&s, sql, DataFaultKind::UnknownInput, &expected, "absente");
}

/// `s`'s deck with the query of data `data` set to `sql`, unchecked, as a merge may leave it.
pub(crate) fn set_sql_unchecked(s: &mut Session, data: &str, sql: &str) {
    let mut deck = s.deck().clone();
    let mut edited = (*deck.data[&id(data)]).clone();
    edited.source = Source::Query { sql: sql.to_owned() };
    deck.data.insert(id(data), Arc::new(edited));
    s.doc.sources.apply(deck, "edit", None).unwrap_or_else(|e| panic!("edit: {e:?}"));
}

#[test]
fn data_read_at_tag_of_a_query_missing_its_input_there_names_that_input() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    set_sql_unchecked(&mut s, "q2", "SELECT a FROM absente");
    apply(&mut s, vec![tag("T1")]);

    // `firsts` reads `absente`, which no data had at `T1`.
    let expected = DataError::query_missing_at_tag("absente", "T1");
    assert_read_fails(&s, "T1", "q2", DataErrorKind::QueryMissingAtTag, &expected, &["absente", "T1"]);
}

#[test]
fn data_read_at_tag_of_a_query_on_a_cycle_there_is_refused_as_a_cycle() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    set_sql_unchecked(&mut s, "q", "SELECT a FROM firsts");
    apply(&mut s, vec![tag("T1")]);

    let at = VersionRef::Tag("T1".to_owned());
    let read = s.data_rows_at(&at, "q2", 2, 0..10, 100).unwrap_or_else(|| panic!("no data q2"));
    let Err(err) = read.and_then(crate::tag_rows::TagRead::run) else { panic!("q2 read at T1") };
    let op = std::error::Error::source(&err).and_then(|e| e.downcast_ref::<OpError>());
    assert_that!(op.map(OpError::kind)).is_equal_to(Some(OpErrorKind::DataRefused(DataFaultKind::Cycle)));
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(OpError::data_cycle("firsts").localize(&fr));
    assert_that!(err.localize(&fr)).contains("« firsts »");
}

#[test]
fn data_read_at_tag_of_a_query_the_engine_fails_is_a_run_error() {
    let (mut s, _dir) = with_query("SELECT zzz FROM ventes");
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    apply(&mut s, vec![tag("T1")]);

    // `top`, computed for the read as `firsts`'s input, fails in the engine: the read says why.
    let at = VersionRef::Tag("T1".to_owned());
    let read = s.data_rows_at(&at, "q2", 2, 0..10, 100).unwrap_or_else(|| panic!("no data q2"));
    let Err(err) = read.and_then(crate::tag_rows::TagRead::run) else { panic!("q2 read at T1") };
    let op = std::error::Error::source(&err).and_then(|e| e.downcast_ref::<OpError>());
    assert_that!(op.map(OpError::kind)).is_equal_to(Some(OpErrorKind::Data(DataErrorKind::QueryRun)));
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
    assert_that!(fr.is_empty()).is_false();
}

#[test]
fn data_read_at_tag_keeps_its_deck_across_an_edit() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    s.settle_queries();
    let at = VersionRef::Tag("T1".to_owned());
    let read = |s: &Session| {
        let read = s.data_rows_at(&at, "m", 2, 0..10, 100).unwrap_or_else(|| panic!("no data m"));
        read.and_then(crate::tag_rows::TagRead::run).unwrap_or_else(|e| panic!("{e}"));
    };

    // Reads at `T1` alternate with edits the plan follows: `T1` is replayed once.
    for i in 0..3 {
        read(&s);
        apply(&mut s, vec![set_b(1, f64::from(i))]);
        s.settle_queries();
    }
    assert_that!(s.derived.replays()).is_equal_to(1);
}

#[test]
fn plan_follows_a_tag_added_with_the_data_unchanged() {
    let (mut s, _dir) = with_query(TOP);
    // Ops refuse a read at a tag no tag has; a merge may leave one.
    set_sql_unchecked(&mut s, "q", "SELECT a FROM ventes AT (VERSION => 'T2')");
    let _ = s.query_statuses();
    let built = s.derived.plans_built();

    apply(&mut s, vec![tag("T2")]);
    s.settle_queries();
    // Every row of `ventes`, as tagged.
    assert_that!(rows(&s, "q")).is_equal_to(3);
    assert_that!(s.derived.plans_built()).is_greater_than(built);
}

#[test]
fn data_read_at_tags_in_turn_replays_each_change_of_tag() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![set_b(1, 5.0)]);
    apply(&mut s, vec![tag("T2")]);
    s.settle_queries();
    let read = |s: &Session, name: &str| {
        let at = VersionRef::Tag(name.to_owned());
        let read = s.data_rows_at(&at, "m", 2, 0..10, 100).unwrap_or_else(|| panic!("no data m"));
        read.and_then(crate::tag_rows::TagRead::run).unwrap_or_else(|e| panic!("{e}"));
    };

    // No query reads a tag: only the deck read last is kept.
    for name in ["T1", "T1", "T2", "T2", "T1"] {
        read(&s, name);
    }
    assert_that!(s.derived.replays()).is_equal_to(3);
}
