//! Data edits a merge loses: those made to a `table` (a generation) or a `layer` (an epoch,
//! replaced by a compaction) container that is no longer current.
//!
//! Before the import, each side's table and layer containers per data key are recorded with
//! the containers under them ([`Tables`]). After it, a data's edits are lost when its table,
//! or within the same table its layer, on either side is not the winner, and changes the
//! winner's creator never saw touched it: ours, or theirs we import. Both peers of a merge
//! report the same loss. A data whose whole entry map was replaced is left to `data_salvage`,
//! which keeps it or reports it through [`unseen`].

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;

use loro::{Container, ContainerID, ContainerTrait, Counter, Frontiers, ID, LoroDoc, ValueOrContainer, VersionVector};
use oku_slides_data::DataId;
use snafu::ResultExt;

use super::ROOT;
use super::compact::LIFT;
use super::data::{DATA, LAYER, TABLE, keyed};
use crate::error::{LoroSnafu, ReplicaInner};

/// Levels walked under a table container: table, columns, column maps, then values.
const TABLE_DEPTH: u32 = 3;

/// Levels walked under a layer container: layer, cells, then values.
const LAYER_DEPTH: u32 = 1;

/// A container and the containers under it.
pub(super) type Under = (ContainerID, HashSet<ContainerID>);

/// Each data key's entry map, its table container and its current layer container, with what
/// is under each of the last two.
pub(super) type Tables = BTreeMap<String, (ContainerID, Under, Option<Under>)>;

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

/// The table containers of `doc`, with what is under each.
pub(super) fn tables(doc: &LoroDoc) -> Tables {
    current(doc)
        .into_iter()
        .map(|(key, (entry, table))| {
            let layer = layer_of(&table).map(|l| under(&l, LAYER_DEPTH));
            (key, (entry, under(&table, TABLE_DEPTH), layer))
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

/// Whether changes of `from` absent from `without` touched one of `under`, lifts aside.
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
    under: &HashSet<ContainerID>,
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
                if changed(doc, peer, at..span.counter.end, under)? {
                    return Ok(true);
                }
                break;
            };
            let len = Counter::try_from(change.len).unwrap_or(Counter::MAX);
            let end = change.id.counter.saturating_add(len).min(span.counter.end);
            if end <= at {
                tracing::warn!(peer, at, "empty change, counted as an edit");
                if changed(doc, peer, at..span.counter.end, under)? {
                    return Ok(true);
                }
                break;
            }
            if change.message.as_deref() != Some(LIFT) && changed(doc, peer, at..end, under)? {
                return Ok(true);
            }
            at = end;
        }
    }
    Ok(false)
}

/// Whether the changes of `peer` over `counters` touched one of `under`.
fn changed(
    doc: &LoroDoc,
    peer: u64,
    counters: Range<Counter>,
    under: &HashSet<ContainerID>,
) -> Result<bool, ReplicaInner> {
    // Callers pass `start < end`; an inverted range is skipped, not guessed.
    let Ok(len) = usize::try_from(counters.end - counters.start) else {
        tracing::warn!(peer, start = counters.start, end = counters.end, "inverted range skipped");
        return Ok(false);
    };
    let ids = doc.try_get_changed_containers_in(ID::new(peer, counters.start), len).context(LoroSnafu)?;
    Ok(ids.iter().any(|id| under.contains(id)))
}

/// What is under the container of `key` in `tables` that `winner` replaced: its table when
/// that is not `winner.1`, else its layer when that is not `winner.2`. With it, the winning
/// container to compare against. `None` when its entry map is not `winner.0`: that is
/// `data_salvage`'s.
fn switched<'a>(
    tables: &'a Tables,
    key: &str,
    winner: &(ContainerID, ContainerID, Option<ContainerID>),
) -> Option<(&'a HashSet<ContainerID>, ContainerID)> {
    let (entry, (table, under), layer) = tables.get(key)?;
    if *entry != winner.0 {
        return None;
    }
    if *table != winner.1 {
        return Some((under, winner.1.clone()));
    }
    match (layer, &winner.2) {
        (Some((ours, under)), Some(won)) if ours != won => Some((under, won.clone())),
        _ => None,
    }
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

/// Whether changes the creator of `won` never saw touched one of `under`: ours since
/// `before`'s past, or, `imported`, theirs (`their_vv`) we did not know. `None` when the
/// history lacks the creation of `won`.
pub(super) fn unseen(
    doc: &LoroDoc,
    imported: bool,
    before: &VersionVector,
    their_vv: &VersionVector,
    won: &ContainerID,
    under: &HashSet<ContainerID>,
) -> Result<Option<bool>, ReplicaInner> {
    let Some(mut known) = creation(doc, won) else { return Ok(None) };
    if imported {
        known.merge(before);
    }
    touched(doc, if imported { their_vv } else { before }, &known, under).map(Some)
}

/// The data of `doc`, after a merge, whose edits were lost on either side.
///
/// `ours` and `theirs` are the tables before the merge, `before` and `their_vv` the
/// versions of both sides. A side's edits are lost when its table is not the winner and
/// changes the winner's creator never saw touched it: ours since `before`'s past, theirs
/// among those imported.
pub(super) fn lost(
    doc: &LoroDoc,
    ours: &Tables,
    theirs: &Tables,
    before: &VersionVector,
    their_vv: &VersionVector,
) -> Result<Vec<DataId>, ReplicaInner> {
    let mut keys = BTreeSet::new();
    for (key, (entry, table)) in current(doc) {
        let winner = (entry, table.id(), layer_of(&table).map(|l| l.id()));
        let (our, their) = (switched(ours, &key, &winner), switched(theirs, &key, &winner));
        let mut lost = false;
        // Ours: changes since `before`'s past; theirs: only the imported ones (`before` known).
        for (side, imported) in [(our, false), (their, true)] {
            let Some((under, won)) = side else { continue };
            // Without the winner's creation, every change would look unseen: no report beats a false one.
            let Some(unseen) = unseen(doc, imported, before, their_vv, &won, under)? else {
                tracing::warn!(data = %key, container = %won, "container creation not in history, loss check skipped");
                continue;
            };
            lost = lost || unseen;
        }
        if lost {
            keys.insert(key);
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
