//! The root map `tags`: one atom per tag id, `{name, date, frontier, bases}`.
//!
//! An atom is last-writer-wins: two peers retagging one id keep one of the two whole.
//! The read is bounded ([`MAX_TAGS`]); a malformed atom is dropped and reported, never
//! repaired, and never deleted by a write.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;

use loro::{
    ContainerID, ContainerType, Counter, Frontiers, ID, LoroDoc, LoroMap, LoroValue, ValueOrContainer, VersionVector,
};
use oku_slides_data::BaseId;
use oku_slides_data::limits::MAX_DATA;
use oku_slides_i18n::Message;
use snafu::ResultExt;
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};

use super::DeckReplica;
use super::authors::PEERS;
use super::schema::TAGS;
use super::write::Res;
use crate::error::{LoroSnafu, TagDateSnafu};
use crate::model::Deck;
use crate::tag::{MAX_TAGS, Tag, TagFrontier, TagId, check_tag_name, tag_name_key};
use crate::validate::{Issue, peer_text};

const NAME: &str = "name";
const DATE: &str = "date";
const FRONTIER: &str = "frontier";
const BASES: &str = "bases";

/// Most malformed tags reported one by one on read; the rest are counted.
const MALFORMED_ISSUES: usize = 32;

/// The tags of `map`, the first [`MAX_TAGS`] well-formed ones by id.
///
/// A malformed atom is dropped with `issue-tag-malformed`, up to [`MALFORMED_ISSUES`];
/// the atoms past the cap and the unreported malformed ones are counted in one
/// `issue-tags-dropped`.
pub(super) fn read(map: &LoroMap, issues: &mut Vec<Issue>) -> BTreeMap<TagId, Tag> {
    let mut ids: Vec<String> = map.keys().map(|k| k.to_string()).collect();
    ids.sort_unstable();
    let mut out = BTreeMap::new();
    let (mut malformed, mut dropped) = (0usize, 0usize);
    for id in ids {
        if out.len() >= MAX_TAGS {
            dropped += 1;
            continue;
        }
        match decode(map, &id) {
            Some((id, tag)) => {
                out.insert(id, tag);
            }
            None if malformed < MALFORMED_ISSUES => {
                malformed += 1;
                issues.push(tag_issue("issue-tag-malformed", &id));
            }
            None => dropped += 1,
        }
    }
    if dropped > 0 {
        issues.push(Issue {
            slide: None,
            element: None,
            message: Message::new("issue-tags-dropped").arg("count", dropped),
        });
    }
    out
}

/// Brings `map` to `tags`; nothing is written when the replica already reads `tags`.
///
/// A changed tag is written whole; a tag the replica reads but `tags` lacks is deleted.
/// Malformed atoms and those past the read cap are left as they are.
pub(super) fn write(map: &LoroMap, tags: &BTreeMap<TagId, Tag>) -> Res {
    let stored = read(map, &mut Vec::new());
    if &stored == tags {
        return Ok(());
    }
    for id in stored.keys().filter(|id| !tags.contains_key(*id)) {
        map.delete(id.as_str()).context(LoroSnafu)?;
    }
    for (id, tag) in tags.iter().filter(|(id, tag)| stored.get(*id) != Some(*tag)) {
        map.insert(id.as_str(), encode(id, tag)?).context(LoroSnafu)?;
    }
    Ok(())
}

/// The issues of the tags `doc` reads: `issue-tag-unreadable` for each tag whose frontier
/// is not in `doc`'s history, `issue-tag-duplicate` once per name shared ignoring case.
pub(super) fn check(doc: &LoroDoc, tags: &BTreeMap<TagId, Tag>, issues: &mut Vec<Issue>) {
    let mut names: HashMap<String, (&str, usize)> = HashMap::new();
    for (id, tag) in tags {
        if !has_frontier(doc, &tag.frontier) {
            issues.push(tag_issue("issue-tag-unreadable", id.as_str()));
        }
        names.entry(tag_name_key(&tag.name)).or_insert((&tag.name, 0)).1 += 1;
    }
    let mut shared: Vec<&str> = names.into_values().filter(|(_, n)| *n > 1).map(|(name, _)| name).collect();
    shared.sort_unstable();
    issues.extend(shared.into_iter().map(|name| tag_issue("issue-tag-duplicate", name)));
}

/// Whether `frontier` decodes to a version `doc`'s history holds whole.
///
/// A forged, foreign or empty frontier, or one this copy has not received yet, is `false`.
pub(super) fn has_frontier(doc: &LoroDoc, frontier: &TagFrontier) -> bool {
    held(doc, frontier).is_some()
}

/// `frontier` decoded, when it names a version `doc`'s history holds whole (see
/// [`has_frontier`]).
pub(super) fn held(doc: &LoroDoc, frontier: &TagFrontier) -> Option<Frontiers> {
    let frontiers = Frontiers::decode(frontier.as_bytes()).ok()?;
    // The empty frontier is the version before any edit: it holds no deck.
    if frontiers.is_empty() {
        return None;
    }
    match doc.try_frontiers_to_vv(&frontiers) {
        Ok(Some(vv)) if doc.oplog_vv().includes_vv(&vv) => Some(frontiers),
        Ok(_) | Err(_) => None,
    }
}

impl DeckReplica {
    /// Whether anything outside the `tags` root changed since `frontier`, compactions and the
    /// `peers` root (author names, not deck content) aside.
    ///
    /// Each tag holds the frontier from before its own op, so right after tagging nothing
    /// changed, even when that op is a peer's first edit and claims its author. An edit then its undo is a change. A frontier this copy does not hold, or a
    /// history it cannot walk, counts as changed: `PREVIOUS` then keeps that tag, whose read
    /// reports it, rather than skip it silently.
    #[must_use]
    pub fn changed_outside_tags_since(&self, frontier: &TagFrontier) -> bool {
        let doc = &self.doc;
        let Some(from) = held(doc, frontier) else { return true };
        let Ok(spans) = doc.try_find_id_spans_between(&from, &doc.oplog_frontiers()) else { return true };
        let ignored =
            [ContainerID::new_root(TAGS, ContainerType::Map), ContainerID::new_root(PEERS, ContainerType::Map)];
        spans.forward.iter().any(|(peer, span)| changed_in(doc, *peer, span.start..span.end, &ignored))
    }

    /// The tag `PREVIOUS` reads in `deck`, this replica's ([`Deck::previous_tag`]).
    ///
    /// Each tag's version vector is computed once; an unreadable frontier is before no other.
    #[must_use]
    pub fn previous_tag<'d>(&self, deck: &'d Deck) -> Option<&'d TagId> {
        let versions = self.tag_versions(deck);
        deck.previous_tag(|a, b| is_before(&versions, a, b), |frontier| self.changed_outside_tags_since(frontier))
    }

    /// The tags of `deck` in causal order, then date, then id: a tag comes after every tag
    /// whose frontier its own strictly includes, by the comparison [`Self::previous_tag`] uses.
    /// Each comes with whether its frontier is held in this history (no replay is made).
    #[must_use]
    pub fn tags_in_order<'d>(&self, deck: &'d Deck) -> Vec<(&'d TagId, &'d Tag, bool)> {
        let versions = self.tag_versions(deck);
        // The tags strictly before one are all before whatever follows it: their count orders
        // two tags causally related, and breaks no other tie. The sort is stable over the
        // tags by id, which breaks the last.
        let rank = |tag: &Tag| deck.tags.values().filter(|o| is_before(&versions, &o.frontier, &tag.frontier)).count();
        let mut tags: Vec<_> = deck.tags.iter().collect();
        tags.sort_by_cached_key(|(_, tag)| (rank(tag), tag.date));
        tags.into_iter().map(|(id, tag)| (id, tag, versions.contains_key(&tag.frontier))).collect()
    }

    /// The version vector of each readable tag frontier of `deck`.
    fn tag_versions<'d>(&self, deck: &'d Deck) -> HashMap<&'d TagFrontier, VersionVector> {
        let doc = &self.doc;
        deck.tags
            .values()
            .filter_map(|tag| Some((&tag.frontier, doc.frontiers_to_vv(&held(doc, &tag.frontier)?)?)))
            .collect()
    }
}

/// Whether frontier `a` is strictly included in `b`; `false` for an unreadable one.
fn is_before(versions: &HashMap<&TagFrontier, VersionVector>, a: &TagFrontier, b: &TagFrontier) -> bool {
    match (versions.get(a), versions.get(b)) {
        (Some(a), Some(b)) => a.partial_cmp(b) == Some(Ordering::Less),
        _ => false,
    }
}

/// Whether the changes of `peer` over `counters` touch a container other than the `ignored`
/// roots, housekeeping commits (compactions, lifts) aside; an unreadable change counts.
fn changed_in(doc: &LoroDoc, peer: u64, counters: Range<Counter>, ignored: &[ContainerID]) -> bool {
    let mut at = counters.start;
    while at < counters.end {
        let Some(change) = doc.get_change(ID::new(peer, at)) else { return true };
        let len = Counter::try_from(change.len).unwrap_or(Counter::MAX);
        let end = change.id.counter.saturating_add(len).min(counters.end);
        if end <= at {
            return true;
        }
        if !change.message.as_deref().is_some_and(super::compact::is_housekeeping) {
            let Ok(len) = usize::try_from(end - at) else { return true };
            match doc.try_get_changed_containers_in(ID::new(peer, at), len) {
                Ok(changed) if changed.iter().all(|c| ignored.contains(c)) => {}
                Ok(_) | Err(_) => return true,
            }
        }
        at = end;
    }
    false
}

/// The current state frontier of `doc`, encoded.
pub(super) fn frontier(doc: &LoroDoc) -> TagFrontier {
    TagFrontier::from_trusted(doc.state_frontiers().encode())
}

/// A message about the tag `tag` (an id or a name, peer-controlled).
fn tag_issue(key: &'static str, tag: &str) -> Issue {
    Issue { slide: None, element: None, message: Message::new(key).arg("tag", peer_text(tag)) }
}

/// The tag stored at `id`, when the id and every field are well formed.
fn decode(map: &LoroMap, id: &str) -> Option<(TagId, Tag)> {
    let id = TagId::try_from(id.to_owned()).ok()?;
    let Some(ValueOrContainer::Value(LoroValue::Map(atom))) = map.get(id.as_str()) else {
        return None;
    };
    let Some(LoroValue::String(name)) = atom.get(NAME) else {
        return None;
    };
    let name = check_tag_name(name).ok().filter(|checked| checked.as_str() == name.as_str())?;
    let Some(LoroValue::String(date)) = atom.get(DATE) else {
        return None;
    };
    let date = crate::tag::rfc3339_utc(OffsetDateTime::parse(date, &Rfc3339).ok()?)?;
    let Some(LoroValue::Binary(frontier)) = atom.get(FRONTIER) else {
        return None;
    };
    let frontier = TagFrontier::new(frontier.to_vec())?;
    let bases = match atom.get(BASES) {
        None => BTreeSet::new(),
        Some(LoroValue::List(list)) if list.len() <= MAX_DATA => list
            .iter()
            .map(|v| match v {
                LoroValue::String(s) => BaseId::try_from(s.to_string()).ok(),
                _ => None,
            })
            .collect::<Option<_>>()?,
        Some(_) => return None,
    };
    Some((id, Tag { name, date, frontier, bases }))
}

/// The atom of `tag`.
fn encode(id: &TagId, tag: &Tag) -> Result<LoroValue, crate::error::ReplicaInner> {
    let date = tag.date.to_offset(UtcOffset::UTC).format(&Rfc3339).context(TagDateSnafu { id: id.as_str() })?;
    let bases: Vec<LoroValue> = tag.bases.iter().map(|b| LoroValue::from(b.as_str())).collect();
    let atom: HashMap<String, LoroValue> = HashMap::from([
        (NAME.to_owned(), LoroValue::from(tag.name.as_str())),
        (DATE.to_owned(), LoroValue::from(date)),
        (FRONTIER.to_owned(), LoroValue::Binary(tag.frontier.as_bytes().to_vec().into())),
        (BASES.to_owned(), LoroValue::from(bases)),
    ]);
    Ok(LoroValue::from(atom))
}
