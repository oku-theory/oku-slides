//! Tags in the replica: round trip, frontier checks, bounded read, merges.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use loro::{Frontiers, ID, LoroValue};
use oku_slides_data::BaseId;
use oku_slides_data::limits::MAX_DATA;
use speculoos::prelude::*;
use time::macros::datetime;

use super::tags::has_frontier;
use super::{DeckReplica, TAGS};
use crate::tag::{MAX_TAG_FRONTIER_BYTES, MAX_TAGS, Tag, TagFrontier, TagId};
use crate::{Deck, Issue, WidgetRegistry};

fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e:?}"))
}

fn registry() -> Arc<WidgetRegistry> {
    crate::test_registry::shared()
}

fn roadmap() -> Deck {
    ok(Deck::from_json(include_str!("../../../../fixtures/roadmap.json")))
}

fn id(s: &str) -> TagId {
    ok(TagId::try_from(s.to_owned()))
}

fn tag(name: &str, frontier: TagFrontier) -> Tag {
    let base = BaseId::from_sha256(&[7; 32]);
    Tag { name: name.to_owned(), date: datetime!(2026-11-28 10:00 UTC), frontier, bases: BTreeSet::from([base]) }
}

fn reopen(r: &DeckReplica) -> DeckReplica {
    ok(DeckReplica::from_snapshot(&ok(r.snapshot()), 1 << 24, registry())).0
}

/// How many of `issues` have the key `key`.
fn of_key(issues: &[Issue], key: &str) -> usize {
    issues.iter().filter(|i| i.message.id() == key).count()
}

/// `r`'s deck with `tags` set, written to `r`.
fn set_tags(r: &mut DeckReplica, tags: BTreeMap<TagId, Tag>) {
    let deck = Deck { tags, ..r.deck().0 };
    ok(r.apply(&deck, "tag", None));
}

/// A raw atom `{name, date, frontier, bases}` with `frontier` as given.
fn atom(name: &str, frontier: Vec<u8>) -> LoroValue {
    LoroValue::from(std::collections::HashMap::from([
        ("name".to_owned(), LoroValue::from(name)),
        ("date".to_owned(), LoroValue::from("2026-11-28T10:00:00Z")),
        ("frontier".to_owned(), LoroValue::Binary(frontier.into())),
    ]))
}

#[test]
fn tags_round_trip_through_replica() {
    let mut r = ok(DeckReplica::new(&roadmap(), registry()));
    let tags = BTreeMap::from([(id("t1"), tag("Rapport", r.tag_frontier()))]);
    set_tags(&mut r, tags.clone());
    let (deck, issues) = reopen(&r).deck();
    assert_that!(issues).is_empty();
    assert_that!(deck.tags).is_equal_to(tags);
}

#[test]
fn tag_frontier_is_in_the_history_it_comes_from() {
    let r = ok(DeckReplica::new(&roadmap(), registry()));
    assert_that!(r.has_frontier(&r.tag_frontier())).is_true();
}

#[test]
fn read_tag_with_unknown_frontier_reports_unreadable() {
    let mut r = ok(DeckReplica::new(&roadmap(), registry()));
    let forged = ok(TagFrontier::new(Frontiers::from(ID::new(99, 7)).encode()).ok_or("too long"));
    assert_that!(r.has_frontier(&forged)).is_false();
    set_tags(&mut r, BTreeMap::from([(id("t1"), tag("Rapport", forged))]));
    let (deck, issues) = reopen(&r).deck();
    assert_that!(deck.tags.contains_key("t1")).is_true();
    assert_that!(of_key(&issues, "issue-tag-unreadable")).is_equal_to(1);
}

#[test]
fn read_tag_with_undecodable_frontier_reports_unreadable() {
    let r = ok(DeckReplica::new(&roadmap(), registry()));
    assert_that!(has_frontier(&r.doc, &ok(TagFrontier::new(vec![0xff; 9]).ok_or("too long")))).is_false();
}

#[test]
fn read_tag_with_empty_frontier_reports_unreadable() {
    let mut r = ok(DeckReplica::new(&roadmap(), registry()));
    let empty = ok(TagFrontier::new(Frontiers::default().encode()).ok_or("too long"));
    assert_that!(r.has_frontier(&empty)).is_false();
    set_tags(&mut r, BTreeMap::from([(id("t1"), tag("Rapport", empty))]));
    let (deck, issues) = reopen(&r).deck();
    assert_that!(deck.tags.contains_key("t1")).is_true();
    assert_that!(of_key(&issues, "issue-tag-unreadable")).is_equal_to(1);
}

#[test]
fn read_bounds_tags_at_max_tags() {
    let r = ok(DeckReplica::new(&roadmap(), registry()));
    let frontier = r.tag_frontier().as_bytes().to_vec();
    let map = r.doc.get_map(TAGS);
    for n in 0..=MAX_TAGS {
        ok(map.insert(&format!("t{n:04}"), atom(&format!("v{n}"), frontier.clone())));
    }
    r.doc.commit();
    let (deck, issues) = r.deck();
    assert_that!(deck.tags.len()).is_equal_to(MAX_TAGS);
    assert_that!(deck.tags.contains_key(format!("t{MAX_TAGS:04}").as_str())).is_false();
    assert_that!(issues.len()).is_equal_to(1);
    assert_that!(of_key(&issues, "issue-tags-dropped")).is_equal_to(1);
}

#[test]
fn read_drops_frontier_over_limit_with_issue() {
    let r = ok(DeckReplica::new(&roadmap(), registry()));
    ok(r.doc.get_map(TAGS).insert("t1", atom("Rapport", vec![0; MAX_TAG_FRONTIER_BYTES + 1])));
    r.doc.commit();
    let (deck, issues) = r.deck();
    assert_that!(deck.tags.is_empty()).is_true();
    assert_that!(of_key(&issues, "issue-tag-malformed")).is_equal_to(1);
}

#[test]
fn write_keeps_malformed_atoms_and_deletes_removed_tags() {
    let mut r = ok(DeckReplica::new(&roadmap(), registry()));
    ok(r.doc.get_map(TAGS).insert("bad", atom(" untrimmed", r.tag_frontier().as_bytes().to_vec())));
    r.doc.commit();
    let frontier = r.tag_frontier();
    set_tags(&mut r, BTreeMap::from([(id("t1"), tag("Rapport", frontier))]));
    set_tags(&mut r, BTreeMap::new());
    let (deck, issues) = r.deck();
    assert_that!(deck.tags.is_empty()).is_true();
    assert_that!(r.doc.get_map(TAGS).get("t1")).is_none();
    assert_that!(r.doc.get_map(TAGS).get("bad")).is_some();
    assert_that!(of_key(&issues, "issue-tag-malformed")).is_equal_to(1);
}

#[test]
fn unchanged_tags_write_nothing() {
    let mut r = ok(DeckReplica::new(&roadmap(), registry()));
    let frontier = r.tag_frontier();
    set_tags(&mut r, BTreeMap::from([(id("t1"), tag("Rapport", frontier))]));
    let before = r.doc.oplog_vv();
    let deck = r.deck().0;
    ok(r.apply(&deck, "again", None));
    assert_that!(r.doc.oplog_vv()).is_equal_to(before);
}

#[test]
fn merged_duplicate_names_report_once() {
    let snap = ok(ok(DeckReplica::new(&roadmap(), registry())).snapshot());
    let open = |peer: u64| {
        let r = ok(DeckReplica::from_snapshot(&snap, 1 << 24, registry())).0;
        ok(r.doc.set_peer_id(peer));
        r
    };
    let (mut a, mut b) = (open(1), open(2));
    let (fa, fb) = (a.tag_frontier(), b.tag_frontier());
    set_tags(&mut a, BTreeMap::from([(id("ta"), tag("Rapport", fa))]));
    set_tags(&mut b, BTreeMap::from([(id("tb"), tag("RAPPORT", fb))]));
    ok(a.merge(&b));
    let (deck, issues) = a.deck();
    assert_that!(deck.tags.len()).is_equal_to(2);
    assert_that!(of_key(&issues, "issue-tag-duplicate")).is_equal_to(1);
    assert_that!(of_key(&issues, "issue-tag-unreadable")).is_equal_to(0);
}

#[test]
fn tags_root_absent_reads_empty() {
    let r = ok(DeckReplica::new(&roadmap(), registry()));
    let (deck, issues) = reopen(&r).deck();
    assert_that!(issues).is_empty();
    assert_that!(deck.tags.is_empty()).is_true();
    assert_that!(r.doc.get_map(TAGS).is_empty()).is_true();
}

/// `atom` for the name `Rapport` with the field `field` replaced by `value`, or removed when `None`.
fn atom_with(frontier: Vec<u8>, field: &str, value: Option<LoroValue>) -> LoroValue {
    let LoroValue::Map(map) = atom("Rapport", frontier) else { panic!("an atom is a map") };
    let mut map = (*map).clone();
    match value {
        Some(v) => map.insert(field.to_owned(), v),
        None => map.remove(field),
    };
    LoroValue::from(map)
}

#[rstest::rstest]
#[case::missing_date("date", None)]
#[case::date_before_year_0_in_utc("date", Some(LoroValue::from("0000-01-01T00:30:00+01:00")))]
#[case::date_after_year_9999_in_utc("date", Some(LoroValue::from("9999-12-31T23:30:00-01:00")))]
#[case::text_frontier("frontier", Some(LoroValue::from("0a0b")))]
#[case::number_base("bases", Some(LoroValue::from(vec![LoroValue::I64(1)])))]
#[case::too_many_bases("bases", Some(LoroValue::from(
    (0..=MAX_DATA).map(|n| LoroValue::from(BaseId::from_sha256(&[u8::try_from(n % 256).unwrap_or(0); 32]).as_str())).collect::<Vec<_>>()
)))]
fn read_malformed_atom_is_dropped_with_issue(#[case] field: &str, #[case] value: Option<LoroValue>) {
    let r = ok(DeckReplica::new(&roadmap(), registry()));
    let frontier = r.tag_frontier().as_bytes().to_vec();
    ok(r.doc.get_map(TAGS).insert("t1", atom_with(frontier, field, value)));
    r.doc.commit();
    let (deck, issues) = r.deck();
    assert_that!(deck.tags.is_empty()).is_true();
    assert_that!(of_key(&issues, "issue-tag-malformed")).is_equal_to(1);
}

#[test]
fn read_malformed_first_atom_keeps_the_next_max_tags() {
    let r = ok(DeckReplica::new(&roadmap(), registry()));
    let frontier = r.tag_frontier().as_bytes().to_vec();
    let map = r.doc.get_map(TAGS);
    ok(map.insert("a-bad", atom(" untrimmed", frontier.clone())));
    for n in 0..MAX_TAGS {
        ok(map.insert(&format!("t{n:04}"), atom(&format!("v{n}"), frontier.clone())));
    }
    r.doc.commit();
    let (deck, issues) = r.deck();
    assert_that!(deck.tags.len()).is_equal_to(MAX_TAGS);
    assert_that!(of_key(&issues, "issue-tag-malformed")).is_equal_to(1);
    assert_that!(of_key(&issues, "issue-tags-dropped")).is_equal_to(0);
}
