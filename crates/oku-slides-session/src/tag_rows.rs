//! A data as it was at a tag, its result computed there on demand.
//!
//! A manual data reads as tagged. A query data reads as its ready result at the tag when a
//! query reading it there computed one; else its result, and those of the query data it reads,
//! are computed for the read ([`AtTag::Compute`]): taken under the lock, run in the query worker
//! with none ([`Compute::run`]), their leases dropped once read, nothing stored. A query that
//! cannot compute there fails the read with its own error, not as a missing result.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

use oku_slides_core::{Deck, OpError, QueryFault, Tag, TagId};
use oku_slides_data::sql::{EngineQuery, VersionRef, parse_query};
use oku_slides_data::{BaseId, Data, DataId, Dataset};
use oku_slides_platform::bases::BaseStore;
use oku_slides_render_worker::DataWorker;
use snafu::{IntoError, ResultExt};

use crate::data_read::RowsRead;
use crate::derived::{Input, Reads, keyed_in, release, result_data, run_query};
use crate::error::PrepareSnafu;
use crate::tag_read::{Fault, refused};
use crate::{Result, Session};

/// A data as it was at a tag.
#[derive(Debug)]
pub(crate) enum AtTag {
    /// A data entered by hand, as tagged.
    Data(Arc<Data>),
    /// A query data, as its ready result at the tag.
    Result(Arc<Data>),
    /// A query data whose result at the tag is computed for this read.
    Compute(Compute),
}

/// The queries to compute at a tag for one read, its target last.
#[derive(Debug)]
pub(crate) struct Compute {
    /// The target's inputs to compute first, in compute order.
    inputs: Vec<Step>,
    target: Step,
}

/// One query computed at a tag: the tagged data, its engine query and what it reads.
#[derive(Debug)]
struct Step {
    id: DataId,
    data: Arc<Data>,
    query: EngineQuery,
    reads: Vec<(String, Feed)>,
}

/// An input of a [`Step`]: a data at hand, or the result of an earlier step.
#[derive(Debug)]
enum Feed {
    Ready(Arc<Data>),
    Step(DataId),
}

/// The leases the results of a [`Compute`] hold on their bases, dropped with it.
#[derive(Debug)]
pub(crate) struct Leases {
    store: BaseStore,
    ids: Vec<BaseId>,
}

impl Drop for Leases {
    fn drop(&mut self) {
        for id in &self.ids {
            release(&self.store, id);
        }
    }
}

impl Compute {
    /// The target's result, computed in `worker`, and the leases to keep while it is read.
    ///
    /// Blocking: call it with no session lock held.
    ///
    /// # Errors
    ///
    /// A query's refusal or failure, or its worker lost.
    pub(crate) fn run(self, worker: &DataWorker, store: &BaseStore) -> Result<(Arc<Data>, Leases)> {
        let mut leases = Leases { store: store.clone(), ids: Vec::new() };
        let mut done: BTreeMap<DataId, Arc<Data>> = BTreeMap::new();
        for step in self.inputs {
            let result = step.run(worker, &done, &mut leases)?;
            done.insert(step.id, result);
        }
        let result = self.target.run(worker, &done, &mut leases)?;
        Ok((result, leases))
    }
}

impl Step {
    /// The step's result, its inputs taken from `done`; its lease added to `leases`.
    fn run(&self, worker: &DataWorker, done: &BTreeMap<DataId, Arc<Data>>, leases: &mut Leases) -> Result<Arc<Data>> {
        let mut inputs = Vec::with_capacity(self.reads.len());
        for (name, feed) in &self.reads {
            let data = match feed {
                Feed::Ready(data) => Arc::clone(data),
                // Computed before: steps run in compute order.
                Feed::Step(id) => Arc::clone(done.get(id).ok_or_else(|| refused(&Fault::InputFailed(name.clone())))?),
            };
            inputs.push((name.clone(), data));
        }
        let out = run_query(worker, &self.query, &inputs).into_result().map_err(OpError::from).context(PrepareSnafu)?;
        leases.ids.push(out.base.id.clone());
        Ok(result_data(&self.data, &out.table()))
    }
}

/// A read of rows of a data as it was at a tag, taken from the session to run with no lock held.
#[derive(Debug)]
pub struct TagRead(Read);

#[derive(Debug)]
enum Read {
    /// A data at hand: its rows read as any data's.
    Rows(Arc<Data>, RowsRead),
    /// A query data computed for the read, then read through `reader`.
    Compute { compute: Compute, id: DataId, columns: usize, span: (Range<usize>, usize), workers: Workers },
}

/// The query worker, the read worker and the store their results' bases live in.
#[derive(Debug)]
struct Workers {
    runner: Arc<DataWorker>,
    reader: Arc<DataWorker>,
    store: BaseStore,
}

impl TagRead {
    /// The data as tagged (a query data as its result there) and its rows read.
    ///
    /// Blocking: call it with no session lock held. A result computed for it is not kept.
    ///
    /// # Errors
    ///
    /// A query's refusal or failure, or the read's.
    pub fn run(self) -> Result<(Arc<Data>, Dataset)> {
        match self.0 {
            Read::Rows(data, read) => Ok((data, read.run()?)),
            Read::Compute { compute, id, columns, span: (rows, max_chars), workers } => {
                let (data, _leases) = compute.run(&workers.runner, &workers.store)?;
                let first = Some(first_columns(&data, columns));
                let read = RowsRead::of_result(&id, Arc::clone(&data), first, rows, max_chars, workers.reader);
                Ok((data, read.run()?))
            }
        }
    }
}

/// The ids of the first `columns` columns of `data`.
pub(crate) fn first_columns(data: &Data, columns: usize) -> Vec<String> {
    data.table().map_or(&[][..], |t| &t.columns).iter().take(columns).map(|c| c.id.clone()).collect()
}

/// A tag of the deck as `tags_list` shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagListed {
    /// The tag's id, which `remove_tag` takes.
    pub id: TagId,
    /// The tag: its name, date, frontier and bases.
    pub tag: Tag,
    /// Whether the tag's frontier is held in this copy's history; `false`: its history is missing here.
    pub readable: bool,
    /// Whether `PREVIOUS` resolves to this tag now.
    pub previous: bool,
}

impl Session {
    /// The deck's tags in causal order, then date, then id, each with whether its history is
    /// held here and whether `PREVIOUS` is it. Replays nothing: a read at a tag may still fail.
    #[must_use]
    pub fn tags_listed(&self) -> Vec<TagListed> {
        let deck = self.deck();
        let replica = self.doc.sources.replica();
        let previous = replica.previous_tag(deck);
        let listed = replica.tags_in_order(deck).into_iter();
        listed
            .map(|(id, tag, readable)| TagListed {
                id: id.clone(),
                tag: tag.clone(),
                readable,
                previous: previous == Some(id),
            })
            .collect()
    }

    /// The read of rows `rows` of the first `columns` columns of the data `id` as it was at the
    /// tag `at`, cells cut at `max_chars`. Run it with no session lock held.
    ///
    /// The data is the one with this id now, whatever its name was then. `None` when the deck
    /// has no data `id`.
    ///
    /// # Errors
    ///
    /// A tag `at` names not, or a deck it does not replay; a data missing at the tag; a query
    /// that cannot compute there, with its fault; as [`Session::rows_read`].
    pub fn data_rows_at(
        &self,
        at: &VersionRef,
        id: &str,
        columns: usize,
        rows: Range<usize>,
        max_chars: usize,
    ) -> Option<Result<TagRead>> {
        let id = DataId::try_from(id.to_owned()).ok()?;
        let name = self.deck().data.get(&id)?.name.clone();
        let read = || -> Result<TagRead> {
            let tag = self.tag_at(at)?;
            Ok(TagRead(match self.at_tag(&tag, &id, &name)? {
                AtTag::Data(data) => {
                    let read = self.rows_read(&id, &data, Some(&first_columns(&data, columns)), rows, max_chars)?;
                    Read::Rows(data, read)
                }
                AtTag::Result(result) => {
                    let first = Some(first_columns(&result, columns));
                    Read::Rows(Arc::clone(&result), self.result_read(&id, result, first, rows, max_chars))
                }
                AtTag::Compute(compute) => {
                    let link = &self.data_link;
                    let workers =
                        Workers { runner: link.query(), reader: link.worker(), store: self.bases.store().clone() };
                    Read::Compute { compute, id, columns, span: (rows, max_chars), workers }
                }
            }))
        };
        Some(read())
    }

    /// The data `id` (named `name` now) as it was at `tag`.
    ///
    /// # Errors
    ///
    /// A deck the tag does not replay; a data missing at the tag; a query data that cannot
    /// compute there ([`Fault`]), or reading one that cannot.
    pub(crate) fn at_tag(&self, tag: &Tag, id: &DataId, name: &str) -> Result<AtTag> {
        let deck = self.derived.tag_deck(self.doc.sources.replica(), tag).map_err(|f| refused(&f))?;
        let missing = || Fault::MissingAtTag { data: name.to_owned(), tag: tag.name.clone() };
        let data = deck.data.get(id).ok_or_else(missing).map_err(|f| refused(&f))?;
        if data.sql().is_none() {
            let base = data.table().and_then(|t| t.base.as_ref());
            if base.is_some_and(|b| !self.doc.sources.bases.contains(&b.id)) {
                return Err(refused(&Fault::BaseMissing { data: name.to_owned(), tag: tag.name.clone() }));
            }
            return Ok(AtTag::Data(Arc::clone(data)));
        }
        // The name a data of the tag's deck has now, else then.
        let named = |id: &DataId| {
            let now = self.deck().data.get(id).or_else(|| deck.data.get(id));
            now.map_or_else(|| id.as_str().to_owned(), |d| d.name.clone())
        };
        let order = keyed_in(&deck, Reads::Tagged { tag: &tag.name, known: &self.doc.sources.bases });
        // Inputs come first in compute order: walked backwards, a reader adds its query inputs.
        let mut want = BTreeSet::from([id.clone()]);
        for (query, keyed) in order.iter().rev() {
            let Some(keyed) = keyed.as_ref().filter(|_| want.contains(query)) else { continue };
            for (_, input) in &keyed.inputs {
                if let Input::Current(input) = input
                    && deck.data.get(input).is_some_and(|d| d.sql().is_some())
                {
                    want.insert(input.clone());
                }
            }
        }
        let frontier = Some(&tag.frontier);
        let mut computed: BTreeMap<DataId, Arc<Data>> = BTreeMap::new();
        let mut steps: Vec<Step> = Vec::new();
        for (query, keyed) in order.iter().filter(|(query, _)| want.contains(query)) {
            let Some(data) = deck.data.get(query) else { continue };
            let keyed = keyed.as_ref().ok_or_else(|| refused(&Fault::InputFailed(named(query))))?;
            if let Some(fault) = &keyed.fault {
                return Err(refused(fault));
            }
            if let Some(table) = self.derived.table(frontier, query, keyed.key) {
                computed.insert(query.clone(), result_data(data, table));
                continue;
            }
            let mut reads = Vec::with_capacity(keyed.inputs.len());
            for (input_name, input) in &keyed.inputs {
                // At a tag, a query reading a version is faulted above.
                let Input::Current(input) = input else { return Err(refused(&Fault::Nested(named(query)))) };
                let feed = match (computed.get(input), deck.data.get(input)) {
                    (Some(result), _) => Feed::Ready(Arc::clone(result)),
                    (None, Some(data)) if data.sql().is_none() => Feed::Ready(Arc::clone(data)),
                    (None, _) => Feed::Step(input.clone()),
                };
                reads.push((input_name.clone(), feed));
            }
            let Some(sql) = data.sql() else { continue };
            let engine = parse_query(sql).and_then(|q| q.for_engine()).map_err(OpError::from).context(PrepareSnafu)?;
            steps.push(Step { id: query.clone(), data: Arc::clone(data), query: engine, reads });
        }
        if let Some(result) = computed.remove(id) {
            return Ok(AtTag::Result(result));
        }
        // The target is last in compute order; absent, it is broken at the tag.
        match steps.pop() {
            Some(target) if target.id == *id => Ok(AtTag::Compute(Compute { inputs: steps, target })),
            _ => Err(broken(&deck, id, data, name, &tag.name)),
        }
    }
}

/// Why the query data `id` (`data`, named `name` now) is not in the compute order of `deck`,
/// the deck at the tag `tag`.
fn broken(deck: &Deck, id: &DataId, data: &Data, name: &str, tag: &str) -> crate::SessionError {
    if let Some(Err(error)) = data.sql().map(parse_query) {
        return PrepareSnafu.into_error(OpError::from(error)).into();
    }
    match deck.query_order().broken.remove(id) {
        Some(QueryFault::MissingInput(input)) => refused(&Fault::MissingAtTag { data: input, tag: tag.to_owned() }),
        Some(QueryFault::Cycle) => PrepareSnafu.into_error(OpError::data_cycle(name)).into(),
        // At a tag, any read at a version is nested, whether or not that deck's tags resolve it.
        Some(QueryFault::UnknownTag(_) | QueryFault::AmbiguousTag(_) | QueryFault::NoPrevious) => {
            refused(&Fault::Nested(name.to_owned()))
        }
        other => {
            tracing::error!(data = %name, fault = ?other, "query out of the compute order at a tag for no known fault");
            refused(&Fault::InputFailed(name.to_owned()))
        }
    }
}
