//! Data entry maps a merge replaced, kept whole in the winning `deck.data` map or reported lost.
//!
//! A merge replaces an entry map by LWW: two copies upgraded apart each create `deck.data`
//! (the whole map loses), two peers salvage the same data, or a data removed then restored
//! gets a fresh entry. Before the import each side's entry maps are recorded ([`entries`]),
//! with the data each side reads there: after the import, the losing entry may read another
//! state (its own table replaced in turn), and Loro keeps the losing container's id usable
//! (`tests/loro_data_salvage_probe.rs`). After it, each recorded entry no longer current under
//! its key is:
//! - written whole under its id when the winning map lacks the key (no element's ref changes),
//!   unless it is marked removed: nothing to keep;
//! - dropped when no change the winning entry's creator never saw touched it (`data_lost`'s
//!   check): nothing is lost, a removal and restore included;
//! - dropped when equal to the winning entry, not removed;
//! - else written whole as a duplicate no view names, under an id drawn from the losing
//!   container, so every peer picks the same one: `m<peer><counter>`, then `_2`, `_3`… past an
//!   existing duplicate that differs (one written from an older state, maybe since edited:
//!   never overwritten), up to `MAX_DATA` candidates, and under a name not taken;
//!   reported lost when none is left;
//! - reported lost when it cannot be read whole (cut by a bound, a base that does not parse, a
//!   kind or column type this version does not know).
//!
//! Every replaced entry ends in one of these cases: none is skipped silently. An entry deleted
//! from a map that did not lose is no replacement.

use std::collections::{BTreeMap, HashSet};

use loro::{Container, ContainerID, ContainerTrait, LoroDoc, LoroMap, ValueOrContainer, VersionVector};
use oku_slides_data::limits::MAX_DATA;
use oku_slides_data::{Data, DataId, IdRepair, default_name};

use super::data::{DATA, sync_data};
use super::data_lost::{Under, under, unseen};
use super::data_read::{read_entry, read_map};
use super::tree::is_marked;
use super::write::map_at;
use super::{ROOT, compact, undo};
use crate::error::ReplicaInner;

/// Levels walked under an entry map: entry, table, layer or columns, cells or column maps,
/// then values.
const ENTRY_DEPTH: u32 = 4;

/// An entry map as its side saw it before a merge.
pub(super) struct Recorded {
    /// The entry map and what is under it.
    pub(super) entry: Under,
    /// It carries a deletion mark.
    removed: bool,
    /// Its data, when it reads whole.
    data: Option<Data>,
}

/// The `deck.data` map of a replica and the entry map under each of its keys.
pub(super) type Entries = (Option<ContainerID>, BTreeMap<String, Recorded>);

/// The `deck.data` map of `doc` and its entry maps, recorded before a merge.
pub(super) fn entries(doc: &LoroDoc) -> Entries {
    let Some(ValueOrContainer::Container(Container::Map(map))) = doc.get_map(ROOT).get(DATA) else {
        return (None, BTreeMap::new());
    };
    let entries = map
        .keys()
        .filter_map(|key| match map.get(&key) {
            Some(ValueOrContainer::Container(Container::Map(m))) => {
                let data = data_id(&key).and_then(|id| read_entry(&m, &id));
                let recorded = Recorded { entry: under(&m, ENTRY_DEPTH), removed: is_marked(&m), data };
                Some((key.to_string(), recorded))
            }
            _ => None,
        })
        .collect();
    (Some(map.id()), entries)
}

/// The two sides of a merge: their [`entries`] before it, and their versions.
pub(super) struct Sides<'a> {
    /// Ours, then theirs.
    pub(super) entries: &'a [Entries; 2],
    /// Our version before the merge.
    pub(super) before: &'a VersionVector,
    /// Their version.
    pub(super) their_vv: &'a VersionVector,
}

/// Keeps or reports each entry map of `sides` the merge replaced, in one silent `oku-migrate`
/// commit when it writes any.
pub(super) fn salvage(doc: &LoroDoc, sides: &Sides<'_>, lost: &mut Vec<DataId>) -> Result<(), ReplicaInner> {
    let Some(ValueOrContainer::Container(Container::Map(winner))) = doc.get_map(ROOT).get(DATA) else { return Ok(()) };
    let mut salvage = Salvage { winner, names: None, copied: false };
    for (imported, (map, entries)) in [false, true].into_iter().zip(sides.entries) {
        let lost_map = map.as_ref() != Some(&salvage.winner.id());
        for (key, recorded) in entries {
            let replaced = match salvage.winner.get(key) {
                Some(ValueOrContainer::Container(Container::Map(won))) if won.id() == recorded.entry.0 => continue,
                Some(ValueOrContainer::Container(Container::Map(won))) => Some(won),
                // Gone from the map it was in: a peer deleted it, not a replacement.
                _ if !lost_map => continue,
                _ => None,
            };
            let Some(id) = data_id(key) else {
                tracing::warn!(key = %key, "replaced data entry with an unusable key not copied");
                continue;
            };
            if !salvage.keep(key, &id, recorded, replaced, |won| {
                unseen(doc, imported, sides.before, sides.their_vv, won, &mut |c| recorded.entry.1.contains(c))
            })? {
                tracing::warn!(data = id.as_str(), "replaced data entry not copied");
                lost.push(id);
            }
        }
    }
    lost.sort_unstable();
    lost.dedup();
    if salvage.copied {
        doc.set_next_commit_origin(undo::SILENT);
        doc.set_next_commit_message(compact::MIGRATE);
        if let Some(newest) = compact::newest_change(doc) {
            doc.set_next_commit_timestamp(newest);
        }
        doc.commit();
    }
    Ok(())
}

/// The winning `deck.data` map being written to.
struct Salvage {
    winner: LoroMap,
    /// The names of the winner's data, lowercased, read at the first duplicate.
    names: Option<HashSet<String>>,
    /// Something was written.
    copied: bool,
}

impl Salvage {
    /// Keeps the entry map `recorded`, replaced under `key` by `won` (`None`: the key is
    /// gone); `unseen` tells whether changes the creator of a container never saw touched it.
    /// False when it is lost: it cannot be read whole.
    fn keep(
        &mut self,
        key: &str,
        id: &DataId,
        recorded: &Recorded,
        won: Option<LoroMap>,
        unseen: impl Fn(&ContainerID) -> Result<Option<bool>, ReplicaInner>,
    ) -> Result<bool, ReplicaInner> {
        let Some(won) = won else {
            // Removed on its side, in a `deck.data` map that lost: nothing to keep.
            if recorded.removed {
                return Ok(true);
            }
            let Some(data) = &recorded.data else { return Ok(false) };
            sync_data(&map_at(&self.winner, key)?, data, None)?;
            self.copied = true;
            return Ok(true);
        };
        // Without the winner's creation, every change counts as unseen: kept rather than lost.
        if unseen(&won.id())? == Some(false) {
            return Ok(true);
        }
        let Some(data) = &recorded.data else { return Ok(false) };
        if !is_marked(&won) && read_entry(&won, id).as_ref() == Some(data) {
            return Ok(true);
        }
        self.duplicate(&recorded.entry.0, data.clone())
    }

    /// Writes `data`, read from the entry map `entry`, as a duplicate unless one already holds it.
    /// False when no duplicate id is left.
    fn duplicate(&mut self, entry: &ContainerID, data: Data) -> Result<bool, ReplicaInner> {
        let ContainerID::Normal { peer, counter, .. } = entry else { return Ok(false) };
        let base = format!("m{peer:016x}{counter:08x}");
        let (plain, _) = default_name(&data.name, 2, |_| false);
        // A deck holds at most `MAX_DATA` data: past as many candidates, none is left.
        for n in 1..=MAX_DATA {
            let key = if n == 1 { base.clone() } else { format!("{base}_{n}") };
            match self.winner.get(&key) {
                None => {
                    let names = self.names.get_or_insert_with(|| {
                        read_map(&self.winner, &mut Vec::new()).data.values().map(|d| d.name.to_lowercase()).collect()
                    });
                    let (name, _) = default_name(&data.name, 2, |n| names.contains(&n.to_lowercase()));
                    names.insert(name.clone());
                    sync_data(&map_at(&self.winner, &key)?, &Data { name, ..data }, None)?;
                    self.copied = true;
                    return Ok(true);
                }
                Some(ValueOrContainer::Container(Container::Map(m))) if !is_marked(&m) => {
                    let held = DataId::try_from(key.clone()).ok().and_then(|k| read_entry(&m, &k));
                    if held.is_some_and(|h| same_copy(&h, &data, &plain)) {
                        return Ok(true);
                    }
                }
                _ => {}
            }
        }
        // No duplicate id left: the caller reports it lost.
        Ok(false)
    }
}

/// The data id a key of `deck.data` reads as.
fn data_id(key: &str) -> Option<DataId> {
    DataId::try_from(IdRepair::new().repair_id(key)).ok()
}

/// Whether the duplicate `held` holds `data`: all but its name, which is `plain` or one of its
/// numbered forms.
fn same_copy(held: &Data, data: &Data, plain: &str) -> bool {
    let renamed = held.name == plain || held.name.strip_prefix(plain).is_some_and(|s| s.starts_with('_'));
    renamed && held.label == data.label && held.inline == data.inline && held.source == data.source
}
