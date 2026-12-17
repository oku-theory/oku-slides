use std::time::Duration;

use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome};
use oku_slides_platform::config::Confinement;
use serde_json::json;
use speculoos::prelude::*;

use super::{Fulfilment, confine_meta};
use crate::{Launch, Link};

/// One storage for every test, never dropped: dropping its runtime in an async test panics.
static STORAGE: std::sync::LazyLock<oku_slides_platform::storage::Storage> =
    std::sync::LazyLock::new(|| oku_slides_platform::storage::Storage::local().unwrap());

const REARM: Duration = Duration::from_secs(600);

/// A judge that is never launched here: only its give-up state is exercised. The folder guard
/// comes second, so it outlives the judge.
fn judge() -> (Fulfilment, tempfile::TempDir) {
    let dir = tempfile::Builder::new().prefix("oku-slides-fulfilment-unit-").tempdir().unwrap();
    let data = dir.path().to_path_buf();
    let launch = Launch {
        command: "true".into(),
        args: Vec::new(),
        path: None,
        process_dir: data.join("fulfilment-agent"),
        ready_within: Duration::from_secs(5),
    };
    let link = Link::for_preset("faux", launch, None, STORAGE.clone());
    let judge = Fulfilment::new(
        link,
        None,
        Confinement::ClaudeCode,
        data.join("fulfilment-work"),
        STORAGE.clone(),
        "judge".into(),
        Duration::from_secs(20),
        REARM,
    );
    (judge, dir)
}

fn failed(why: FulfilmentFailure) -> FulfilmentOutcome {
    FulfilmentOutcome::Failed(why)
}

#[test]
fn confine_meta_holds_the_options_and_system_prompt() {
    let meta = serde_json::Value::Object(confine_meta("You check decks."));
    assert_that!(meta).is_equal_to(json!({
        "systemPrompt": "You check decks.",
        "claudeCode": { "options": { "tools": [], "settingSources": [], "mcpServers": {}, "persistSession": false } },
    }));
}

#[tokio::test(start_paused = true)]
async fn three_timeouts_give_up_then_rearm_after_the_delay() {
    let (judge, _dir) = judge();
    judge.settle(&failed(FulfilmentFailure::Timeout));
    judge.settle(&failed(FulfilmentFailure::Timeout));
    assert_that!(judge.given_up()).is_false();
    judge.settle(&failed(FulfilmentFailure::Timeout));
    assert_that!(judge.given_up()).is_true();
    tokio::time::advance(REARM.saturating_sub(Duration::from_secs(1))).await;
    assert_that!(judge.given_up()).is_true();
    tokio::time::advance(Duration::from_secs(2)).await;
    assert_that!(judge.given_up()).is_false();
    // Re-armed with a fresh count: one more timeout does not give it up again.
    judge.settle(&failed(FulfilmentFailure::Timeout));
    assert_that!(judge.given_up()).is_false();
}

#[tokio::test(start_paused = true)]
async fn launch_failure_never_rearms() {
    let (judge, _dir) = judge();
    judge.settle(&failed(FulfilmentFailure::Launch));
    assert_that!(judge.given_up()).is_true();
    tokio::time::advance(REARM * 3).await;
    assert_that!(judge.given_up()).is_true();
}

#[test]
fn success_resets_the_counter() {
    let (judge, _dir) = judge();
    judge.settle(&failed(FulfilmentFailure::Invalid));
    judge.settle(&failed(FulfilmentFailure::Error));
    judge.settle(&FulfilmentOutcome::Nothing);
    judge.settle(&failed(FulfilmentFailure::Timeout));
    judge.settle(&failed(FulfilmentFailure::Timeout));
    assert_that!(judge.given_up()).is_false();
}

#[test]
fn cut_leaves_the_counter() {
    let (judge, _dir) = judge();
    judge.settle(&failed(FulfilmentFailure::Timeout));
    judge.settle(&failed(FulfilmentFailure::Timeout));
    judge.settle(&failed(FulfilmentFailure::Cut));
    judge.settle(&failed(FulfilmentFailure::Stale));
    assert_that!(judge.given_up()).is_false();
    judge.settle(&failed(FulfilmentFailure::Timeout));
    assert_that!(judge.given_up()).is_true();
}

#[test]
fn unknown_outcome_neither_resets_nor_counts() {
    let (judge, _dir) = judge();
    let unknown = FulfilmentOutcome::Unknown(json!("partial"));
    judge.settle(&failed(FulfilmentFailure::Timeout));
    judge.settle(&failed(FulfilmentFailure::Timeout));
    judge.settle(&unknown);
    assert_that!(judge.given_up()).is_false();
    judge.settle(&failed(FulfilmentFailure::Timeout));
    assert_that!(judge.given_up()).is_true();
}

#[test]
fn clones_share_the_give_up() {
    let (judge, _dir) = judge();
    let other = judge.clone();
    other.settle(&failed(FulfilmentFailure::ToolCall));
    assert_that!(judge.given_up()).is_true();
}

fn known_zero(usage: &oku_slides_core::FulfilmentUsage) -> bool {
    usage.tokens.is_none() && usage.cost.as_ref().is_some_and(|c| c.amount == 0.0 && c.currency == "USD")
}

#[test]
fn given_up_run_carries_a_known_zero_cost() {
    let (judge, _dir) = judge();
    let run = judge.given_up_run();
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::GivenUp));
    assert_that!(known_zero(&run.usage)).is_true();
}

#[tokio::test]
async fn launch_failure_judgement_carries_a_known_zero_cost() {
    let (judge, _dir) = judge();
    let input = oku_slides_session::FulfilmentInput { request: "a. b.".into(), outline: "1".into(), deck_stamp: 0 };
    let run = judge.judge(&input, &tokio_util::sync::CancellationToken::new()).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Launch));
    assert_that!(known_zero(&run.usage)).is_true();
}

#[tokio::test]
async fn cut_before_any_session_carries_a_known_zero_cost() {
    let (judge, _dir) = judge();
    let input = oku_slides_session::FulfilmentInput { request: "a. b.".into(), outline: "1".into(), deck_stamp: 0 };
    let cancel = tokio_util::sync::CancellationToken::new();
    cancel.cancel();
    let run = judge.judge(&input, &cancel).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Cut));
    assert_that!(known_zero(&run.usage)).is_true();
}

#[tokio::test]
async fn an_older_launch_does_not_sweep_the_folder_of_a_newer_one() {
    let (judge, dir) = judge();
    let work = dir.path().join("fulfilment-work");
    let (newer, older) = (work.join("newer"), work.join("older"));
    judge.prepare(2, newer.clone()).await.unwrap();
    judge.prepare(1, older.clone()).await.unwrap();
    assert_that!(newer.is_dir()).is_true();
    assert_that!(older.is_dir()).is_true();
}
