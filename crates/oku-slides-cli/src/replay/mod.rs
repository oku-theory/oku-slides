//! `oku-slides replay`: replays a scenario's prompts against agents, judges and compares the
//! runs, and trains instruction variants on them.

mod args;
mod bench;
mod driver;
mod errors;
mod events;
mod guard;
mod judge_cmd;
mod outdir;
mod process;
mod report_cmd;
mod settings;
mod step;
mod train_cmd;
mod turn;
#[cfg(test)]
mod wire_tests;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use color_eyre::eyre::{Result, eyre};
use oku_slides_platform::Platform;
use oku_slides_render::Fonts;
use oku_slides_replay::{AgentSpec, ReplayError, RunRecord, Scenario, StepRange, parse_target};

use self::args::{JudgeArgs, JudgeCmdArgs, RunArgs};
pub(crate) use self::args::{ReplayCmd, help};
use self::driver::{DriveOptions, cli, drive, preflight};
use self::errors::{AgentsFailedSnafu, DuplicateAgentSnafu, localize_replay};
use self::judge_cmd::{JudgeCommand, JudgeOptions, judge_run};
use self::report_cmd::{compare_runs, write_matrix, write_report};
use self::train_cmd::train_variants;
use crate::out::Out;

/// `path` from the working folder: the platform's storage takes absolute paths.
fn absolute(path: &Path) -> Result<PathBuf, ReplayError> {
    std::path::absolute(path).map_err(|e| ReplayError::read(path, e))
}

/// Runs a `replay` command.
///
/// # Errors
/// A refused scenario or option, a failed start, a failed step, or a run that cannot be judged.
pub(crate) fn run(cmd: ReplayCmd, platform: &Platform, out: &mut Out<'_>, fonts: Fonts) -> Result<()> {
    match cmd {
        ReplayCmd::Run(args) => run_scenario(&args, platform, out, fonts),
        ReplayCmd::Judge(args) => judge_again(&args, platform, out),
        ReplayCmd::Compare(args) => compare_runs(&args, platform, out),
        ReplayCmd::Train(args) => train_variants(&args, platform, out, fonts),
    }
}

/// The judge `args` ask for, checked before anything runs; `final_only` judges only the final deck.
fn judge_command(args: &JudgeArgs, final_only: bool, platform: &Platform, out: &Out<'_>) -> Result<JudgeCommand> {
    let opts = JudgeOptions {
        command: args.judge.clone(),
        model: args.judge_model.clone(),
        samples: args.judge_samples,
        final_samples: args.final_samples(),
        timeout: Duration::from_secs(args.judge_timeout),
        final_timeout: Duration::from_secs(args.final_judge_timeout),
        final_only,
    };
    JudgeCommand::resolve(platform, &opts).map_err(|e| cli(e, out.localizer()))
}

/// The `--agent` values as agents: the settings' own pair of targets when none is given; two with one
/// run folder are refused.
fn agents_of(texts: &[String], platform: &Platform, out: &Out<'_>) -> Result<Vec<AgentSpec>> {
    let l = out.localizer();
    let mut agents = Vec::new();
    for text in texts {
        agents.push(AgentSpec::parse(text).map_err(|e| eyre!(localize_replay(&e, l)))?);
    }
    if agents.is_empty() {
        let settings = &platform.settings.agent;
        agents.push(AgentSpec { simple: settings.simple().clone(), complex: settings.complex().clone() });
    }
    let mut seen = BTreeSet::new();
    for agent in &agents {
        let agent = agent.dir_name();
        if !seen.insert(agent.clone()) {
            return Err(cli(DuplicateAgentSnafu { agent }.build(), l));
        }
    }
    Ok(agents)
}

/// `replay run`: each agent in turn into the same timestamped folder, then the matrix of those that finished.
fn run_scenario(args: &RunArgs, platform: &Platform, out: &mut Out<'_>, fonts: Fonts) -> Result<()> {
    let l = out.localizer();
    let replay = |e: ReplayError| eyre!(localize_replay(&e, l));
    let absolute_opt = |p: Option<&PathBuf>| p.map(|p| absolute(p)).transpose().map_err(replay);
    let scenario = Scenario::load(&platform.storage, &absolute(&args.scenario).map_err(replay)?).map_err(replay)?;
    let agents = agents_of(&args.agent, platform, out)?;
    let range = match (&args.steps, args.from) {
        (Some(text), _) => StepRange::parse(text).map_err(replay)?,
        (None, Some(first)) => StepRange { first, last: u32::MAX },
        (None, None) => StepRange { first: scenario.steps.first().map_or(0, |s| s.id), last: u32::MAX },
    };
    let judge = if args.no_judge { None } else { Some(judge_command(&args.judge, false, platform, out)?) };
    let fulfilment_judge = args.fulfilment_judge.as_deref().map(parse_target).transpose().map_err(replay)?;
    let opts = DriveOptions {
        range,
        base: absolute_opt(args.base.as_ref())?,
        variant: absolute_opt(args.variant.as_ref())?,
        update_packs: args.pins.adopts_packs(),
        out: absolute_opt(args.out.as_ref())?.unwrap_or_else(|| scenario.dir.join("runs")),
        step_timeout: Duration::from_millis(args.step_timeout_ms),
        fonts,
        judge,
        fulfilment_judge,
    };
    let start = preflight(platform, &scenario, &opts, &agents, l)?;
    let mut finished = Vec::new();
    let mut failed = Vec::new();
    for agent in &agents {
        match drive(platform, &scenario, &opts, &start, agent, out) {
            Ok((record, dir)) => {
                let cost = record.cost();
                out.line(
                    "cli-replay-done",
                    &[
                        ("steps", record.steps.len().into()),
                        ("dir", dir.display().to_string().into()),
                        ("cost", format!("{:.4}", cost.known_usd).into()),
                        ("unknown", cost.unknown_turns.into()),
                        ("flagged", record.flagged().into()),
                    ],
                )?;
                finished.push((dir, record));
            }
            // One agent alone fails as it always did; with several, the others still run.
            Err(e) if agents.len() == 1 => return Err(e),
            Err(e) => {
                out.line(
                    "cli-replay-agent-failed",
                    &[("agent", agent.dir_name().into()), ("error", e.to_string().into())],
                )?;
                failed.push(agent.dir_name());
            }
        }
    }
    if agents.len() > 1 && finished.len() > 1 {
        let folder = finished.first().and_then(|(dir, _)| dir.parent()).map(Path::to_path_buf);
        let folder = folder.ok_or_else(|| eyre!(localize_replay(&ReplayError::compare_too_few(), l)))?;
        write_matrix(platform, &folder, finished.into_iter().map(|(_, record)| record).collect(), l, out)?;
    }
    if failed.is_empty() { Ok(()) } else { Err(cli(AgentsFailedSnafu { agents: failed.join(", ") }.build(), l)) }
}

/// `replay judge`: judges a run folder again, in place.
fn judge_again(args: &JudgeCmdArgs, platform: &Platform, out: &mut Out<'_>) -> Result<()> {
    let l = out.localizer();
    let replay = |e: ReplayError| eyre!(localize_replay(&e, l));
    let scenario = Scenario::load(&platform.storage, &absolute(&args.scenario).map_err(replay)?).map_err(replay)?;
    let run_dir = absolute(&args.run_dir).map_err(replay)?;
    let mut record = RunRecord::load(&platform.storage, &run_dir).map_err(replay)?;
    let judge = judge_command(&args.judge, args.final_only, platform, out)?;
    let refs = judge_run(platform, &scenario, &mut record, &run_dir, &judge, out)?;
    write_report(platform, &scenario, &record, &run_dir, &refs, l)?;
    let cost = record.cost();
    out.line(
        "cli-replay-judged",
        &[
            ("dir", run_dir.display().to_string().into()),
            ("cost", format!("{:.4}", cost.known_usd).into()),
            ("unknown", cost.unknown_turns.into()),
        ],
    )?;
    Ok(())
}
