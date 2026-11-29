//! The keys of the deck's queries, and of the query data they read at a tag.
//!
//! A current input is keyed as before. A read at a tag (`AT (VERSION => …)`, a frame of the
//! engine query) is keyed by the tag's frontier, the data id and the data's key in the deck
//! replayed at the tag: a manual data's [`manual_key`], or a query data's key computed there, a
//! job at the tag. A query at a tag that reads a version itself is never computed: its reader
//! fails with `data-query-nested-version`. A manual data read at a tag over a base the deck
//! does not know (`SourceBundle::bases`) fails its reader with `data-query-base-missing`, never
//! as empty rows. A fault ([`Fault`]) is part of the key.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use oku_slides_core::{Deck, DeckReplica, QueryFault, TagFrontier};
use oku_slides_data::sql::{VersionedInput, parse_query};
use oku_slides_data::{BaseId, DataId, Table};
use oku_slides_render_worker::engine_version;
use sha2::{Digest, Sha256};

use super::ResultKey;
use crate::tag_read::{Fault, TagDecks, Unresolved, Versions};

/// What a query reads: a data of its own deck, or one at a tag's version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Input {
    /// A data of the deck the query is computed in.
    Current(DataId),
    /// The data `data` in the deck tagged at `frontier`.
    AtTag { frontier: TagFrontier, data: DataId },
}

impl Input {
    /// Where the input's data is, from a query computed at `at`, and its id.
    pub(super) fn target<'a>(&'a self, at: Option<&'a TagFrontier>) -> (Option<&'a TagFrontier>, &'a DataId) {
        match self {
            Input::Current(id) => (at, id),
            Input::AtTag { frontier, data } => (Some(frontier), data),
        }
    }
}

/// A query of the deck as it computes: its key, and the data it reads by name or frame.
pub(crate) struct Keyed {
    pub(crate) key: ResultKey,
    pub(crate) inputs: Vec<(String, Input)>,
    /// Why it cannot compute, known before it runs.
    pub(crate) fault: Option<Fault>,
}

/// A deck's queries that are not broken, in compute order, each keyed; `None` while an input
/// has no key (a broken query, or a name two data share).
pub(crate) type Order = Vec<(DataId, Option<Keyed>)>;

/// The queries of a deck, and those its reads at a tag need computed there.
pub(super) struct Planned {
    pub(super) current: Order,
    /// By tag frontier: the deck replayed there, and the queries needed in it, in order.
    pub(super) tags: BTreeMap<TagFrontier, (Arc<Deck>, Order)>,
}

/// A deck's [`Planned`] queries, built once per revision of the deck and shared.
pub(super) struct Plan<'d> {
    deck: &'d Deck,
    planned: Arc<Planned>,
}

impl std::ops::Deref for Plan<'_> {
    type Target = Planned;

    fn deref(&self) -> &Planned {
        &self.planned
    }
}

impl<'d> Plan<'d> {
    /// The plan `planned` of `deck`.
    pub(super) fn new(deck: &'d Deck, planned: Arc<Planned>) -> Self {
        Self { deck, planned }
    }

    /// The deck queries at `at` are computed in.
    pub(super) fn deck(&self, at: Option<&TagFrontier>) -> Option<&Deck> {
        match at {
            None => Some(self.deck),
            Some(frontier) => self.tags.get(frontier).map(|(deck, _)| &**deck),
        }
    }

    /// The key of the query `id` at `at`, when it has one.
    pub(super) fn key(&self, at: Option<&TagFrontier>, id: &DataId) -> Option<ResultKey> {
        let order = match at {
            None => &self.current,
            Some(frontier) => &self.tags.get(frontier)?.1,
        };
        order.iter().find(|(query, _)| query == id).and_then(|(_, keyed)| keyed.as_ref()).map(|k| k.key)
    }
}

/// The plan of `deck`, whose history `replica` holds and which knows the bases `known`; tag
/// decks replayed through `decks`.
pub(super) fn plan(deck: &Deck, replica: &DeckReplica, decks: &mut TagDecks, known: &BTreeSet<BaseId>) -> Planned {
    decks.sync(deck);
    let versions = Versions::new(deck, replica);
    let mut full: BTreeMap<TagFrontier, (Arc<Deck>, Order)> = BTreeMap::new();
    let mut needed: BTreeSet<(TagFrontier, DataId)> = BTreeSet::new();
    // Computed once per tag deck, on its first unkeyed read.
    let mut broken_at: BTreeMap<TagFrontier, BTreeMap<DataId, QueryFault>> = BTreeMap::new();
    let mut at_tag = |input: &VersionedInput| -> Result<Option<(Input, ResultKey)>, Fault> {
        let (tag, id) = match versions.resolve(input) {
            Ok(resolved) => resolved,
            Err(Unresolved::Fault(fault)) => return Err(fault),
            // As a current read of such a name, the query waits: validation reports the name.
            Err(Unresolved::Unknown(_) | Unresolved::Ambiguous(_)) => return Ok(None),
        };
        let (tag_deck, order) = if let Some(found) = full.get(&tag.frontier) {
            found
        } else {
            let tag_deck = decks.deck(replica, tag)?;
            let order = keyed_in(&tag_deck, Reads::Tagged { tag: &tag.name, known });
            full.entry(tag.frontier.clone()).or_insert((tag_deck, order))
        };
        let name = || deck.data.get(&id).map_or_else(|| input.name.clone(), |d| d.name.clone());
        let Some(data) = tag_deck.data.get(&id) else {
            return Err(Fault::MissingAtTag { data: name(), tag: tag.name.clone() });
        };
        let key = match data.table() {
            Some(table) if !base_known(table, known) => {
                return Err(Fault::BaseMissing { data: name(), tag: tag.name.clone() });
            }
            Some(table) => manual_key(table),
            None => match order.iter().find(|(query, _)| *query == id) {
                Some((_, Some(Keyed { fault: Some(fault), .. }))) => return Err(fault.clone()),
                Some((_, Some(keyed))) => {
                    needed.insert((tag.frontier.clone(), id.clone()));
                    keyed.key
                }
                _ => {
                    let broken = broken_at.entry(tag.frontier.clone()).or_insert_with(|| tag_deck.query_order().broken);
                    let at = AtTagDeck { deck: tag_deck, order, broken, tag: &tag.name };
                    return Err(unkeyed(&at, &id, deck));
                }
            },
        };
        let key = digest(&[tag.frontier.as_bytes(), id.as_str().as_bytes(), &key.0]);
        Ok(Some((Input::AtTag { frontier: tag.frontier.clone(), data: id }, key)))
    };
    let current = keyed_in(deck, Reads::Now(&mut at_tag));
    decks.keep_only(&full);
    let mut tags = BTreeMap::new();
    for (frontier, (tag_deck, order)) in full {
        let mut want: BTreeSet<DataId> =
            needed.iter().filter(|(at, _)| *at == frontier).map(|(_, id)| id.clone()).collect();
        // Inputs come first in compute order: walked backwards, a reader adds its inputs.
        for (id, keyed) in order.iter().rev() {
            let Some(keyed) = keyed.as_ref().filter(|_| want.contains(id)) else { continue };
            for (_, input) in &keyed.inputs {
                if let Input::Current(input) = input
                    && tag_deck.data.get(input).is_some_and(|d| d.sql().is_some())
                {
                    want.insert(input.clone());
                }
            }
        }
        // Kept even with no query needed: a manual data read there is read in its deck.
        let order: Order = order.into_iter().filter(|(id, _)| want.contains(id)).collect();
        tags.insert(frontier, (tag_deck, order));
    }
    Planned { current, tags }
}

/// A deck at a tag as [`unkeyed`] reads it: its keys and broken queries.
pub(crate) struct AtTagDeck<'a> {
    /// The session's deck replayed at the tag.
    pub(crate) deck: &'a Deck,
    /// Its queries keyed by [`keyed_in`].
    pub(crate) order: &'a Order,
    /// Its broken queries, from [`Deck::query_order`].
    pub(crate) broken: &'a BTreeMap<DataId, QueryFault>,
    /// The tag's name.
    pub(crate) tag: &'a str,
}

/// Why the query data `id` has no key at the tag `at`.
///
/// A query broken there says how; one reading a version is nested; else the first input (in
/// name order) leaving it unkeyed says why, a query input following the same rule. Data are
/// named as `now`, the session's deck, names them, else as the tag's deck does; a name neither
/// has stays as the query writes it, lowercased.
pub(crate) fn unkeyed(at: &AtTagDeck<'_>, id: &DataId, now: &Deck) -> Fault {
    let AtTagDeck { deck, order, broken, tag } = *at;
    let mut names: HashMap<String, Vec<&DataId>> = HashMap::new();
    for (data_id, data) in &deck.data {
        names.entry(data.name.to_ascii_lowercase()).or_default().push(data_id);
    }
    let keyed: BTreeSet<&DataId> = order.iter().filter(|(_, k)| k.is_some()).map(|(q, _)| q).collect();
    let mut seen = BTreeSet::new();
    let mut id = id.clone();
    loop {
        let name = named(deck, &id, now);
        if !seen.insert(id.clone()) {
            tracing::error!(data = %name, tag, "query inputs loop at a tag outside the cycles found");
            return Fault::InputFailed(name);
        }
        let Some(sql) = deck.data.get(&id).and_then(|d| d.sql()) else {
            tracing::error!(data = %name, tag, "unkeyed data at a tag is no query there");
            return Fault::InputFailed(name);
        };
        let tag = tag.to_owned();
        match broken.get(&id) {
            Some(QueryFault::MissingInput(input)) => {
                return Fault::MissingAtTag { data: cased(input, deck, now), tag };
            }
            Some(QueryFault::Cycle) => return Fault::CycleAtTag { data: name, tag },
            Some(QueryFault::Invalid(_)) => return Fault::InvalidAtTag { data: name, tag, sql: sql.to_owned() },
            Some(QueryFault::UnknownTag(_) | QueryFault::AmbiguousTag(_) | QueryFault::NoPrevious) => {
                return Fault::Nested(name);
            }
            // `QueryFault` is non-exhaustive: a variant added later lands here until named above.
            Some(other) => {
                tracing::error!(data = %name, tag, fault = ?other, "query broken at a tag for an unknown fault");
                return Fault::InputFailed(name);
            }
            None => {}
        }
        // Not broken, the query parses: `query_order` breaks the others as invalid.
        let Ok(query) = parse_query(sql) else {
            return Fault::InvalidAtTag { data: name, tag, sql: sql.to_owned() };
        };
        if !query.versioned_inputs().is_empty() {
            return Fault::Nested(name);
        }
        let mut next = None;
        for input in query.inputs() {
            match names.get(&input).map(Vec::as_slice).unwrap_or_default() {
                [] => return Fault::MissingAtTag { data: cased(&input, deck, now), tag },
                [only] if deck.data.get(*only).is_some_and(|d| d.sql().is_some()) && !keyed.contains(only) => {
                    next = Some((*only).clone());
                    break;
                }
                [_] => {}
                [_, ..] => return Fault::AmbiguousAtTag { name: cased(&input, deck, now), tag },
            }
        }
        let Some(input) = next else {
            tracing::error!(data = %name, tag, "query unkeyed at a tag for no known fault");
            return Fault::InputFailed(name);
        };
        id = input;
    }
}

/// The name of the data `id` of `deck` as `now` names it, else as `deck` does.
fn named(deck: &Deck, id: &DataId, now: &Deck) -> String {
    let data = now.data.get(id).or_else(|| deck.data.get(id));
    data.map_or_else(|| id.as_str().to_owned(), |d| d.name.clone())
}

/// The name `input` (lowercased) as a data of `now` writes it, else one of `deck`, else as is.
fn cased(input: &str, deck: &Deck, now: &Deck) -> String {
    let mut data = now.data.values().chain(deck.data.values());
    data.find(|d| d.name.eq_ignore_ascii_case(input)).map_or_else(|| input.to_owned(), |d| d.name.clone())
}

/// Whether the base `table` reads, if any, is among `known`.
fn base_known(table: &Table, known: &BTreeSet<BaseId>) -> bool {
    table.base.as_ref().is_none_or(|b| known.contains(&b.id))
}

/// Resolves and keys a read at a tag; `None` for a name no data or several have now.
type AtTag<'f> = &'f mut dyn FnMut(&VersionedInput) -> Result<Option<(Input, ResultKey)>, Fault>;

/// The deck [`keyed_in`] keys, and how its reads resolve.
pub(crate) enum Reads<'f> {
    /// The session's deck: a read at a tag resolves through the closure.
    Now(AtTag<'f>),
    /// The deck tagged `tag`: a query reading a version is [`Fault::Nested`], one reading a
    /// faulted query inherits its fault, one reading a manual data over a base not in `known`
    /// is [`Fault::BaseMissing`].
    Tagged { tag: &'f str, known: &'f BTreeSet<BaseId> },
}

/// `deck`'s queries keyed in compute order, as `reads` says.
pub(crate) fn keyed_in(deck: &Deck, mut reads: Reads<'_>) -> Order {
    let mut names: HashMap<String, Vec<&DataId>> = HashMap::new();
    for (id, data) in &deck.data {
        names.entry(data.name.to_ascii_lowercase()).or_default().push(id);
    }
    let engine = engine_version();
    let mut keys: BTreeMap<DataId, (ResultKey, Option<Fault>)> = BTreeMap::new();
    let mut out = Vec::new();
    for id in deck.query_order().order {
        let Some(data) = deck.data.get(&id) else { continue };
        let Some(sql) = data.sql() else { continue };
        // In the order, a query parses: `query_order` breaks the others.
        let Ok(query) = parse_query(sql) else { continue };
        let mut fault = None;
        let mut inputs = Vec::new();
        let mut pairs: Vec<(String, ResultKey)> = Vec::new();
        for name in query.inputs() {
            let Some([input]) = names.get(&name).map(Vec::as_slice) else { break };
            let tagged = matches!(reads, Reads::Tagged { .. });
            let key = match deck.data.get(*input).and_then(|d| Some((&d.name, d.table()?))) {
                Some((name, table)) => {
                    if let Reads::Tagged { tag, known } = &reads
                        && fault.is_none()
                        && !base_known(table, known)
                    {
                        fault = Some(Fault::BaseMissing { data: name.clone(), tag: (*tag).to_owned() });
                    }
                    Some(manual_key(table))
                }
                None => keys.get(*input).map(|(key, inherited)| {
                    if tagged && fault.is_none() {
                        fault.clone_from(inherited);
                    }
                    *key
                }),
            };
            let Some(key) = key else { break };
            pairs.push((name.clone(), key));
            inputs.push((name, Input::Current((*input).clone())));
        }
        let mut whole = pairs.len() == query.inputs().len();
        // The frames `Query::for_engine` names, in the same order.
        for (i, read) in query.versioned_inputs().iter().enumerate() {
            let Reads::Now(at_tag) = &mut reads else {
                fault.get_or_insert_with(|| Fault::Nested(data.name.clone()));
                break;
            };
            if !whole || fault.is_some() {
                break;
            }
            match at_tag(read) {
                Ok(Some((input, key))) => {
                    let frame = format!("__at_{i}");
                    pairs.push((frame.clone(), key));
                    inputs.push((frame, input));
                }
                Ok(None) => {
                    whole = false;
                    break;
                }
                Err(error) => fault = Some(error),
            }
        }
        let keyed = whole.then(|| {
            let mut fields: Vec<&[u8]> = vec![engine.as_bytes(), sql.as_bytes()];
            for (name, key) in &pairs {
                fields.push(name.as_bytes());
                fields.push(&key.0);
            }
            if let Some(fault) = &fault {
                fields.extend(fault.key_fields().into_iter().map(str::as_bytes));
            }
            let key = digest(&fields);
            keys.insert(id.clone(), (key, fault.clone()));
            Keyed { key, inputs, fault }
        });
        out.push((id, keyed));
    }
    out
}

/// A manual data's key: its base id and its overlay (columns, rows and cells) as JSON.
pub(super) fn manual_key(table: &Table) -> ResultKey {
    let base = table.base.as_ref().map(|b| b.id.hex()).unwrap_or_default();
    let overlay = Table { generation: String::new(), epoch: String::new(), base: None, ..table.clone() };
    let json = serde_json::to_vec(&overlay).unwrap_or_else(|e| {
        // A table always serializes; the error text still keys it apart from any other.
        tracing::error!(error = %e, "data overlay not serialized for its key");
        e.to_string().into_bytes()
    });
    digest(&[base.as_bytes(), &json])
}

/// sha256 of `fields`, each prefixed by its length.
fn digest(fields: &[&[u8]]) -> ResultKey {
    let mut hasher = Sha256::new();
    for field in fields {
        hasher.update(u64::try_from(field.len()).unwrap_or(u64::MAX).to_le_bytes());
        hasher.update(field);
    }
    ResultKey(hasher.finalize().into())
}

#[cfg(test)]
#[path = "derived_keys_tests.rs"]
mod derived_keys_tests;
