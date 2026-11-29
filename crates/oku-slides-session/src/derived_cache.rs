//! The query results a deck file caches (`data/<key hex>.json`, see `oku_slides_core::CachedResult`).
//!
//! Open seeds a query `Ready` when the key computed from the opened deck names a cache entry
//! (`Derived::seed`): its view draws with no recompute. A query data a read at a tag computes
//! there is seeded the same way, by its key at the tag. Any other entry is ignored and its query
//! computes again. Save writes the ready results of the keys the plan needs now, at a tag
//! included (`Derived::cache`): a removed tag's drop out.
//! [`DeckResults`] runs the same seed and recompute for the one-shot CLI.

use std::collections::BTreeMap;

use oku_slides_core::{CachedResult, Deck, Issue, ResultKeyHex, SourceBundle, TagFrontier};
use oku_slides_data::{BaseId, DataId};
use oku_slides_platform::bases::BaseStore;
use oku_slides_render::Results;
use oku_slides_render_worker::QueryOut;

use super::{Derived, QueryState, ResultKey};
use crate::Session;
use crate::data_link::DataLink;

/// The cache entry name of `key`.
fn hex_of(key: ResultKey) -> ResultKeyHex {
    hex::encode(key.0)
}

impl Derived {
    /// The keys `deck`'s plan computes, each with where: its current queries, and those its
    /// reads at a tag compute there.
    fn planned(&self, deck: &Deck, sources: &SourceBundle) -> Vec<(Option<TagFrontier>, DataId, ResultKey)> {
        let plan = self.plan(deck, sources);
        let current = plan.current.iter().map(|query| (None, query));
        let tags =
            plan.tags.iter().flat_map(|(frontier, (_, order))| order.iter().map(move |query| (Some(frontier), query)));
        let mut planned = Vec::new();
        for (at, (id, keyed)) in current.chain(tags) {
            if let Some(keyed) = keyed {
                planned.push((at.cloned(), id.clone(), keyed.key));
            }
        }
        planned
    }

    /// Sets ready each query of `deck`, current or computed at a tag, whose key names an entry
    /// of `cached`, its base leased in the store; an entry whose base the store lacks is
    /// skipped (logged).
    pub(crate) fn seed(&mut self, deck: &Deck, sources: &SourceBundle, cached: &BTreeMap<ResultKeyHex, CachedResult>) {
        if cached.is_empty() {
            return;
        }
        for (at, id, key) in self.planned(deck, sources) {
            let Some(entry) = cached.get(&hex_of(key)) else { continue };
            let base = &entry.base.id;
            let leased = self
                .store
                .contains(base)
                .and_then(|held| if held { self.store.lease([base]).map(|()| true) } else { Ok(false) });
            match leased {
                Ok(true) => {
                    let out = QueryOut { base: entry.base.clone(), columns: entry.columns.clone() };
                    self.set(at.as_ref(), id, QueryState::ready(key, out));
                }
                Ok(false) => tracing::warn!(data = ?id, "cached query result skipped: its base is not stored"),
                Err(e) => tracing::warn!(data = ?id, error = %e, "cached query result skipped: base not leased"),
            }
        }
    }

    /// The ready results of `deck`'s plan for their current keys, as the deck caches them: its
    /// queries', and those its reads at a tag computed there.
    pub(crate) fn cache(&self, deck: &Deck, sources: &SourceBundle) -> BTreeMap<ResultKeyHex, CachedResult> {
        self.planned(deck, sources)
            .into_iter()
            .filter_map(|(at, id, planned)| match self.state(at.as_ref(), &id)? {
                QueryState::Ready { key, out, .. } if *key == planned => {
                    let hex = hex_of(*key);
                    Some((hex.clone(), CachedResult { key: hex, columns: out.columns.clone(), base: out.base.clone() }))
                }
                _ => None,
            })
            .collect()
    }
}

impl Session {
    /// Seeds the query results the installed document's file caches; the cache is then the
    /// session's to rewrite at the next save.
    pub(crate) fn seed_cached_results(&mut self) {
        let cached = std::mem::take(&mut self.doc.sources.results);
        self.derived.seed(self.doc.sources.deck(), &self.doc.sources, &cached);
    }

    /// Sets the document's cache to the current ready results, before a save writes it.
    pub(crate) fn fill_cached_results(&mut self) {
        self.doc.sources.results = self.derived.cache(self.doc.sources.deck(), &self.doc.sources);
    }
}

/// A deck's query results for a one-shot command (the CLI's `check`, `render`, `save`): seeded
/// from the file's cache as an open does, the rest computed blocking in compute order.
///
/// The ready results' bases stay leased until it drops.
#[derive(Debug)]
pub struct DeckResults {
    derived: Derived,
}

impl DeckResults {
    /// The results of `bundle`'s deck: those its file caches for their current key, then the
    /// others computed by a query worker of `launch` and `settings`, started only if one is
    /// needed.
    ///
    /// # Blocking
    ///
    /// Runs every query left in the worker.
    #[must_use]
    pub fn compute(
        bundle: &SourceBundle,
        launch: &oku_slides_platform::RenderLaunch,
        settings: &oku_slides_platform::config::RenderSettings,
        store: &BaseStore,
    ) -> Self {
        let mut derived = Derived::new(store.clone());
        let deck = bundle.deck();
        derived.seed(deck, bundle, &bundle.results);
        let link = DataLink::new(launch.clone(), settings.clone(), store.clone());
        loop {
            let jobs = derived.jobs(deck, bundle, &|| link.query());
            if jobs.is_empty() {
                return Self { derived };
            }
            for job in jobs {
                let reply = job.run();
                // A failure stays in its state: `issues` reports it.
                derived.land(deck, bundle, job, reply);
            }
        }
    }

    /// The results `bundle`'s views read, `None` for a query that did not compute.
    #[must_use]
    pub fn results(&self, bundle: &SourceBundle) -> Results {
        self.derived.results(bundle.deck(), bundle)
    }

    /// `issue-data-query-failed` for each query of `bundle`'s deck that failed.
    #[must_use]
    pub fn issues(&self, bundle: &SourceBundle) -> Vec<Issue> {
        self.derived.failed_issues(bundle.deck(), bundle)
    }

    /// The bases of the ready results, which the render worker must know.
    pub fn bases(&self) -> impl Iterator<Item = BaseId> + '_ {
        self.derived.bases()
    }

    /// The ready results as the deck caches them, for a save.
    #[must_use]
    pub fn cache(&self, bundle: &SourceBundle) -> BTreeMap<ResultKeyHex, CachedResult> {
        self.derived.cache(bundle.deck(), bundle)
    }
}

#[cfg(test)]
#[path = "derived_cache_tests.rs"]
pub(crate) mod derived_cache_tests;
