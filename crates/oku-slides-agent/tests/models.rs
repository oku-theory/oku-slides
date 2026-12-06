//! The complex target's model, asked of each session before a prompt.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

mod common;

use common::{Harness, Routed, Simple, logged, sessions_in, start_routed, wait_error, wait_turn_ended};
use oku_slides_router::{Backend, Router, RouterError};
use oku_slides_session::agent::AgentUi;
use serde_json::{Value, json};
use speculoos::prelude::*;

/// The router's model, faked: every turn is complex.
struct Complex;

impl Backend for Complex {
    fn logits(&mut self, _prompt: &str) -> Result<(f32, f32), RouterError> {
        Ok((-5.0, 5.0))
    }
}

/// A fake agent offering `fast` (in use) and `deep`, resuming its sessions; `crash` kills it.
fn script() -> Value {
    json!({
        "resume": true,
        "models": [{ "id": "fast", "name": "Fast" }, { "id": "deep", "name": "Deep" }],
        "turns": [{ "chunks": ["ok"] }],
        "by_prompt": { "crash": { "crash": true } }
    })
}

/// Tab `t-1` on the fake agent following `script`, its complex target asking `model`.
async fn start(script: Value, model: &str) -> Harness {
    let routed = Routed {
        complex_model: Some(model.to_owned()),
        simple: Simple::SamePreset(None),
        router: Router::with_backend(Complex),
    };
    start_routed(script, routed).await
}

async fn say(h: &Harness, text: &str) {
    h.tab("t-1").agent.prompt(text.to_owned(), AgentUi::default());
    wait_turn_ended(h.tab("t-1")).await;
}

/// Kills the agent in the middle of a turn: relaunched, it resumes the session on `fast`.
async fn crash(h: &Harness) {
    let mut rx = h.tab("t-1").agent.subscribe();
    h.tab("t-1").agent.prompt("crash".to_owned(), AgentUi::default());
    wait_error(&mut rx).await;
}

/// The model values the fake agent was asked, in order.
fn asked(h: &Harness) -> Vec<String> {
    logged(&h.log, "session/set_config_option")
        .iter()
        .map(|p| p["value"].as_str().unwrap_or_else(|| panic!("value: {p}")).to_owned())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn ensure_model_not_offered_is_refused_and_the_turn_runs() {
    let h = start(script(), "huge").await;
    say(&h, "un").await;
    say(&h, "deux").await;
    assert_that!(asked(&h)).is_empty();
    assert_that!(logged(&h.log, "session/prompt")).has_length(2);
}

#[tokio::test(flavor = "multi_thread")]
async fn ensure_model_in_use_is_not_asked_again() {
    let h = start(script(), "deep").await;
    say(&h, "un").await;
    say(&h, "deux").await;
    assert_that!(asked(&h)).is_equal_to(vec!["deep".to_owned()]);
}

#[tokio::test(flavor = "multi_thread")]
async fn ensure_model_is_asked_again_of_a_session_resumed_after_a_restart() {
    let h = start(script(), "deep").await;
    say(&h, "un").await;
    crash(&h).await;
    say(&h, "trois").await;
    assert_that!(sessions_in(&h.log, "session/resume")).has_length(1);
    assert_that!(asked(&h)).is_equal_to(vec!["deep".to_owned(), "deep".to_owned()]);
}

#[tokio::test(flavor = "multi_thread")]
async fn ensure_model_is_asked_of_a_session_resumed_without_options() {
    let mut script = script();
    script["no_options_on_reopen"] = json!(true);
    let h = start(script, "deep").await;
    say(&h, "un").await;
    crash(&h).await;
    // The resume reply tells no options: the offer of the agent's earlier sessions stands in.
    say(&h, "trois").await;
    assert_that!(sessions_in(&h.log, "session/resume")).has_length(1);
    assert_that!(asked(&h)).is_equal_to(vec!["deep".to_owned(), "deep".to_owned()]);
}
