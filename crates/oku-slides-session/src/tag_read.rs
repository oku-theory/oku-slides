//! Data read at a tag: the tag a versioned read names, and the deck as it was tagged.
//!
//! A read `AT (VERSION => …)` names its data by its current name: that resolves to its id, read
//! in the deck replayed at the tag ([`TagDecks`]), whatever its name was then. `PREVIOUS` is the
//! latest tag when anything outside the tags changed since it, else the one before
//! ([`oku_slides_core::DeckReplica::previous_tag`]), computed once per [`Versions`].
//!
//! A deck replayed at a frontier never changes: each is replayed once, kept while a tag has
//! its frontier and a query reads it. Replays are synchronous, as all session work: the host
//! runs it off the async runtime, and no lock is held across an await.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use oku_slides_core::{Deck, DeckReplica, OpError, Tag, TagFrontier, TagId, TagLookup};
use oku_slides_data::sql::{VersionRef, VersionedInput};
use oku_slides_data::{DataError, DataId};
use snafu::{IntoError, ResultExt};

use crate::error::PrepareSnafu;
use crate::{Result, Session};

/// Why a read at a tag has no data: built into a [`DataError`] by [`Fault::error`].
///
/// A query's key digests it ([`Fault::key_fields`]), so a query faulting for another reason
/// computes again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Fault {
    /// The data named `data` did not exist at the tag `tag`.
    MissingAtTag { data: String, tag: String },
    /// No tag has this name.
    TagUnknown(String),
    /// Several tags have this name.
    TagAmbiguous(String),
    /// The deck at this tag could not be replayed.
    TagUnreadable(String),
    /// `PREVIOUS` names no tag.
    NoPrevious,
    /// This query data, read at a tag, reads a version itself.
    Nested(String),
    /// This query data, read at a tag, cannot compute there.
    InputFailed(String),
    /// The data named `data` reads at the tag `tag` a base this copy of the deck lacks.
    BaseMissing { data: String, tag: String },
}

impl Fault {
    /// The fault as a query's key digests it: a stable name, then its strings.
    pub(crate) fn key_fields(&self) -> Vec<&str> {
        match self {
            Fault::MissingAtTag { data, tag } => vec!["missing-at-tag", data, tag],
            Fault::TagUnknown(tag) => vec!["tag-unknown", tag],
            Fault::TagAmbiguous(tag) => vec!["tag-ambiguous", tag],
            Fault::TagUnreadable(tag) => vec!["tag-unreadable", tag],
            Fault::NoPrevious => vec!["no-previous"],
            Fault::Nested(data) => vec!["nested", data],
            Fault::InputFailed(data) => vec!["input-failed", data],
            Fault::BaseMissing { data, tag } => vec!["base-missing", data, tag],
        }
    }

    /// The error a query reading at a tag fails with.
    pub(crate) fn error(&self) -> DataError {
        match self {
            Fault::MissingAtTag { data, tag } => DataError::query_missing_at_tag(data, tag),
            Fault::TagUnknown(tag) => DataError::query_tag_unknown(tag),
            Fault::TagAmbiguous(tag) => DataError::query_tag_ambiguous(tag),
            Fault::TagUnreadable(tag) => DataError::query_tag_unreadable(tag),
            Fault::NoPrevious => DataError::query_no_previous(),
            Fault::Nested(data) => DataError::query_nested_version(data),
            Fault::InputFailed(data) => DataError::query_input_failed(data),
            Fault::BaseMissing { data, tag } => DataError::query_base_missing(data, tag),
        }
    }
}

/// The decks replayed at a tag, by frontier: at most one per tag of the deck.
#[derive(Debug, Default)]
pub(crate) struct TagDecks {
    decks: BTreeMap<TagFrontier, Arc<Deck>>,
    /// The replays run, for tests.
    #[cfg(test)]
    pub(crate) replays: usize,
}

impl TagDecks {
    /// Forgets the decks of frontiers no tag of `deck` has any more.
    pub(crate) fn sync(&mut self, deck: &Deck) {
        self.decks.retain(|frontier, _| deck.tags.values().any(|tag| tag.frontier == *frontier));
    }

    /// Forgets the decks of frontiers `read` does not hold.
    pub(crate) fn keep_only<T>(&mut self, read: &BTreeMap<TagFrontier, T>) {
        self.decks.retain(|frontier, _| read.contains_key(frontier));
    }

    /// The deck at `tag`, replayed from `replica` unless kept.
    ///
    /// # Errors
    ///
    /// `data-query-tag-unreadable` when the replay fails (logged).
    pub(crate) fn deck(&mut self, replica: &DeckReplica, tag: &Tag) -> Result<Arc<Deck>, Fault> {
        if let Some(deck) = self.decks.get(&tag.frontier) {
            return Ok(Arc::clone(deck));
        }
        #[cfg(test)]
        {
            self.replays += 1;
        }
        let (deck, _) = replica.deck_at_frontier(&tag.frontier).map_err(|e| {
            tracing::warn!(tag = %tag.name, error = %oku_slides_platform::errors::one_line(&e), "tag not replayed");
            Fault::TagUnreadable(tag.name.clone())
        })?;
        let deck = Arc::new(deck);
        self.decks.insert(tag.frontier.clone(), Arc::clone(&deck));
        Ok(deck)
    }
}

/// The tags of a deck as its versioned reads resolve them; `PREVIOUS` computed once.
pub(crate) struct Versions<'a> {
    deck: &'a Deck,
    replica: &'a DeckReplica,
    previous: OnceCell<Option<TagId>>,
}

impl<'a> Versions<'a> {
    /// The versions of `deck`, whose history `replica` holds.
    pub(crate) fn new(deck: &'a Deck, replica: &'a DeckReplica) -> Self {
        Self { deck, replica, previous: OnceCell::new() }
    }

    /// The tag `at` names.
    ///
    /// # Errors
    ///
    /// A name no tag or several have, or `PREVIOUS` naming none.
    pub(crate) fn tag(&self, at: &VersionRef) -> Result<&'a Tag, Fault> {
        let id = match at {
            VersionRef::Tag(name) => match self.deck.tag_named(name) {
                Ok(id) => id.clone(),
                Err(TagLookup::Unknown) => return Err(Fault::TagUnknown(name.clone())),
                Err(TagLookup::Ambiguous) => return Err(Fault::TagAmbiguous(name.clone())),
            },
            VersionRef::Previous => {
                let previous = self.previous.get_or_init(|| self.replica.previous_tag(self.deck).cloned());
                previous.clone().ok_or(Fault::NoPrevious)?
            }
        };
        self.deck.tags.get(&id).ok_or(Fault::TagUnknown(id.as_str().to_owned()))
    }

    /// The tag `input` reads at, and the id its name has now.
    ///
    /// # Errors
    ///
    /// As [`Versions::tag`]; a name no data or several have now, as for a current read.
    pub(crate) fn resolve(&self, input: &VersionedInput) -> Result<(&'a Tag, DataId), Unresolved> {
        let tag = self.tag(&input.at)?;
        let named: Vec<&DataId> = self
            .deck
            .data
            .iter()
            .filter(|(_, data)| data.name.eq_ignore_ascii_case(&input.name))
            .map(|(id, _)| id)
            .collect();
        match named.as_slice() {
            [id] => Ok((tag, (*id).clone())),
            [] => Err(Unresolved::Unknown(input.name.clone())),
            _ => Err(Unresolved::Ambiguous(input.name.clone())),
        }
    }
}

/// Why a read at a tag does not resolve.
#[derive(Debug)]
pub(crate) enum Unresolved {
    /// The tag does not resolve.
    Fault(Fault),
    /// No data has this name now.
    Unknown(String),
    /// Several data have this name now.
    Ambiguous(String),
}

impl From<Fault> for Unresolved {
    fn from(fault: Fault) -> Self {
        Unresolved::Fault(fault)
    }
}

impl Session {
    /// The tag `at` names in the deck.
    ///
    /// # Errors
    ///
    /// As [`Versions::tag`], localized.
    pub(crate) fn tag_at(&self, at: &VersionRef) -> Result<Tag> {
        let versions = Versions::new(self.deck(), self.doc.sources.replica());
        versions.tag(at).cloned().map_err(|f| refused(&f))
    }

    /// The tag `input` reads at, and the id its name has now.
    ///
    /// # Errors
    ///
    /// As [`Versions::resolve`], localized.
    pub(crate) fn resolve_at(&self, input: &VersionedInput) -> Result<(Tag, DataId)> {
        let versions = Versions::new(self.deck(), self.doc.sources.replica());
        match versions.resolve(input) {
            Ok((tag, id)) => Ok((tag.clone(), id)),
            Err(Unresolved::Fault(fault)) => Err(refused(&fault)),
            Err(Unresolved::Unknown(name)) => Err(OpError::data_unknown_input(&name)).context(PrepareSnafu)?,
            Err(Unresolved::Ambiguous(name)) => Err(OpError::data_name_ambiguous(&name)).context(PrepareSnafu)?,
        }
    }
}

/// `fault` as a refused read.
pub(crate) fn refused(fault: &Fault) -> crate::SessionError {
    PrepareSnafu.into_error(OpError::from(fault.error())).into()
}

#[cfg(test)]
#[path = "tag_read_tests.rs"]
mod tag_read_tests;
