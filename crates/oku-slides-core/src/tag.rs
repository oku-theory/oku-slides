//! Tags: a named version of the deck, a replica frontier with the bases it pins.
//!
//! A tag lives in the replica's `tags` root ([`crate::DeckReplica`]); its frontier points
//! into the replica's own history, so a copy that lacks it reports the tag unreadable.

use std::collections::BTreeSet;

use oku_slides_data::limits::MAX_DATA;
use oku_slides_data::{BaseId, DataError, DataId};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::{OffsetDateTime, UtcOffset};

use crate::error::{OpError, TagNameSnafu};
use crate::model::Deck;

/// Most tags in a deck; a replica read keeps the first ones by id.
pub const MAX_TAGS: usize = 256;

/// Most bytes of an encoded tag frontier.
pub const MAX_TAG_FRONTIER_BYTES: usize = 4096;

/// Most characters of a tag name, once trimmed.
pub const MAX_TAG_NAME_CHARS: usize = 100;

/// Id of a tag in its deck: the same form as a [`DataId`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TagId(String);

impl TagId {
    /// The id as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Lets a map keyed by `TagId` be read with a `&str`; consistent with the derived order.
impl std::borrow::Borrow<str> for TagId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for TagId {
    type Error = DataError;

    fn try_from(id: String) -> Result<Self, DataError> {
        DataId::try_from(id).map(|id| TagId(id.into()))
    }
}

impl From<TagId> for String {
    fn from(id: TagId) -> String {
        id.0
    }
}

/// JSON schema: a string holding a valid id.
impl JsonSchema for TagId {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "TagId".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "string", "pattern": "^[A-Za-z0-9_-]{1,64}$" })
    }
}

/// A replica frontier, as `Frontiers::encode` writes it; hexadecimal in JSON.
///
/// Its bytes are untrusted: they are only ever decoded to be checked against the oplog.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TagFrontier(Vec<u8>);

impl TagFrontier {
    /// The frontier of `bytes`, or `None` past [`MAX_TAG_FRONTIER_BYTES`].
    #[must_use]
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        (bytes.len() <= MAX_TAG_FRONTIER_BYTES).then_some(Self(bytes))
    }

    /// The frontier a replica encodes from its own state, which needs no bound check.
    pub(crate) fn from_trusted(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The encoded frontier.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Serialize for TagFrontier {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&hex::encode(&self.0))
    }
}

impl<'de> Deserialize<'de> for TagFrontier {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let text = oku_slides_data::bounded::string::<D, { 2 * MAX_TAG_FRONTIER_BYTES }>(d)?;
        let bytes = hex::decode(text).map_err(D::Error::custom)?;
        Self::new(bytes).ok_or_else(|| D::Error::custom("tag frontier too long"))
    }
}

/// JSON schema: an even run of hexadecimal characters.
impl JsonSchema for TagFrontier {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "TagFrontier".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "string", "pattern": "^([0-9a-f]{2}){0,4096}$" })
    }
}

/// A named version of the deck.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Tag {
    /// Name shown to the user, checked by [`check_tag_name`] and stored trimmed.
    #[serde(deserialize_with = "name")]
    pub name: String,
    /// When the tag was set, in UTC; RFC 3339 in JSON.
    #[serde(serialize_with = "time::serde::rfc3339::serialize", deserialize_with = "utc")]
    #[schemars(with = "String")]
    pub date: OffsetDateTime,
    /// The replica version the tag names.
    pub frontier: TagFrontier,
    /// The bases the tagged version reads, kept with the deck; at most [`MAX_DATA`].
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty", deserialize_with = "bases")]
    pub bases: BTreeSet<BaseId>,
}

/// A valid tag name, already trimmed: the replica drops any other on read.
fn name<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde::de::Error;
    let name = oku_slides_data::bounded::string::<D, { 4 * MAX_TAG_NAME_CHARS }>(d)?;
    match check_tag_name(&name) {
        Ok(checked) if checked == name => Ok(name),
        _ => Err(D::Error::custom(OpError::from(TagNameSnafu { name: &name }.build()))),
    }
}

/// An RFC 3339 date, brought to UTC.
fn utc<'de, D: Deserializer<'de>>(d: D) -> Result<OffsetDateTime, D::Error> {
    use serde::de::{Error, Unexpected};
    let date = time::serde::rfc3339::deserialize(d)?;
    rfc3339_utc(date).ok_or_else(|| {
        D::Error::invalid_value(
            Unexpected::Other("a date out of range in UTC"),
            &"an RFC 3339 date, years 0 to 9999 in UTC",
        )
    })
}

/// `date` in UTC, when its UTC form is still RFC 3339 (years 0 to 9999): a tag's date is
/// shown and written back in it.
pub(crate) fn rfc3339_utc(date: OffsetDateTime) -> Option<OffsetDateTime> {
    let utc = date.checked_to_offset(UtcOffset::UTC)?;
    utc.format(&time::format_description::well_known::Rfc3339).ok().map(|_| utc)
}

/// At most [`MAX_DATA`] bases.
fn bases<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeSet<BaseId>, D::Error> {
    oku_slides_data::bounded::vec::<D, BaseId, { MAX_DATA }>(d).map(BTreeSet::from_iter)
}

/// The trimmed `name`, when it is a valid tag name: 1 to [`MAX_TAG_NAME_CHARS`]
/// characters, none a control character.
///
/// # Errors
///
/// `op-tag-name` ([`crate::OpErrorKind::TagName`]) for any other name.
pub fn check_tag_name(name: &str) -> Result<String, OpError> {
    let trimmed = name.trim();
    let chars = trimmed.chars().count();
    if (1..=MAX_TAG_NAME_CHARS).contains(&chars) && !trimmed.chars().any(char::is_control) {
        Ok(trimmed.to_owned())
    } else {
        Err(TagNameSnafu { name }.build().into())
    }
}

/// The key two tag names share when they are equal ignoring case.
#[must_use]
pub fn tag_name_key(name: &str) -> String {
    name.to_lowercase()
}

/// Why a tag name finds no single tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagLookup {
    /// No tag has the name.
    Unknown,
    /// Several tags have it, as a merge may leave them.
    Ambiguous,
}

impl Deck {
    /// The bases the deck's manual data read now.
    #[must_use]
    pub fn manual_bases(&self) -> BTreeSet<BaseId> {
        self.data.values().filter_map(|d| d.table()?.base.as_ref().map(|b| b.id.clone())).collect()
    }

    /// The bases the deck's tags pin: the union of every tag's `bases`.
    #[must_use]
    pub fn pinned_bases(&self) -> BTreeSet<BaseId> {
        self.tags.values().flat_map(|tag| tag.bases.iter().cloned()).collect()
    }

    /// The names of the tags pinning one of `bases`, in tag id order.
    #[must_use]
    pub fn tags_pinning(&self, bases: &BTreeSet<BaseId>) -> Vec<&str> {
        let pins = |tag: &&Tag| !tag.bases.is_disjoint(bases);
        self.tags.values().filter(pins).map(|tag| tag.name.as_str()).collect()
    }

    /// The tag named `name`, case ignored.
    ///
    /// # Errors
    ///
    /// [`TagLookup::Unknown`] when no tag has the name, [`TagLookup::Ambiguous`] when several do.
    pub fn tag_named(&self, name: &str) -> Result<&TagId, TagLookup> {
        let key = tag_name_key(name);
        let mut found = self.tags.iter().filter(|(_, tag)| tag_name_key(&tag.name) == key).map(|(id, _)| id);
        match (found.next(), found.next()) {
            (Some(id), None) => Ok(id),
            (None, _) => Err(TagLookup::Unknown),
            (Some(_), Some(_)) => Err(TagLookup::Ambiguous),
        }
    }

    /// The tag `PREVIOUS` reads: the latest tag T0, or, when nothing outside the tags changed
    /// since T0, the next tag in the same order (causal, then date, then id) once T0 is set
    /// aside, which may be a tag concurrent with T0. `None` without tags, or with T0 alone and
    /// nothing changed.
    ///
    /// Latest is causal: a tag no other tag's frontier strictly includes, per `before(a, b)`
    /// (frontier `a` strictly included in `b`); among those, the latest date, then the greater
    /// id. Core has no history to compare frontiers with: the caller, holding the replica,
    /// answers `before` and `current_changed_since`.
    pub fn previous_tag(
        &self,
        before: impl Fn(&TagFrontier, &TagFrontier) -> bool,
        current_changed_since: impl Fn(&TagFrontier) -> bool,
    ) -> Option<&TagId> {
        let all: Vec<_> = self.tags.iter().collect();
        let (t0, tag) = latest(&all, &before)?;
        if current_changed_since(&tag.frontier) {
            return Some(t0);
        }
        let rest: Vec<_> = all.iter().filter(|(id, _)| *id != t0).copied().collect();
        latest(&rest, &before).map(|(id, _)| id)
    }
}

/// The causally latest of `tags`, ties by date then id (see [`Deck::previous_tag`]).
///
/// One pass keeps the tags no tag seen so far includes: `before` is a strict partial order
/// (an unreadable frontier is before no other, and none before it), so a tag dropped stays
/// included in a kept one, tags of equal frontiers are all kept, and a linear history compares
/// each tag about twice.
fn latest<'a>(
    tags: &[(&'a TagId, &'a Tag)],
    before: &impl Fn(&TagFrontier, &TagFrontier) -> bool,
) -> Option<(&'a TagId, &'a Tag)> {
    let mut maxima: Vec<(&'a TagId, &'a Tag)> = Vec::new();
    for &(id, tag) in tags {
        if maxima.iter().any(|(_, kept)| before(&tag.frontier, &kept.frontier)) {
            continue;
        }
        maxima.retain(|(_, kept)| !before(&kept.frontier, &tag.frontier));
        maxima.push((id, tag));
    }
    maxima.into_iter().max_by_key(|(id, tag)| (tag.date, *id))
}

#[cfg(test)]
#[path = "tag_tests.rs"]
mod tag_tests;
