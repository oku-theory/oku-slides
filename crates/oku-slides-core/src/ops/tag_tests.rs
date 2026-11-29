//! The tag ops, the query checks on tags, and the tag lookups of the deck.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use oku_slides_chart::ChartLabels;
use oku_slides_data::{BaseId, BaseRef, DataId, NewTable};
use oku_slides_i18n::{FluentValue, Localize, Localizer};
use serde_json::json;
use speculoos::prelude::*;
use time::OffsetDateTime;
use time::macros::datetime;

use super::TagStamp;
use crate::error::{DataFaultKind, OpErrorKind, TagFaultKind, TransactionError};
use crate::model::Deck;
use crate::ops::{Op, apply_all};
use crate::prepare::{Origin, PrepareCtx, prepare_ops};
use crate::query_order::QueryFault;
use crate::tag::{MAX_TAGS, Tag, TagFrontier, TagId, TagLookup};
use crate::test_registry::registry;
use crate::{DeckReplica, OpError};

const NOW: OffsetDateTime = datetime!(2026-11-28 10:00 UTC);

fn did(id: &str) -> DataId {
    DataId::try_from(id.to_owned()).unwrap()
}

fn tid(id: &str) -> TagId {
    TagId::try_from(id.to_owned()).unwrap()
}

fn frontier(byte: u8) -> TagFrontier {
    TagFrontier::new(vec![byte; 8]).unwrap()
}

fn base(byte: u8) -> BaseId {
    BaseId::from_sha256(&[byte; 32])
}

fn tag(name: &str, date: OffsetDateTime, frontier: TagFrontier) -> Tag {
    Tag { name: name.to_owned(), date, frontier, bases: BTreeSet::new() }
}

fn sales() -> NewTable {
    serde_json::from_value(json!({
        "generation": "g1",
        "columns": [{ "id": "c1", "name": "Month" }, { "id": "c2", "name": "sales" }],
        "rows": [{ "id": "r1", "cells": ["Jan", 10] }]
    }))
    .unwrap()
}

fn add_query(id: &str, name: &str, sql: &str) -> Op {
    Op::AddData { id: Some(did(id)), name: name.to_owned(), label: None, table: None, sql: Some(sql.to_owned()) }
}

fn set_query(data: &str, sql: &str) -> Op {
    Op::SetQuery { data: did(data), sql: sql.to_owned() }
}

/// A deck with the data `d1` (sales) and the tag `t1` (Q1).
fn deck() -> Deck {
    let mut deck = Deck::from_json(r#"{"slides":[{"id":"s","kind":"essentiel/content"}]}"#).unwrap();
    let add = Op::AddData { id: Some(did("d1")), name: "sales".into(), label: None, table: Some(sales()), sql: None };
    apply_all(&mut deck, vec![add], &registry()).unwrap();
    deck.tags.insert(tid("t1"), tag("Q1", NOW, frontier(1)));
    deck
}

fn stamp(id: &str) -> TagStamp {
    TagStamp { id: tid(id), date: NOW, frontier: frontier(9), bases: BTreeSet::new() }
}

fn tag_version(name: &str, stamp: Option<TagStamp>) -> Op {
    Op::TagVersion { name: name.to_owned(), stamp }
}

fn prepare(deck: &Deck, ops: Vec<Op>, frontier: Option<&TagFrontier>, origin: Origin) -> Result<Vec<Op>, OpError> {
    let registry = registry();
    let labels = ChartLabels::default();
    let mut ids = |taken: &dyn Fn(&str) -> bool| (1..=99).map(|n| format!("t{n}")).find(|id| !taken(id)).unwrap();
    let mut ctx = PrepareCtx { deck, registry: &registry, labels: &labels, ids: &mut ids, origin, frontier, now: NOW };
    prepare_ops(ops, &mut ctx).map(|p| p.ops)
}

fn refused(deck: &mut Deck, ops: Vec<Op>) -> TransactionError {
    let before = deck.clone();
    let err = apply_all(deck, ops, &registry()).unwrap_err();
    assert_that!(*deck).is_equal_to(before);
    err
}

fn fr() -> Localizer {
    Localizer::new(Some("fr"))
}

fn q(s: &str) -> FluentValue<'static> {
    FluentValue::from(s.to_owned())
}

#[test]
fn tag_version_records_frontier_given_by_prepare() {
    let mut deck = deck();
    let pinned = BaseRef { id: base(7), bytes: 10, rows: 1, columns: Vec::new() };
    let entry = deck.data.get_mut(&did("d1")).unwrap();
    Arc::make_mut(entry).table_mut().unwrap().base = Some(pinned);
    let current = frontier(4);
    let ops = prepare(&deck, vec![tag_version("  Draft  ", None)], Some(&current), Origin::External).unwrap();
    apply_all(&mut deck, ops, &registry()).unwrap();
    let made = &deck.tags[&tid("t2")];
    assert_that!(made.name.as_str()).is_equal_to("Draft");
    assert_that!(made.frontier).is_equal_to(&current);
    assert_that!(made.date).is_equal_to(NOW);
    assert_that!(made.bases).is_equal_to(BTreeSet::from([base(7)]));
}

#[test]
fn tag_version_without_stamp_is_refused_unstamped() {
    let mut deck = deck();
    let err = refused(&mut deck, vec![tag_version("Draft", None)]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::Unstamped));
    assert_that!(err.op_error().localize(&fr())).is_equal_to(fr().tr("op-tag-unstamped"));
}

#[test]
fn tag_version_with_external_stamp_refused() {
    let op: Op = serde_json::from_value(json!({
        "op": "tag_version",
        "name": "Draft",
        "stamp": { "id": "t9", "date": "2026-11-28T10:00:00Z", "frontier": "0909", "bases": [] }
    }))
    .unwrap();
    let err = prepare(&deck(), vec![op], Some(&frontier(4)), Origin::External).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::StampExternal));
    assert_that!(err.localize(&fr())).is_equal_to(fr().tr("op-tag-stamp-external"));
}

#[test]
fn tag_version_with_other_op_refused() {
    let mut deck = deck();
    let other = Op::SetVar { key: "k".into(), value: json!("v") };
    let err = refused(&mut deck, vec![tag_version("Draft", Some(stamp("t2"))), other]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::NotAlone));
    assert_that!(err.op_error().localize(&fr())).is_equal_to(fr().tr("op-tag-not-alone"));
}

#[test]
fn tag_version_duplicate_name_ignoring_case_refused() {
    let mut deck = deck();
    let err = refused(&mut deck, vec![tag_version(" q1 ", Some(stamp("t2")))]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::Duplicate));
    assert_that!(err.op_error().localize(&fr())).is_equal_to(fr().tr_with("op-tag-duplicate", &[("name", q("q1"))]));
}

#[test]
fn tag_version_past_max_tags_refused() {
    let mut deck = deck();
    for n in deck.tags.len()..MAX_TAGS {
        deck.tags.insert(tid(&format!("x{n}")), tag(&format!("T{n}"), NOW, frontier(1)));
    }
    let err = refused(&mut deck, vec![tag_version("Draft", Some(stamp("t2")))]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::TooMany));
    assert_that!(err.op_error().localize(&fr()))
        .is_equal_to(fr().tr_with("op-tag-too-many", &[("max", MAX_TAGS.into())]));
}

#[test]
fn tag_version_with_frontier_too_large_refused() {
    let mut deck = deck();
    let big = TagStamp { frontier: TagFrontier::from_trusted(vec![0; 4097]), ..stamp("t2") };
    let err = refused(&mut deck, vec![tag_version("Draft", Some(big))]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::TooLarge));
    assert_that!(err.op_error().localize(&fr())).is_equal_to(fr().tr("op-tag-too-large"));
}

#[test]
fn remove_tag_used_by_query_refused_listing_data() {
    let mut deck = deck();
    let reads = add_query("d3", "top", "SELECT * FROM sales AT (VERSION => 'q1')");
    apply_all(&mut deck, vec![reads], &registry()).unwrap();
    let err = refused(&mut deck, vec![Op::RemoveTag { tag: tid("t1") }]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::InUse));
    let args = [("tag", q("Q1")), ("data", q("top")), ("more", 0.into())];
    assert_that!(err.op_error().localize(&fr())).is_equal_to(fr().tr_with("op-tag-in-use", &args));
}

#[test]
fn remove_tag_used_through_previous_refused() {
    let mut deck = deck();
    let reads = add_query("d3", "delta", "SELECT * FROM sales AT (VERSION => PREVIOUS)");
    apply_all(&mut deck, vec![reads], &registry()).unwrap();
    let err = refused(&mut deck, vec![Op::RemoveTag { tag: tid("t1") }]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::InUse));
    assert_that!(err.op_error().subject()).is_equal_to(Some("Q1"));
}

#[test]
fn remove_tag_unread_applies() {
    let mut deck = deck();
    apply_all(&mut deck, vec![Op::RemoveTag { tag: tid("t1") }], &registry()).unwrap();
    assert_that!(deck.tags.is_empty()).is_true();
}

#[test]
fn remove_tag_missing_refused() {
    let mut deck = deck();
    let err = refused(&mut deck, vec![Op::RemoveTag { tag: tid("t9") }]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::Missing));
    assert_that!(err.op_error().localize(&fr())).is_equal_to(fr().tr_with("op-tag-missing", &[("tag", q("t9"))]));
}

#[test]
fn undo_remove_tag_restores_it() {
    let mut replica =
        DeckReplica::new(&Deck { tags: BTreeMap::new(), ..deck() }, crate::test_registry::shared()).unwrap();
    let mut next = replica.deck().0;
    let ops = prepare(&next, vec![tag_version("Q1", None)], Some(&replica.tag_frontier()), Origin::External).unwrap();
    apply_all(&mut next, ops, &registry()).unwrap();
    replica.apply(&next, "Tag", None).unwrap();
    let tagged = replica.deck().0.tags;
    assert_that!(tagged.len()).is_equal_to(1);
    let id = tagged.keys().next().unwrap().clone();
    apply_all(&mut next, vec![Op::RemoveTag { tag: id }], &registry()).unwrap();
    replica.apply(&next, "Remove tag", None).unwrap();
    assert_that!(replica.deck().0.tags.is_empty()).is_true();
    assert_that!(replica.undo().unwrap()).is_true();
    assert_that!(replica.deck().0.tags).is_equal_to(tagged);
}

#[test]
fn undo_tag_version_removes_it_redo_restores_it() {
    let mut replica =
        DeckReplica::new(&Deck { tags: BTreeMap::new(), ..deck() }, crate::test_registry::shared()).unwrap();
    let mut next = replica.deck().0;
    let ops = prepare(&next, vec![tag_version("Q1", None)], Some(&replica.tag_frontier()), Origin::External).unwrap();
    apply_all(&mut next, ops, &registry()).unwrap();
    replica.apply(&next, "Tag", None).unwrap();
    let tagged = replica.deck().0.tags;
    assert_that!(tagged.len()).is_equal_to(1);
    assert_that!(replica.undo().unwrap()).is_true();
    assert_that!(replica.deck().0.tags.is_empty()).is_true();
    assert_that!(replica.redo().unwrap()).is_true();
    // Same id, name, date, frontier and bases.
    assert_that!(replica.deck().0.tags).is_equal_to(tagged);
}

#[test]
fn tag_version_with_stamp_from_host_refused() {
    let err =
        prepare(&deck(), vec![tag_version("Draft", Some(stamp("t9")))], Some(&frontier(4)), Origin::Host).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::TagRefused(TagFaultKind::StampExternal));
    assert_that!(err.localize(&fr())).is_equal_to(fr().tr("op-tag-stamp-external"));
}

#[test]
fn set_query_unknown_tag_refused() {
    let mut deck = deck();
    apply_all(&mut deck, vec![add_query("d3", "top", "SELECT * FROM sales")], &registry()).unwrap();
    let err = refused(&mut deck, vec![set_query("d3", "SELECT * FROM sales AT (VERSION => 'Q2')")]);
    let kind = OpErrorKind::DataRefused(DataFaultKind::QueryUnknownTag);
    assert_that!(err.op_error().kind()).is_equal_to(kind);
    assert_that!(err.op_error().localize(&fr()))
        .is_equal_to(fr().tr_with("op-data-query-unknown-tag", &[("tag", q("Q2"))]));
}

#[test]
fn set_query_ambiguous_tag_refused() {
    let mut deck = deck();
    deck.tags.insert(tid("t2"), tag("q1", NOW, frontier(2)));
    let err = refused(&mut deck, vec![add_query("d3", "top", "SELECT * FROM sales AT (VERSION => 'Q1')")]);
    let kind = OpErrorKind::DataRefused(DataFaultKind::QueryAmbiguousTag);
    assert_that!(err.op_error().kind()).is_equal_to(kind);
    assert_that!(err.op_error().localize(&fr()))
        .is_equal_to(fr().tr_with("op-data-query-ambiguous-tag", &[("tag", q("Q1"))]));
}

#[test]
fn set_query_previous_without_tags_refused() {
    let mut deck = Deck { tags: BTreeMap::new(), ..deck() };
    let err = refused(&mut deck, vec![add_query("d3", "delta", "SELECT * FROM sales AT (VERSION => PREVIOUS)")]);
    let kind = OpErrorKind::DataRefused(DataFaultKind::QueryNoPrevious);
    assert_that!(err.op_error().kind()).is_equal_to(kind);
    assert_that!(err.op_error().localize(&fr())).is_equal_to(fr().tr("op-data-query-no-previous"));
}

#[test]
fn set_query_versioned_read_of_unknown_data_refused() {
    let mut deck = deck();
    let err = refused(&mut deck, vec![add_query("d3", "top", "SELECT * FROM gone AT (VERSION => 'Q1')")]);
    assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::UnknownInput));
}

#[test]
fn query_order_has_no_edge_for_versioned_read() {
    let mut deck = deck();
    let own_past = add_query("d3", "top", "SELECT * FROM sales UNION ALL SELECT * FROM top AT (VERSION => 'Q1')");
    apply_all(&mut deck, vec![own_past], &registry()).unwrap();
    let order = deck.query_order();
    assert_that!(order.broken.is_empty()).is_true();
    assert_that!(order.order).is_equal_to(vec![did("d3")]);
}

#[test]
fn query_order_reports_tag_faults_a_merge_leaves() {
    let mut deck = deck();
    let reads = [
        add_query("d3", "top", "SELECT * FROM sales AT (VERSION => 'Q1')"),
        add_query("d4", "delta", "SELECT * FROM sales AT (VERSION => PREVIOUS)"),
    ];
    apply_all(&mut deck, reads.into(), &registry()).unwrap();
    deck.tags.insert(tid("t2"), tag("q1", NOW, frontier(2)));
    assert_that!(deck.query_order().broken.get(&did("d3"))).is_equal_to(Some(&QueryFault::AmbiguousTag("Q1".into())));
    deck.tags.clear();
    let broken = deck.query_order().broken;
    assert_that!(broken.get(&did("d3"))).is_equal_to(Some(&QueryFault::UnknownTag("Q1".into())));
    assert_that!(broken.get(&did("d4"))).is_equal_to(Some(&QueryFault::NoPrevious));
    let message = QueryFault::NoPrevious.message("delta");
    assert_that!(message.id()).is_equal_to("issue-data-query-no-previous");
}

#[test]
fn tag_named_ignores_case_and_reports_ambiguity() {
    let mut deck = deck();
    assert_that!(deck.tag_named("q1")).is_equal_to(Ok(&tid("t1")));
    assert_that!(deck.tag_named("Q2")).is_equal_to(Err(TagLookup::Unknown));
    deck.tags.insert(tid("t2"), tag("q1", NOW, frontier(2)));
    assert_that!(deck.tag_named("Q1")).is_equal_to(Err(TagLookup::Ambiguous));
}

/// Tags `a` < `b`, and `c` and `d` concurrent with `b`: the order is given by frontier byte.
fn ordered_deck() -> Deck {
    let mut deck = deck();
    deck.tags.clear();
    deck.tags.insert(tid("a"), tag("A", datetime!(2026-11-28 12:00 UTC), frontier(1)));
    deck.tags.insert(tid("b"), tag("B", datetime!(2026-11-28 09:00 UTC), frontier(2)));
    deck.tags.insert(tid("c"), tag("C", datetime!(2026-11-28 10:00 UTC), frontier(3)));
    deck.tags.insert(tid("d"), tag("D", datetime!(2026-11-28 10:00 UTC), frontier(4)));
    deck
}

/// `a` (byte 1) is strictly before every other tag; the others are concurrent.
fn before(x: &TagFrontier, y: &TagFrontier) -> bool {
    x.as_bytes()[0] == 1 && y.as_bytes()[0] != 1
}

#[test]
fn previous_tag_picks_causally_latest_then_date_then_id() {
    let deck = ordered_deck();
    // `a` has the latest date but `b`, `c` and `d` include it; `c` and `d` tie on date, `d` has
    // the greater id.
    assert_that!(deck.previous_tag(before, |_| true)).is_equal_to(Some(&tid("d")));
    let without_d = Deck { tags: deck.tags.into_iter().filter(|(id, _)| id.as_str() != "d").collect(), ..deck };
    assert_that!(without_d.previous_tag(before, |_| true)).is_equal_to(Some(&tid("c")));
}

#[test]
fn previous_tag_skips_latest_when_nothing_changed_since() {
    let deck = ordered_deck();
    let changed_since = |f: &TagFrontier| f.as_bytes()[0] != 4;
    assert_that!(deck.previous_tag(before, changed_since)).is_equal_to(Some(&tid("c")));
    let only = Deck { tags: deck.tags.into_iter().filter(|(id, _)| id.as_str() == "d").collect(), ..deck };
    assert_that!(only.previous_tag(before, changed_since)).is_none();
    assert_that!(Deck { tags: BTreeMap::new(), ..only }.previous_tag(before, |_| true)).is_none();
}

#[test]
fn previous_tag_on_a_linear_history_compares_linearly() {
    let mut deck = deck();
    deck.tags.clear();
    let n: u8 = 60;
    for i in 1..=n {
        deck.tags.insert(tid(&format!("t{i:02}")), tag(&format!("T{i}"), NOW, frontier(i)));
    }
    let compared = std::cell::Cell::new(0_usize);
    let before = |x: &TagFrontier, y: &TagFrontier| {
        compared.set(compared.get() + 1);
        x.as_bytes()[0] < y.as_bytes()[0]
    };

    // Nothing changed since the latest: both it and the one before are looked for.
    assert_that!(deck.previous_tag(before, |_| false)).is_equal_to(Some(&tid(&format!("t{:02}", n - 1))));
    assert_that!(compared.get()).is_less_than_or_equal_to(4 * usize::from(n));
}

/// Frontier bytes of a history forked at 1 into 2 and 3, merged at 4, and 5 concurrent with all
/// but 1: `x` strictly before `y`, transitively.
fn forked_before(x: &TagFrontier, y: &TagFrontier) -> bool {
    matches!((x.as_bytes()[0], y.as_bytes()[0]), (1, 2..=5) | (2 | 3, 4))
}

/// `previous_tag` by its definition: the tags no tag includes, then date, then id.
fn previous_by_definition(deck: &Deck, changed_since: impl Fn(&TagFrontier) -> bool) -> Option<TagId> {
    let latest = |tags: &[(&TagId, &Tag)]| {
        tags.iter()
            .filter(|(_, t)| !tags.iter().any(|(_, o)| forked_before(&t.frontier, &o.frontier)))
            .max_by_key(|(id, t)| (t.date, *id))
            .map(|(id, t)| ((*id).clone(), (*t).clone()))
    };
    let all: Vec<_> = deck.tags.iter().collect();
    let (t0, tag) = latest(&all)?;
    if changed_since(&tag.frontier) {
        return Some(t0);
    }
    let rest: Vec<_> = all.into_iter().filter(|(id, _)| **id != t0).collect();
    latest(&rest).map(|(id, _)| id)
}

/// Every order of `items`.
fn permutations(items: &[u8]) -> Vec<Vec<u8>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    (0..items.len())
        .flat_map(|i| {
            let mut rest = items.to_vec();
            let first = rest.remove(i);
            permutations(&rest).into_iter().map(move |mut p| {
                p.insert(0, first);
                p
            })
        })
        .collect()
}

#[test]
fn previous_tag_on_a_forked_history_does_not_depend_on_tag_order() {
    // Two tags share the merge's frontier and date: the id breaks their tie.
    let tags = [
        (1, datetime!(2026-11-28 12:00 UTC)),
        (2, datetime!(2026-11-28 11:00 UTC)),
        (3, datetime!(2026-11-28 11:30 UTC)),
        (4, datetime!(2026-11-28 10:00 UTC)),
        (4, datetime!(2026-11-28 10:00 UTC)),
        (5, datetime!(2026-11-28 09:00 UTC)),
    ];
    // The ids, hence the order tags are seen in, run over every permutation.
    for ids in permutations(&[0, 1, 2, 3, 4, 5]) {
        let mut deck = deck();
        deck.tags.clear();
        for (&(byte, date), id) in tags.iter().zip(&ids) {
            deck.tags.insert(tid(&format!("t{id}")), tag(&format!("T{id}"), date, frontier(byte)));
        }
        for changed in [true, false] {
            let expected = previous_by_definition(&deck, |_| changed);
            assert_that!(deck.previous_tag(forked_before, |_| changed).cloned()).is_equal_to(expected);
        }
    }
}
