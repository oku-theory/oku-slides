//! t-1801: a tag names the version before the op that makes it. `prepare_ops` stamps the
//! replica frontier it is given; read back from the replica, the tag holds that frontier, not
//! the one its own write produced.

use oku_slides_core::{ChartLabels, Deck, DeckReplica, Op, Origin, PrepareCtx, apply_all, fresh_ids, prepare_ops};
use speculoos::prelude::*;
use time::macros::datetime;

use crate::common;

#[test]
fn tag_frontier_is_the_replica_frontier_before_the_op() {
    let registry = common::shared();
    let mut replica =
        DeckReplica::new(&common::data_deck(), registry.clone()).unwrap_or_else(|e| panic!("replica: {e}"));
    let before = replica.tag_frontier();
    let mut next: Deck = replica.deck().0;
    let labels = ChartLabels::default();
    let mut ids = fresh_ids();
    let mut ctx = PrepareCtx {
        deck: &next,
        registry: &registry,
        labels: &labels,
        ids: &mut *ids,
        origin: Origin::External,
        frontier: Some(&before),
        now: datetime!(2026-11-28 10:00 UTC),
    };
    let ops = prepare_ops(vec![Op::TagVersion { name: "Q1".into(), stamp: None }], &mut ctx)
        .unwrap_or_else(|e| panic!("prepare: {e}"))
        .ops;
    apply_all(&mut next, ops, &registry).unwrap_or_else(|e| panic!("apply: {e}"));
    replica.apply(&next, "Tag", None).unwrap_or_else(|e| panic!("write: {e}"));

    let tags = replica.deck().0.tags;
    let tag = tags.values().next().unwrap_or_else(|| panic!("no tag read back"));
    assert_that!(tags.len()).is_equal_to(1);
    assert_that!(tag.frontier).is_equal_to(&before);
    assert_that!(replica.tag_frontier()).is_not_equal_to(&before);
    assert_that!(replica.has_frontier(&tag.frontier)).is_true();
}
