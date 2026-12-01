//! Scores, weights and the judge's verdicts.

use serde::{Deserialize, Serialize};

use crate::error::{BadWeightsSnafu, ReplayError};

/// The six criteria, each in `1.0..=5.0`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Scores {
    /// Variety and fit of the layouts.
    pub layout_richness: f32,
    /// Quality of the widgets used.
    pub widget_craft: f32,
    /// Visual hierarchy and polish.
    pub hierarchy_polish: f32,
    /// Absence of defects (5 is none).
    pub defects: f32,
    /// Whether the prompts were followed.
    pub instruction_fidelity: f32,
    /// Whether the facts of the prompts are kept.
    pub fact_fidelity: f32,
}

/// Weights of the headline score, from the `[weights]` table; all optional.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Weights {
    /// Weight of `layout_richness`.
    pub layout_richness: f32,
    /// Weight of `widget_craft`.
    pub widget_craft: f32,
    /// Weight of `hierarchy_polish`.
    pub hierarchy_polish: f32,
    /// Weight of `defects`.
    pub defects: f32,
    /// Weight of `instruction_fidelity`.
    pub instruction_fidelity: f32,
    /// Weight of `fact_fidelity`.
    pub fact_fidelity: f32,
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            layout_richness: 3.0,
            widget_craft: 3.0,
            hierarchy_polish: 2.0,
            defects: 2.0,
            instruction_fidelity: 1.0,
            fact_fidelity: 1.0,
        }
    }
}

impl Scores {
    /// The six scores, in declaration order.
    pub(crate) fn values(&self) -> [f32; 6] {
        [
            self.layout_richness,
            self.widget_craft,
            self.hierarchy_polish,
            self.defects,
            self.instruction_fidelity,
            self.fact_fidelity,
        ]
    }

    /// The scores of `values`, in declaration order.
    pub(crate) fn from_values(v: [f32; 6]) -> Self {
        Self {
            layout_richness: v[0],
            widget_craft: v[1],
            hierarchy_polish: v[2],
            defects: v[3],
            instruction_fidelity: v[4],
            fact_fidelity: v[5],
        }
    }

    /// Whether every score is finite and in `1.0..=5.0`.
    pub(crate) fn in_range(&self) -> bool {
        self.values().iter().all(|v| v.is_finite() && (1.0..=5.0).contains(v))
    }
}

impl Weights {
    fn all(&self) -> [f32; 6] {
        [
            self.layout_richness,
            self.widget_craft,
            self.hierarchy_polish,
            self.defects,
            self.instruction_fidelity,
            self.fact_fidelity,
        ]
    }

    /// The weighted mean of `s`. Call [`Weights::validate`] first: the sum must be positive.
    #[must_use]
    pub fn headline(&self, s: &Scores) -> f32 {
        let values = s.values();
        let weights = self.all();
        let total: f32 = weights.iter().sum();
        weights.iter().zip(values).map(|(w, v)| w * v).sum::<f32>() / total
    }

    /// Checks every weight is finite and non-negative, with a positive sum.
    ///
    /// # Errors
    /// [`crate::ReplayErrorKind::BadWeights`].
    pub fn validate(&self) -> Result<(), ReplayError> {
        let all = self.all();
        if all.iter().any(|w| !w.is_finite() || *w < 0.0) {
            return BadWeightsSnafu { reason: "weights must be finite and not negative" }
                .fail()
                .map_err(ReplayError::from);
        }
        let sum: f32 = all.iter().sum();
        if !sum.is_finite() || sum <= 0.0 {
            return BadWeightsSnafu { reason: "weights must have a positive sum" }.fail().map_err(ReplayError::from);
        }
        Ok(())
    }
}

/// A judge's comment on one slide.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlideComment {
    /// Slide number, from 1.
    pub slide: u32,
    /// The comment.
    pub comment: String,
}

/// One judge sample.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    /// The six scores.
    pub scores: Scores,
    /// Comments per slide.
    pub per_slide: Vec<SlideComment>,
    /// Overall summary.
    pub summary: String,
}

/// The outcome of judging one step or one deck.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Judged {
    /// At least one sample parsed.
    Verdict {
        /// The parsed samples.
        samples: Vec<Verdict>,
        /// Mean of the samples' scores.
        mean: Scores,
        /// Headline of `mean`.
        headline: f32,
        /// Largest headline difference between samples.
        spread: f32,
        /// Judge cost; `None` when unknown (never counted as 0).
        cost_usd: Option<f64>,
    },
    /// The judge's output could not be used.
    Unjudged {
        /// The raw output kept for inspection.
        raw: String,
        /// Why it was refused.
        reason: String,
    },
}

impl Judged {
    /// Why a judged value read from a file cannot be trusted: a score outside `1.0..=5.0`, a
    /// headline or spread that is not finite, or a cost that is not finite and non-negative.
    pub(crate) fn invalid(&self) -> Option<&'static str> {
        let Self::Verdict { samples, mean, headline, spread, cost_usd } = self else { return None };
        if !mean.in_range() || samples.iter().any(|s| !s.scores.in_range()) {
            return Some("a score is not a finite number in 1..=5");
        }
        if !headline.is_finite() || !spread.is_finite() {
            return Some("the headline or spread is not finite");
        }
        if cost_usd.is_some_and(|c| !c.is_finite() || c < 0.0) {
            return Some("the judge cost is not a finite non-negative number");
        }
        None
    }

    /// The judge's cost: `None` when unknown, including an unjudged outcome.
    #[must_use]
    pub fn cost_usd(&self) -> Option<f64> {
        match self {
            Self::Verdict { cost_usd, .. } => *cost_usd,
            Self::Unjudged { .. } => None,
        }
    }
}

#[cfg(test)]
#[path = "scores_tests.rs"]
mod scores_tests;
