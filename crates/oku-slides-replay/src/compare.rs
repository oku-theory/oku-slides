//! Comparing runs: their scores side by side, with deltas against the first run.

use std::collections::BTreeMap;
use std::path::PathBuf;

use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome};
use serde::Serialize;

use crate::error::ReplayError;
use crate::report::cache_percent;
use crate::run::{AgentSpec, CacheTokens, CostTotal, FulfilmentStep, RunRecord};
use crate::scores::{Judged, Scores};

/// One run in a [`Comparison`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunSummary {
    /// The run's agent folder, as the report must name it (relative to the report for its pictures).
    pub dir: PathBuf,
    /// The agent replayed.
    pub agent: AgentSpec,
    /// Headline of the final deck; `None` when it was not judged.
    pub headline: Option<f32>,
    /// Mean of the judged steps' headlines; `None` when none was judged.
    pub steps_mean: Option<f32>,
    /// Mean scores of the final deck.
    pub scores: Option<Scores>,
    /// `scores` minus the first run's, per dimension; `None` when either side is.
    pub delta: Option<Scores>,
    /// `headline` minus the first run's; `None` when either side is.
    pub headline_delta: Option<f32>,
    /// Cost of the run, unknown turns apart.
    pub cost: CostTotal,
    /// Wall time of the steps.
    pub duration_ms: u64,
    /// Answers given by a default rather than a rule.
    pub flagged: usize,
    /// Steps the router sent to the simple agent.
    pub simple: usize,
    /// Steps the router routed; 0 for a run with one target.
    pub routed: usize,
    /// Steps the router could not decide and sent to the complex agent.
    pub fallbacks: usize,
    /// Blocking slide lint findings of the last step's deck (advisories are not counted); `None`
    /// when not recorded.
    pub lint: Option<u32>,
    /// `lint` minus the first run's; `None` when either side is.
    pub lint_delta: Option<i64>,
    /// The replayed steps' cache tokens together; `None` when a step's are unknown.
    pub cache: Option<CacheTokens>,
    /// What the fulfilment judge cost and found; `None` when it did not run in this run.
    pub fulfilment: Option<FulfilmentSummary>,
}

/// A run's fulfilment judgements together.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FulfilmentSummary {
    /// The judge's known cost, USD.
    pub cost_usd: f64,
    /// Steps whose agent or judge cost is unknown, left out of `cost_usd` and `share`.
    pub unknown: usize,
    /// `cost_usd` as a percentage of the known cost of the agent and the judge together, the
    /// scoring judge left out; `None` when that is 0.
    pub share: Option<f64>,
    /// Judgements that found items missing.
    pub found: usize,
    /// Judgements that found nothing missing.
    pub nothing: usize,
    /// Judgements that gave no answer, per failure (its `snake_case` name).
    pub failed: BTreeMap<String, usize>,
    /// Judgements a newer app recorded with an outcome this build does not know.
    pub other: usize,
}

/// Runs of one scenario, from one start, with one judge, side by side.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparison {
    /// The runs, in the order given; the first is the reference of every delta.
    pub runs: Vec<RunSummary>,
    /// Per step id, each run's headline; `None` for a step it lacks or did not judge.
    pub per_step: BTreeMap<u32, Vec<Option<f32>>>,
    /// Per step id, each run's headline minus the first run's.
    pub per_step_delta: BTreeMap<u32, Vec<Option<f32>>>,
}

/// Compares `runs`, each with the folder it was read from.
///
/// # Errors
/// [`crate::ReplayErrorKind::CompareTooFew`] for fewer than two runs;
/// [`crate::ReplayErrorKind::CompareMismatch`] when a run's scenario, first step, start checkpoint,
/// judge model, rubric or `packs_updated` differs from the first run's. Different step sets and
/// adopted versions are fine.
pub fn compare(runs: &[(PathBuf, RunRecord)]) -> Result<Comparison, ReplayError> {
    let Some(((_, first), rest)) = runs.split_first().filter(|(_, rest)| !rest.is_empty()) else {
        return Err(ReplayError::compare_too_few());
    };
    let sha = |r: &RunRecord| r.meta.base.as_ref().map(|b| b.checkpoint_sha256.clone());
    for (_, run) in rest {
        let (a, b) = (&first.meta, &run.meta);
        let differs = if a.scenario != b.scenario {
            Some("scenario")
        } else if a.start_step != b.start_step {
            Some("start_step")
        } else if sha(first) != sha(run) {
            Some("checkpoint")
        } else if a.judge_model != b.judge_model {
            Some("judge_model")
        } else if a.rubric_sha256 != b.rubric_sha256 {
            Some("rubric")
        } else if a.packs_updated != b.packs_updated {
            Some("packs_updated")
        } else {
            None
        };
        if let Some(field) = differs {
            return Err(ReplayError::compare_mismatch(field));
        }
    }
    let reference = final_scores(first);
    let reference_headline = final_headline(first);
    let reference_lint = final_lint(first);
    let summaries = runs
        .iter()
        .map(|(dir, run)| {
            let scores = final_scores(run);
            let headline = final_headline(run);
            let (simple, routed) = run.routed_simple();
            let lint = final_lint(run);
            RunSummary {
                dir: dir.clone(),
                agent: run.meta.agent.clone(),
                headline,
                steps_mean: steps_mean(run),
                scores,
                delta: scores.zip(reference).map(|(s, r)| minus(&s, &r)),
                headline_delta: headline.zip(reference_headline).map(|(h, r)| h - r),
                cost: run.cost(),
                duration_ms: run.steps.iter().fold(0, |sum, s| sum.saturating_add(s.duration_ms)),
                flagged: run.flagged(),
                simple,
                routed,
                fallbacks: run.fallbacks(),
                lint,
                lint_delta: lint.zip(reference_lint).map(|(n, r)| i64::from(n) - i64::from(r)),
                cache: run.cache(),
                fulfilment: fulfilment(run),
            }
        })
        .collect();
    let ids: Vec<u32> = {
        let mut ids: Vec<u32> = runs.iter().flat_map(|(_, r)| r.steps.iter().map(|s| s.id)).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };
    let mut per_step = BTreeMap::new();
    let mut per_step_delta = BTreeMap::new();
    for id in ids {
        let headlines: Vec<Option<f32>> = runs.iter().map(|(_, r)| step_headline(r, id)).collect();
        let deltas = headlines.iter().map(|h| h.zip(headlines[0]).map(|(h, first)| h - first)).collect();
        per_step.insert(id, headlines);
        per_step_delta.insert(id, deltas);
    }
    Ok(Comparison { runs: summaries, per_step, per_step_delta })
}

impl Comparison {
    /// One row per run; a missing number is `-`.
    #[must_use]
    pub fn rows(&self) -> Vec<CompareRow> {
        let number = |v: Option<f32>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"));
        self.runs
            .iter()
            .map(|r| CompareRow {
                agent: r.agent.dir_name(),
                headline: number(r.headline),
                delta: r.headline_delta.map_or_else(|| "-".to_owned(), |d| format!("{d:+.2}")),
                steps: number(r.steps_mean),
                cost: format!("{:.4}", r.cost.known_usd),
                unknown_turns: r.cost.unknown_turns,
                flagged: r.flagged,
                simple: r.simple,
                routed: r.routed,
                fallbacks: r.fallbacks,
                cache: cache_percent(r.cache),
                fulfilment: r.fulfilment.as_ref().map(FulfilmentRow::of),
            })
            .collect()
    }
}

/// One run's line of `replay compare`, numbers already formatted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareRow {
    /// The agent's folder name.
    pub agent: String,
    /// Final headline, or `-`.
    pub headline: String,
    /// Its difference with the first run's, signed, or `-`.
    pub delta: String,
    /// Mean of the steps' headlines, or `-`.
    pub steps: String,
    /// The known cost in USD.
    pub cost: String,
    /// Turns whose cost is unknown, left out of `cost`.
    pub unknown_turns: usize,
    /// Answers given by a default.
    pub flagged: usize,
    /// Steps the router sent to the simple agent.
    pub simple: usize,
    /// Steps the router routed; 0 for a run with one target.
    pub routed: usize,
    /// Steps the router could not decide.
    pub fallbacks: usize,
    /// The share of the input read from the prompt cache, in percent; `None`: unknown.
    pub cache: Option<String>,
    /// The fulfilment judge's line; `None` when it did not run.
    pub fulfilment: Option<FulfilmentRow>,
}

/// A run's fulfilment judge figures, already formatted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FulfilmentRow {
    /// The judge's known cost in USD.
    pub cost: String,
    /// Steps whose agent or judge cost is unknown, left out of `cost` (the judge's) and `share`.
    pub unknown: usize,
    /// The judge's share of the known cost of the agent and the judge, in percent to a tenth, or `-`.
    pub share: String,
    /// Judgements that found items missing.
    pub found: usize,
    /// Judgements that found nothing missing.
    pub nothing: usize,
    /// Judgements without an answer: `0`, or the count and each failure (`3 (timeout 2, invalid 1)`).
    pub failed: String,
    /// Judgements whose outcome this build does not know (a newer app's).
    pub other: usize,
}

impl FulfilmentRow {
    /// The arguments of the line `replay-report-fulfilment` for the run of `agent`.
    #[must_use]
    pub fn args(&self, agent: &str) -> [(&'static str, String); 8] {
        [
            ("agent", agent.to_owned()),
            ("cost", self.cost.clone()),
            ("share", self.share.clone()),
            ("unknown", self.unknown.to_string()),
            ("found", self.found.to_string()),
            ("nothing", self.nothing.to_string()),
            ("failed", self.failed.clone()),
            ("other", self.other.to_string()),
        ]
    }

    fn of(f: &FulfilmentSummary) -> Self {
        let total: usize = f.failed.values().sum();
        let failed = if total == 0 {
            "0".to_owned()
        } else {
            let each: Vec<String> = f.failed.iter().map(|(why, n)| format!("{why} {n}")).collect();
            format!("{total} ({})", each.join(", "))
        };
        Self {
            cost: format!("{:.4}", f.cost_usd),
            unknown: f.unknown,
            share: f.share.map_or_else(|| "-".to_owned(), |share| format!("{share:.1}")),
            found: f.found,
            nothing: f.nothing,
            failed,
            other: f.other,
        }
    }
}

/// What the fulfilment judge cost and found over `run`; `None` when it ran on no step.
fn fulfilment(run: &RunRecord) -> Option<FulfilmentSummary> {
    let steps: Vec<&FulfilmentStep> = run.steps.iter().filter_map(|s| s.fulfilment.as_ref()).collect();
    if steps.is_empty() {
        return None;
    }
    let cost_usd = steps.iter().filter_map(|f| f.cost_usd).fold(0.0, |all, c| all + c);
    // A step whose agent or judge cost is unknown makes the share partial.
    let played = || run.steps.iter().filter(|s| !s.skipped);
    let unknown = played()
        .filter(|s| s.cost_usd.is_none() || s.fulfilment.as_ref().is_some_and(|f| f.cost_usd.is_none()))
        .count();
    // The scoring judge is the replay's own spend, not the app's: it stays out of the share.
    let agent: f64 = played().filter_map(|s| s.cost_usd).sum();
    let total = agent + cost_usd;
    let share = (total > 0.0).then(|| cost_usd / total * 100.0);
    let (mut found, mut nothing, mut failed, mut other) = (0, 0, BTreeMap::new(), 0);
    for outcome in steps.iter().flat_map(|f| &f.outcomes) {
        match outcome {
            FulfilmentOutcome::Found(_) => found += 1,
            FulfilmentOutcome::Nothing => nothing += 1,
            FulfilmentOutcome::Failed(why) => *failed.entry(failure_name(*why).to_owned()).or_insert(0) += 1,
            FulfilmentOutcome::Unknown(_) => other += 1,
        }
    }
    Some(FulfilmentSummary { cost_usd, unknown, share, found, nothing, failed, other })
}

/// The `snake_case` name of `why`, as the usage record writes it.
fn failure_name(why: FulfilmentFailure) -> &'static str {
    match why {
        FulfilmentFailure::Launch => "launch",
        FulfilmentFailure::GivenUp => "given_up",
        FulfilmentFailure::Timeout => "timeout",
        FulfilmentFailure::ToolCall => "tool_call",
        FulfilmentFailure::Invalid => "invalid",
        FulfilmentFailure::Error => "error",
        FulfilmentFailure::Cut => "cut",
        FulfilmentFailure::Stale => "stale",
    }
}

/// The judged outcome's mean scores and headline, when it has a verdict.
fn verdict(judged: Option<&Judged>) -> Option<(Scores, f32)> {
    match judged? {
        Judged::Verdict { mean, headline, .. } => Some((*mean, *headline)),
        Judged::Unjudged { .. } => None,
    }
}

fn final_scores(run: &RunRecord) -> Option<Scores> {
    verdict(run.final_judged.as_ref()).map(|(s, _)| s)
}

fn final_headline(run: &RunRecord) -> Option<f32> {
    verdict(run.final_judged.as_ref()).map(|(_, h)| h)
}

fn final_lint(run: &RunRecord) -> Option<u32> {
    run.steps.last()?.lint_errors()
}

fn step_headline(run: &RunRecord, id: u32) -> Option<f32> {
    let step = run.steps.iter().find(|s| s.id == id)?;
    verdict(step.judged.as_ref()).map(|(_, h)| h)
}

fn steps_mean(run: &RunRecord) -> Option<f32> {
    let headlines: Vec<f32> = run.steps.iter().filter_map(|s| verdict(s.judged.as_ref())).map(|(_, h)| h).collect();
    if headlines.is_empty() {
        return None;
    }
    // A step count never nears the range where `f32` loses integers.
    #[expect(clippy::cast_precision_loss, reason = "a count of steps")]
    Some(headlines.iter().sum::<f32>() / headlines.len() as f32)
}

/// `a - b` per dimension.
fn minus(a: &Scores, b: &Scores) -> Scores {
    let (a, b) = (a.values(), b.values());
    Scores::from_values(std::array::from_fn(|i| a[i] - b[i]))
}

#[cfg(test)]
#[path = "compare_tests.rs"]
mod compare_tests;
