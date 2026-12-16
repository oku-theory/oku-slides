//! `replay run`: one agent over a scenario's steps, each leaving its pictures and checkpoint.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use color_eyre::eyre::{Result, eyre};
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_platform::Platform;
use oku_slides_platform::config::Target;
use oku_slides_platform::storage::{self, StorageError, StorageErrorKind};
use oku_slides_render::Fonts;
use oku_slides_replay::{
    AdoptedVersion, AgentSpec, BaseRef, References, ReplayError, RunMeta, RunRecord, Scenario, SlideShot, Step,
    StepRange, StepRecord, StopReason, checkpoint_for, start_checkpoint, step_dir, write_json,
};
use oku_slides_session::{AdoptedPin, Session, UpdatedPin, Workspace};
use time::OffsetDateTime;

use crate::host::{Host, HostOptions};
use crate::out::Out;
use crate::replay::errors::{
    BaseStepFailedSnafu, NoStepInRangeSnafu, PackUpdateRefusedSnafu, ReplayCliError, RouterUnavailableSnafu,
    RunExistsSnafu, StepFailedSnafu, ThemeRefusedSnafu, localize_replay,
};
use crate::replay::events::TabEvents;
use crate::replay::judge_cmd::{JudgeCommand, judge_run};
use crate::replay::outdir::{check_out_dir, git_command};
use crate::replay::report_cmd::write_report;
use crate::replay::settings::{install_variant, run_settings};
use crate::replay::step::{
    ROUTER_FALLBACK, StepFiles, USAGE_MISSING, capture, checkpoint_relative, fulfilment_step, ledger_turns, new_usage,
    other_model, ran, sha256_hex, usage_cache, usage_totals, write_shots, write_step_files,
};
use crate::replay::turn::{Tab, TurnOutcome};

/// What `replay run` was asked for.
pub(crate) struct DriveOptions {
    pub range: StepRange,
    /// The agent folder of an earlier run, to resume from its checkpoint.
    pub base: Option<PathBuf>,
    pub variant: Option<PathBuf>,
    /// Whether the start deck takes every pack and theme update before the first step.
    pub update_packs: bool,
    /// The folder the run's timestamped folder goes in.
    pub out: PathBuf,
    pub step_timeout: Duration,
    pub fonts: Fonts,
    /// The judge of the steps and the final deck; `None`: `--no-judge`.
    pub judge: Option<JudgeCommand>,
    /// The fulfilment judge of the run (`--fulfilment-judge`); `None`: off, whatever the app settings say.
    pub fulfilment_judge: Option<Target>,
}

pub(crate) fn cli(e: impl Into<ReplayCliError>, l: &Localizer) -> color_eyre::Report {
    eyre!(e.into().localize(l))
}

pub(crate) fn replay(e: &ReplayError, l: &Localizer) -> color_eyre::Report {
    eyre!(localize_replay(e, l))
}

/// The `git rev-parse HEAD` of the working folder, when there is one.
fn git_sha() -> Option<String> {
    let output = git_command(Path::new(".")).args(["rev-parse", "HEAD"]).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// `yyyymmdd-hhmmss`, UTC.
fn stamp(t: OffsetDateTime) -> String {
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.year(), u8::from(t.month()), t.day(), t.hour(), t.minute(), t.second())
}

/// The checkpoint a run starting at `first` opens, and where it came from; `None`: a fresh deck.
///
/// Checked before anything starts: a missing one is refused (`MissingCheckpoint`), and so is one
/// of a step that failed in the base run (`BaseStepFailed`).
fn base_checkpoint(
    platform: &Platform,
    scenario: &Scenario,
    opts: &DriveOptions,
    first: u32,
) -> Result<Option<(PathBuf, BaseRef)>> {
    let l = &platform.localizer;
    let Some(previous) = start_checkpoint(scenario, first) else {
        if opts.base.is_some() {
            tracing::warn!(first, "replay: the run starts at the first step, --base is not used");
        }
        return Ok(None);
    };
    let Some(base) = opts.base.clone() else {
        let path = PathBuf::from(checkpoint_relative(previous));
        return Err(cli(ReplayCliError::missing_checkpoint(previous, &path), l));
    };
    let checkpoint = checkpoint_for(&base, previous);
    let bytes = match platform.storage.read(&checkpoint) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == StorageErrorKind::NotFound => {
            return Err(cli(ReplayCliError::missing_checkpoint(previous, &checkpoint), l));
        }
        Err(e) => return Err(replay(&ReplayError::read(&checkpoint, e), l)),
    };
    // A failed step may leave a checkpoint behind: resuming from it would replay a broken deck.
    let record = RunRecord::load(&platform.storage, &base).map_err(|e| replay(&e, l))?;
    match record.steps.iter().find(|s| s.id == previous) {
        None => return Err(cli(ReplayCliError::missing_checkpoint(previous, &checkpoint), l)),
        Some(step) if step.error.is_some() => {
            return Err(cli(BaseStepFailedSnafu { step: previous, path: base.display().to_string() }.build(), l));
        }
        Some(_) => {}
    }
    Ok(Some((checkpoint, BaseRef { run: base, checkpoint_sha256: sha256_hex(&bytes) })))
}

/// Creates one folder in an existing parent; `shared`: an existing one is taken as is.
fn make_dir(path: &Path, shared: bool) -> Result<(), StorageError> {
    match storage::create_dir(path) {
        Err(e) if shared && e.kind() == StorageErrorKind::AlreadyExists => Ok(()),
        other => other,
    }
}

/// Creates `out/<stamp>/<agent>`, one folder at a time; the agent's must be new (`RunExists`).
fn make_run_dir(out: &Path, started_at: OffsetDateTime, agent: &AgentSpec, l: &Localizer) -> Result<PathBuf> {
    let stamped = out.join(stamp(started_at));
    let run_dir = stamped.join(agent.dir_name());
    for shared in [out, stamped.as_path()] {
        make_dir(shared, true).map_err(|e| replay(&ReplayError::write(shared, e), l))?;
    }
    match make_dir(&run_dir, false) {
        Ok(()) => Ok(run_dir),
        Err(e) if e.kind() == StorageErrorKind::AlreadyExists => {
            Err(cli(RunExistsSnafu { path: run_dir.display().to_string() }.build(), l))
        }
        Err(e) => Err(replay(&ReplayError::write(&run_dir, e), l)),
    }
}

/// What the checks shared by all agents found.
pub(crate) struct Start {
    /// The first step to replay.
    first: u32,
    /// The checkpoint the run resumes from, and where it came from; `None`: a fresh deck.
    base: Option<(PathBuf, BaseRef)>,
    /// The time naming the run's folder, shared by all agents.
    stamped_at: OffsetDateTime,
}

impl Start {
    /// The folder [`drive`] makes for `agent` under `out`.
    pub(crate) fn run_dir(&self, out: &Path, agent: &AgentSpec) -> PathBuf {
        out.join(stamp(self.stamped_at)).join(agent.dir_name())
    }

    /// SHA-256 of the checkpoint the run resumes from; `None`: a fresh deck.
    pub(crate) fn base_sha256(&self) -> Option<String> {
        self.base.as_ref().map(|(_, b)| b.checkpoint_sha256.clone())
    }
}

/// The checks every agent would repeat, done once before any folder is made or agent started: the
/// range, the `--base` checkpoint, the output folder, each agent's preset and model, the variant.
///
/// # Errors
/// A refused option (range, checkpoint, folder, preset, variant).
pub(crate) fn preflight(
    platform: &Platform,
    scenario: &Scenario,
    opts: &DriveOptions,
    agents: &[AgentSpec],
    l: &Localizer,
) -> Result<Start> {
    let steps = scenario.steps_in(Some(&opts.range));
    let Some(first) = steps.first().map(|s| s.id) else {
        let range = format!("{}..{}", opts.range.first, opts.range.last);
        return Err(cli(NoStepInRangeSnafu { range }.build(), l));
    };
    let base = base_checkpoint(platform, scenario, opts, first)?;
    check_out_dir(&opts.out).map_err(|e| cli(e, l))?;
    let root = tempfile::tempdir()?;
    let mut first_settings = None;
    for agent in agents {
        let settings = run_settings(&platform.settings, root.path(), agent, opts.fulfilment_judge.as_ref(), scenario)
            .map_err(|e| cli(e, l))?;
        first_settings.get_or_insert(settings);
    }
    if let (Some(variant), Some(settings)) = (&opts.variant, first_settings) {
        let scratch = Platform::with_settings(settings)?;
        install_variant(&scratch, variant, l)?;
    }
    Ok(Start { first, base, stamped_at: OffsetDateTime::now_utc() })
}

/// Replays the steps of `scenario` in `opts.range` with `agent`, then judges them unless the run
/// failed; returns the record and its folder `<opts.out>/<stamped_at>/<agent>`.
///
/// [`preflight`] checks the agent's preset and the variant first; `drive` builds its own run
/// settings and installs the variant again, so their refusals can still come from here (a variant
/// folder changed since the check, say).
///
/// # Errors
/// A folder that exists, an unknown preset (`UnknownPreset`), a refused variant (`VariantLayout`,
/// `PackRefused`), a failed start, a failed step (`StepFailed`, once `run.json` holds the steps
/// done), a failed judge, or a refused reference file.
pub(crate) fn drive(
    platform: &Platform,
    scenario: &Scenario,
    opts: &DriveOptions,
    start: &Start,
    agent: &AgentSpec,
    out: &mut Out<'_>,
) -> Result<(RunRecord, PathBuf)> {
    let l = out.localizer();
    let steps = scenario.steps_in(Some(&opts.range));
    let (first, base) = (start.first, start.base.clone());
    let run_dir = make_run_dir(&opts.out, start.stamped_at, agent, l)?;
    let root = tempfile::tempdir()?;
    let settings = run_settings(&platform.settings, root.path(), agent, opts.fulfilment_judge.as_ref(), scenario)
        .map_err(|e| cli(e, l))?;
    let mut run_platform = Platform::with_settings(settings)?.with_render_launch(platform.render_launch.clone());
    run_platform.program_path = platform.program_path.clone();
    let variant_sha256 = match &opts.variant {
        Some(variant) => Some(install_variant(&run_platform, variant, l)?),
        None => None,
    };
    let input = match &base {
        Some((checkpoint, _)) => {
            let copy = root.path().join(format!("start-{}", oku_slides_replay::CHECKPOINT_FILE));
            let bytes = platform.storage.read(checkpoint).map_err(|e| replay(&ReplayError::read(checkpoint, e), l))?;
            platform.storage.write(&copy, bytes).map_err(|e| replay(&ReplayError::write(&copy, e), l))?;
            Some(copy)
        }
        None => None,
    };
    let mut record = RunRecord {
        meta: RunMeta {
            scenario: scenario.name.clone(),
            agent: agent.clone(),
            git_sha: git_sha(),
            start_step: first,
            base: base.map(|(_, base)| base),
            range: opts.range,
            started_at: OffsetDateTime::now_utc(),
            judge_model: None,
            rubric_sha256: None,
            variant_sha256,
            packs_updated: opts.update_packs,
            adopted: Vec::new(),
            fulfilment_judge: opts.fulfilment_judge.as_ref().map(Target::to_string),
        },
        steps: Vec::new(),
        final_judged: None,
    };
    // The tab needs a resume folder: its agent works in a folder there.
    let tabs = run_platform.settings.paths.data().join("replay");
    let host_options =
        HostOptions { fonts: opts.fonts.clone(), input: input.as_deref(), dir: Some(&tabs), speaker: false };
    let host = Host::start(&run_platform, host_options)?;
    let result = await_router(&host, l)
        .and_then(|()| run_steps(&run_platform, &host, scenario, &steps, opts, &run_dir, &mut record, out));
    host.shutdown();
    if let Err(e) = result {
        // The report shows how far the run got; the step's failure stays the error reported.
        if let Err(w) = write_report(platform, scenario, &record, &run_dir, &References::default(), l) {
            tracing::warn!(error = %w, "replay: the report of a failed run was not written");
        }
        return Err(e);
    }
    let refs = match &opts.judge {
        Some(judge) => match judge_run(platform, scenario, &mut record, &run_dir, judge, out) {
            Ok(refs) => refs,
            Err(e) => {
                // The steps succeeded: their report is still written, the judge's failure stays the error.
                if let Err(w) = write_report(platform, scenario, &record, &run_dir, &References::default(), l) {
                    tracing::warn!(error = %w, "replay: the report of a run whose judging failed was not written");
                }
                return Err(e);
            }
        },
        None => References::default(),
    };
    write_report(platform, scenario, &record, &run_dir, &refs, l)?;
    Ok((record, run_dir))
}

/// Waits for the router's model to load when the host routes (two different targets), so that no
/// step's route falls back for want of a model that was still loading.
///
/// # Errors
/// `RouterUnavailable` when the model cannot be downloaded or loaded: a pair run needs it.
fn await_router(host: &Host, l: &Localizer) -> Result<()> {
    let Some(router) = host.stack.router() else { return Ok(()) };
    host.runtime.block_on(router.ready()).map_err(|e| cli(RouterUnavailableSnafu { message: e.to_string() }.build(), l))
}

/// Moves every pin of tab `tab`'s deck older than the library to its current version.
///
/// # Errors
/// `PackUpdateRefused` with the session's localized reason: a refused update fails the run.
fn adopt_pack_updates(host: &Host, tab: &str, l: &Localizer) -> Result<Vec<AdoptedVersion>> {
    let (result, _) = Workspace::with_session(&host.workspace, tab, Session::adopt_pack_updates);
    let adopted =
        result.and_then(|r| r).map_err(|e| cli(PackUpdateRefusedSnafu { message: e.localize(l) }.build(), l))?;
    Ok(adopted.iter().map(adopted_version).collect())
}

/// What `run.json` records of one adopted pin.
fn adopted_version(a: &AdoptedPin) -> AdoptedVersion {
    let pin = match a.pin {
        UpdatedPin::Pack(kind) => kind.files_dir(),
        UpdatedPin::Theme => "theme",
    };
    AdoptedVersion {
        pin: pin.to_owned(),
        namespace: a.namespace.as_str().to_owned(),
        from: a.from.to_string(),
        to: a.to.to_string(),
    }
}

/// The steps, in order, on a started host; stops at the first failed step.
#[expect(clippy::too_many_arguments, reason = "the run's parts, each borrowed differently")]
fn run_steps(
    platform: &Platform,
    host: &Host,
    scenario: &Scenario,
    steps: &[&Step],
    opts: &DriveOptions,
    run_dir: &Path,
    record: &mut RunRecord,
    out: &mut Out<'_>,
) -> Result<()> {
    let l = out.localizer();
    // The tabs lease their data bases while the run lasts.
    let _leases = platform.bases()?.spawn_refresh(host.runtime.handle());
    let tabs = Workspace::lock(&host.workspace).tab_ids();
    let Some(id) = tabs.first().cloned() else { return Err(eyre!(l.tr("cli-replay-no-tab"))) };
    let events = TabEvents::attach(&host.stack, id.clone());
    let mut tab = Tab { host, id, events, last_turn: 0, answered: BTreeSet::new() };
    if record.meta.base.is_none()
        && let Some(theme) = &scenario.theme
    {
        let (result, _) = Workspace::with_session(&host.workspace, &tab.id, |s| {
            s.find_theme_info(theme).and_then(|info| s.pick_theme(&info.namespace))
        });
        let picked = result.and_then(|r| r);
        picked.map_err(|e| cli(ThemeRefusedSnafu { theme: theme.clone(), message: e.localize(l) }.build(), l))?;
    }
    if opts.update_packs {
        record.meta.adopted = adopt_pack_updates(host, &tab.id, l)?;
        out.line("cli-replay-packs-updated", &[("count", record.meta.adopted.len().into())])?;
    }
    let mut previous: BTreeMap<String, (Option<u128>, SlideShot)> = BTreeMap::new();
    let agent = record.meta.agent.clone();
    for step in steps {
        let started = Instant::now();
        let turn = StepTurn { timeout: opts.step_timeout, agent: &agent };
        let done = one_step(platform, &mut tab, scenario, step, turn, run_dir, &mut previous, l)?;
        let failed = done.error.clone();
        let changed = done.shots.iter().filter(|s| s.changed).count();
        record
            .steps
            .push(StepRecord { duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX), ..done });
        let saved =
            record.steps.last().map(|s| write_json(&platform.storage, &step_dir(run_dir, s.id).join("step.json"), s));
        saved.transpose().map_err(|e| replay(&e, l))?;
        record.save(&platform.storage, run_dir).map_err(|e| replay(&e, l))?;
        if let Some(error) = failed {
            return Err(cli(StepFailedSnafu { step: step.id, error }.build(), l));
        }
        let seconds = format!("{:.1}", started.elapsed().as_secs_f64());
        out.line(
            "cli-replay-step",
            &[("step", step.id.into()), ("changed", changed.into()), ("seconds", seconds.into())],
        )?;
    }
    Ok(())
}

/// How a step's turn runs: its time limit and the agents the run asked for.
#[derive(Clone, Copy)]
struct StepTurn<'a> {
    timeout: Duration,
    /// The models of `--agent`'s targets: a turn on another model than its target's fails the step.
    agent: &'a AgentSpec,
}

/// One step: its turn (unless skipped), its cost, its pictures and its checkpoint.
#[expect(clippy::too_many_arguments, reason = "the run's parts, each borrowed differently")]
fn one_step(
    platform: &Platform,
    tab: &mut Tab<'_>,
    scenario: &Scenario,
    step: &Step,
    turn: StepTurn<'_>,
    run_dir: &Path,
    previous: &mut BTreeMap<String, (Option<u128>, SlideShot)>,
    l: &Localizer,
) -> Result<StepRecord> {
    let storage = &platform.storage;
    let mut warnings = Vec::new();
    let (mut outcome, substitutions, usage) = if step.skip {
        let outcome = TurnOutcome { answers: Vec::new(), stop: StopReason::Other("skipped".to_owned()), error: None };
        (outcome, Vec::new(), Vec::new())
    } else {
        let (attachments, substitutions) = tab.attach(storage, step, l)?;
        let before = ledger_turns(tab, l)?;
        let since = OffsetDateTime::now_utc();
        let outcome = tab.turn(scenario, step, attachments, turn.timeout, l);
        let usage = if outcome.error.is_none() { new_usage(tab, &before, since, l)? } else { Vec::new() };
        (outcome, substitutions, usage)
    };
    let (cost_usd, tokens) = usage_totals(&usage);
    if outcome.error.is_none()
        && let Some(other) = other_model(&usage, turn.agent)
    {
        // `none` selects the message's no-model variant.
        let used = other.used.unwrap_or_else(|| "none".to_owned());
        let args = [("asked", other.asked.into()), ("used", used.into())];
        outcome.error = Some(l.tr_with("cli-replay-model-not-used", &args));
    }
    let ran = ran(&usage);
    if !step.skip && outcome.error.is_none() && cost_usd.is_none() {
        warnings.push(USAGE_MISSING.to_owned());
    }
    let checkpoint = checkpoint_for(run_dir, step.id);
    let dir = step_dir(run_dir, step.id);
    make_dir(&dir, false).map_err(|e| replay(&ReplayError::write(&dir, e), l))?;
    let deck = capture(tab, previous, &checkpoint, l)?;
    warnings.extend(deck.warnings);
    let shots = write_shots(storage, run_dir, step.id, deck.slides, previous).map_err(|e| replay(&e, l))?;
    tab.settle();
    let transcript = tab.events.take_transcript();
    let files = StepFiles { answers: &outcome.answers, usage: &usage, transcript: &transcript, deck: &deck.snapshot };
    write_step_files(storage, run_dir, step.id, &files).map_err(|e| replay(&e, l))?;
    let mut record = StepRecord {
        id: step.id,
        skipped: step.skip,
        manual_edit: step.manual_edit,
        substitutions,
        shots,
        answers: outcome.answers,
        cost_usd,
        tokens,
        duration_ms: 0,
        warnings,
        stop: outcome.stop,
        judged: None,
        error: outcome.error,
        checkpoint: Some(checkpoint_relative(step.id)),
        route: ran.route,
        agent: ran.agent,
        model: ran.model,
        lint: deck.lint,
        lint_blocking: deck.lint_blocking,
        cache: usage_cache(&usage),
        fulfilment: fulfilment_step(&usage),
    };
    // A fallback is recorded in the step, never hidden: its turn ran on the complex agent.
    if record.fell_back() {
        record.warnings.push(ROUTER_FALLBACK.to_owned());
    }
    Ok(record)
}
