//! Deterministic slide lint, read from the compiled [`Layout`] and the deck: body zones
//! filled only at the top, boxes past their limit, texts over each other, bracketed
//! placeholders left in, titles announcing a count the body does not show. Findings are data;
//! the host words them through Fluent (`lint-<key>`). The render worker runs it after each deck
//! render (t-327).

#[cfg(test)]
mod fixture;
mod overflow;
mod overlap;
mod placeholder;
mod scope;
mod thresholds;
mod title_count;
mod underfilled;

use oku_slides_core::Deck;
use serde::{Deserialize, Serialize};

use crate::Layout;
use scope::Scope;
pub use thresholds::LintThresholds;

/// A defect of one slide, or of one element of it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Finding {
    /// Id of the slide.
    pub slide: String,
    /// Id of the element; `None` for the slide itself or one of its own fields.
    pub element: Option<String>,
    /// What is wrong, with its measure.
    pub kind: FindingKind,
}

/// What a [`Finding`] reports; its numbers are integers, so a finding has an identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum FindingKind {
    /// The body zone is filled only down to `fill_pct` % of its height.
    Underfilled {
        /// How far down the zone the lowest element ends, in percent.
        fill_pct: u32,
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
}

impl FindingKind {
    /// Keys of all kinds, as [`FindingKind::key`] gives them.
    pub const KEYS: [&'static str; 5] = ["underfilled", "overflow", "overlap", "placeholder", "title_count"];

    /// Stable key of the kind: counts, Fluent message `lint-<key>`.
    #[must_use]
    pub fn key(&self) -> &'static str {
        match self {
            Self::Underfilled { .. } => "underfilled",
            Self::Overflow { .. } => "overflow",
            Self::Overlap { .. } => "overlap",
            Self::Placeholder { .. } => "placeholder",
            Self::TitleCount { .. } => "title_count",
        }
    }
}

/// The limit an [`FindingKind::Overflow`] passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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

/// The findings of `deck` as rendered into `layout`, in deck order, at most
/// [`LintThresholds::max_findings`]. `lang`, the interface language, reads title counts when
/// the deck sets no language of its own.
#[must_use]
pub fn lint(deck: &Deck, layout: &Layout, thresholds: &LintThresholds, lang: Option<&str>) -> Vec<Finding> {
    let scope = Scope::new(deck, layout);
    let mut out = Vec::new();
    underfilled::check(&scope, thresholds, &mut out);
    overflow::check(&scope, thresholds, &mut out);
    overlap::check(&scope, thresholds, &mut out);
    placeholder::check(deck, thresholds, &mut out);
    title_count::check(deck, lang, thresholds, &mut out);
    out.sort_by(|a, b| scope.order(&a.slide).cmp(&scope.order(&b.slide)).then_with(|| a.cmp(b)));
    out.dedup();
    if out.len() > thresholds.max_findings {
        tracing::warn!(found = out.len(), kept = thresholds.max_findings, "slide lint findings cut");
        out.truncate(thresholds.max_findings);
    }
    out
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod mod_tests;
