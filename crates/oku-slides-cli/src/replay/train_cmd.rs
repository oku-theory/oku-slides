//! `replay train`: the training loop on the CLI bench, then its report.

use std::path::{Path, PathBuf};
use std::time::Duration;

use color_eyre::eyre::{Result, eyre};
use oku_slides_i18n::Localizer;
use oku_slides_platform::Platform;
use oku_slides_platform::storage::{self, StorageErrorKind};
use oku_slides_render::Fonts;
use oku_slides_replay::{
    AgentSpec, ReplayError, Resume, RunRecord, Scenario, StepRange, TrainConfig, TrainLog, TrainSetup,
    render_train_report, rubric_sha256, train, validate_variant, variant_hash, write_bytes,
};

use crate::out::Out;
use crate::replay::args::TrainArgs;
use crate::replay::bench::{CliBench, OptimizerCommand, Watched};
use crate::replay::driver::{DriveOptions, cli, preflight, replay};
use crate::replay::errors::{JudgeSamplesTooFewSnafu, ReplayCliError, RunExistsSnafu, localize_replay};
use crate::replay::outdir::{check_out_dir, work_tree};
use crate::replay::process::runtime;
use crate::replay::{absolute, agents_of, judge_command};

/// Iterations in a row without a kept variant before training stops.
const PATIENCE: u32 = 3;
/// Smallest noise margin, on the 1..=5 headline scale.
const MIN_MARGIN: f32 = 0.1;
/// Standard errors a gain must pass: about 5% of noise alone passes it, one-sided.
const MARGIN_Z: f32 = 1.645;
/// Most entries the write guard fingerprints.
const GUARD_MAX_FILES: usize = 100_000;
/// The training page, in the training folder.
const REPORT_FILE: &str = "report.html";

/// The checks done before anything runs: final judge samples, then the configuration.
///
/// # Errors
/// `JudgeSamplesTooFew` under two final samples; `BadTrainConfig` (as `Replay`) from the config.
pub(crate) fn check_train(args: &TrainArgs, cfg: &TrainConfig) -> Result<(), ReplayCliError> {
    let samples = args.judge.final_samples().get();
    if samples < 2 {
        return Err(JudgeSamplesTooFewSnafu { samples }.build().into());
    }
    cfg.validate()?;
    Ok(())
}

/// The training's config from `args`; the judge, start variant and bases are filled in later.
fn train_config(
    args: &TrainArgs,
    scenario: &Scenario,
    agents: &[AgentSpec],
    train: StepRange,
    holdout: StepRange,
) -> TrainConfig {
    TrainConfig {
        // Completed once the judge, the start variant and the bases are known.
        setup: TrainSetup {
            scenario: scenario.name.clone(),
            train,
            holdout,
            variant_sha256: String::new(),
            judge_model: String::new(),
            judge_samples: u32::from(args.judge.judge_samples.get()),
            final_judge_samples: u32::from(args.judge.final_samples().get()),
            rubric_sha256: rubric_sha256(),
            packs_updated: args.pins.adopts_packs(),
            train_base: None,
            holdout_base: None,
        },
        agents: agents.to_vec(),
        iterations: args.iterations,
        max_cost_usd: args.max_cost,
        patience: PATIENCE,
        min_margin: MIN_MARGIN,
        z: MARGIN_Z,
        weights: scenario.weights,
        allow_unknown_cost: args.allow_unknown_cost,
    }
}

/// `replay train`: checks everything, trains, then writes `report.html` even when training stopped.
///
/// With `--resume`, the training already in the output folder goes on (see [`train`]): its
/// finished, judged runs are offered for reuse and new runs are numbered after its last.
pub(crate) fn train_variants(args: &TrainArgs, platform: &Platform, out: &mut Out<'_>, fonts: Fonts) -> Result<()> {
    let l = out.localizer();
    let rep = |e: ReplayError| eyre!(localize_replay(&e, l));
    let scenario = Scenario::load(&platform.storage, &absolute(&args.scenario).map_err(rep)?).map_err(rep)?;
    let agents = agents_of(&args.agent, platform, out)?;
    let (train_range, holdout) =
        (StepRange::parse(&args.train).map_err(rep)?, StepRange::parse(&args.holdout).map_err(rep)?);
    let mut cfg = train_config(args, &scenario, &agents, train_range, holdout);
    check_train(args, &cfg).map_err(|e| cli(e, l))?;
    let dir = match &args.out {
        Some(dir) => absolute(dir).map_err(rep)?,
        None => scenario.dir.join("train"),
    };
    check_out_dir(&dir).map_err(|e| cli(e, l))?;
    let judge = judge_command(&args.judge, false, platform, out)?;
    judge.label().clone_into(&mut cfg.setup.judge_model);
    let timeout = Duration::from_secs(args.optimizer_timeout);
    let optimizer = OptimizerCommand::resolve(platform, args.optimizer.as_deref(), timeout).map_err(|e| cli(e, l))?;
    let scratch = tempfile::tempdir()?;
    let start = match &args.variant {
        Some(variant) => absolute(variant).map_err(rep)?,
        None => default_variant(platform, scratch.path()).map_err(rep)?,
    };
    let start_files = validate_variant(&start, &platform.storage).map_err(rep)?;
    cfg.setup.variant_sha256 = variant_hash(&start_files);
    let base = args.base.as_ref().map(|b| absolute(b)).transpose().map_err(rep)?;
    let mut opts = DriveOptions {
        range: train_range,
        base: base.clone(),
        variant: Some(start.clone()),
        update_packs: args.pins.adopts_packs(),
        out: dir.join("runs"),
        step_timeout: Duration::from_millis(args.step_timeout_ms),
        fonts,
        judge: Some(judge),
        fulfilment_judge: None,
    };
    // Both ranges' checkpoints, the presets and the variant, before any agent or optimizer starts.
    opts.range = train_range;
    cfg.setup.train_base = preflight(platform, &scenario, &opts, &agents, l)?.base_sha256();
    opts.range = holdout;
    cfg.setup.holdout_base = preflight(platform, &scenario, &opts, &agents, l)?.base_sha256();
    let resume = open_train_dir(args.resume, platform, &dir, l)?;
    // Canonical, so the optimizer's write rule names the folder its tools see.
    let dir = storage::canonical(&dir).map_err(|e| rep(ReplayError::read(&dir, e)))?;
    let repo = work_tree(&std::env::current_dir()?).map_err(|e| cli(e, l))?;
    let watched = Watched {
        repo,
        dirs: [Some(scenario.dir.clone()), Some(dir.clone()), base, Some(start.clone())]
            .into_iter()
            .flatten()
            .collect(),
        max_files: GUARD_MAX_FILES,
    };
    let mut bench = CliBench::new(platform, &scenario, opts, dir.clone(), train_range, optimizer, watched, runtime()?);
    let resume = resume.map(|(resume, last)| {
        bench.resumed(&resume.runs, last);
        resume
    });
    let result = train(&mut bench, &cfg, &start, &dir, &platform.storage, resume);
    // The page is written whatever stopped training, as long as the log was saved.
    let log = match &result {
        Ok(log) => Some(log.clone()),
        // Training's own error stays the one reported; the page's absence is said, never silent.
        Err(_) => TrainLog::load(&platform.storage, &dir)
            .inspect_err(|e| {
                tracing::warn!(error = %localize_replay(e, l), "replay: training stopped, its report was not written");
            })
            .ok(),
    };
    if let Some(log) = &log {
        let best = validate_variant(&log.best, &platform.storage).map_err(rep)?;
        let page = render_train_report(log, &start_files, &best, l);
        write_bytes(&platform.storage, &dir.join(REPORT_FILE), page.into_bytes()).map_err(rep)?;
    }
    let log = result.map_err(|e| replay(&e, l))?;
    out.line(
        "cli-replay-train-done",
        &[
            ("dir", dir.display().to_string().into()),
            ("iterations", log.iterations.len().saturating_sub(1).into()),
            ("best", log.best.display().to_string().into()),
            ("cost", format!("{:.4}", log.cost.known_usd).into()),
            ("unknown", log.cost.unknown_turns.into()),
        ],
    )?;
    Ok(())
}

/// Why the training folder could not be made.
enum Made {
    /// It holds a training already: its `runs/`.
    Used,
    Failed(ReplayError),
}

/// Makes the training folder (it may exist), then its `runs/`, one folder at a time: a `runs/`
/// already there means a training ran here (`Made::Used`). `train` then makes `variant-00/`,
/// refusing one already there too, before any replay.
fn make_train_dir(dir: &Path) -> Result<(), Made> {
    let make = |path: &Path, may_exist: bool| match storage::create_dir(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == StorageErrorKind::AlreadyExists => {
            if may_exist {
                Ok(())
            } else {
                Err(Made::Used)
            }
        }
        Err(e) => Err(Made::Failed(ReplayError::write(path, e))),
    };
    make(dir, true)?;
    make(&dir.join("runs"), false)
}

/// The training to resume in `dir` and its highest run number, or `None` once a fresh `dir` is made.
fn open_train_dir(resume: bool, platform: &Platform, dir: &Path, l: &Localizer) -> Result<Option<(Resume, u32)>> {
    let rep = |e: ReplayError| eyre!(localize_replay(&e, l));
    if resume {
        let log = TrainLog::load(&platform.storage, dir).map_err(rep)?;
        let (runs, highest) = prior_runs(&platform.storage, &dir.join("runs")).map_err(rep)?;
        return Ok(Some((Resume { log, runs }, highest)));
    }
    make_train_dir(dir).map_err(|e| match e {
        Made::Used => cli(RunExistsSnafu { path: dir.display().to_string() }.build(), l),
        Made::Failed(e) => rep(e),
    })?;
    Ok(None)
}

/// The records of a training's runs (`runs/NNN/<stamp>/<agent>/run.json`), in replay order, and
/// the highest `NNN` folder, with or without a record.
///
/// A run folder without a readable `run.json` (a run that failed early) is skipped with a warning:
/// it is replayed, never patched.
///
/// # Errors
/// `Read` when a folder cannot be listed.
fn prior_runs(storage: &storage::Storage, runs: &Path) -> Result<(Vec<(PathBuf, RunRecord)>, u32), ReplayError> {
    let list = |dir: &Path| {
        let mut dirs = storage.list_dirs(dir).map_err(|e| ReplayError::read(dir, e))?;
        dirs.sort();
        Ok::<_, ReplayError>(dirs)
    };
    let number = |dir: &Path| dir.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse::<u32>().ok());
    // By number: `1000` comes after `999`. Only `NNN` folders are runs of this training.
    let mut numbered: Vec<(u32, PathBuf)> = list(runs)?.into_iter().filter_map(|d| Some((number(&d)?, d))).collect();
    numbered.sort();
    let highest = numbered.last().map_or(0, |(n, _)| *n);
    let mut found = Vec::new();
    for (_, numbered) in numbered {
        for stamped in list(&numbered)? {
            for agent in list(&stamped)? {
                match RunRecord::load(storage, &agent) {
                    Ok(record) => found.push((agent, record)),
                    Err(e) => tracing::warn!(dir = %agent.display(), error = %e, "replay: a run is not reusable"),
                }
            }
        }
    }
    Ok((found, highest))
}

/// The embedded instructions written as a variant into `scratch/start`, no packs.
fn default_variant(platform: &Platform, scratch: &Path) -> Result<PathBuf, ReplayError> {
    let dir = scratch.join("start");
    for (name, text) in oku_slides_agent::embedded_files() {
        write_bytes(&platform.storage, &dir.join("instructions").join(name), text.as_bytes().to_vec())?;
    }
    Ok(dir)
}

#[cfg(test)]
#[path = "train_cmd_tests.rs"]
mod train_cmd_tests;
