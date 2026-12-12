//! Resuming a training: what its replays were made with, the loop's scores, and what a resume
//! restores, reuses and sets aside.

use std::path::{Path, PathBuf};

use oku_slides_platform::storage::Storage;
use serde::{Deserialize, Serialize};

use crate::error::ReplayError;
use crate::noise::Noise;
use crate::not_resumable::{NotResumable, SetupField};
use crate::range::StepRange;
use crate::run::{AgentSpec, RunRecord};
use crate::scores::Judged;
use crate::train::{Iteration, State, TrainLog};
use crate::variant::{copy_variant, validate_variant, variant_hash};

/// What every replay of a training is made with; a resume needs the same.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrainSetup {
    /// The scenario's name.
    pub scenario: String,
    /// The range a variant is trained on.
    pub train: StepRange,
    /// The range a variant must not regress on.
    pub holdout: StepRange,
    /// The start variant's `variant_hash`.
    pub variant_sha256: String,
    /// The judge's model, or its command when it is not the default one.
    pub judge_model: String,
    /// Judge calls per judged step.
    pub judge_samples: u32,
    /// Judge calls on a range's final deck, whose mean headline training compares.
    pub final_judge_samples: u32,
    /// SHA-256 of the rubric, hex.
    pub rubric_sha256: String,
    /// Whether the start deck takes every pack and theme update first (on unless `--keep-pins`).
    pub packs_updated: bool,
    /// SHA-256 of the checkpoint the train range starts from; `None`: a fresh deck.
    pub train_base: Option<String>,
    /// SHA-256 of the checkpoint the holdout range starts from; `None`: a fresh deck.
    pub holdout_base: Option<String>,
}

impl TrainSetup {
    /// The first field differing from `saved`; `None` when they are the same.
    #[must_use]
    pub fn differs(&self, saved: &Self) -> Option<SetupField> {
        let fields = [
            (SetupField::Scenario, self.scenario == saved.scenario),
            (SetupField::TrainRange, self.train == saved.train),
            (SetupField::HoldoutRange, self.holdout == saved.holdout),
            (SetupField::StartVariant, self.variant_sha256 == saved.variant_sha256),
            (SetupField::Judge, self.judge_model == saved.judge_model),
            (SetupField::JudgeSamples, self.judge_samples == saved.judge_samples),
            (SetupField::FinalJudgeSamples, self.final_judge_samples == saved.final_judge_samples),
            (SetupField::Rubric, self.rubric_sha256 == saved.rubric_sha256),
            (
                if saved.packs_updated { SetupField::PinsAdopted } else { SetupField::PinsFrozen },
                self.packs_updated == saved.packs_updated,
            ),
            (SetupField::TrainBase, self.train_base == saved.train_base),
            (SetupField::HoldoutBase, self.holdout_base == saved.holdout_base),
        ];
        fields.into_iter().find_map(|(field, same)| (!same).then_some(field))
    }

    /// Whether `record` is a finished, judged run of the start variant with `agent` over `range`,
    /// made with this setup: no step failed, the final deck has a verdict of every sample.
    #[must_use]
    pub fn reusable(&self, record: &RunRecord, agent: &AgentSpec, range: &StepRange) -> bool {
        let m = &record.meta;
        let base = if *range == self.train { &self.train_base } else { &self.holdout_base };
        let judged = match &record.final_judged {
            Some(Judged::Verdict { samples, .. }) => u32::try_from(samples.len()) == Ok(self.final_judge_samples),
            _ => false,
        };
        judged
            && m.scenario == self.scenario
            && m.agent == *agent
            && m.range == *range
            && m.judge_model.as_deref() == Some(self.judge_model.as_str())
            && m.rubric_sha256.as_deref() == Some(self.rubric_sha256.as_str())
            && m.variant_sha256.as_deref() == Some(self.variant_sha256.as_str())
            && m.packs_updated == self.packs_updated
            && m.base.as_ref().map(|b| &b.checkpoint_sha256) == base.as_ref()
            && record.steps.iter().all(|s| s.error.is_none())
    }
}

/// The training loop's scores, kept in `train.json` so a resume goes on from them.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TrainState {
    /// The best variant's train headline per agent.
    pub best_train: Vec<f32>,
    /// The baseline's holdout headline per agent.
    pub holdout_floor: Vec<f32>,
    /// Judge and replay noise of every judged range so far.
    pub noise: Noise,
    /// Replays behind each `best_train` headline: 2 for the baseline, 1 for a kept variant.
    pub best_runs: u32,
}

/// One resume, as `train.json` records it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Resumption {
    /// Iterations taken from the log as they were (0: the baseline is redone).
    pub restored: u32,
    /// The run folders reused instead of replayed.
    pub reused: Vec<PathBuf>,
    /// The folders of an interrupted iteration, renamed aside.
    pub set_aside: Vec<PathBuf>,
    /// The log's iterations not restored: a failed baseline.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dropped: Vec<Iteration>,
}

/// A training to resume: its log and the records of its runs.
#[derive(Debug, Clone)]
pub struct Resume {
    /// Its `train.json`.
    pub log: TrainLog,
    /// Each run's agent folder and record, in replay order.
    pub runs: Vec<(PathBuf, RunRecord)>,
}

/// Takes the first run of `pool` that [`TrainSetup::reusable`] accepts.
pub(crate) fn take_reusable(
    pool: &mut Vec<(PathBuf, RunRecord)>,
    setup: &TrainSetup,
    agent: &AgentSpec,
    range: StepRange,
) -> Option<(PathBuf, RunRecord)> {
    let at = pool.iter().position(|(_, record)| setup.reusable(record, agent, &range))?;
    Some(pool.remove(at))
}

/// Puts the log of `resume` back into `state`; returns the runs a redone baseline may reuse.
///
/// The setup and agents must be the log's. When the baseline succeeded, every logged iteration
/// is restored as it was, with the loop's scores; the best variant must still hash as logged.
/// Otherwise the baseline is redone (its failed record kept in the resumption). The cost goes on
/// from the log's. The folders an interrupted iteration left (`variant-NN`, `evidence-NN`) are
/// renamed `*-interrupted-K`, never deleted; a `variant-00` holding the start variant is kept.
///
/// # Errors
/// `TrainNotResumable`; `VariantLayout` for a refused best variant; `Write`.
pub(crate) fn restore(state: &mut State<'_>, resume: Resume) -> Result<Vec<(PathBuf, RunRecord)>, ReplayError> {
    let Resume { log, runs } = resume;
    let Some(saved) = &log.setup else {
        return Err(ReplayError::train_not_resumable(NotResumable::NoSetup));
    };
    if let Some(field) = state.cfg.setup.differs(saved) {
        return Err(ReplayError::train_not_resumable(NotResumable::SetupDiffers(field)));
    }
    if log.agents != state.cfg.agents {
        return Err(ReplayError::train_not_resumable(NotResumable::AgentsDiffer));
    }
    let mut resumption = Resumption::default();
    let k = log.resumes.len() + 1;
    state.log.cost = log.cost;
    state.log.resumes = log.resumes;
    let next = if log.iterations.first().is_some_and(|it| it.kept) {
        let Some(nums) = log.state else {
            return Err(ReplayError::train_not_resumable(NotResumable::BaselineScoresMissing));
        };
        restore_iterations(state, log.iterations, nums, log.best)?;
        resumption.restored = u32::try_from(state.log.iterations.len()).unwrap_or(u32::MAX);
        state.log.iterations.len()
    } else {
        resumption.dropped = log.iterations;
        0
    };
    let names = [format!("variant-{next:02}"), format!("evidence-{next:02}")];
    for name in names {
        let dir = state.out.join(&name);
        if !exists(state.storage, &dir)? || (next == 0 && holds_start(state, &dir)) {
            continue;
        }
        let aside = state.out.join(format!("{name}-interrupted-{k}"));
        if exists(state.storage, &aside)? {
            return Err(ReplayError::write(&aside, "already there"));
        }
        state.storage.rename(&dir, &aside).map_err(|e| ReplayError::write(&aside, e))?;
        resumption.set_aside.push(aside);
    }
    if next == 0 && !exists(state.storage, &state.log.best)? {
        copy_variant(&state.best, &state.log.best, state.storage)?;
    }
    state.log.resumes.push(resumption);
    Ok(runs)
}

/// Restores a logged training whose baseline succeeded: iterations, scores, seen variants, notes
/// and best variant, checked against its logged hash.
fn restore_iterations(
    state: &mut State<'_>,
    iterations: Vec<Iteration>,
    nums: TrainState,
    best: PathBuf,
) -> Result<(), ReplayError> {
    let agents = state.cfg.agents.len();
    if nums.best_train.len() != agents || nums.holdout_floor.len() != agents {
        return Err(ReplayError::train_not_resumable(NotResumable::ScoresMismatch));
    }
    for it in &iterations {
        if !it.variant_hash.is_empty() {
            state.seen.insert(it.variant_hash.clone());
        }
        if it.n > 0 {
            let note = state.out.join(format!("iteration-{:02}.md", it.n));
            if !exists(state.storage, &note)? {
                return Err(ReplayError::train_not_resumable(NotResumable::note_missing(&note)));
            }
            state.evidence.push(note);
        }
    }
    let best_hash = iterations.iter().rev().find(|it| it.kept).map(|it| it.variant_hash.clone()).unwrap_or_default();
    let files = validate_variant(&best, state.storage)?;
    if variant_hash(&files) != best_hash {
        return Err(ReplayError::train_not_resumable(NotResumable::best_variant_changed(&best)));
    }
    state.best = files;
    state.log.best = best;
    state.log.iterations = iterations;
    state.nums = nums;
    state.baselined = true;
    Ok(())
}

/// Whether `dir` holds the start variant, unchanged.
fn holds_start(state: &State<'_>, dir: &Path) -> bool {
    validate_variant(dir, state.storage).is_ok_and(|files| variant_hash(&files) == state.cfg.setup.variant_sha256)
}

fn exists(storage: &Storage, path: &Path) -> Result<bool, ReplayError> {
    storage.exists(path).map_err(|e| ReplayError::read(path, e))
}

#[cfg(test)]
#[path = "train_resume_tests.rs"]
mod train_resume_tests;
