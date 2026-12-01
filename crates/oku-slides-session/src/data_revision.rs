//! The data revision of a deck tab: what the data canvas compares to know it must re-read.

use std::sync::{Mutex, PoisonError};

use oku_slides_core::{Deck, Slide, ViewKind, plan_views};
use oku_slides_data::{Data, DataCell, DataId, Source, Table};
use serde::{Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::fields;
use crate::interp::interp;
use crate::{Document, Mode, QueryStatus, Session};

/// What the data canvas compares to know it must re-read: a hash of the deck's data graph and
/// whether the deck shows its history.
///
/// The graph hash covers each data (its content, its query's status and result), each view
/// reading it and its kind (chart, table or list), the titles of the slides holding those views and the deck's language: an edit of
/// anything else leaves it as is. Same graph, same hash: an undo brings the hash back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DataRevision {
    /// The graph hash, as a decimal string: JavaScript numbers do not hold a `u64`.
    #[serde(serialize_with = "decimal")]
    pub graph: u64,
    /// The tab shows its history: the canvas reads the deck set aside, read-only.
    pub in_history: bool,
}

/// Writes `value` as a decimal string, which JavaScript reads without losing digits.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde's serialize_with passes a reference")]
pub(crate) fn decimal<S: Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(value)
}

/// The graph hash last computed, with the key it was computed for.
///
/// The key is the edited deck's replica change count, which grows with each commit (an undo
/// included), and the query status generation (`Derived::generation`).
#[derive(Debug, Default)]
pub(crate) struct DataRevisionCache {
    last: Mutex<Option<(GraphKey, u64)>>,
    /// Hashes computed, for tests.
    #[cfg(test)]
    computed: std::sync::atomic::AtomicUsize,
}

/// The replica change count and the query status generation.
type GraphKey = (usize, u64);

impl DataRevisionCache {
    /// The hash for `key`: the cached one, or `compute`'s, kept; not locked while computing.
    fn graph(&self, key: GraphKey, compute: impl FnOnce() -> u64) -> u64 {
        if let Some((_, graph)) = self.last.lock().unwrap_or_else(PoisonError::into_inner).filter(|(k, _)| *k == key) {
            return graph;
        }
        let graph = compute();
        #[cfg(test)]
        self.computed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        *self.last.lock().unwrap_or_else(PoisonError::into_inner) = Some((key, graph));
        graph
    }

    /// Forgets the hash: the document it was computed for is gone.
    pub(crate) fn clear(&self) {
        *self.last.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// How many hashes were computed.
    #[cfg(test)]
    pub(crate) fn computed(&self) -> usize {
        self.computed.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl Session {
    /// The live data revision of `deck`, the deck the tab edits, for the tab bar.
    pub(crate) fn data_revision(&self, deck: &Document) -> DataRevision {
        let key = (deck.sources.replica().len_changes(), self.derived.generation());
        let graph = self.data_revision.graph(key, || self.graph_hash(deck));
        DataRevision { graph, in_history: matches!(self.mode, Mode::History { .. }) }
    }

    /// The hash of `deck`'s data graph: its data, their views and kinds, and the slides holding them.
    fn graph_hash(&self, deck: &Document) -> u64 {
        let user = deck.sources.deck();
        let statuses = self.derived.statuses(user, &deck.sources);
        let mut hash = GraphHasher::default();
        for (id, data) in &user.data {
            hash.u64(data_version(id, data, statuses.get(id)));
        }
        // The views the graph draws: those naming a data of the deck, in document order.
        let mut shown = std::collections::BTreeSet::new();
        let (plans, _) = plan_views(user, &self.registry);
        for plan in plans.into_iter().filter(|p| user.data.contains_key(p.data.as_str())) {
            hash.str(&plan.view.slide);
            hash.str(&plan.view.element);
            hash.str(&plan.data);
            hash.str(match plan.kind {
                ViewKind::Chart => "chart",
                ViewKind::Table => "table",
                ViewKind::List => "list",
            });
            shown.insert(plan.view.slide);
        }
        for slide in user.slides.iter().filter(|s| shown.contains(&s.id)) {
            hash.str(&slide.id);
            hash.opt(slide_title(user, slide, self).as_deref());
        }
        hash.opt(user.params.lang.as_deref());
        hash.finish()
    }
}

/// The title of `slide`, its variables replaced, as the slide list shows it.
pub(crate) fn slide_title(deck: &Deck, slide: &Slide, session: &Session) -> Option<String> {
    fields::slide_text(deck, slide, &session.registry, "title").map(|t| interp(t, &deck.vars))
}

/// A hash of data `id`: its name, label, kind and content, and its query's `status`.
///
/// Same data and status, same hash, across sessions and runs.
pub(crate) fn data_version(id: &DataId, data: &Data, status: Option<&QueryStatus<'_>>) -> u64 {
    let mut hash = GraphHasher::default();
    hash.str(id.as_str());
    hash.str(&data.name);
    hash.opt(data.label.as_deref());
    hash.bool(data.inline);
    match &data.source {
        Source::Manual(table) => {
            hash.str("manual");
            hash.table(table);
        }
        Source::Query { sql } => {
            hash.str("query");
            hash.str(sql);
        }
    }
    match status {
        None => hash.str("none"),
        Some(QueryStatus::Pending) => hash.str("pending"),
        Some(QueryStatus::Ready(table)) => {
            hash.str("ready");
            hash.table(table);
        }
        Some(QueryStatus::Failed(message)) => {
            hash.str("failed");
            // Its English text: stable across runs, unlike a `Debug` form.
            hash.str(&message.to_string());
        }
    }
    hash.finish()
}

/// SHA-256 over length-prefixed fields, so no two field sequences hash the same bytes.
#[derive(Default)]
struct GraphHasher(Sha256);

impl GraphHasher {
    fn bytes(&mut self, bytes: &[u8]) {
        self.len(bytes.len());
        self.0.update(bytes);
    }

    /// A length, at its platform width: the hash is only compared within one process.
    fn len(&mut self, n: usize) {
        self.0.update(n.to_le_bytes());
    }

    fn str(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }

    fn opt(&mut self, s: Option<&str>) {
        match s {
            None => self.bytes(&[0]),
            Some(s) => {
                self.bytes(&[1]);
                self.str(s);
            }
        }
    }

    fn bool(&mut self, b: bool) {
        self.bytes(&[u8::from(b)]);
    }

    fn u64(&mut self, n: u64) {
        self.bytes(&n.to_le_bytes());
    }

    /// The table's generation, layer, columns, rows, base and overlay cells.
    fn table(&mut self, table: &Table) {
        self.str(&table.generation);
        self.str(&table.epoch);
        self.len(table.columns.len());
        for column in &table.columns {
            self.str(&column.id);
            self.str(&column.name);
            self.str(&format!("{:?}", column.ty));
        }
        self.len(table.rows.len());
        for row in table.rows.iter() {
            self.str(row);
        }
        match &table.base {
            None => self.bytes(&[0]),
            Some(base) => {
                self.bytes(&[1]);
                self.str(base.id.hex());
            }
        }
        self.len(table.cells.len());
        for (key, cell) in &table.cells {
            self.str(&key.row);
            self.str(&key.column);
            match cell {
                DataCell::Number(n) => {
                    self.str("n");
                    self.u64(n.to_bits());
                }
                DataCell::Text(t) => {
                    self.str("t");
                    self.str(t);
                }
                DataCell::Bool(b) => {
                    self.str("b");
                    self.bool(*b);
                }
                DataCell::Null => self.str("0"),
            }
        }
    }

    /// The first 8 bytes of the digest.
    fn finish(self) -> u64 {
        let digest = self.0.finalize();
        let mut first = [0; 8];
        first.copy_from_slice(&digest[..8]);
        u64::from_le_bytes(first)
    }
}

#[cfg(test)]
#[path = "data_revision_tests.rs"]
mod data_revision_tests;
