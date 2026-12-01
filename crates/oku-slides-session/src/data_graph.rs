//! The deck's data lineage, as the data canvas draws it: each data, the slides showing them,
//! which data each query reads and which slides show each data.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use oku_slides_a2ui::DataRow;
use oku_slides_core::{Deck, ViewKind, plan_views};
use oku_slides_data::sql::{VersionRef, parse_query};
use oku_slides_data::{DataId, Table};
use oku_slides_i18n::Localize;
use serde::{Serialize, Serializer};

use crate::data_list::{count, data_list, named_data};
use crate::data_revision::{data_version, decimal, slide_title};
use crate::derived::query_status;
use crate::{Mode, QueryStatus, Session};

/// The column names a data node carries: a collapsed node shows the first few.
const NODE_COLUMNS: usize = 8;

/// The deck's data graph: nodes in id order, slides in deck order, edges sorted.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DataGraph {
    /// Every data of the deck, in id order.
    pub data: Vec<DataNode>,
    /// The slides showing at least one data, in deck order.
    pub slides: Vec<SlideNode>,
    /// The data each query reads, one edge per input, query and version.
    pub reads: Vec<ReadEdge>,
    /// The data each slide shows, with its view count.
    pub shows: Vec<ShowEdge>,
    /// The deck's language (`params.lang`), in which its sheets read and write numbers.
    pub lang: Option<String>,
}

/// A data, as the data panel lists it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DataNode {
    /// The data panel's row; its `error` (the panel's last refusal) is always `None`.
    #[serde(flatten)]
    pub row: DataRow,
    /// Why the data's query failed, as the data pane says it.
    pub query_error: Option<String>,
    /// Its first column names; none while a query has no result.
    pub column_names: Vec<String>,
    /// A hash of the data and its query's status, as a decimal string.
    #[serde(serialize_with = "decimal")]
    pub version: u64,
}

/// A slide showing data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SlideNode {
    /// The slide's id.
    pub slide: String,
    /// Its position in the deck, from 1.
    pub number: u32,
    /// Its title, variables replaced.
    pub title: Option<String>,
    /// Its views of a deck data, in document order.
    pub views: Vec<GraphView>,
}

/// A view of a data on a slide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GraphView {
    /// The element holding the view; the slide's id for a slide param.
    pub element: String,
    /// What the view shows the data as.
    pub kind: ViewKind,
    /// The data shown.
    pub data: DataId,
}

/// A query `to` reading the data `from`, now or at a version.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ReadEdge {
    /// The data read.
    pub from: DataId,
    /// The query data reading it.
    pub to: DataId,
    /// The version read; `None` for the current one.
    #[serde(serialize_with = "version_at")]
    pub at: Option<VersionRef>,
}

/// The slide `slide` showing the data `data` in `count` views.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShowEdge {
    /// The data shown.
    pub data: DataId,
    /// The slide showing it.
    pub slide: String,
    /// How many of the slide's views show it.
    pub count: u32,
}

/// Writes `at` as `null`, `{"kind":"tag","name":…}` or `{"kind":"previous"}`.
#[expect(clippy::ref_option, reason = "serde's serialize_with passes a reference")]
fn version_at<S: Serializer>(at: &Option<VersionRef>, serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    enum At<'a> {
        Tag { name: &'a str },
        Previous,
    }
    let at = at.as_ref().map(|at| match at {
        VersionRef::Tag(name) => At::Tag { name },
        VersionRef::Previous => At::Previous,
    });
    at.serialize(serializer)
}

impl Session {
    /// The deck's data graph; `None` while the tab shows its history.
    #[must_use]
    pub fn data_graph(&self) -> Option<DataGraph> {
        if matches!(self.mode, Mode::History { .. }) {
            return None;
        }
        let deck = self.doc.sources.deck();
        let statuses = self.query_statuses();
        // `data_list` gives one row per data, in id order: the same order as `deck.data`.
        let rows = data_list(deck, &statuses, &self.localizer);
        let data = rows
            .into_iter()
            .zip(&deck.data)
            .map(|(row, (id, found))| {
                let status = statuses.get(id);
                let query_error = match status {
                    Some(QueryStatus::Failed(message)) => Some(message.localize(&self.localizer)),
                    _ => None,
                };
                let table = match query_status(&statuses, id, found) {
                    None => found.table(),
                    Some(QueryStatus::Ready(table)) => Some(table),
                    Some(QueryStatus::Pending | QueryStatus::Failed(_)) => None,
                };
                let column_names = table.map(column_names).unwrap_or_default();
                DataNode { row, query_error, column_names, version: data_version(id, found, status) }
            })
            .collect();
        let (slides, shows) = self.slide_nodes(deck);
        Some(DataGraph { data, slides, reads: read_edges(deck), shows, lang: deck.params.lang.clone() })
    }

    /// The slides of `deck` showing a deck data, in deck order, and what each shows.
    fn slide_nodes(&self, deck: &Deck) -> (Vec<SlideNode>, Vec<ShowEdge>) {
        let (plans, _) = plan_views(deck, &self.registry);
        let mut by_slide: HashMap<String, Vec<GraphView>> = HashMap::new();
        for plan in plans {
            // A view naming no data of the deck draws no edge: its slide shows the issue.
            let Some((data, _)) = deck.data.get_key_value(plan.data.as_str()) else { continue };
            let view = GraphView { element: plan.view.element, kind: plan.kind, data: data.clone() };
            by_slide.entry(plan.view.slide).or_default().push(view);
        }
        let mut slides = Vec::new();
        let mut shows = Vec::new();
        for (index, slide) in deck.slides.iter().enumerate() {
            let Some(views) = by_slide.remove(&slide.id) else { continue };
            let mut counts: BTreeMap<&DataId, usize> = BTreeMap::new();
            for view in &views {
                *counts.entry(&view.data).or_default() += 1;
            }
            shows.extend(counts.into_iter().map(|(data, n)| ShowEdge {
                data: data.clone(),
                slide: slide.id.clone(),
                count: count(n),
            }));
            let title = slide_title(deck, slide, self);
            slides.push(SlideNode { slide: slide.id.clone(), number: count(index + 1), title, views });
        }
        (slides, shows)
    }
}

/// The first [`NODE_COLUMNS`] column names of `table`; a table bounds each one as a label.
fn column_names(table: &Table) -> Vec<String> {
    table.columns.iter().take(NODE_COLUMNS).map(|c| c.name.clone()).collect()
}

/// The data each query of `deck` reads, now or at a version, sorted.
///
/// A name resolves as the query's run resolves it; a name no single data has, and a query that
/// does not parse, give no edge (the query's error says why). A query reading itself (at
/// `PREVIOUS`) draws no loop.
fn read_edges(deck: &Deck) -> Vec<ReadEdge> {
    let mut edges = BTreeSet::new();
    for (to, found) in &deck.data {
        let Some(sql) = found.sql() else { continue };
        let Ok(query) = parse_query(sql) else { continue };
        let now = query.inputs().into_iter().map(|name| (name, None));
        let versioned = query.versioned_inputs().into_iter().map(|input| (input.name, Some(input.at)));
        for (name, at) in now.chain(versioned) {
            let Some((from, _)) = named_data(deck, &name) else { continue };
            if from != to {
                edges.insert(ReadEdge { from: from.clone(), to: to.clone(), at });
            }
        }
    }
    edges.into_iter().collect()
}

#[cfg(test)]
#[path = "data_graph_tests.rs"]
mod data_graph_tests;
