use clap::Parser;
use oku_slides_platform::config::Target;
use oku_slides_replay::{AgentSpec, StepRange, TrainConfig, TrainSetup};
use speculoos::prelude::*;

use super::*;
use crate::replay::errors::ReplayCliErrorKind;

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    args: TrainArgs,
}

fn parse(extra: &[&str]) -> TrainArgs {
    let base = ["train", "scn.toml", "--train", "2..3", "--holdout", "4", "--max-cost", "5"];
    Cli::try_parse_from(base.iter().chain(extra)).unwrap_or_else(|e| panic!("{e}")).args
}

fn config(max_cost_usd: f64) -> TrainConfig {
    TrainConfig {
        setup: TrainSetup {
            scenario: "scn".into(),
            train: StepRange { first: 2, last: 3 },
            holdout: StepRange { first: 4, last: 4 },
            variant_sha256: String::new(),
            judge_model: "opus".into(),
            judge_samples: 2,
            rubric_sha256: String::new(),
            packs_updated: false,
            train_base: None,
            holdout_base: None,
        },
        agents: vec![AgentSpec::single(Target::new("claude", None))],
        iterations: 8,
        max_cost_usd,
        patience: PATIENCE,
        min_margin: MIN_MARGIN,
        allow_unknown_cost: false,
    }
}

#[test]
fn train_args_judge_samples_default_to_two() {
    assert_that!(parse(&[]).judge.judge_samples.get()).is_equal_to(2);
    assert_that!(check_train(&parse(&[]), &config(5.0)).is_ok()).is_true();
}

#[test]
fn train_args_one_judge_sample_is_refused() {
    let err = check_train(&parse(&["--judge-samples", "1"]), &config(5.0)).err();
    assert_that!(err.map(|e| e.kind())).is_equal_to(Some(ReplayCliErrorKind::JudgeSamplesTooFew));
}

#[test]
fn train_args_nan_max_cost_is_refused() {
    let err = check_train(&parse(&[]), &config(f64::NAN)).err();
    assert_that!(err.map(|e| e.kind())).is_equal_to(Some(ReplayCliErrorKind::Replay));
}

#[test]
fn train_args_optimizer_timeout_defaults_to_half_an_hour() {
    assert_that!(parse(&[]).optimizer_timeout).is_equal_to(1800);
}
