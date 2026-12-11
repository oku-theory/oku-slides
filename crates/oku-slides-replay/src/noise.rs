//! The noise of judged range headlines, pooled over a training, and the margins it sets.
//!
//! A range's headline varies with the judge (its samples disagree) and with the replay (the agent
//! does not redo the same deck). The judge's variance is pooled over every judged range; the
//! replay's comes from the baseline, which replays the train range twice per agent. A difference
//! of mean headlines is kept as real only when it passes `z` standard errors of that difference.

use serde::{Deserialize, Serialize};

/// Judge and replay noise pooled over a training's judged ranges.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Noise {
    /// Sum over judged ranges of the squared deviations of the sample headlines from their mean.
    pub judge_ss: f32,
    /// Degrees of freedom of `judge_ss`: each range's samples minus one, summed.
    pub judge_df: u32,
    /// Fewest judge samples behind one range's headline (0 before any).
    pub samples: u32,
    /// Variance of one range's headline between two replays of the baseline, pooled over agents.
    pub replay_var: f32,
}

/// What a margin compares: a mean of `new_runs` replays against one of `best_runs`, per agent,
/// averaged over `agents`; every count is at least 1.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Margin {
    /// Standard errors a difference must pass.
    pub(crate) z: f32,
    /// Smallest margin.
    pub(crate) min: f32,
    pub(crate) new_runs: u32,
    pub(crate) best_runs: u32,
    pub(crate) agents: u32,
}

impl Noise {
    /// Adds the sample headlines of one judged range.
    pub(crate) fn add_samples(&mut self, headlines: &[f32]) {
        if headlines.is_empty() {
            return;
        }
        // Judge samples are counted in a u8: exact in u32 and f32.
        #[expect(clippy::cast_possible_truncation, reason = "at most 255 judge samples")]
        let n = headlines.len() as u32;
        #[expect(clippy::cast_precision_loss, reason = "at most 255 judge samples")]
        let mean = headlines.iter().sum::<f32>() / n as f32;
        self.judge_ss += headlines.iter().map(|h| (h - mean).powi(2)).sum::<f32>();
        self.judge_df += n - 1;
        self.samples = if self.samples == 0 { n } else { self.samples.min(n) };
    }

    /// Sets the replay variance from each agent's two baseline train headlines.
    pub(crate) fn set_replay_pairs(&mut self, pairs: &[(f32, f32)]) {
        if pairs.is_empty() {
            return;
        }
        #[expect(clippy::cast_precision_loss, reason = "a handful of agents")]
        let n = pairs.len() as f32;
        self.replay_var = pairs.iter().map(|(a, b)| (a - b).powi(2) / 2.0).sum::<f32>() / n;
    }

    /// Variance of one range's headline: the replay's, or the judge's over a range's samples
    /// when larger (the replay's rests on one pair per agent, the judge's on every range).
    pub(crate) fn range_var(&self) -> f32 {
        let judge = if self.judge_df == 0 || self.samples == 0 {
            0.0
        } else {
            #[expect(clippy::cast_precision_loss, reason = "counts of judge samples")]
            let var = self.judge_ss / self.judge_df as f32 / self.samples as f32;
            var
        };
        self.replay_var.max(judge)
    }

    /// `z` standard errors of the difference `m` describes, at least `m.min`.
    pub(crate) fn margin(&self, m: &Margin) -> f32 {
        #[expect(clippy::cast_precision_loss, reason = "a handful of runs and agents")]
        let (new, best, agents) = (m.new_runs as f32, m.best_runs as f32, m.agents as f32);
        let se = (self.range_var() * (1.0 / new + 1.0 / best) / agents).sqrt();
        m.min.max(m.z * se)
    }
}

#[cfg(test)]
#[path = "noise_tests.rs"]
mod noise_tests;
