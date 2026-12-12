use std::num::NonZeroU8;

use clap::Parser;
use oku_slides_platform::config::Target;
use oku_slides_replay::{AgentSpec, Defaults, Scenario, StepRange, TrainConfig, TrainSetup, Weights};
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
            judge_samples: 1,
            final_judge_samples: 4,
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
        z: MARGIN_Z,
        weights: Weights::default(),
        allow_unknown_cost: false,
    }
}

#[test]
fn train_args_final_judge_samples_default_to_four_and_step_samples_to_one() {
    let args = parse(&[]);
    assert_that!(args.judge.final_judge_samples.map(NonZeroU8::get)).is_equal_to(Some(4));
    assert_that!(args.judge.judge_samples.get()).is_equal_to(1);
    assert_that!(check_train(&args, &config(5.0)).is_ok()).is_true();
}

#[test]
fn train_args_one_final_judge_sample_is_refused() {
    let err = check_train(&parse(&["--final-judge-samples", "1"]), &config(5.0)).err();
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

fn scenario() -> Scenario {
    Scenario {
        name: "scn".into(),
        locale: None,
        theme: None,
        reference_dir: None,
        defaults: Defaults::default(),
        weights: Weights::default(),
        steps: Vec::new(),
        dir: PathBuf::from("/scn"),
    }
}

/// t-2065: a training adopts the library's pins unless `--keep-pins`, in its setup and its replays.
#[test]
fn train_adopts_the_library_pins_by_default_and_keep_pins_freezes_them() {
    let (train, holdout) = (StepRange { first: 2, last: 3 }, StepRange { first: 4, last: 4 });
    let setup = |extra: &[&str]| train_config(&parse(extra), &scenario(), &[], train, holdout).setup.packs_updated;
    assert_that!(setup(&[])).is_true();
    assert_that!(setup(&["--keep-pins"])).is_false();
    assert_that!(parse(&[]).pins.adopts_packs()).is_true();
    assert_that!(parse(&["--keep-pins"]).pins.adopts_packs()).is_false();
}
