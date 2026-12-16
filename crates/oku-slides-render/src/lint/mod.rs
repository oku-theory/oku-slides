//! Deterministic slide lint, read from the compiled [`Layout`] and the deck: body zones
//! filled only at the top, content slides with nothing but a title, boxes past their limit, texts over each other, bracketed
//! placeholders left in, titles announcing a count the body does not show, widget params a
//! widget cannot honor (it draws a fallback). Findings are data;
//! the host words them through Fluent (`lint-<key>`). Findings come in deck order, a slide's
//! in rule order (underfilled, empty body, overflow, overlap, placeholder, title count, params), each
//! rule's own order within it, and the cap keeps that prefix; equal findings are kept, one per
//! faulty item. The render worker runs it after each deck render (t-327).

mod empty_body;
#[cfg(test)]
mod fixture;
mod overflow;
mod overlap;
mod params;
mod placeholder;
mod scope;
mod thresholds;
mod title_count;
mod underfilled;

use std::borrow::Cow;
use std::collections::HashSet;

use oku_slides_core::{Deck, ParamType, ResolvedList, ResolvedLists, Slide, WidgetRegistry, fill_lists};
use serde::{Deserialize, Serialize};

use crate::Layout;
use scope::Scope;
pub use thresholds::LintThresholds;

/// A defect of one slide, or of one element of it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Finding {
    /// Id of the slide.
    pub slide: String,
    /// Id of the element; `None` for the slide itself or one of its own fields.
    pub element: Option<String>,
    /// What is wrong, with its measure.
    pub kind: FindingKind,
}

/// What a [`Finding`] reports; its numbers are integers, so a finding has an identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum FindingKind {
    /// The body zone is filled only down to `fill_pct` % of its height.
    Underfilled {
        /// How far down the zone the lowest element ends, in percent.
        fill_pct: u32,
    },
    /// A content slide shows nothing under its title: no element, empty texts or lists, or
    /// heading lines only (`heading_only`).
    EmptyBody {
        /// Whether the body holds heading lines (not none at all).
        heading_only: bool,
    },
    /// A box passes its limit on `side` by `pt` points.
    Overflow {
        /// Which limit it passes.
        side: OverflowSide,
        /// By how much, in pt (0 for [`OverflowSide::Page`]).
        pt: u32,
    },
    /// A text covers `pct` % of another one, `with` (an element id or a slide field).
    Overlap {
        /// The other text: an element id, or the name of a field of the slide.
        with: String,
        /// Share of the smaller text covered, in percent.
        pct: u32,
    },
    /// The text parameter `field` holds the bracketed placeholder `text`.
    Placeholder {
        /// Parameter that holds it.
        field: String,
        /// The bracketed text, cut to [`LintThresholds::max_quote_chars`].
        text: String,
    },
    /// The title announces `said` things, but no group of the body has that many.
    TitleCount {
        /// The count the title announces.
        said: u32,
        /// The size of the body's largest group (cards, list items, columns).
        shown: u32,
    },
    /// The widget param `param` holds a value the widget cannot honor: it draws a fallback.
    Param {
        /// The param of the element.
        param: String,
        /// What is wrong with its value.
        fault: ParamFault,
    },
}

/// How much a finding matters to the agent that caused it (t-2009).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LintSeverity {
    /// The slide is broken: text or a box leaves its limits, a placeholder or a param is
    /// left in. The agent must fix it before it calls the work done.
    Error,
    /// The slide may be fine as designed (an airy slide, a deliberate overlap, a title that
    /// counts loosely): worth a look, never a reason to loop.
    Advisory,
}

impl FindingKind {
    /// Whether the finding blocks ([`LintSeverity::Error`]) or only advises.
    #[must_use]
    pub fn severity(&self) -> LintSeverity {
        match self {
            Self::Overflow { .. } | Self::Placeholder { .. } | Self::Param { .. } => LintSeverity::Error,
            Self::Underfilled { .. } | Self::EmptyBody { .. } | Self::Overlap { .. } | Self::TitleCount { .. } => {
                LintSeverity::Advisory
            }
        }
    }

    /// Keys of all kinds, as [`FindingKind::key`] gives them.
    pub const KEYS: [&'static str; 7] =
        ["underfilled", "empty_body", "overflow", "overlap", "placeholder", "title_count", "param"];

    /// Stable key of the kind: counts, Fluent message `lint-<key>`.
    #[must_use]
    pub fn key(&self) -> &'static str {
        match self {
            Self::Underfilled { .. } => "underfilled",
            Self::EmptyBody { .. } => "empty_body",
            Self::Overflow { .. } => "overflow",
            Self::Overlap { .. } => "overlap",
            Self::Placeholder { .. } => "placeholder",
            Self::TitleCount { .. } => "title_count",
            Self::Param { .. } => "param",
        }
    }
}

/// Why a [`FindingKind::Param`] value cannot be honored; each fault has its Fluent message
/// `lint-param-<fault>` (kebab case).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ParamFault {
    /// A column ratio of `parts` parts for `columns` columns: the columns are drawn equal.
    WeightsCount {
        /// Parts of the ratio (`2:1` has 2).
        parts: usize,
        /// Columns the widget lays out.
        columns: usize,
    },
    /// A list of values that adds up to zero: nothing to share, the element is drawn empty.
    ZeroTotal,
    /// A value below zero: the element is drawn empty.
    NegativeValue,
    /// A progress `base/bar` with no `target`: an empty bar is drawn.
    MissingTarget,
    /// A progress `base/bar` whose `target` is zero or below: an empty bar is drawn.
    TargetNotPositive,
    /// A link whose endpoint `from` or `to` is unset, empty or names no item: it is not drawn.
    UnknownEndpoint {
        /// The key the link starts from (empty when unset).
        from: String,
        /// The key the link goes to (empty when unset).
        to: String,
    },
    /// A link from the item `key` to itself: it is not drawn.
    SelfLink {
        /// The key of the item.
        key: String,
    },
    /// A link that repeats an earlier one from `from` to `to`: it is drawn once.
    DuplicateLink {
        /// The key the link starts from.
        from: String,
        /// The key the link goes to.
        to: String,
    },
    /// A link from `from` to `to` that closes a loop over the links before it: it is not drawn.
    Cycle {
        /// The key the link starts from.
        from: String,
        /// The key the link goes to.
        to: String,
    },
    /// An item whose `key` an earlier item already has: only the first one is drawn.
    DuplicateKey {
        /// The repeated key.
        key: String,
    },
    /// A row with `found` values for `expected` columns: the missing ones are drawn empty.
    MissingCells {
        /// Values the row holds.
        found: usize,
        /// Columns the widget lays out.
        expected: usize,
    },
    /// A row with `found` values for `expected` columns: the extra ones are not drawn.
    ExtraCells {
        /// Values the row holds.
        found: usize,
        /// Columns the widget lays out.
        expected: usize,
    },
    /// `count` items of one list are marked recommended: only the first is highlighted.
    SeveralRecommended {
        /// Items marked.
        count: usize,
    },
    /// A `base/stat` trend with a single number: no sparkline is drawn.
    ShortTrend,
    /// A `base/gauge` whose maximum is not above its minimum: only its track is drawn.
    GaugeRange,
    /// A first cell set to span `span` columns of a grid of `columns`, fewer: it is drawn
    /// one cell wide and one cell high.
    SpanColumns {
        /// Columns the value spans.
        span: usize,
        /// Columns the widget lays out.
        columns: usize,
    },
}

/// The limit an [`FindingKind::Overflow`] passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverflowSide {
    /// The bottom of the body zone, of the element's frame, or of the page's content area.
    Bottom,
    /// The right edge of the body zone or of the page's content area.
    Right,
    /// The slide runs onto a page of its own.
    Page,
}

impl OverflowSide {
    /// Stable name, a Fluent selector.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Right => "right",
            Self::Page => "page",
        }
    }
}

/// The findings of `deck` as rendered into `layout`, in deck order (within a slide, in rule
/// order: underfilled, empty body, overflow, overlap, placeholder, title count, params; then each rule's
/// own order), at most [`LintThresholds::max_findings`]. `lists` are the bound lists the render
/// of this same `deck` read ([`crate::Renderer::lists`] right after rendering it): widget params
/// and placeholders are checked on those items, as Typst drew them. Lists read for another deck
/// check items it does not show. `registry` holds the widgets the render drew with: layouts and
/// elements are read through their schema.
/// `lang`, the interface language, reads title counts when the deck sets no language of its own.
#[must_use]
pub fn lint(
    deck: &Deck,
    lists: &ResolvedLists,
    layout: &Layout,
    registry: &WidgetRegistry,
    thresholds: &LintThresholds,
    lang: Option<&str>,
) -> Vec<Finding> {
    let scope = Scope::new(deck, layout);
    let filled = filled(deck, lists);
    let mut out = Vec::new();
    let empty = empty_body::check(&filled, registry, thresholds);
    // A slide told to have no body needs no word about how little of the zone it fills.
    let skip: HashSet<&str> = empty.iter().map(|f| f.slide.as_str()).collect();
    underfilled::check(&scope, registry, thresholds, &skip, &mut out);
    out.extend(empty);
    overflow::check(&scope, thresholds, &mut out);
    overlap::check(&scope, thresholds, &mut out);
    placeholder::check(&filled, thresholds, &mut out);
    title_count::check(deck, lang, thresholds, &mut out);
    params::check(&filled, lists, &mut out);
    // Stable: within a slide, rule order then each rule's own order. No dedup: a rule reports
    // equal findings only when each stands for its own item (two compare criteria short of cells).
    out.sort_by_key(|f| scope.order(&f.slide));
    if out.len() > thresholds.max_findings {
        tracing::warn!(found = out.len(), kept = thresholds.max_findings, "slide lint findings cut");
        out.truncate(thresholds.max_findings);
    }
    out
}

/// Whether `slide` is drawn in a sparse layout ([`LintThresholds::sparse_layouts`]): its
/// `layout` choice as Typst reads it, the schema default when unset or not one of its values.
/// A slide whose kind declares no `layout` choice is not sparse.
fn sparse(slide: &Slide, registry: &WidgetRegistry, thresholds: &LintThresholds) -> bool {
    let Some(param) = registry.get(&slide.kind).and_then(|s| s.param("layout")) else { return false };
    let ParamType::Choice { values } = &param.ty else { return false };
    let set = slide.params.text("layout").filter(|l| values.iter().any(|v| v == l));
    let layout = set.or_else(|| param.default.as_ref().and_then(|d| d.as_str()));
    layout.is_some_and(|l| thresholds.sparse_layouts.contains(&l))
}

/// `deck` with each bound flat list replaced by the items the render read. A pending list
/// keeps its binding, so it is never read as empty: Typst draws no items for it either, and
/// the session reports it pending (`issue-list-pending`).
fn filled<'a>(deck: &'a Deck, lists: &ResolvedLists) -> Cow<'a, Deck> {
    let read: ResolvedLists = lists
        .iter()
        .filter(|(_, l)| matches!(l, ResolvedList::Items(_)))
        .map(|(k, l)| (k.clone(), l.clone()))
        .collect();
    fill_lists(deck, &read)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod mod_tests;
