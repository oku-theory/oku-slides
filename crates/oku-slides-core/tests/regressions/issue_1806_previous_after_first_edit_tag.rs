//! t-1806: a peer's first edit claims its author in the same commit. When that edit is
//! `tag_version`, the `peers` root it writes is author metadata, not deck content: `PREVIOUS`
//! must still skip the new tag, nothing having changed since it, and read the earlier one.

use oku_slides_core::{
    ChartLabels, Deck, Op, Origin, ParamValue, PrepareCtx, SourceBundle, SourceLimits, apply_all, fresh_ids,
    prepare_ops,
};
use speculoos::prelude::*;
use time::macros::datetime;

use crate::common;

const MIB: usize = 1024 * 1024;

/// Tags the bundle's deck `name`, stamped with the replica frontier before the op.
fn tag(bundle: &mut SourceBundle, name: &str) {
    let registry = common::shared();
    let frontier = bundle.replica().tag_frontier();
    let mut next: Deck = bundle.deck().clone();
    let labels = ChartLabels::default();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck: &next,
        registry: &registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::External,
        frontier: Some(&frontier),
        now: datetime!(2026-11-28 10:00 UTC),
    };
    let ops = prepare_ops(vec![Op::TagVersion { name: name.into(), stamp: None }], &mut ctx)
        .unwrap_or_else(|e| panic!("prepare: {e}"))
        .ops;
    apply_all(&mut next, ops, &registry).unwrap_or_else(|e| panic!("apply: {e}"));
    bundle.apply(next, "Tag", None).unwrap_or_else(|e| panic!("write: {e}"));
}

#[test]
fn previous_skips_a_tag_made_by_a_fresh_peers_first_edit() {
    let mut first = SourceBundle::new(common::data_deck(), common::shared()).unwrap_or_else(|e| panic!("{e}"));
    first.set_author(Some("Julie".into()));
    tag(&mut first, "Q1");
    let mut edited = first.deck().clone();
    edited.slides[0].params.set("title", ParamValue::Text("Edited".into()));
    first.apply(edited, "Edit", None).unwrap_or_else(|e| panic!("edit: {e}"));
    let zip = first.to_zip().unwrap_or_else(|e| panic!("zip: {e}"));

    // Reopened: a fresh peer, which has not claimed its author yet.
    let limits = SourceLimits { replica_bytes: 32 * MIB, total_bytes: 256 * MIB, compact_after_secs: 0 };
    let (mut reopened, _) =
        SourceBundle::from_zip(&zip, limits, common::shared()).unwrap_or_else(|e| panic!("reopen: {e}"));
    reopened.set_author(Some("Julie".into()));
    let peer = reopened.replica().peer_id();
    assert_that!(reopened.replica().author_of(peer)).is_none();
    tag(&mut reopened, "Q2");
    assert_that!(reopened.replica().author_of(peer)).is_equal_to(Some("Julie".to_owned()));

    let deck = reopened.deck();
    let q1 = deck.tag_named("Q1").unwrap_or_else(|e| panic!("Q1: {e:?}"));
    let q2 = deck.tag_named("Q2").unwrap_or_else(|e| panic!("Q2: {e:?}"));
    assert_that!(reopened.replica().changed_outside_tags_since(&deck.tags[q2].frontier)).is_false();
    assert_that!(reopened.replica().previous_tag(deck)).is_equal_to(Some(q1));
}
