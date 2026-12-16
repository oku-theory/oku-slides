//! The fulfilment judge on the fake agent: its confined session, its answer, its bounds, its
//! cleanup and its give-up.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{fake_launch, launch_storage, logged};
use oku_slides_agent::{Fulfilment, JudgeRun, Link};
use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome, UsageCost};
use oku_slides_platform::config::Confinement;
use oku_slides_session::{FulfilmentInput, Judgement, Missing};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;
use tokio_util::sync::CancellationToken;

/// The judge's system prompt in these tests.
const SYSTEM: &str = "You check decks. SYSTEM-CANARY";

/// The longest answer the judge reads (`fulfilment_answer::ANSWER_CHARS`).
const ANSWER_CHARS: usize = 16_384;

/// A judge on the fake agent, its log and its work folders, in a fresh data folder.
struct Judge {
    fulfilment: Fulfilment,
    log: PathBuf,
    work: PathBuf,
    /// Last: removed after the judge.
    _dir: tempfile::TempDir,
}

fn judge_on(script: &Value, timeout: Duration) -> Judge {
    judge_with(script, timeout, None)
}

/// A judge on `script`, or on `command` in place of the fake agent.
fn judge_with(script: &Value, timeout: Duration, command: Option<&str>) -> Judge {
    let dir = tempfile::Builder::new().prefix("oku-slides-fulfilment-").tempdir().unwrap_or_else(|e| panic!("{e}"));
    let log = dir.path().join("log.jsonl");
    // The handshake waits longer than the judgement: the judgement's deadline is what ends it.
    let launch =
        fake_launch(dir.path(), (script, "script.json"), (&log, "fulfilment-agent"), command, Duration::from_secs(30));
    let link = Link::for_preset("fake", launch, None, launch_storage());
    let work = dir.path().join("fulfilment-work");
    let judge = Fulfilment::new(
        link,
        None,
        Confinement::ClaudeCode,
        work.clone(),
        launch_storage(),
        SYSTEM.into(),
        timeout,
        Duration::from_secs(600),
    );
    Judge { fulfilment: judge, log, work, _dir: dir }
}

fn input() -> FulfilmentInput {
    FulfilmentInput { request: "add a footer".into(), outline: "1. Intro\n2. Plan".into(), deck_stamp: 1 }
}

const FOUND: &str = r#"{"missing":[{"item":"footer","where":"2","why":"no footer"}]}"#;

async fn judged(j: &Judge) -> JudgeRun {
    j.fulfilment.judge(&input(), &CancellationToken::new()).await
}

fn failed(why: FulfilmentFailure) -> FulfilmentOutcome {
    FulfilmentOutcome::Failed(why)
}

/// The entries left under `work` (none when it is gone).
fn left_in(work: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(work).map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect()).unwrap_or_default()
}

/// The fake agent's messages for `method` once there are `n` (5 s at most).
async fn logged_n(log: &Path, method: &str, n: usize) -> Vec<Value> {
    for _ in 0..250 {
        let got = logged(log, method);
        if got.len() >= n {
            return got;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("{n} {method} expected in the fake agent's log");
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_returns_found_items_and_its_cost() {
    let script = json!({ "turns": [{
        "chunks": [FOUND], "usage": [30, 20, 10], "cost": { "amount": 0.02, "currency": "USD" },
    }] });
    let j = judge_on(&script, Duration::from_secs(10));
    let run = judged(&j).await;
    let missing = Missing { item: "footer".into(), place: "2".into(), why: "no footer".into() };
    assert_that!(run.judged).is_equal_to(Judgement::Found(vec![missing]));
    assert_that!(run.usage.outcome).is_equal_to(FulfilmentOutcome::Found(1));
    assert_that!(run.usage.agent.as_str()).is_equal_to("fake");
    assert_that!(run.usage.tokens.map(|t| t.total)).is_equal_to(Some(30));
    assert_that!(run.usage.cost).is_equal_to(Some(UsageCost { amount: 0.02, currency: "USD".into() }));
    assert_that!(j.fulfilment.given_up()).is_false();
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_returns_nothing_on_an_empty_list() {
    let j = judge_on(&json!({ "turns": [{ "chunks": [r#"{"missing":[]}"#] }] }), Duration::from_secs(10));
    let run = judged(&j).await;
    assert_that!(run.judged).is_equal_to(Judgement::Nothing);
    assert_that!(run.usage.outcome).is_equal_to(FulfilmentOutcome::Nothing);
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_session_is_confined() {
    let j = judge_on(&json!({ "turns": [{ "chunks": [r#"{"missing":[]}"#] }] }), Duration::from_secs(10));
    judged(&j).await;
    let new = &logged(&j.log, "session/new")[0];
    assert_that!(new["_meta"]["claudeCode"]["options"]).is_equal_to(json!({
        "tools": [], "settingSources": [], "mcpServers": {}, "persistSession": false,
    }));
    assert_that!(new["_meta"]["systemPrompt"].as_str()).is_equal_to(Some(SYSTEM));
    assert_that!(new["mcpServers"]).is_equal_to(json!([]));
    let cwd = PathBuf::from(new["cwd"].as_str().unwrap_or_default());
    assert_that!(cwd.parent()).is_equal_to(Some(j.work.as_path()));
    let prompt = &logged(&j.log, "session/prompt")[0]["prompt"];
    let texts: Vec<&str> = prompt.as_array().into_iter().flatten().filter_map(|b| b["text"].as_str()).collect();
    assert_that!(texts).is_equal_to(vec![
        "<oku-slides-request>add a footer</oku-slides-request>\n<oku-slides-outline>1. Intro\n2. Plan</oku-slides-outline>",
    ]);
}

/// Whatever ends a judgement, its work folder goes.
#[rstest]
#[case::found(json!({ "turns": [{ "chunks": [FOUND] }] }), FulfilmentOutcome::Found(1), false)]
#[case::nothing(json!({ "turns": [{ "chunks": [r#"{"missing":[]}"#] }] }), FulfilmentOutcome::Nothing, false)]
#[case::timeout(json!({ "turns": [{ "delay_ms": 30_000 }] }), failed(FulfilmentFailure::Timeout), false)]
#[case::tool_call(
    json!({ "turns": [{ "tool_calls": [{ "id": "c-1", "title": "Read" }] }] }),
    failed(FulfilmentFailure::ToolCall),
    false
)]
#[case::invalid(json!({ "turns": [{ "chunks": ["not json"] }] }), failed(FulfilmentFailure::Invalid), false)]
#[case::cut(json!({ "turns": [{ "wait_cancel": true }] }), failed(FulfilmentFailure::Cut), true)]
#[case::late_session_new(json!({ "new_session_delay_ms": 30_000 }), failed(FulfilmentFailure::Timeout), false)]
#[tokio::test(flavor = "multi_thread")]
async fn judge_folder_is_gone_after_every_outcome(
    #[case] script: Value,
    #[case] outcome: FulfilmentOutcome,
    #[case] cut: bool,
) {
    let j = judge_on(&script, Duration::from_millis(1500));
    let cancel = CancellationToken::new();
    let run = if cut {
        let log = j.log.clone();
        let canceller = cancel.clone();
        let cutting = tokio::spawn(async move {
            logged_n(&log, "session/prompt", 1).await;
            canceller.cancel();
        });
        let run = j.fulfilment.judge(&input(), &cancel).await;
        cutting.await.unwrap_or_else(|e| panic!("{e}"));
        run
    } else {
        j.fulfilment.judge(&input(), &cancel).await
    };
    assert_that!(run.usage.outcome).is_equal_to(outcome);
    assert_that!(logged(&j.log, "session/new")).has_length(1);
    assert_that!(left_in(&j.work)).is_empty();
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_tool_call_fails_and_gives_up() {
    let script = json!({ "turns": [{ "tool_calls": [{ "id": "c-1", "title": "Read" }], "chunks": [FOUND] }] });
    let j = judge_on(&script, Duration::from_secs(10));
    let run = judged(&j).await;
    assert_that!(run.judged).is_equal_to(Judgement::Failed);
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::ToolCall));
    assert_that!(j.fulfilment.given_up()).is_true();
    // Given up: the next judgement launches nothing.
    let next = judged(&j).await;
    assert_that!(next.usage.outcome).is_equal_to(failed(FulfilmentFailure::GivenUp));
    assert_that!(logged(&j.log, "session/new")).has_length(1);
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_tool_call_after_text_still_fails() {
    let script = json!({ "turns": [{
        "tool_calls": [{ "id": "c-1", "title": "Read", "before": r#"{"missing":[]}"# }],
    }] });
    let j = judge_on(&script, Duration::from_secs(10));
    let run = judged(&j).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::ToolCall));
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_permission_request_is_refused_without_a_prompt() {
    let script = json!({ "turns": [{ "ask_permission": true, "chunks": [FOUND] }] });
    let j = judge_on(&script, Duration::from_secs(10));
    let run = judged(&j).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::ToolCall));
    let answer = logged_n(&j.log, "session/request_permission", 1).await;
    assert_that!(answer[0]).is_equal_to(json!({ "outcome": "cancelled" }));
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_slow_session_new_times_out_within_the_deadline() {
    let j = judge_on(&json!({ "new_session_delay_ms": 30_000 }), Duration::from_secs(1));
    let start = Instant::now();
    let run = judged(&j).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Timeout));
    // The deadline, then a cleanup bounded by its own 2 s.
    assert_that!(start.elapsed()).is_less_than(Duration::from_secs(4));
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_hanging_initialize_times_out() {
    let j = judge_on(&json!({ "hang_initialize": true }), Duration::from_secs(1));
    let start = Instant::now();
    let run = judged(&j).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Timeout));
    assert_that!(start.elapsed()).is_less_than(Duration::from_secs(4));
    assert_that!(j.fulfilment.given_up()).is_false();
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_timeouts_give_up_after_three_in_a_row() {
    let j = judge_on(&json!({ "turns": [{ "delay_ms": 30_000 }] }), Duration::from_secs(1));
    for _ in 0..2 {
        assert_that!(judged(&j).await.usage.outcome).is_equal_to(failed(FulfilmentFailure::Timeout));
        assert_that!(j.fulfilment.given_up()).is_false();
    }
    assert_that!(judged(&j).await.usage.outcome).is_equal_to(failed(FulfilmentFailure::Timeout));
    assert_that!(j.fulfilment.given_up()).is_true();
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_invalid_json_fails_invalid() {
    let j = judge_on(&json!({ "turns": [{ "chunks": [r#"{"missing":[{"item":"x"}]}"#] }] }), Duration::from_secs(10));
    let run = judged(&j).await;
    assert_that!(run.judged).is_equal_to(Judgement::Failed);
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Invalid));
}

/// An answer of `chars` characters, the item's text made of two-byte `é`, in chunks of 1,000.
fn answer_of(chars: usize) -> Vec<String> {
    let frame = r#"{"missing":[{"item":"","where":"1","why":"x"}]}"#;
    let item = "é".repeat(chars - frame.chars().count());
    let text = frame.replace(r#""item":"""#, &format!(r#""item":"{item}""#));
    let chars: Vec<char> = text.chars().collect();
    chars.chunks(1000).map(|c| c.iter().collect()).collect()
}

#[rstest]
#[case::at_the_bound(ANSWER_CHARS, FulfilmentOutcome::Found(1))]
#[case::one_more(ANSWER_CHARS + 1, failed(FulfilmentFailure::Invalid))]
#[tokio::test(flavor = "multi_thread")]
async fn judge_answer_at_answer_chars_parses_and_one_more_fails(
    #[case] chars: usize,
    #[case] outcome: FulfilmentOutcome,
) {
    let j = judge_on(&json!({ "turns": [{ "chunks": answer_of(chars) }] }), Duration::from_secs(10));
    assert_that!(judged(&j).await.usage.outcome).is_equal_to(outcome);
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_cancel_cleans_up_and_keeps_the_cost() {
    let script = json!({ "turns": [{ "wait_cancel": true, "cost": { "amount": 0.01, "currency": "USD" } }] });
    let j = judge_on(&script, Duration::from_secs(10));
    let cancel = CancellationToken::new();
    let (log, canceller) = (j.log.clone(), cancel.clone());
    let cutting = tokio::spawn(async move {
        logged_n(&log, "session/prompt", 1).await;
        // The cost is sent before the turn waits for its cancel.
        tokio::time::sleep(Duration::from_millis(200)).await;
        canceller.cancel();
    });
    let run = j.fulfilment.judge(&input(), &cancel).await;
    cutting.await.unwrap_or_else(|e| panic!("{e}"));
    assert_that!(run.judged).is_equal_to(Judgement::Failed);
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Cut));
    assert_that!(run.usage.cost).is_equal_to(Some(UsageCost { amount: 0.01, currency: "USD".into() }));
    logged_n(&j.log, "session/cancel", 1).await;
    assert_that!(left_in(&j.work)).is_empty();
    assert_that!(j.fulfilment.given_up()).is_false();
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn judge_launch_failure_gives_up() {
    // An agent that counts its launches and exits before the handshake.
    let bin = tempfile::Builder::new().prefix("oku-slides-no-agent-").tempdir().unwrap_or_else(|e| panic!("{e}"));
    let launches = bin.path().join("launches");
    let agent = bin.path().join("agent.sh");
    std::fs::write(&agent, format!("#!/bin/sh\necho launched >> '{}'\nexit 1\n", launches.display()))
        .unwrap_or_else(|e| panic!("{e}"));
    std::fs::set_permissions(&agent, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .unwrap_or_else(|e| panic!("{e}"));
    let j = judge_with(&json!({}), Duration::from_secs(10), agent.to_str());
    let run = judged(&j).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Launch));
    assert_that!(j.fulfilment.given_up()).is_true();
    // Given up: the next judgement fails at once, launching nothing.
    let next = judged(&j).await;
    assert_that!(next.usage.outcome).is_equal_to(failed(FulfilmentFailure::GivenUp));
    let count = std::fs::read_to_string(&launches).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(count.lines().count()).is_equal_to(1);
}

#[tokio::test(flavor = "multi_thread")]
async fn judge_error_reply_closes_the_session() {
    let j = judge_on(&json!({ "turns": [{ "error": "boom" }] }), Duration::from_secs(10));
    let run = judged(&j).await;
    assert_that!(run.usage.outcome).is_equal_to(failed(FulfilmentFailure::Error));
    // The prompt was answered: closed, never cancelled.
    logged_n(&j.log, "session/close", 1).await;
    assert_that!(logged(&j.log, "session/cancel")).is_empty();
    assert_that!(left_in(&j.work)).is_empty();
}

#[tokio::test(flavor = "multi_thread")]
async fn judged_session_is_closed() {
    let j = judge_on(&json!({ "turns": [{ "chunks": [FOUND] }] }), Duration::from_secs(10));
    judged(&j).await;
    let closed = logged_n(&j.log, "session/close", 1).await;
    assert_that!(closed[0]["sessionId"].as_str()).is_equal_to(Some("sess-1"));
    assert_that!(logged(&j.log, "session/cancel")).is_empty();
}
