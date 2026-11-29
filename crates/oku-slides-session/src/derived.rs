//! Query results the session holds: their keys, their states and their recompute.
//!
//! A query data's result is keyed by what it depends on ([`ResultKey`]): the engine version,
//! its SQL and its inputs' keys in name order; a manual input is keyed by its base id and its
//! overlay, a query input by its own key. After each use of the session (every path that edits it
//! goes through the workspace's acquisition) the workspace takes the jobs of
//! the queries whose key changed ([`Session::query_jobs`]): in compute order, one per data in
//! flight, each once its query inputs are ready. A job runs with no lock held
//! ([`QueryJob::run`]) and lands under the lock ([`Session::finish_query`]), dropped if its key
//! changed meanwhile; a result landing renders the deck again. A job dropped without landing
//! clears its in-flight mark, so the next request takes it again.
//!
//! A ready result is a base the store keeps leased (the worker's adoption) until its state is
//! replaced. A view of a pending or failed query draws its failure frame; a failed one also
//! raises `issue-data-query-failed`. A ready result's views raise the view issues planned over
//! it ([`Session::query_issues`]). A query reading a failed input fails too, naming it
//! (`data-query-input-failed`), and computes again once the input's key changes. A query
//! reading a pending or broken input stays pending: the input says why.
//!
//! A job whose worker was lost, replaced or timed out ([`QueryReply::Lost`]) is not the query's
//! fault: its query stays pending and computes again, at most [`QUERY_ATTEMPTS`] times for one
//! key, then fails with the last error like a refused query (t-1794). A query timeout counts as
//! lost: the host cannot tell a hung worker from a slow query, so a query that truly exceeds the
//! bound fails after [`QUERY_ATTEMPTS`] times the timeout, holding the one query worker.
//!
//! A query reading a data at a tag (t-1802) reads it in the deck replayed there; a query data
//! read so computes there too, as an internal job whose state is kept apart
//! ([`Derived::at_tags`]), never shown, cached in the deck file like the others ([`cache`]).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use oku_slides_core::{Deck, DeckReplica, Issue, SourceBundle, Tag, TagFrontier, TagId, ViewRef, plan_views};
use oku_slides_data::sql::{EngineQuery, parse_query};
use oku_slides_data::{BaseId, Data, DataError, DataErrorKind, DataId, Source, Table};
use oku_slides_i18n::{Localize, Message};
use oku_slides_platform::bases::BaseStore;
use oku_slides_render::{RenderErrorKind, Results, with_results};
use oku_slides_render_worker::{DataResult, DataWorker, QueryOut};

pub(crate) use self::keys::{AtTagDeck, Input, Keyed, Reads, keyed_in, unkeyed};
use self::keys::{Plan, Planned};
use crate::Session;
use crate::tag_read::{Fault, TagDecks};

/// Runs of one query for one key before a lost worker fails it.
pub(crate) const QUERY_ATTEMPTS: u8 = 3;

/// What a query result depends on: sha256 of the engine version, the SQL and the input keys
/// in name order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ResultKey(pub [u8; 32]);

/// Where a query data's result stands.
#[derive(Debug)]
pub enum QueryState {
    /// Not computed for its current inputs yet, or waiting for one of them.
    Pending,
    /// Computed for `key`.
    Ready {
        /// The inputs it was computed for.
        key: ResultKey,
        /// The result: its base and columns.
        out: Arc<QueryOut>,
        /// The result as a table over its base, built once from `out`.
        table: Table,
    },
    /// Refused or failed for `key`.
    Failed {
        /// The inputs it failed for.
        key: ResultKey,
        /// Why.
        error: DataError,
    },
}

impl QueryState {
    /// Ready for `key` with `out`, its table built from it.
    pub(crate) fn ready(key: ResultKey, out: QueryOut) -> Self {
        let table = out.table();
        QueryState::Ready { key, out: Arc::new(out), table }
    }

    fn key(&self) -> Option<ResultKey> {
        match self {
            QueryState::Pending => None,
            QueryState::Ready { key, .. } | QueryState::Failed { key, .. } => Some(*key),
        }
    }
}

/// Where a query data's result stands for the deck's current inputs.
#[derive(Debug, Clone)]
pub enum QueryStatus<'a> {
    /// Not computed for the current inputs yet, or waiting for one of them.
    Pending,
    /// Computed for the current inputs: the result as a table over its base.
    Ready(&'a Table),
    /// Refused or failed for the current inputs, or unable to compute (cycle, missing input,
    /// invalid query): why.
    Failed(Message),
}

/// A query data computed now (`None`) or at a tag's frontier.
type Target = (Option<TagFrontier>, DataId);

/// The decks replayed at a tag, and the plan of the deck's last revision.
#[derive(Default)]
struct Plans {
    decks: TagDecks,
    kept: Option<Kept>,
    /// The plans built, for tests.
    #[cfg(test)]
    built: usize,
}

impl std::fmt::Debug for Plans {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Plans").field("decks", &self.decks).field("kept", &self.kept.is_some()).finish_non_exhaustive()
    }
}

/// A plan, and what it was built from: the replica's version, the bases known, the deck's
/// tags and data (each the same `Arc`, so a copy of the deck finds it and an edit does not).
///
/// These are all `keys::plan` reads: a new input it reads joins them, or a kept plan goes
/// stale. A fault in the plan is kept with it, a replay at a frontier being deterministic.
struct Kept {
    frontier: TagFrontier,
    bases: BTreeSet<BaseId>,
    tags: BTreeMap<TagId, Tag>,
    data: BTreeMap<DataId, Arc<Data>>,
    planned: Arc<Planned>,
}

impl Kept {
    /// Whether this plan is the plan of `deck` over `sources`, the replica at `frontier`.
    fn plans(&self, deck: &Deck, sources: &SourceBundle, frontier: &TagFrontier) -> bool {
        self.frontier == *frontier
            && self.bases == sources.bases
            && self.tags == deck.tags
            && self.data.len() == deck.data.len()
            && self.data.iter().zip(&deck.data).all(|((a, x), (b, y))| a == b && Arc::ptr_eq(x, y))
    }
}

/// The session's query results.
#[derive(Debug)]
pub(crate) struct Derived {
    pub(crate) states: BTreeMap<DataId, QueryState>,
    /// The states of the query data read at a tag, by its frontier: internal, never shown.
    pub(crate) at_tags: BTreeMap<(TagFrontier, DataId), QueryState>,
    /// The data a job is computing, each cleared when its job is dropped.
    in_flight: Arc<Mutex<BTreeSet<Target>>>,
    /// The runs each data lost to its worker for a key, cleared once it lands otherwise.
    lost: BTreeMap<Target, (ResultKey, u8)>,
    /// The decks replayed at a tag a query reads, and the last plan built.
    plans: Mutex<Plans>,
    store: BaseStore,
}

impl Derived {
    /// No result yet; the ready ones will be leased in `store`.
    pub(crate) fn new(store: BaseStore) -> Self {
        Self {
            states: BTreeMap::new(),
            at_tags: BTreeMap::new(),
            in_flight: Arc::default(),
            lost: BTreeMap::new(),
            plans: Mutex::default(),
            store,
        }
    }

    /// The bases of the ready results, which the render and query workers read.
    pub(crate) fn bases(&self) -> impl Iterator<Item = BaseId> + '_ {
        self.states.values().chain(self.at_tags.values()).filter_map(|state| match state {
            QueryState::Ready { out, .. } => Some(out.base.id.clone()),
            QueryState::Pending | QueryState::Failed { .. } => None,
        })
    }

    /// The plan of `deck`, whose history and known bases `sources` holds: a read at a tag over
    /// a base it does not know fails.
    ///
    /// The plan of the last revision is kept: a deck with the same data and tags over the same
    /// replica version and bases reuses it.
    fn plan<'d>(&self, deck: &'d Deck, sources: &SourceBundle) -> Plan<'d> {
        let mut plans = self.plans.lock().unwrap_or_else(PoisonError::into_inner);
        let frontier = sources.replica().tag_frontier();
        if let Some(kept) = &plans.kept
            && kept.plans(deck, sources, &frontier)
        {
            return Plan::new(deck, Arc::clone(&kept.planned));
        }
        #[cfg(test)]
        {
            plans.built += 1;
        }
        let planned = Arc::new(keys::plan(deck, sources.replica(), &mut plans.decks, &sources.bases));
        plans.kept = Some(Kept {
            frontier,
            bases: sources.bases.clone(),
            tags: deck.tags.clone(),
            data: deck.data.clone(),
            planned: Arc::clone(&planned),
        });
        Plan::new(deck, planned)
    }

    /// The deck at the tag `tag` of the deck, replayed from `replica` unless kept.
    pub(crate) fn tag_deck(&self, replica: &DeckReplica, tag: &Tag) -> Result<Arc<Deck>, Fault> {
        self.plans.lock().unwrap_or_else(PoisonError::into_inner).decks.read(replica, tag)
    }

    fn state(&self, at: Option<&TagFrontier>, id: &DataId) -> Option<&QueryState> {
        match at {
            None => self.states.get(id),
            Some(frontier) => self.at_tags.get(&(frontier.clone(), id.clone())),
        }
    }

    fn set(&mut self, at: Option<&TagFrontier>, id: DataId, state: QueryState) {
        let old = match at {
            None => self.states.insert(id, state),
            Some(frontier) => self.at_tags.insert((frontier.clone(), id), state),
        };
        if let Some(QueryState::Ready { out, .. }) = old {
            release(&self.store, &out.base.id);
        }
    }

    fn remove(&mut self, at: Option<&TagFrontier>, id: &DataId) {
        self.lost.remove(&(at.cloned(), id.clone()));
        let old = match at {
            None => self.states.remove(id),
            Some(frontier) => self.at_tags.remove(&(frontier.clone(), id.clone())),
        };
        if let Some(QueryState::Ready { out, .. }) = old {
            release(&self.store, &out.base.id);
        }
    }

    /// The ready result of `id` at `at`, as a table, whatever its key.
    pub(crate) fn ready_table(&self, at: Option<&TagFrontier>, id: &DataId) -> Option<&Table> {
        match self.state(at, id)? {
            QueryState::Ready { table, .. } => Some(table),
            QueryState::Pending | QueryState::Failed { .. } => None,
        }
    }

    /// How many tag decks were replayed.
    #[cfg(test)]
    pub(crate) fn replays(&self) -> usize {
        self.plans.lock().unwrap_or_else(PoisonError::into_inner).decks.replays
    }

    /// How many plans were built.
    #[cfg(test)]
    pub(crate) fn plans_built(&self) -> usize {
        self.plans.lock().unwrap_or_else(PoisonError::into_inner).built
    }

    /// The ready result of `id` at `at` for `key`, as a table.
    pub(crate) fn table(&self, at: Option<&TagFrontier>, id: &DataId, key: ResultKey) -> Option<&Table> {
        match self.state(at, id)? {
            QueryState::Ready { key: ready, table, .. } if *ready == key => Some(table),
            _ => None,
        }
    }

    /// Marks `id` at `at` in flight until the returned guard drops; `None` when a job already
    /// computes it.
    fn take_flight(&self, at: Option<&TagFrontier>, id: &DataId) -> Option<InFlight> {
        let target = (at.cloned(), id.clone());
        let mut set = self.in_flight.lock().unwrap_or_else(PoisonError::into_inner);
        set.insert(target.clone()).then(|| InFlight { set: Arc::clone(&self.in_flight), target })
    }

    /// The name of the first input of `keyed` (computed at `at`) whose query failed for its
    /// current key: its name now, else its name in the deck it was read in.
    fn failed_input(&self, plan: &Plan<'_>, at: Option<&TagFrontier>, keyed: &Keyed) -> Option<String> {
        keyed.inputs.iter().find_map(|(_, input)| {
            let (at, id) = input.target(at);
            if !matches!(self.state(at, id), Some(QueryState::Failed { .. })) {
                return None;
            }
            let now = plan.deck(None).and_then(|deck| deck.data.get(id));
            now.or_else(|| plan.deck(at)?.data.get(id)).map(|d| d.name.clone())
        })
    }

    /// The data `keyed` (computed at `at`) reads, a query input as its ready result; `None`
    /// while one is not ready.
    fn inputs(&self, plan: &Plan<'_>, at: Option<&TagFrontier>, keyed: &Keyed) -> Option<Vec<(String, Arc<Data>)>> {
        keyed
            .inputs
            .iter()
            .map(|(name, input)| {
                let (at, id) = input.target(at);
                let data = plan.deck(at)?.data.get(id)?;
                if data.table().is_some() {
                    return Some((name.clone(), Arc::clone(data)));
                }
                Some((name.clone(), result_data(data, self.ready_table(at, id)?)))
            })
            .collect()
    }
}

impl Drop for Derived {
    fn drop(&mut self) {
        for state in self.states.values().chain(self.at_tags.values()) {
            if let QueryState::Ready { out, .. } = state {
                release(&self.store, &out.base.id);
            }
        }
    }
}

/// The status of the deck's data `id` (`data`) in `statuses`: `None` for a data entered by hand,
/// else as [`status_of_query`] tells it.
#[must_use]
pub fn query_status<'a>(
    statuses: &BTreeMap<DataId, QueryStatus<'a>>,
    id: &DataId,
    data: &Data,
) -> Option<QueryStatus<'a>> {
    data.sql().map(|_| status_of_query(statuses, id, &data.name))
}

/// The status of the deck's query data `id` (named `name`) in `statuses`.
///
/// `statuses` cover every query data of the deck; a query missing from them is a bug, logged and
/// told as failed (`session-data-query-no-state`), never as pending.
pub(crate) fn status_of_query<'a>(
    statuses: &BTreeMap<DataId, QueryStatus<'a>>,
    id: &DataId,
    name: &str,
) -> QueryStatus<'a> {
    statuses.get(id).cloned().unwrap_or_else(|| {
        tracing::error!(data = %id.as_str(), "a query data without a status");
        QueryStatus::Failed(Message::new("session-data-query-no-state").arg("data", name.to_owned()))
    })
}

/// The query data `data` as its ready result `table`: a data entered by hand, read like one.
pub(crate) fn result_data(data: &Data, table: &Table) -> Arc<Data> {
    Arc::new(Data { source: Source::Manual(table.clone()), ..data.clone() })
}

/// Runs `query` over `inputs` in `worker`: its result, its refusal, or its worker lost.
/// Blocking: call it with no session lock held.
pub(crate) fn run_query(worker: &DataWorker, query: &EngineQuery, inputs: &[(String, Arc<Data>)]) -> QueryReply {
    QueryReply::of(worker.run_query(query, inputs))
}

/// Drops the lease a ready result held on its base.
pub(crate) fn release(store: &BaseStore, id: &BaseId) {
    if let Err(e) = store.release([id]) {
        tracing::warn!(error = %e, "query result lease not released");
    }
}

/// `issue-data-query-failed`: the query of the data `name` failed for `error`.
fn failed(name: &str, error: &DataError) -> Issue {
    let message = Message::new("issue-data-query-failed").arg("data", name.to_owned()).arg("reason", error.message());
    Issue { slide: None, element: None, message }
}

/// The views of `id` and of every query reading it, directly or through other queries: those
/// a change of `id` redraws once the results land.
pub(crate) fn dependent_views(deck: &Deck, id: &DataId) -> Vec<ViewRef> {
    let mut seen = BTreeSet::from([id.clone()]);
    let mut stack = vec![id.clone()];
    let mut views = Vec::new();
    while let Some(next) = stack.pop() {
        views.extend(deck.data_users(&next));
        for reader in deck.data_readers(&next) {
            if seen.insert(reader.clone()) {
                stack.push(reader);
            }
        }
    }
    views
}

/// The in-flight mark of a query data, cleared on drop.
#[derive(Debug)]
struct InFlight {
    set: Arc<Mutex<BTreeSet<Target>>>,
    target: Target,
}

impl Drop for InFlight {
    fn drop(&mut self) {
        self.set.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.target);
    }
}

/// A query computing, taken from the session to run with no lock held.
///
/// Dropped, landed or not, it clears its data's in-flight mark.
#[derive(Debug)]
pub(crate) struct QueryJob {
    /// The query data.
    pub(crate) data: DataId,
    /// The tag frontier it computes at, `None` for now.
    at: Option<TagFrontier>,
    _flight: InFlight,
    key: ResultKey,
    query: EngineQuery,
    inputs: Vec<(String, Arc<Data>)>,
    worker: Arc<DataWorker>,
    store: BaseStore,
}

/// How a query run ended.
#[derive(Debug)]
pub(crate) enum QueryReply {
    /// The result, its base adopted (and leased) in the store.
    Done(QueryOut),
    /// The query was refused, or its worker failed for it (out of memory, a bad frame).
    Refused(DataError),
    /// Its worker was lost, replaced or timed out: a run again may succeed.
    Lost(DataError),
}

impl QueryReply {
    /// The reply of a worker's `run`: a timeout, a lost or replaced worker is [`QueryReply::Lost`].
    pub(crate) fn of(run: DataResult<QueryOut>) -> Self {
        match run {
            Ok(Ok(out)) => QueryReply::Done(out),
            Ok(Err(error)) if error.kind() == DataErrorKind::QueryTimeout => QueryReply::Lost(error),
            Ok(Err(error)) => QueryReply::Refused(error),
            Err(e) => {
                let reason = oku_slides_platform::errors::one_line(&e);
                tracing::warn!(error = %reason, "query worker failed");
                let error = DataError::query_run(reason);
                match e.kind() {
                    RenderErrorKind::WorkerLost | RenderErrorKind::Stale | RenderErrorKind::Timeout => {
                        QueryReply::Lost(error)
                    }
                    _ => QueryReply::Refused(error),
                }
            }
        }
    }

    /// The result, or why there is none.
    pub(crate) fn into_result(self) -> Result<QueryOut, DataError> {
        match self {
            QueryReply::Done(out) => Ok(out),
            QueryReply::Refused(error) | QueryReply::Lost(error) => Err(error),
        }
    }
}

impl QueryJob {
    /// Runs the query in the data worker. Blocking; call it with no session lock held.
    pub(crate) fn run(&self) -> QueryReply {
        run_query(&self.worker, &self.query, &self.inputs)
    }

    /// Drops a job whose result is not kept: a written base loses its adoption lease.
    pub(crate) fn abandon(self, reply: QueryReply) {
        if let QueryReply::Done(out) = reply {
            release(&self.store, &out.base.id);
        }
    }
}

impl Derived {
    /// `issue-data-query-failed` for each query of `deck` whose result failed for its current
    /// inputs; `sources` holds its history.
    pub(crate) fn failed_issues(&self, deck: &Deck, sources: &SourceBundle) -> Vec<Issue> {
        self.plan(deck, sources)
            .current
            .iter()
            .filter_map(|(id, keyed)| match self.states.get(id)? {
                QueryState::Failed { key, error } if Some(*key) == keyed.as_ref().map(|k| k.key) => {
                    Some(failed(&deck.data.get(id)?.name, error))
                }
                _ => None,
            })
            .collect()
    }

    /// The status of each query data of `deck` for its current inputs, broken ones failed.
    pub(crate) fn statuses(&self, deck: &Deck, sources: &SourceBundle) -> BTreeMap<DataId, QueryStatus<'_>> {
        let named = |id: &DataId| deck.data.get(id).map_or("", |d| d.name.as_str()).to_owned();
        let mut out: BTreeMap<DataId, QueryStatus<'_>> = deck
            .query_order()
            .broken
            .into_iter()
            .map(|(id, fault)| {
                let message = fault.message(&named(&id));
                (id, QueryStatus::Failed(message))
            })
            .collect();
        for (id, keyed) in &self.plan(deck, sources).current {
            let current = keyed.as_ref().map(|k| k.key);
            let status = match self.states.get(id) {
                Some(QueryState::Ready { key, table, .. }) if Some(*key) == current => QueryStatus::Ready(table),
                Some(QueryState::Failed { key, error }) if Some(*key) == current => {
                    QueryStatus::Failed(error.message())
                }
                _ => QueryStatus::Pending,
            };
            out.insert(id.clone(), status);
        }
        out
    }

    /// The results `deck`'s views read: each query data's ready result for its current inputs,
    /// `None` while it is pending or failed.
    pub(crate) fn results(&self, deck: &Deck, sources: &SourceBundle) -> Results {
        self.plan(deck, sources)
            .current
            .iter()
            .map(|(id, keyed)| {
                let table = keyed.as_ref().and_then(|k| self.table(None, id, k.key)).cloned();
                (id.clone(), table)
            })
            .collect()
    }

    /// Marks pending the queries of `deck` whose key changed, and takes a job for each whose
    /// inputs are ready and that no job computes yet, in compute order; `worker` runs them.
    ///
    /// The queries read at a tag come first; those no query reads any more are dropped.
    pub(crate) fn jobs(
        &mut self,
        deck: &Deck,
        sources: &SourceBundle,
        worker: &dyn Fn() -> Arc<DataWorker>,
    ) -> Vec<QueryJob> {
        let plan = self.plan(deck, sources);
        let live: BTreeSet<&DataId> = plan.current.iter().map(|(id, _)| id).collect();
        let gone: Vec<DataId> = self.states.keys().filter(|id| !live.contains(id)).cloned().collect();
        for id in &gone {
            self.remove(None, id);
        }
        let live: BTreeSet<(&TagFrontier, &DataId)> = plan
            .tags
            .iter()
            .flat_map(|(frontier, (_, order))| order.iter().map(move |(id, _)| (frontier, id)))
            .collect();
        let gone: Vec<(TagFrontier, DataId)> =
            self.at_tags.keys().filter(|(frontier, id)| !live.contains(&(frontier, id))).cloned().collect();
        for (frontier, id) in &gone {
            self.remove(Some(frontier), id);
        }
        let mut jobs = Vec::new();
        for (frontier, (_, order)) in &plan.tags {
            self.take_jobs(&plan, Some(frontier), order, worker, &mut jobs);
        }
        self.take_jobs(&plan, None, &plan.current, worker, &mut jobs);
        jobs
    }

    /// [`Derived::jobs`] for the queries of `order`, computed at `at`.
    fn take_jobs(
        &mut self,
        plan: &Plan<'_>,
        at: Option<&TagFrontier>,
        order: &keys::Order,
        worker: &dyn Fn() -> Arc<DataWorker>,
        jobs: &mut Vec<QueryJob>,
    ) {
        for (id, keyed) in order {
            let Some(keyed) = keyed else {
                self.set(at, id.clone(), QueryState::Pending);
                continue;
            };
            let state = self.state(at, id);
            if state.and_then(QueryState::key) == Some(keyed.key) {
                continue;
            }
            if let Some(fault) = &keyed.fault {
                self.set(at, id.clone(), QueryState::Failed { key: keyed.key, error: fault.error() });
                continue;
            }
            // Inputs come first in compute order: their state is already current.
            if let Some(input) = self.failed_input(plan, at, keyed) {
                let error = DataError::query_input_failed(input);
                self.set(at, id.clone(), QueryState::Failed { key: keyed.key, error });
                continue;
            }
            if !matches!(state, Some(QueryState::Pending)) {
                self.set(at, id.clone(), QueryState::Pending);
            }
            let Some(inputs) = self.inputs(plan, at, keyed) else { continue };
            let Some(sql) = plan.deck(at).and_then(|deck| deck.data.get(id)).and_then(|d| d.sql()) else { continue };
            let query = match parse_query(sql).and_then(|q| q.for_engine()) {
                Ok(query) => query,
                Err(error) => {
                    self.set(at, id.clone(), QueryState::Failed { key: keyed.key, error });
                    continue;
                }
            };
            let Some(flight) = self.take_flight(at, id) else { continue };
            let store = self.store.clone();
            let (data, at) = (id.clone(), at.cloned());
            jobs.push(QueryJob { data, at, _flight: flight, key: keyed.key, query, inputs, worker: worker(), store });
        }
    }

    /// Lands `job`'s `reply`, unless its query's inputs in `deck` changed meanwhile: then the
    /// result is dropped (`None`) and the next [`Derived::jobs`] computes it again.
    pub(crate) fn land(
        &mut self,
        deck: &Deck,
        sources: &SourceBundle,
        job: QueryJob,
        reply: QueryReply,
    ) -> Option<Landed> {
        let current = self.plan(deck, sources).key(job.at.as_ref(), &job.data);
        if current != Some(job.key) {
            job.abandon(reply);
            return None;
        }
        let target = (job.at.clone(), job.data.clone());
        let reply = match reply {
            QueryReply::Lost(error) => {
                let runs = match self.lost.get(&target) {
                    Some((key, runs)) if *key == job.key => runs.saturating_add(1),
                    _ => 1,
                };
                if runs < QUERY_ATTEMPTS {
                    self.lost.insert(target, (job.key, runs));
                    // Still pending: the next `jobs` takes it again.
                    return Some(Landed::Retried(error));
                }
                QueryReply::Refused(error)
            }
            reply => reply,
        };
        self.lost.remove(&target);
        let (state, landed) = match reply {
            // A result at a tag is internal: no view shows it, its reader's landing redraws.
            QueryReply::Done(out) if job.at.is_some() => (QueryState::ready(job.key, out), Landed::Internal),
            QueryReply::Done(out) => (QueryState::ready(job.key, out), Landed::Ready),
            QueryReply::Lost(error) | QueryReply::Refused(error) => {
                // A query at a tag raises no issue: its reader fails naming it.
                if job.at.is_some() {
                    (QueryState::Failed { key: job.key, error }, Landed::Internal)
                } else {
                    let issue = deck.data.get(&job.data).map(|data| failed(&data.name, &error));
                    (QueryState::Failed { key: job.key, error }, Landed::Failed(issue))
                }
            }
        };
        self.set(job.at.as_ref(), job.data.clone(), state);
        Some(landed)
    }
}

/// How a landed job left its query.
#[derive(Debug)]
pub(crate) enum Landed {
    /// Ready: the deck renders again.
    Ready,
    /// Failed, raising this issue (none when the data is gone).
    Failed(Option<Issue>),
    /// Ready or failed at a tag: nothing shows it, nothing renders again.
    Internal,
    /// Its worker was lost for this reason: still pending, it computes again.
    Retried(DataError),
}

impl Session {
    /// The state of the result of query data `id`; `None` for a data that is not a query, or a
    /// query no request has looked at yet.
    #[must_use]
    pub fn query_state(&self, id: &DataId) -> Option<&QueryState> {
        self.derived.states.get(id)
    }

    /// The issues the query results raise: `issue-data-query-failed` for each query whose
    /// result failed for its current inputs, then the view issues the ready results raise
    /// (missing column, truncated, render budget) that the deck alone does not, since a query
    /// view plans as derived without its result.
    #[must_use]
    pub fn query_issues(&self) -> Vec<Issue> {
        let deck = self.doc.sources.deck();
        let mut issues = self.derived.failed_issues(deck, &self.doc.sources);
        if let Cow::Owned(over) = with_results(deck, &self.query_results(deck)) {
            let stored = plan_views(deck, &self.registry).1;
            issues.extend(plan_views(&over, &self.registry).1.into_iter().filter(|i| !stored.contains(i)));
        }
        issues
    }

    /// The results `deck`'s views read: each query data's ready result for its current inputs,
    /// `None` while it is pending or failed.
    pub(crate) fn query_results(&self, deck: &Deck) -> Results {
        self.derived.results(deck, &self.doc.sources)
    }

    /// The status of each query data of the deck for its current inputs; data entered by hand
    /// have none.
    #[must_use]
    pub fn query_statuses(&self) -> BTreeMap<DataId, QueryStatus<'_>> {
        self.derived.statuses(self.doc.sources.deck(), &self.doc.sources)
    }

    /// Computes the query results until none is left to compute, as the workspace's thread
    /// does after each request; for tests on a session outside a workspace.
    #[cfg(any(test, feature = "test-support"))]
    pub fn settle_queries(&mut self) {
        loop {
            let jobs = self.query_jobs();
            if jobs.is_empty() {
                return;
            }
            for job in jobs {
                let reply = job.run();
                self.finish_query(job, reply);
            }
        }
    }

    /// Marks pending the queries whose key changed, and takes a job for each whose inputs are
    /// ready and that no job computes yet, in compute order.
    pub(crate) fn query_jobs(&mut self) -> Vec<QueryJob> {
        let link = &self.data_link;
        let sources = &self.doc.sources;
        self.derived.jobs(sources.deck(), sources, &|| link.query())
    }

    /// Lands `job`'s `reply`, unless its query's inputs changed meanwhile: then the result is
    /// dropped and the next [`Session::query_jobs`] computes it again. A result renders the deck.
    ///
    /// Returns whether the query's state changed, for the host to push the tab's views again.
    pub(crate) fn finish_query(&mut self, job: QueryJob, reply: QueryReply) -> bool {
        match self.derived.land(self.doc.sources.deck(), &self.doc.sources, job, reply) {
            None | Some(Landed::Internal) => false,
            Some(Landed::Retried(error)) => {
                tracing::warn!(error = %error.localize(&self.localizer), "query worker lost: computed again");
                false
            }
            // A failed query keeps the placeholder its pending one drew.
            Some(Landed::Failed(issue)) => {
                if let Some(issue) = issue {
                    tracing::warn!(issue = %issue.localize(&self.localizer), "query failed");
                }
                true
            }
            Some(Landed::Ready) => {
                self.sync_bases();
                if let Err(e) = self.rerender() {
                    tracing::warn!(error = %e.one_line(), "render after a query result failed");
                }
                true
            }
        }
    }
}

#[path = "derived_keys.rs"]
mod keys;

#[path = "derived_cache.rs"]
mod cache;
pub use cache::DeckResults;
#[cfg(test)]
pub(crate) use cache::derived_cache_tests;

#[cfg(test)]
#[path = "derived_tests.rs"]
pub(crate) mod derived_tests;

#[cfg(test)]
#[path = "derived_lost_tests.rs"]
mod derived_lost_tests;
