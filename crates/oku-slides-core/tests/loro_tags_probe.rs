//! Loro 1.17.1 characterization probe for t-1798 (data entities phase 3, Task 1): tags of the
//! deck's state in a root `tags`, next to `deck`. These tests pin the library behavior the
//! replica and the session rely on, not the product behavior.
//!
//! - (1) "Only `tags` changed since a frontier" is decided by walking the op spans after it
//!   (`try_find_id_spans_between` + `try_get_changed_containers_in`), never by `LoroDoc::diff`,
//!   which checks the live document out to both versions (t-809 forbids `checkout`).
//! - (2) A tag's frontier is included in another's when its version vector is below.
//! - (3) Replaying `updates_till` a tag's frontier reads the deck as it was, before and after a
//!   later data compaction (a silent commit replacing a layer) and `compact_change_store`.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

use std::cmp::Ordering;
use std::time::{Duration, Instant};

use loro::{
    ContainerID, ContainerType, ExportMode, Frontiers, ID, LoroDoc, LoroMap, LoroValue, UndoManager, ValueOrContainer,
};
use speculoos::prelude::*;

const DECK: &str = "deck";
const TAGS: &str = "tags";
const SILENT: &str = "oku-silent";
const COMMITS: u32 = 10_000;

/// `unwrap` outside test functions, refused by clippy.
trait Must<T> {
    fn must(self) -> T;
}

impl<T, E: std::fmt::Display> Must<T> for Result<T, E> {
    fn must(self) -> T {
        self.unwrap_or_else(|e| panic!("loro: {e}"))
    }
}

/// A deterministic peer, set up like `replica::configure`.
fn peer(id: u64) -> LoroDoc {
    let doc = LoroDoc::new();
    doc.set_peer_id(id).must();
    doc.set_record_timestamp(false);
    doc.set_change_merge_interval(-1);
    doc
}

fn fork(a: &LoroDoc, id: u64) -> LoroDoc {
    let b = peer(id);
    b.import(&a.export(ExportMode::Snapshot).must()).must();
    b
}

fn sync(a: &LoroDoc, b: &LoroDoc) {
    a.import(&b.export(ExportMode::all_updates()).must()).must();
    b.import(&a.export(ExportMode::all_updates()).must()).must();
}

fn undo_of(doc: &LoroDoc) -> UndoManager {
    let mut m = UndoManager::new(doc);
    m.set_merge_interval(0);
    m.add_exclude_origin_prefix(SILENT);
    m
}

/// One deck edit, one commit.
fn edit(doc: &LoroDoc, key: &str, value: i64) {
    doc.get_map(DECK).insert(key, value).must();
    doc.commit();
}

/// The table `d1` of the deck, created with its first layer.
fn table(doc: &LoroDoc) -> LoroMap {
    let data = match doc.get_map(DECK).get("data") {
        Some(ValueOrContainer::Container(loro::Container::Map(m))) => m,
        _ => doc.get_map(DECK).insert_container("data", LoroMap::new()).must(),
    };
    match data.get("d1") {
        Some(ValueOrContainer::Container(loro::Container::Map(m))) => m,
        _ => data.insert_container("d1", LoroMap::new()).must(),
    }
}

fn layer(doc: &LoroDoc) -> LoroMap {
    match table(doc).get("layer") {
        Some(ValueOrContainer::Container(loro::Container::Map(m))) => m,
        other => panic!("no layer: {other:?}"),
    }
}

/// A new layer of `d1`, epoch `epoch` over `base`, empty cells, in a silent commit.
fn compact_layer(doc: &LoroDoc, epoch: i64, base: &str) {
    let l = table(doc).insert_container("layer", LoroMap::new()).must();
    l.insert("epoch", epoch).must();
    l.insert("base", base).must();
    l.insert_container("cells", LoroMap::new()).must();
    doc.set_next_commit_origin(SILENT);
    doc.commit();
}

fn cells(doc: &LoroDoc) -> LoroMap {
    match layer(doc).get("cells") {
        Some(ValueOrContainer::Container(loro::Container::Map(m))) => m,
        other => panic!("no cells: {other:?}"),
    }
}

/// Tags `name`: an atom holding the encoded frontier before the tagging op, in its own commit.
fn tag(doc: &LoroDoc, id: &str, name: &str) -> Frontiers {
    let before = doc.state_frontiers();
    let atom = LoroValue::from(vec![LoroValue::from(name), LoroValue::Binary(before.encode().into())]);
    doc.get_map(TAGS).insert(id, atom).must();
    doc.commit();
    before
}

/// The frontier stored in tag `id`, decoded.
fn tag_frontier(doc: &LoroDoc, id: &str) -> Frontiers {
    let Some(ValueOrContainer::Value(LoroValue::List(atom))) = doc.get_map(TAGS).get(id) else {
        panic!("no tag {id}");
    };
    let Some(LoroValue::Binary(bytes)) = atom.get(1) else { panic!("tag {id} without frontier") };
    Frontiers::decode(bytes).must()
}

/// The chosen check: whether every op after `f` is in the `tags` root map. Tags hold atoms
/// only, so that map is the only container `tags` ever has: no path lookup is needed.
fn only_tags_changed_since(doc: &LoroDoc, f: &Frontiers) -> bool {
    let tags = ContainerID::new_root(TAGS, ContainerType::Map);
    let spans = doc.try_find_id_spans_between(f, &doc.oplog_frontiers()).must();
    assert_that!(spans.retreat.is_empty()).is_true();
    spans.forward.iter().all(|(peer, span)| {
        let len = usize::try_from(span.end - span.start).must();
        doc.try_get_changed_containers_in(ID::new(*peer, span.start), len).must().iter().all(|c| *c == tags)
    })
}

/// The rejected check: a state diff, which checks the document out internally.
fn only_tags_differ_since(doc: &LoroDoc, f: &Frontiers) -> bool {
    let tags = ContainerID::new_root(TAGS, ContainerType::Map);
    doc.diff(f, &doc.state_frontiers()).must().iter().all(|(c, _)| *c == tags)
}

/// A doc with `COMMITS` deck commits.
fn busy(id: u64) -> LoroDoc {
    let doc = peer(id);
    for i in 0..COMMITS {
        edit(&doc, &format!("k{}", i % 64), i64::from(i));
    }
    doc
}

fn timed(f: impl FnOnce() -> bool) -> (bool, Duration) {
    let start = Instant::now();
    let out = f();
    (out, start.elapsed())
}

#[test]
fn tags_only_change_since_frontier_is_detected() {
    let a = busy(1);
    let at_t1 = tag(&a, "t1", "Rapport 2026-10");
    assert_that!(tag_frontier(&a, "t1")).is_equal_to(at_t1.clone());

    // Right after tagging: only `tags` changed, both checks agree.
    assert_that!(only_tags_changed_since(&a, &at_t1)).is_true();
    assert_that!(only_tags_differ_since(&a, &at_t1)).is_true();

    // A peer's tag merged in: still only `tags`.
    let b = fork(&a, 2);
    tag(&b, "t2", "Other");
    sync(&a, &b);
    assert_that!(only_tags_changed_since(&a, &at_t1)).is_true();
    assert_that!(only_tags_differ_since(&a, &at_t1)).is_true();

    // A peer's deck edit merged in: both see it.
    let c = fork(&a, 3);
    edit(&b, "peer", 1);
    sync(&a, &b);
    assert_that!(only_tags_changed_since(&a, &at_t1)).is_false();
    assert_that!(only_tags_differ_since(&a, &at_t1)).is_false();

    // A local edit then its undo: the deck is as it was at the tag, yet both checks see a
    // change (the diff still reports the touched key, as a removal of an absent one).
    tag(&c, "t3", "Third");
    let at_t3 = tag_frontier(&c, "t3");
    let mut undo_c = undo_of(&c);
    edit(&c, "x", 1);
    undo_c.undo().must();
    assert_that!(only_tags_changed_since(&c, &at_t3)).is_false();
    assert_that!(only_tags_differ_since(&c, &at_t3)).is_false();
    let touched: Vec<String> =
        c.diff(&at_t3, &c.state_frontiers()).must().iter().map(|(id, delta)| format!("{id} {delta:?}")).collect();
    println!("diff after an edit and its undo: {touched:?}");

    // The undo of a tag op touches `tags` only.
    let before_t4 = c.state_frontiers();
    tag(&c, "t4", "Fourth");
    undo_c.undo().must();
    assert_that!(c.get_map(TAGS).get("t4")).is_none();
    assert_that!(only_tags_changed_since(&c, &before_t4)).is_true();

    // A silent compaction commit outside `tags` counts as a change (the session decides).
    let before_compaction = a.state_frontiers();
    compact_layer(&a, 2, "sha256:x");
    assert_that!(only_tags_changed_since(&a, &before_compaction)).is_false();

    // Timing on 10,000 commits: a tag at the end (the usual case) and at the start (worst).
    let late_doc = busy(4);
    let late = tag(&late_doc, "late", "Late");
    let (walk_late, t_walk_late) = timed(|| only_tags_changed_since(&late_doc, &late));
    let (diff_late, t_diff_late) = timed(|| only_tags_differ_since(&late_doc, &late));
    let early_doc = peer(5);
    let early = tag(&early_doc, "early", "Early");
    for i in 0..COMMITS {
        edit(&early_doc, &format!("k{}", i % 64), i64::from(i));
    }
    let (walk_early, t_walk_early) = timed(|| only_tags_changed_since(&early_doc, &early));
    let (diff_early, t_diff_early) = timed(|| only_tags_differ_since(&early_doc, &early));
    assert_that!((walk_late, diff_late, walk_early, diff_early)).is_equal_to((true, true, false, false));
    println!(
        "{COMMITS} commits: walk {t_walk_late:?} (tag last), {t_walk_early:?} (tag first); \
         diff {t_diff_late:?} (tag last), {t_diff_early:?} (tag first)"
    );
}

#[test]
fn unknown_frontier_is_an_error_not_a_panic() {
    let a = busy(1);
    let forged = Frontiers::from(ID::new(99, 7));
    assert_that!(a.try_find_id_spans_between(&forged, &a.oplog_frontiers())).is_err();
    assert_that!(a.frontiers_to_vv(&forged)).is_none();
}

/// Whether `a`'s frontier is strictly included in `b`'s.
fn strictly_before(doc: &LoroDoc, a: &Frontiers, b: &Frontiers) -> bool {
    let (Some(va), Some(vb)) = (doc.frontiers_to_vv(a), doc.frontiers_to_vv(b)) else {
        panic!("unknown frontier");
    };
    va.partial_cmp(&vb) == Some(Ordering::Less)
}

#[test]
fn frontier_inclusion_orders_tags() {
    let a = busy(1);
    let t0 = tag(&a, "t0", "Base");
    let b = fork(&a, 2);
    edit(&a, "a", 1);
    let ta = tag(&a, "ta", "A");
    edit(&b, "b", 1);
    let tb = tag(&b, "tb", "B");
    sync(&a, &b);
    edit(&a, "after", 1);
    let t1 = tag(&a, "t1", "After merge");

    assert_that!(strictly_before(&a, &t0, &ta)).is_true();
    assert_that!(strictly_before(&a, &t0, &tb)).is_true();
    // Concurrent tags: neither includes the other.
    assert_that!(strictly_before(&a, &ta, &tb)).is_false();
    assert_that!(strictly_before(&a, &tb, &ta)).is_false();
    assert_that!(strictly_before(&a, &ta, &t1)).is_true();
    assert_that!(strictly_before(&a, &tb, &t1)).is_true();
    assert_that!(strictly_before(&a, &t1, &t1)).is_false();
    // The same answers on the peer, whose frontiers are decoded from the merged tags.
    assert_that!(strictly_before(&b, &tag_frontier(&b, "ta"), &tag_frontier(&b, "tb"))).is_false();
    assert_that!(strictly_before(&b, &tag_frontier(&b, "t0"), &tag_frontier(&b, "tb"))).is_true();
}

/// The deck replayed into a fresh document up to `f`, as `replica/history.rs` does.
fn deck_at(doc: &LoroDoc, f: &Frontiers) -> LoroValue {
    let vv = doc.frontiers_to_vv(f).unwrap_or_else(|| panic!("unknown frontier"));
    let version = peer(9);
    version.import(&doc.export(ExportMode::updates_till(&vv)).must()).must();
    version.get_map(DECK).get_deep_value()
}

#[test]
fn updates_till_tag_frontier_reads_deck() {
    let a = busy(1);
    table(&a).insert_container("layer", LoroMap::new()).must().insert_container("cells", LoroMap::new()).must();
    a.commit();
    cells(&a).insert("r1:c1", "before").must();
    a.commit();
    let t = tag(&a, "t", "Rapport 2026-10");
    let at_tag = a.get_map(DECK).get_deep_value();
    cells(&a).insert("r1:c1", "after").must();
    a.commit();

    let first = deck_at(&a, &t);
    assert_that!(first).is_equal_to(at_tag.clone());

    compact_layer(&a, 2, "sha256:x");
    a.compact_change_store();
    assert_that!(deck_at(&a, &tag_frontier(&a, "t"))).is_equal_to(first.clone());

    // Same after a save and reopen.
    let reopened = peer(3);
    reopened.import(&a.export(ExportMode::Snapshot).must()).must();
    assert_that!(deck_at(&reopened, &tag_frontier(&reopened, "t"))).is_equal_to(first);
    assert_that!(cells(&reopened).len()).is_equal_to(0);
}
