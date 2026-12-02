//! Data edits a merge loses: those made to a `table` (a generation) or a `layer` (an epoch,
//! replaced by a compaction) container that is no longer current.
//!
//! After the import, each container the merge's changes touched is placed by climbing the
//! inserts that created it ([`Place`]): a data's edits are lost when they touched a table under
//! its current entry map that is not the winner, or a layer of the winning table that is not
//! the current one, and the winner's creator never saw them: ours, when the winner is new to
//! us, or theirs we import. The history keeps a replaced table, so both peers of a merge report
//! the same loss, whichever merges first. A data whose whole entry map was replaced is left to
//! `data_salvage`, which keeps it or reports it through [`unseen`].

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

use loro::{
    Container, ContainerID, ContainerTrait, Counter, Frontiers, ID, IdSpan, JsonMapOp, JsonOpContent, LoroDoc,
    LoroValue, ValueOrContainer, VersionVector,
};
use oku_slides_data::DataId;
use snafu::ResultExt;

use super::ROOT;
use super::compact::LIFT;
use super::data::{DATA, LAYER, TABLE, keyed};
use crate::error::{LoroSnafu, ReplicaInner};

/// A container and the containers under it.
pub(super) type Under = (ContainerID, HashSet<ContainerID>);

/// A container's id and what is under it, down `depth` levels.
pub(super) fn under(map: &loro::LoroMap, depth: u32) -> Under {
    let mut out = HashSet::new();
    walk(&Container::Map(map.clone()), depth, &mut out);
    (map.id(), out)
}

/// The current layer of `table`.
fn layer_of(table: &loro::LoroMap) -> Option<loro::LoroMap> {
    match table.get(LAYER) {
        Some(ValueOrContainer::Container(Container::Map(l))) => Some(l),
        _ => None,
    }
}

/// The entry map and current table container of each data key of `doc`.
fn current(doc: &LoroDoc) -> BTreeMap<String, (ContainerID, loro::LoroMap)> {
    let Some(ValueOrContainer::Container(Container::Map(data))) = doc.get_map(ROOT).get(DATA) else {
        return BTreeMap::new();
    };
    data.keys()
        .filter_map(|key| {
            let Some(ValueOrContainer::Container(Container::Map(m))) = data.get(&key) else { return None };
            let Some(ValueOrContainer::Container(Container::Map(t))) = m.get(TABLE) else { return None };
            Some((key.to_string(), (m.id(), t)))
        })
        .collect()
}

/// Adds `container` and its child containers, down `depth` levels, to `out`.
fn walk(container: &Container, depth: u32, out: &mut HashSet<ContainerID>) {
    out.insert(container.id());
    if depth == 0 {
        return;
    }
    let children: Vec<Container> = match container {
        Container::Map(m) => m
            .keys()
            .filter_map(|k| match m.get(&k) {
                Some(ValueOrContainer::Container(c)) => Some(c),
                _ => None,
            })
            .collect(),
        Container::MovableList(l) => (0..l.len())
            .filter_map(|i| match l.get(i) {
                Some(ValueOrContainer::Container(c)) => Some(c),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    for child in &children {
        walk(child, depth - 1, out);
    }
}

/// Whether changes of `from` absent from `without` touched a container `hit` accepts, lifts
/// aside.
///
/// A lift ([`LIFT`]) is the same on every peer that opened the same stored deck, so its
/// commits are never an edit the winner lost; each change is walked to skip them. That holds
/// only while every peer lifts from identical inputs (the same chart labels, the same widget
/// registry): a lift that differs between peers is still skipped, its loss unreported.
///
/// A [`MIGRATE`](super::compact::MIGRATE) commit is deliberately not skipped: a merge's
/// salvage (`data_salvage`) copies the losing edit of a data in one, and that data must still
/// be reported lost, so the user learns the merge kept the edit aside.
fn touched(
    doc: &LoroDoc,
    from: &VersionVector,
    without: &VersionVector,
    hit: &mut impl FnMut(&ContainerID) -> bool,
) -> Result<bool, ReplicaInner> {
    for span in from.sub_iter(without) {
        let (peer, mut at) = (span.peer, span.counter.start);
        // `sub_iter` yields spans with `start <= end`; one that is not is skipped, not guessed.
        if at > span.counter.end {
            tracing::warn!(peer, start = at, end = span.counter.end, "inverted span skipped");
            continue;
        }
        while at < span.counter.end {
            // The span is in the oplog, so its changes are: a missing one counts as an edit,
            // a false report beating a lost edit gone unnoticed.
            let Some(change) = doc.get_change(ID::new(peer, at)) else {
                tracing::warn!(peer, at, "change not in history, counted as an edit");
                if changed(doc, peer, at..span.counter.end, hit)? {
                    return Ok(true);
                }
                break;
            };
            let len = Counter::try_from(change.len).unwrap_or(Counter::MAX);
            let end = change.id.counter.saturating_add(len).min(span.counter.end);
            if end <= at {
                tracing::warn!(peer, at, "empty change, counted as an edit");
                if changed(doc, peer, at..span.counter.end, hit)? {
                    return Ok(true);
                }
                break;
            }
            if change.message.as_deref() != Some(LIFT) && changed(doc, peer, at..end, hit)? {
                return Ok(true);
            }
            at = end;
        }
    }
    Ok(false)
}

/// Whether the changes of `peer` over `counters` touched a container `hit` accepts.
fn changed(
    doc: &LoroDoc,
    peer: u64,
    counters: Range<Counter>,
    hit: &mut impl FnMut(&ContainerID) -> bool,
) -> Result<bool, ReplicaInner> {
    // Callers pass `start < end`; an inverted range is skipped, not guessed.
    let Ok(len) = usize::try_from(counters.end - counters.start) else {
        tracing::warn!(peer, start = counters.start, end = counters.end, "inverted range skipped");
        return Ok(false);
    };
    let ids = doc.try_get_changed_containers_in(ID::new(peer, counters.start), len).context(LoroSnafu)?;
    Ok(ids.iter().any(hit))
}

/// The version `container` was created at: the changes its creator had seen, and its own.
///
/// `None` when the history lacks its creation (shallow snapshots are refused on entry, so
/// never in practice).
fn creation(doc: &LoroDoc, container: &ContainerID) -> Option<VersionVector> {
    match container {
        ContainerID::Normal { peer, counter, .. } => doc.frontiers_to_vv(&Frontiers::from(ID::new(*peer, *counter))),
        ContainerID::Root { .. } => Some(VersionVector::default()),
    }
}

/// Whether changes the creator of `won` never saw touched a container `hit` accepts: ours
/// since `before`'s past, or, `imported`, theirs (`their_vv`) we did not know. `None` when the
/// history lacks the creation of `won`.
pub(super) fn unseen(
    doc: &LoroDoc,
    imported: bool,
    before: &VersionVector,
    their_vv: &VersionVector,
    won: &ContainerID,
    hit: &mut impl FnMut(&ContainerID) -> bool,
) -> Result<Option<bool>, ReplicaInner> {
    let Some(mut known) = creation(doc, won) else { return Ok(None) };
    if imported {
        known.merge(before);
    }
    touched(doc, if imported { their_vv } else { before }, &known, hit).map(Some)
}

/// Which container lost: a table, or a layer of the winning table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Level {
    Table,
    Layer,
}

/// Where a container sits against the current data entries, each by its index in [`Winner`]s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// Elsewhere in the doc, or under a replaced entry map (`data_salvage`'s).
    Outside,
    /// A current entry map.
    Entry(usize),
    /// The winning table of an entry.
    Won(usize),
    /// Under the winning table, its current layer included.
    Kept(usize),
    /// A table, or a layer of the winning table, that is not current, or under one.
    Lost(usize, Level),
}

/// A data key's current entry map, its table and the table's current layer.
struct Winner {
    key: String,
    entry: ContainerID,
    table: ContainerID,
    layer: Option<ContainerID>,
}

/// The container `id` was inserted in, with its key there when that is a map. `None` for a
/// root container, one a tree node holds, or one whose creation is not in the history.
fn parent(doc: &LoroDoc, id: &ContainerID) -> Option<(ContainerID, Option<String>)> {
    let ContainerID::Normal { peer, counter, .. } = id else { return None };
    let ops = doc.export_json_in_id_span(IdSpan::new(*peer, *counter, counter.saturating_add(1)));
    let Some(op) = ops.into_iter().flat_map(|c| c.ops).find(|op| op.counter == *counter) else {
        tracing::warn!(container = %id, "container creation not in history, placed outside the data");
        return None;
    };
    let key = match op.content {
        JsonOpContent::Map(JsonMapOp::Insert { key, value: LoroValue::Container(c) }) if c == *id => Some(key),
        // The op at a container's own ID is the insert that created it: no value to check.
        JsonOpContent::List(_) | JsonOpContent::MovableList(_) => None,
        // A tree node's meta map is created by the node, outside any data.
        JsonOpContent::Tree(_) => return None,
        _ => {
            tracing::warn!(container = %id, "container created by no insert of it, placed outside the data");
            return None;
        }
    };
    Some((op.container, key))
}

/// The place of a container inserted under `key` in one at `up`.
fn step(up: Place, key: Option<&str>, id: &ContainerID, winners: &[Winner]) -> Place {
    match up {
        Place::Entry(i) if key == Some(TABLE) => {
            if winners.get(i).is_some_and(|w| w.table == *id) {
                Place::Won(i)
            } else {
                Place::Lost(i, Level::Table)
            }
        }
        Place::Won(i) if key == Some(LAYER) => {
            if winners.get(i).is_some_and(|w| w.layer.as_ref() == Some(id)) {
                Place::Kept(i)
            } else {
                Place::Lost(i, Level::Layer)
            }
        }
        Place::Entry(i) | Place::Won(i) => Place::Kept(i),
        Place::Outside | Place::Kept(_) | Place::Lost(..) => up,
    }
}

/// The place of `id`, climbing the inserts that created it; `places` caches every container
/// met. `entries` maps each current entry map to its index in `winners`.
fn place(
    doc: &LoroDoc,
    id: &ContainerID,
    entries: &HashMap<ContainerID, usize>,
    winners: &[Winner],
    places: &mut HashMap<ContainerID, Place>,
) -> Place {
    let mut chain: Vec<(ContainerID, Option<String>)> = Vec::new();
    let mut seen = HashSet::from([id.clone()]);
    let mut at = id.clone();
    let mut up = loop {
        if let Some(&known) = places.get(&at) {
            break known;
        }
        if let Some(&i) = entries.get(&at) {
            break Place::Entry(i);
        }
        let Some((next, key)) = parent(doc, &at) else { break Place::Outside };
        // Inserts never form a cycle in a history Loro accepted; a crafted one is not climbed.
        if !seen.insert(next.clone()) {
            tracing::warn!(container = %id, "container creations form a cycle, placed outside the data");
            break Place::Outside;
        }
        chain.push((at, key));
        at = next;
    };
    places.insert(at, up);
    while let Some((child, key)) = chain.pop() {
        up = step(up, key.as_deref(), &child, winners);
        places.insert(child, up);
    }
    up
}

/// Whether `won` was created by a change `before` lacks.
fn is_new(before: &VersionVector, won: &ContainerID) -> bool {
    match won {
        ContainerID::Normal { peer, counter, .. } => !before.includes_id(ID::new(*peer, *counter)),
        ContainerID::Root { .. } => false,
    }
}

/// Each data and level a lost container of which the changes in `from` but not `without`
/// touched: one walk gating the walks per winner, each over a part of it.
fn lost_touched(
    doc: &LoroDoc,
    (from, without): (&VersionVector, &VersionVector),
    entries: &HashMap<ContainerID, usize>,
    winners: &[Winner],
    places: &mut HashMap<ContainerID, Place>,
) -> Result<HashSet<(usize, Level)>, ReplicaInner> {
    let mut found = HashSet::new();
    touched(doc, from, without, &mut |id| {
        if let Place::Lost(i, level) = place(doc, id, entries, winners, places) {
            found.insert((i, level));
        }
        false
    })?;
    Ok(found)
}

/// The data of `doc`, after a merge, whose edits were lost on either side.
///
/// `before` and `their_vv` are the versions of both sides. Edits to a table or layer that lost
/// are lost when the winner's creator never saw them: ours, only when the winner is new to us,
/// and theirs we import. A winner we held already met our edits in the merge that brought
/// one of them here, merges being the only import of another peer's changes; that merge
/// reported the loss.
pub(super) fn lost(
    doc: &LoroDoc,
    before: &VersionVector,
    their_vv: &VersionVector,
) -> Result<Vec<DataId>, ReplicaInner> {
    let winners: Vec<Winner> = current(doc)
        .into_iter()
        .map(|(key, (entry, table))| Winner { key, entry, table: table.id(), layer: layer_of(&table).map(|l| l.id()) })
        .collect();
    let entries: HashMap<ContainerID, usize> = winners.iter().enumerate().map(|(i, w)| (w.entry.clone(), i)).collect();
    let mut places = HashMap::new();
    let theirs_hit = lost_touched(doc, (their_vv, before), &entries, &winners, &mut places)?;
    // Ours are walked from what every new winner's creator saw, `None` with no new winner.
    let mut seen_by_new: Option<VersionVector> = None;
    for won in winners.iter().flat_map(|w| std::iter::once(&w.table).chain(w.layer.as_ref())) {
        if is_new(before, won) {
            let known = creation(doc, won).unwrap_or_default();
            seen_by_new = Some(seen_by_new.map_or(known.clone(), |v| v.intersection(&known)));
        }
    }
    let ours_hit = match &seen_by_new {
        Some(seen) => lost_touched(doc, (before, seen), &entries, &winners, &mut places)?,
        None => HashSet::new(),
    };
    let mut keys = BTreeSet::new();
    for (i, winner) in winners.iter().enumerate() {
        for (level, won) in [(Level::Table, Some(&winner.table)), (Level::Layer, winner.layer.as_ref())] {
            let Some(won) = won else { continue };
            let mut check = |imported: bool| -> Result<bool, ReplicaInner> {
                let mut hit =
                    |id: &ContainerID| place(doc, id, &entries, &winners, &mut places) == Place::Lost(i, level);
                // Without the winner's creation, every change would look unseen: no report beats a false one.
                Ok(unseen(doc, imported, before, their_vv, won, &mut hit)?.unwrap_or_else(|| {
                    tracing::warn!(data = %winner.key, container = %won, imported, "winner creation not in history, side skipped");
                    false
                }))
            };
            let ours = is_new(before, won) && ours_hit.contains(&(i, level)) && check(false)?;
            if ours || (theirs_hit.contains(&(i, level)) && check(true)?) {
                keys.insert(winner.key.clone());
                break;
            }
        }
    }
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let Some(ValueOrContainer::Container(Container::Map(data))) = doc.get_map(ROOT).get(DATA) else {
        return Ok(Vec::new());
    };
    Ok(keyed(&data).into_iter().filter(|(_, key)| keys.contains(key)).map(|(id, _)| id).collect())
}

#[cfg(test)]
#[path = "data_lost_tests.rs"]
mod data_lost_tests;
