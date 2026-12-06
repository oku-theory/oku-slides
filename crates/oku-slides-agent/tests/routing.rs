//! Routed turns: each turn of a deck tab runs on the simple or the complex target.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

mod common;

use std::sync::PoisonError;
use std::time::Duration;

use common::{Harness, Routed, Simple, logged, sessions_in, start_routed, start_routed_ready_within, wait_turn_ended};
use oku_slides_agent::AgentEvent;
use oku_slides_core::UsageRecord;
use oku_slides_router::{Backend, Router, RouterError};
use oku_slides_session::agent::AgentUi;
use serde_json::{Value, json};
use speculoos::prelude::*;

/// A turn whose text holds this marker is simple; any other is complex.
const SIMPLE: &str = "zz-simple";
/// As `SIMPLE`, after a pause longer than the next prompt takes to arrive.
const SLOW_SIMPLE: &str = "zz-slow";

/// The router's model, faked: it reads the markers in the turn's text.
struct Markers;

impl Backend for Markers {
    fn logits(&mut self, prompt: &str) -> Result<(f32, f32), RouterError> {
        if prompt.contains(SLOW_SIMPLE) {
            std::thread::sleep(Duration::from_millis(400));
            return Ok((5.0, -5.0));
        }
        Ok(if prompt.contains(SIMPLE) { (5.0, -5.0) } else { (-5.0, 5.0) })
    }
}

fn replying(text: &str) -> Value {
    json!({ "turns": [ { "chunks": [text] } ] })
}

fn other(script: Value) -> Routed {
    Routed {
        complex_model: None,
        simple: Simple::Other { script, command: None },
        router: Router::with_backend(Markers),
    }
}

async fn say(h: &Harness, text: &str) {
    h.tab("t-1").agent.prompt(text.to_owned(), AgentUi::default());
    wait_turn_ended(h.tab("t-1")).await;
}

/// The text blocks of every `session/prompt` in `log`, prompt by prompt.
fn prompts(log: &std::path::Path) -> Vec<Vec<String>> {
    logged(log, "session/prompt")
        .iter()
        .map(|p| {
            p["prompt"]
                .as_array()
                .map(|blocks| blocks.iter().map(|b| b["text"].as_str().unwrap_or_default().to_owned()).collect())
                .unwrap_or_default()
        })
        .collect()
}

/// The last block of each prompt: the user's text.
fn said(log: &std::path::Path) -> Vec<String> {
    prompts(log).into_iter().filter_map(|blocks| blocks.last().cloned()).collect()
}

async fn records(h: &Harness, n: usize) -> Vec<UsageRecord> {
    for _ in 0..250 {
        let got: Vec<UsageRecord> = h
            .session("t-1")
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .usage_ledger()
            .map(|l| l.records().cloned().collect())
            .unwrap_or_default();
        if got.len() >= n {
            return got;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("{n} usage records expected");
}

fn routes(records: &[UsageRecord]) -> Vec<(String, Option<String>, Option<String>)> {
    records
        .iter()
        .map(|r| {
            let route = r.route.as_ref();
            (r.agent.clone(), route.map(|r| r.role.clone()), route.map(|r| r.reason.clone()))
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn routed_short_edit_runs_on_the_simple_target() {
    let h = start_routed(replying("Complex reply."), other(replying("Simple reply."))).await;
    say(&h, "Hello").await;
    let edit = format!("{SIMPLE} make the title bigger");
    say(&h, &edit).await;

    assert_that!(said(&h.log)).is_equal_to(vec!["Hello".to_owned()]);
    assert_that!(said(&h.log_bis)).is_equal_to(vec![edit]);
    // The simple target reads what the complex one did since its own last turn (never).
    let simple = prompts(&h.log_bis).remove(0);
    let recap = simple.iter().find(|b| b.contains("User: Hello")).cloned().unwrap_or_default();
    assert_that!(recap.contains("Agent: Complex reply.")).is_true();
    let records = records(&h, 2).await;
    let routes = routes(&records);
    assert_that!(routes.iter().any(|(agent, role, reason)| agent == "bis"
        && role.as_deref() == Some("simple")
        && reason.as_deref().is_some_and(|r| r.starts_with("decided:"))))
    .is_true();
}

#[tokio::test(flavor = "multi_thread")]
async fn routed_first_tab_turn_runs_on_the_complex_target() {
    let h = start_routed(replying("Complex reply."), other(replying("Simple reply."))).await;
    let edit = format!("{SIMPLE} make the title bigger");
    say(&h, &edit).await;

    assert_that!(said(&h.log)).is_equal_to(vec![edit]);
    assert_that!(logged(&h.log_bis, "session/prompt")).is_empty();
    let records = records(&h, 1).await;
    assert_that!(routes(&records)).is_equal_to(vec![(
        "fake".to_owned(),
        Some("complex".to_owned()),
        Some("rule:first".to_owned()),
    )]);
}

#[tokio::test(flavor = "multi_thread")]
async fn same_preset_targets_share_one_session_and_switch_model() {
    let models = json!([{ "id": "big", "name": "Big" }, { "id": "small", "name": "Small" }]);
    let script = json!({ "models": models, "turns": [ { "chunks": ["Done."] } ] });
    let routed = Routed {
        complex_model: Some("big".to_owned()),
        simple: Simple::SamePreset(Some("small".to_owned())),
        router: Router::with_backend(Markers),
    };
    let h = start_routed(script, routed).await;
    say(&h, "Hello").await;
    say(&h, &format!("{SIMPLE} make the title bigger")).await;
    say(&h, "Rewrite the whole story").await;

    assert_that!(sessions_in(&h.log, "session/new")).has_length(1);
    let session = sessions_in(&h.log, "session/prompt");
    assert_that!(session).has_length(3);
    assert_that!(session.iter().all(|s| *s == session[0])).is_true();
    let asked: Vec<String> = logged(&h.log, "session/set_config_option")
        .iter()
        .map(|p| p["value"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_that!(asked).is_equal_to(vec!["small".to_owned(), "big".to_owned()]);
    // One session saw every turn: no recap.
    assert_that!(prompts(&h.log).iter().flatten().any(|b| b.contains("User: Hello"))).is_false();
}

#[tokio::test(flavor = "multi_thread")]
async fn simple_target_start_failure_runs_the_turn_on_the_complex_target_as_a_fallback() {
    let routed = Routed {
        complex_model: None,
        simple: Simple::Other { script: replying("Simple reply."), command: Some("/nonexistent/oku-agent".to_owned()) },
        router: Router::with_backend(Markers),
    };
    let h = start_routed(json!({ "turns": [ { "chunks": ["Complex reply."] } ] }), routed).await;
    say(&h, "Hello").await;
    let mut rx = h.tab("t-1").agent.subscribe();
    let (first, second) = (format!("{SIMPLE} first edit"), format!("{SIMPLE} second edit"));
    say(&h, &first).await;
    say(&h, &second).await;

    // Both edits run on the complex target: no turn fails.
    assert_that!(said(&h.log)).is_equal_to(vec!["Hello".to_owned(), first, second]);
    let mut failed = false;
    while let Ok(e) = rx.try_recv() {
        failed |= matches!(e, AgentEvent::Error { .. } | AgentEvent::Availability { unusable: Some(_) });
    }
    assert_that!(failed).is_false();
    // Each is recorded as a fallback of the complex target.
    let records = records(&h, 3).await;
    let fallbacks: Vec<_> = routes(&records)
        .into_iter()
        .filter(|(_, role, reason)| {
            role.as_deref() == Some("complex") && reason.as_deref() == Some("fallback:simple_unavailable")
        })
        .collect();
    assert_that!(fallbacks).has_length(2);
}

#[tokio::test(flavor = "multi_thread")]
async fn simple_target_that_never_starts_is_tried_once_then_skipped_with_one_notice() {
    let hanging = json!({ "hang_initialize": true, "turns": [ { "chunks": ["Simple reply."] } ] });
    let script = json!({ "turns": [ { "chunks": ["Complex reply."] } ] });
    let h = start_routed_ready_within(script, &["t-1"], other(hanging), Duration::from_secs(2)).await;
    say(&h, "Hello").await;
    let edits: Vec<String> = (1..=3).map(|n| format!("{SIMPLE} edit {n}")).collect();
    for edit in &edits {
        say(&h, edit).await;
    }

    // One launch of the simple target only: later simple turns go straight to complex.
    assert_that!(logged(&h.log_bis, "initialize")).has_length(1);
    let mut all = vec!["Hello".to_owned()];
    all.extend(edits);
    assert_that!(said(&h.log)).is_equal_to(all);
    let records = records(&h, 4).await;
    let fallbacks = routes(&records)
        .into_iter()
        .filter(|(_, _, reason)| reason.as_deref() == Some("fallback:simple_unavailable"))
        .count();
    assert_that!(fallbacks).is_equal_to(3);
    // The user is told once, in the turn that found it unusable.
    let notice: String =
        oku_slides_i18n::Localizer::new(Some("fr")).tr("agent-simple-target-unusable").chars().take(30).collect();
    let cards = h
        .tab("t-1")
        .hub
        .surfaces()
        .iter()
        .filter(|s| serde_json::to_string(s).unwrap_or_default().contains(notice.as_str()))
        .count();
    assert_that!(cards).is_equal_to(1);
}

#[tokio::test(flavor = "multi_thread")]
async fn simple_target_given_up_by_one_tab_is_not_waited_for_by_a_turn_already_routed() {
    let hanging = json!({ "hang_initialize": true, "turns": [ { "chunks": ["Simple reply."] } ] });
    let script = json!({ "turns": [ { "chunks": ["Complex reply."] } ] });
    let h = start_routed_ready_within(script, &["t-1", "t-2"], other(hanging), Duration::from_secs(2)).await;
    for tab in ["t-1", "t-2"] {
        h.tab(tab).agent.prompt("Hello".to_owned(), AgentUi::default());
        wait_turn_ended(h.tab(tab)).await;
    }
    // Both simple turns are routed while the simple target hangs: the second waits on its link.
    for tab in ["t-1", "t-2"] {
        h.tab(tab).agent.prompt(format!("{SIMPLE} edit in {tab}"), AgentUi::default());
    }
    for tab in ["t-1", "t-2"] {
        wait_turn_ended(h.tab(tab)).await;
    }

    assert_that!(logged(&h.log_bis, "initialize")).has_length(1);
    assert_that!(said(&h.log)).has_length(4);
}

#[tokio::test(flavor = "multi_thread")]
async fn same_preset_complex_target_without_a_model_restores_the_sessions_own() {
    let models = json!([{ "id": "big", "name": "Big" }, { "id": "small", "name": "Small" }]);
    let script = json!({ "models": models, "turns": [ { "chunks": ["Done."] } ] });
    let routed = Routed {
        complex_model: None,
        simple: Simple::SamePreset(Some("small".to_owned())),
        router: Router::with_backend(Markers),
    };
    let h = start_routed(script, routed).await;
    say(&h, "Hello").await;
    say(&h, &format!("{SIMPLE} make the title bigger")).await;
    say(&h, "Rewrite the whole story").await;

    let asked: Vec<String> = logged(&h.log, "session/set_config_option")
        .iter()
        .map(|p| p["value"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_that!(asked).is_equal_to(vec!["small".to_owned(), "big".to_owned()]);
}

#[tokio::test(flavor = "multi_thread")]
async fn same_preset_complex_target_restores_the_model_of_a_session_resumed_without_options() {
    let models = json!([{ "id": "big", "name": "Big" }, { "id": "small", "name": "Small" }]);
    let script = json!({
        "resume": true,
        "no_options_on_reopen": true,
        "models": models,
        "turns": [ { "chunks": ["Done."] } ],
        "by_prompt": { "crash": { "crash": true } }
    });
    let routed = Routed {
        complex_model: None,
        simple: Simple::SamePreset(Some("small".to_owned())),
        router: Router::with_backend(Markers),
    };
    let h = start_routed(script, routed).await;
    say(&h, "Hello").await;
    // Relaunched, the agent resumes the session without telling its model.
    let mut rx = h.tab("t-1").agent.subscribe();
    h.tab("t-1").agent.prompt("crash".to_owned(), AgentUi::default());
    common::wait_error(&mut rx).await;
    say(&h, &format!("{SIMPLE} make the title bigger")).await;
    say(&h, "Rewrite the whole story").await;

    assert_that!(sessions_in(&h.log, "session/resume")).has_length(1);
    let asked: Vec<String> = logged(&h.log, "session/set_config_option")
        .iter()
        .map(|p| p["value"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_that!(asked).is_equal_to(vec!["small".to_owned(), "big".to_owned()]);
}

#[tokio::test(flavor = "multi_thread")]
async fn complex_session_survives_a_restart_after_the_simple_target_took_over() {
    let complex = json!({ "resume": true, "turns": [ { "chunks": ["Complex reply."] } ] });
    let simple = json!({ "resume": true, "turns": [ { "chunks": ["Simple reply."] } ] });
    let h = start_routed(complex.clone(), other(simple.clone())).await;
    say(&h, "Hello").await;
    say(&h, &format!("{SIMPLE} make the title bigger")).await;
    let h = h.restart(complex, Some(other(simple))).await;
    say(&h, "Rewrite the whole story").await;

    assert_that!(said(&h.log)).is_equal_to(vec!["Hello".to_owned(), "Rewrite the whole story".to_owned()]);
    // The complex agent resumes its own session: no second one, no lost memory.
    assert_that!(sessions_in(&h.log, "session/new")).has_length(1);
    assert_that!(sessions_in(&h.log, "session/resume")).is_equal_to(vec!["sess-1".to_owned()]);
}

#[tokio::test(flavor = "multi_thread")]
async fn replaced_prompt_drops_the_late_route() {
    let h = start_routed(replying("Complex reply."), other(replying("Simple reply."))).await;
    say(&h, "Hello").await;
    let mut rx = h.tab("t-1").agent.subscribe();
    let agent = &h.tab("t-1").agent;
    agent.prompt(format!("{SLOW_SIMPLE} make the title bigger"), AgentUi::default());
    agent.prompt("Rewrite the whole story".to_owned(), AgentUi::default());
    let ended = common::until(&mut rx, |e| matches!(e, AgentEvent::TurnEnded { .. })).await;
    assert_that!(matches!(ended, AgentEvent::TurnEnded { ref stop, .. } if stop == "cancelled")).is_true();
    common::until(&mut rx, |e| matches!(e, AgentEvent::TurnEnded { .. })).await;

    assert_that!(said(&h.log)).is_equal_to(vec!["Hello".to_owned(), "Rewrite the whole story".to_owned()]);
    assert_that!(logged(&h.log_bis, "session/prompt")).is_empty();
}
