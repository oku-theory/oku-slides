//! The `replay` command line.

use std::num::NonZeroU8;
use std::path::PathBuf;

use clap::{Args, Subcommand};
use oku_slides_i18n::Localizer;

/// `oku-slides replay …`.
#[derive(Debug, Subcommand)]
pub(crate) enum ReplayCmd {
    /// Replays a scenario's prompts with one or several agents.
    Run(RunArgs),
    /// Judges a run again, in place.
    Judge(JudgeCmdArgs),
    /// Compares runs side by side in an HTML page.
    Compare(CompareArgs),
    /// Trains instruction and pack variants against a scenario.
    Train(TrainArgs),
}

/// The judge options of `replay run` and `replay judge`.
#[derive(Debug, Args)]
pub(crate) struct JudgeArgs {
    #[arg(long)]
    pub judge: Option<String>,
    #[arg(long, default_value = "opus")]
    pub judge_model: String,
    #[arg(long, default_value = "1")]
    pub judge_samples: NonZeroU8,
    /// `None`: `judge_samples`.
    #[arg(long)]
    pub final_judge_samples: Option<NonZeroU8>,
    #[arg(long, default_value_t = 300, value_parser = clap::value_parser!(u64).range(1..))]
    pub judge_timeout: u64,
    #[arg(long, default_value_t = 900, value_parser = clap::value_parser!(u64).range(1..))]
    pub final_judge_timeout: u64,
}

impl JudgeArgs {
    /// Judge calls on the final deck: `final_judge_samples`, else `judge_samples`.
    pub(crate) fn final_samples(&self) -> NonZeroU8 {
        self.final_judge_samples.unwrap_or(self.judge_samples)
    }
}

/// `oku-slides replay judge`.
#[derive(Debug, Args)]
pub(crate) struct JudgeCmdArgs {
    pub run_dir: PathBuf,
    #[arg(long)]
    pub scenario: PathBuf,
    #[arg(long)]
    pub final_only: bool,
    #[command(flatten)]
    pub judge: JudgeArgs,
}

/// `oku-slides replay compare`.
#[derive(Debug, Args)]
pub(crate) struct CompareArgs {
    #[arg(required = true, num_args = 1..)]
    pub run_dirs: Vec<PathBuf>,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

/// The pin policy shared by `replay run` and `replay train`.
#[derive(Debug, Args)]
pub(crate) struct PinArgs {
    #[arg(long)]
    pub keep_pins: bool,
}

impl PinArgs {
    /// Whether the start deck takes every pack and theme update before the first step (t-2065).
    pub(crate) fn adopts_packs(&self) -> bool {
        !self.keep_pins
    }
}

/// `oku-slides replay run`.
#[derive(Debug, Args)]
pub(crate) struct RunArgs {
    pub scenario: PathBuf,
    #[arg(long)]
    pub agent: Vec<String>,
    #[arg(long, conflicts_with = "from")]
    pub steps: Option<String>,
    #[arg(long)]
    pub from: Option<u32>,
    #[arg(long)]
    pub base: Option<PathBuf>,
    #[arg(long)]
    pub variant: Option<PathBuf>,
    #[command(flatten)]
    pub pins: PinArgs,
    /// The fulfilment judge, `preset` or `preset:model`; off without it.
    #[arg(long)]
    pub fulfilment_judge: Option<String>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long, default_value_t = 900_000)]
    pub step_timeout_ms: u64,
    #[command(flatten)]
    pub judge: JudgeArgs,
    #[arg(
        long,
        conflicts_with_all = [
            "judge",
            "judge_model",
            "judge_samples",
            "final_judge_samples",
            "judge_timeout",
            "final_judge_timeout"
        ]
    )]
    pub no_judge: bool,
}

/// `oku-slides replay train`: the final deck's judge is averaged over four samples by default.
#[derive(Debug, Args)]
#[command(mut_arg("final_judge_samples", |a| a.default_value("4")))]
pub(crate) struct TrainArgs {
    pub scenario: PathBuf,
    #[arg(long)]
    pub agent: Vec<String>,
    #[arg(long)]
    pub base: Option<PathBuf>,
    #[arg(long)]
    pub train: String,
    #[arg(long)]
    pub holdout: String,
    #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u32).range(1..))]
    pub iterations: u32,
    #[arg(long)]
    pub max_cost: f64,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long)]
    pub variant: Option<PathBuf>,
    #[command(flatten)]
    pub pins: PinArgs,
    #[arg(long)]
    pub optimizer: Option<String>,
    #[arg(long, default_value_t = 1800, value_parser = clap::value_parser!(u64).range(1..))]
    pub optimizer_timeout: u64,
    #[arg(long, default_value_t = 900_000)]
    pub step_timeout_ms: u64,
    #[arg(long)]
    pub allow_unknown_cost: bool,
    #[arg(long)]
    pub resume: bool,
    #[command(flatten)]
    pub judge: JudgeArgs,
}

/// The `replay` command's help, in the language of `l`.
pub(crate) fn help(c: clap::Command, l: &Localizer) -> clap::Command {
    let help = |id: &str| l.tr(id);
    let judge = |c: clap::Command| {
        c.mut_arg("judge", |a| a.help(help("cli-arg-replay-judge")))
            .mut_arg("judge_model", |a| a.help(help("cli-arg-replay-judge-model")))
            .mut_arg("judge_samples", |a| a.help(help("cli-arg-replay-judge-samples")))
            .mut_arg("final_judge_samples", |a| a.help(help("cli-arg-replay-final-judge-samples")))
            .mut_arg("judge_timeout", |a| a.help(help("cli-arg-replay-judge-timeout")))
            .mut_arg("final_judge_timeout", |a| a.help(help("cli-arg-replay-final-judge-timeout")))
    };
    c.about(help("cli-cmd-replay"))
        .mut_subcommand("run", |c| {
            judge(c)
                .about(help("cli-cmd-replay-run"))
                .mut_arg("no_judge", |a| a.help(help("cli-arg-replay-no-judge")))
                .mut_arg("scenario", |a| a.help(help("cli-arg-replay-scenario")))
                .mut_arg("agent", |a| a.help(help("cli-arg-replay-agent")))
                .mut_arg("steps", |a| a.help(help("cli-arg-replay-steps")))
                .mut_arg("from", |a| a.help(help("cli-arg-replay-from")))
                .mut_arg("base", |a| a.help(help("cli-arg-replay-base")))
                .mut_arg("variant", |a| a.help(help("cli-arg-replay-variant")))
                .mut_arg("keep_pins", |a| a.help(help("cli-arg-replay-keep-pins")))
                .mut_arg("fulfilment_judge", |a| a.help(help("cli-arg-replay-fulfilment-judge")))
                .mut_arg("out", |a| a.help(help("cli-arg-replay-out")))
                .mut_arg("step_timeout_ms", |a| a.help(help("cli-arg-replay-step-timeout")))
        })
        .mut_subcommand("judge", |c| {
            judge(c)
                .about(help("cli-cmd-replay-judge"))
                .mut_arg("run_dir", |a| a.help(help("cli-arg-replay-run-dir")))
                .mut_arg("scenario", |a| a.help(help("cli-arg-replay-scenario")))
                .mut_arg("final_only", |a| a.help(help("cli-arg-replay-judge-final-only")))
        })
        .mut_subcommand("train", |c| {
            judge(c)
                .about(help("cli-cmd-replay-train"))
                .mut_arg("final_judge_samples", |a| a.help(help("cli-arg-replay-train-final-judge-samples")))
                .mut_arg("scenario", |a| a.help(help("cli-arg-replay-scenario")))
                .mut_arg("agent", |a| a.help(help("cli-arg-replay-agent")))
                .mut_arg("base", |a| a.help(help("cli-arg-replay-train-base")))
                .mut_arg("train", |a| a.help(help("cli-arg-replay-train-train")))
                .mut_arg("holdout", |a| a.help(help("cli-arg-replay-train-holdout")))
                .mut_arg("iterations", |a| a.help(help("cli-arg-replay-train-iterations")))
                .mut_arg("max_cost", |a| a.help(help("cli-arg-replay-train-max-cost")))
                .mut_arg("out", |a| a.help(help("cli-arg-replay-train-out")))
                .mut_arg("variant", |a| a.help(help("cli-arg-replay-train-variant")))
                .mut_arg("keep_pins", |a| a.help(help("cli-arg-replay-keep-pins")))
                .mut_arg("optimizer", |a| a.help(help("cli-arg-replay-train-optimizer")))
                .mut_arg("optimizer_timeout", |a| a.help(help("cli-arg-replay-train-optimizer-timeout")))
                .mut_arg("step_timeout_ms", |a| a.help(help("cli-arg-replay-step-timeout")))
                .mut_arg("allow_unknown_cost", |a| a.help(help("cli-arg-replay-train-allow-unknown-cost")))
                .mut_arg("resume", |a| a.help(help("cli-arg-replay-train-resume")))
        })
        .mut_subcommand("compare", |c| {
            c.about(help("cli-cmd-replay-compare"))
                .mut_arg("run_dirs", |a| a.help(help("cli-arg-replay-compare-runs")))
                .mut_arg("out", |a| a.help(help("cli-arg-replay-compare-out")))
        })
}
