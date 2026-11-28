//! The tag ops: `tag_version` names the deck's current version, `remove_tag` drops a tag.
//!
//! A tag names the version before the op that makes it: `prepare_ops` stamps the replica
//! frontier, the date and the pinned bases; an external stamp is refused there, and an unstamped
//! op here. A tag is removed only while no query reads it, by name or through `PREVIOUS`.

use std::collections::BTreeSet;

use oku_slides_data::BaseId;
use oku_slides_data::limits::MAX_DATA;
use oku_slides_data::sql::{VersionRef, parse_query};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::error::{DuplicateIdSnafu, OpError, TagFault};
use crate::model::Deck;
use crate::tag::{MAX_TAG_FRONTIER_BYTES, MAX_TAGS, Tag, TagFrontier, TagId, TagLookup, check_tag_name, tag_name_key};

/// Query data named in `op-tag-in-use`; the others are counted only.
const NAMED_READERS: usize = 10;

/// What `prepare_ops` stamps on a `tag_version`: the new tag's id, date, frontier and bases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagStamp {
    /// Id of the new tag, drawn against the deck's tags.
    pub id: TagId,
    /// When the tag is made, by the host clock.
    #[serde(with = "time::serde::rfc3339")]
    pub date: OffsetDateTime,
    /// The replica frontier before the op.
    pub frontier: TagFrontier,
    /// The bases of the deck's manual data, which the tag pins.
    pub bases: BTreeSet<BaseId>,
}

impl TagStamp {
    /// The stamp of a new tag of `deck`: `id`, `date` in UTC, `frontier`, and the bases of
    /// the deck's manual data.
    pub(crate) fn of(deck: &Deck, id: TagId, date: OffsetDateTime, frontier: TagFrontier) -> Self {
        TagStamp { id, date: date.to_offset(time::UtcOffset::UTC), frontier, bases: deck.manual_bases() }
    }
}

/// `tag_version`: adds the tag `name` with its stamp.
pub(super) fn tag_version(deck: &mut Deck, name: &str, stamp: Option<TagStamp>) -> Result<(), OpError> {
    let stamp = stamp.ok_or(TagFault::Unstamped)?;
    let name = check_tag_name(name)?;
    if deck.tag_named(&name) != Err(TagLookup::Unknown) {
        return Err(TagFault::Duplicate { name }.into());
    }
    if deck.tags.len() >= MAX_TAGS {
        return Err(TagFault::TooMany { max: MAX_TAGS }.into());
    }
    if stamp.frontier.as_bytes().len() > MAX_TAG_FRONTIER_BYTES || stamp.bases.len() > MAX_DATA {
        return Err(TagFault::TooLarge.into());
    }
    if deck.tags.contains_key(&stamp.id) {
        return Err(DuplicateIdSnafu { id: stamp.id.as_str() }.build().into());
    }
    let TagStamp { id, date, frontier, bases } = stamp;
    deck.tags.insert(id, Tag { name, date, frontier, bases });
    Ok(())
}

/// `remove_tag`: drops the tag `id`, refused while a query reads it.
pub(super) fn remove_tag(deck: &mut Deck, id: &TagId) -> Result<(), OpError> {
    let Some(tag) = deck.tags.get(id) else {
        return Err(TagFault::Missing { tag: id.as_str().to_owned() }.into());
    };
    let key = tag_name_key(&tag.name);
    let reads = |at: &VersionRef| match at {
        VersionRef::Previous => true,
        VersionRef::Tag(name) => tag_name_key(name) == key,
    };
    let readers: Vec<&str> = deck
        .data
        .values()
        .filter(|d| {
            let query = d.sql().and_then(|sql| parse_query(sql).ok());
            query.is_some_and(|q| q.versioned_inputs().iter().any(|v| reads(&v.at)))
        })
        .map(|d| d.name.as_str())
        .collect();
    if !readers.is_empty() {
        let more = readers.len().saturating_sub(NAMED_READERS);
        let data = readers.into_iter().take(NAMED_READERS).map(str::to_owned).collect();
        return Err(TagFault::InUse { tag: tag.name.clone(), data, more }.into());
    }
    deck.tags.remove(id);
    Ok(())
}

#[cfg(test)]
#[path = "tag_tests.rs"]
mod tag_tests;
