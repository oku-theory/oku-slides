//! The training bench of `replay train`: replays through the driver, proposals from the optimizer.
//!
//! The optimizer is a child process (`claude -p` by default) run in the variant folder, its file
//! tools confined to that folder and the evidence folder, allowed to write and edit the variant
//! only. Its prompt inlines its instructions and both folders' file lists. Its evidence (iteration
//! notes, the last train runs' records and the worst-judged step's renders) is copied into
//! `evidence-NN` beside the variant, so it never reads a run folder in place. The [`WriteGuard`]
//! checks after every call that nothing else changed.

use std::path::{Path, PathBuf};
use std::time::Duration;

use oku_slides_i18n::Localizer;
use oku_slides_platform::storage::{self, Storage};
use oku_slides_platform::{Platform, find_program};
use oku_slides_replay::{
    AgentSpec, Bench, CostTotal, Judged, Proposal, RUN_FILE, RangeRun, ReplayError, RunRecord, Scenario, StepRange,
    optimizer_prompt, unwrap_envelope, validate_variant, write_bytes,
};
use tokio::runtime::Runtime;

use crate::out::Out;
use crate::replay::driver::{DriveOptions, drive, preflight};
use crate::replay::errors::{BadOptimizerCommandSnafu, OptimizerNotFoundSnafu, ReplayCliError, localize_replay};
use crate::replay::guard::{GuardRoots, WriteGuard};
use crate::replay::process::{CLAUDE_CONFINED, run_child};

/// The optimizer's own program when `--optimizer` is not given.
const DEFAULT_PROGRAM: &str = "claude";
/// Most renders of the worst-judged step copied as evidence, per run.
const MAX_SHOTS: usize = 4;
/// Most characters of the optimizer's answer kept as its rationale.
const MAX_RATIONALE: usize = 2000;

/// An optimizer command, checked before training starts.
pub(crate) struct OptimizerCommand {
    program: PathBuf,
    /// The words after the program of an `--optimizer` command; `None`: the default command.
    args: Option<Vec<String>>,
    timeout: Duration,
}

impl OptimizerCommand {
    /// Splits `--optimizer` (shell words, never run through a shell) and finds its program.
    ///
    /// # Errors
    /// `BadOptimizerCommand` for unbalanced quotes or an empty command, `OptimizerNotFound` when
    /// the program is not found.
    pub(crate) fn resolve(
        platform: &Platform,
        command: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, ReplayCliError> {
        let words = match command {
            Some(text) => shell_words::split(text)
                .map_err(|e| BadOptimizerCommandSnafu { text, message: e.to_string() }.build())?,
            None => vec![DEFAULT_PROGRAM.to_owned()],
        };
        let Some((name, rest)) = words.split_first() else {
            return Err(BadOptimizerCommandSnafu { text: command.unwrap_or_default(), message: "empty command" }
                .build()
                .into());
        };
        let program = find_program(&platform.storage, Path::new(name), platform.program_path.get())
            .ok_or_else(|| OptimizerNotFoundSnafu { program: name.clone() }.build())?;
        Ok(Self { program, args: command.map(|_| rest.to_vec()), timeout })
    }

    /// The command line proposing into `variant` from `evidence` (both absolute, canonical).
    fn argv(&self, variant: &Path, evidence: &Path) -> Vec<String> {
        match &self.args {
            Some(args) => std::iter::once(self.program.display().to_string()).chain(args.iter().cloned()).collect(),
            None => default_optimizer_argv(&self.program, variant, evidence),
        }
    }
}

/// `claude -p` answering in JSON, with the Read, Write and Edit tools only, confined
/// ([`CLAUDE_CONFINED`]) to `variant` (its working folder) and `evidence`, writing and editing
/// `variant` only. Never a bypass mode.
pub(crate) fn default_optimizer_argv(program: &Path, variant: &Path, evidence: &Path) -> Vec<String> {
    let write = format!("Write(/{}/**)", variant.display());
    let edit = format!("Edit(/{}/**)", variant.display());
    let program = program.display().to_string();
    let words = [&program, "-p", "--output-format", "json"].into_iter().chain(CLAUDE_CONFINED);
    let tools = ["--tools", "Read,Write,Edit", "--allowedTools", "Read", &write, &edit];
    let mut argv: Vec<String> = words.chain(tools).map(str::to_owned).collect();
    argv.extend(["--add-dir".to_owned(), variant.display().to_string(), evidence.display().to_string()]);
    argv
}

/// What [`CliBench`] watches besides the variant: the guard's roots but the evidence folder.
pub(crate) struct Watched {
    /// The git work tree training runs in, if any.
    pub repo: Option<PathBuf>,
    /// The scenario, the training folder, the base run and the start variant.
    pub dirs: Vec<PathBuf>,
    /// Most entries fingerprinted.
    pub max_files: usize,
}

/// The bench `replay train` runs on.
pub(crate) struct CliBench<'a> {
    pub platform: &'a Platform,
    pub scenario: &'a Scenario,
    /// The replay options; range, variant and output folder change at every replay.
    pub opts: DriveOptions,
    /// The training folder.
    pub out: PathBuf,
    pub train: StepRange,
    pub optimizer: OptimizerCommand,
    pub watched: Watched,
    pub rt: Runtime,
    /// Replays done, naming their folders `runs/NNN`.
    runs: u32,
    /// The agent folders of the last train replays, one per agent.
    last_train: Vec<(String, PathBuf)>,
}

impl<'a> CliBench<'a> {
    /// A bench with no replay done yet.
    #[expect(clippy::too_many_arguments, reason = "every field is a training input")]
    pub(crate) fn new(
        platform: &'a Platform,
        scenario: &'a Scenario,
        opts: DriveOptions,
        out: PathBuf,
        train: StepRange,
        optimizer: OptimizerCommand,
        watched: Watched,
        rt: Runtime,
    ) -> Self {
        Self { platform, scenario, opts, out, train, optimizer, watched, rt, runs: 0, last_train: Vec::new() }
    }

    /// Goes on from a resumed training: new replays are numbered after `last` (its highest
    /// `runs/NNN`), and each agent's last train run of `runs` feeds the optimizer.
    pub(crate) fn resumed(&mut self, runs: &[(PathBuf, RunRecord)], last: u32) {
        self.runs = last;
        for (dir, record) in runs {
            if record.meta.range == self.train {
                let agent = record.meta.agent.dir_name();
                self.last_train.retain(|(name, _)| *name != agent);
                self.last_train.push((agent, dir.clone()));
            }
        }
    }

    /// Copies the notes, the last train records and their worst step's renders into `dir`.
    ///
    /// Returns the copied files' names, in copy order, for the optimizer's prompt.
    fn gather(&self, notes: &[PathBuf], dir: &Path) -> Result<Vec<String>, ReplayError> {
        let storage = &self.platform.storage;
        // A new folder: one already there (planted, or left over) is refused, never merged into.
        storage::create_dir(dir).map_err(|e| ReplayError::write(dir, e))?;
        let mut copied = Vec::new();
        let mut copy = |from: &Path, name: String| -> Result<(), ReplayError> {
            // Two sources on one name would overwrite the first copy and list the name twice.
            if copied.contains(&name) {
                return Err(ReplayError::write(&dir.join(&name), "two evidence files share this name"));
            }
            let bytes = storage.read(from).map_err(|e| ReplayError::read(from, e))?;
            write_bytes(storage, &dir.join(&name), bytes)?;
            copied.push(name);
            Ok(())
        };
        for note in notes {
            if let Some(name) = note.file_name().and_then(|n| n.to_str()) {
                copy(note, name.to_owned())?;
            }
        }
        for (agent, run) in &self.last_train {
            let record = RunRecord::load(storage, run)?;
            copy(&run.join(RUN_FILE), format!("{agent}-{RUN_FILE}"))?;
            let worst = record
                .steps
                .iter()
                .filter_map(|s| match &s.judged {
                    Some(Judged::Verdict { headline, .. }) => Some((s, *headline)),
                    _ => None,
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((step, _)) = worst {
                for shot in step.shots.iter().filter(|s| s.changed).take(MAX_SHOTS) {
                    copy(&run.join(&shot.file), format!("{agent}-{}", shot.file.replace('/', "-")))?;
                }
            }
        }
        Ok(copied)
    }
}

/// What a failed replay in the agent folder `dir` spent, as far as its record tells.
///
/// The failed turn itself may have cost something no record holds: one unknown turn. A record
/// that exists but cannot be read lost every cost it held: one more unknown turn, logged, never
/// counted as nothing. No folder or no record yet: the run spent nothing recorded.
pub(crate) fn failed_run_cost(storage: &Storage, dir: Option<&Path>, l: &Localizer) -> CostTotal {
    let recorded = match dir {
        None => Ok(CostTotal::default()),
        Some(dir) => match storage.exists(&dir.join(RUN_FILE)) {
            Ok(false) => Ok(CostTotal::default()),
            Ok(true) => RunRecord::load(storage, dir).map(|r| r.cost()),
            Err(e) => Err(ReplayError::read(&dir.join(RUN_FILE), e)),
        },
    };
    let mut cost = recorded.unwrap_or_else(|e| {
        tracing::warn!(error = %localize_replay(&e, l), "replay: a failed run's cost is unknown, its record is unreadable");
        CostTotal { known_usd: 0.0, unknown_turns: 1 }
    });
    cost.unknown_turns += 1;
    cost
}

impl Bench for CliBench<'_> {
    fn replay(&mut self, variant: &Path, agent: &AgentSpec, range: &StepRange) -> RangeRun {
        self.runs += 1;
        self.opts.range = *range;
        self.opts.variant = Some(variant.to_owned());
        // `runs/` was made by `replay train`; the driver makes `NNN/` and what it holds.
        self.opts.out = self.out.join("runs").join(format!("{:03}", self.runs));
        let l = &self.platform.localizer;
        let mut out = Out::new(l);
        let mut dir = None;
        let result =
            preflight(self.platform, self.scenario, &self.opts, std::slice::from_ref(agent), l).and_then(|start| {
                dir = Some(start.run_dir(&self.opts.out, agent));
                drive(self.platform, self.scenario, &self.opts, &start, agent, &mut out)
            });
        match result {
            Ok((record, dir)) => {
                if *range == self.train {
                    self.last_train.retain(|(name, _)| *name != agent.dir_name());
                    self.last_train.push((agent.dir_name(), dir));
                }
                RangeRun { cost: record.cost(), record: Some(record), error: None }
            }
            Err(e) => {
                let cost = failed_run_cost(&self.platform.storage, dir.as_deref(), l);
                RangeRun { record: None, cost, error: Some(e.to_string()) }
            }
        }
    }

    fn propose(&mut self, _best: &Path, notes: &[PathBuf], out: &Path) -> Result<Proposal, ReplayError> {
        let n = out.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix("variant-"));
        let n =
            n.ok_or_else(|| ReplayError::optimizer_failed(format!("{} is not a variant-NN folder", out.display())))?;
        let evidence = self.out.join(format!("evidence-{n}"));
        let evidence_files = self.gather(notes, &evidence)?;
        let roots = GuardRoots {
            repo: self.watched.repo.clone(),
            dirs: self.watched.dirs.iter().cloned().chain([evidence.clone()]).collect(),
            exclude: out.to_owned(),
            max_files: self.watched.max_files,
        };
        let storage = &self.platform.storage;
        let guard = WriteGuard::snapshot(&roots, storage).map_err(ReplayCliError::into_replay)?;
        let files: Vec<String> = validate_variant(out, storage)?.paths().map(str::to_owned).collect();
        let prompt = optimizer_prompt(out, &evidence, &files, &evidence_files);
        let argv = self.optimizer.argv(out, &evidence);
        let answer = run_child(&argv, &prompt, out, self.optimizer.timeout, &self.rt);
        // Checked whatever the optimizer answered: a failed call may still have written.
        guard.verify(storage)?;
        let answer = answer.map_err(ReplayCliError::into_replay)?;
        let (text, cost_usd) = unwrap_envelope(&answer).map_err(ReplayError::optimizer_failed)?;
        let rationale = text.trim().chars().take(MAX_RATIONALE).collect();
        Ok(Proposal { variant: out.to_owned(), rationale, cost_usd })
    }
}

#[cfg(test)]
#[path = "bench_tests.rs"]
mod bench_tests;
