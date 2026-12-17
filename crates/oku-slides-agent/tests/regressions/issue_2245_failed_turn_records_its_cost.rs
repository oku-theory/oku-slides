//! t-2245: a failed turn was recorded only when the fulfilment judge ran; otherwise its cost rolled
//! into the next turn's record. Every failed turn is now recorded with its own cost and the tokens
//! of the replies it got before failing (a failed deck review keeps the first reply's).

use std::sync::PoisonError;
use std::time::{Duration, Instant};

use oku_slides_core::{UsageCost, UsageRecord};
use oku_slides_session::agent::AgentUi;
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{Deck, Harness, deck_with_an_issue, start, start_deck, theme_ref, wait_error, wait_turn_ended};

/// `t-1`'s records once it holds `n` (10 s at most).
async fn records(h: &Harness, n: usize) -> Vec<UsageRecord> {
    let begin = Instant::now();
    loop {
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
        assert_that!(begin.elapsed() < Duration::from_secs(10)).is_true();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn usd(amount: f64) -> UsageCost {
    UsageCost { amount, currency: "USD".into() }
}

#[tokio::test(flavor = "multi_thread")]
async fn issue_2245_failed_turn_records_its_cost() {
    let script = json!({ "turns": [
        { "error": "boom", "cost": { "amount": 0.5, "currency": "USD" } },
        { "usage": [3, 2, 1], "cost": { "amount": 0.75, "currency": "USD" } },
    ] });
    let h = start(script).await;
    let t = h.tab("t-1");
    let mut rx = t.agent.subscribe();
    t.agent.prompt("un".into(), AgentUi::default());
    wait_error(&mut rx).await;
    t.agent.prompt("deux".into(), AgentUi::default());
    wait_turn_ended(t).await;
    let r = records(&h, 2).await;
    assert_that!(r).has_length(2);
    assert_that!(r[0].tokens).is_none();
    assert_that!(r[0].cost.clone()).is_equal_to(Some(usd(0.5)));
    assert_that!(r[0].fulfilment.clone()).is_none();
    // The second turn holds only its own share of the session's cumulative cost.
    assert_that!(r[1].tokens.map(|t| t.total)).is_equal_to(Some(3));
    assert_that!(r[1].cost.clone()).is_equal_to(Some(usd(0.25)));
}

#[tokio::test(flavor = "multi_thread")]
async fn issue_2245_failed_deck_review_keeps_the_first_reply_usage() {
    let (_dir, path) = deck_with_an_issue();
    let set_theme = json!({ "tool": "apply", "args": { "ops": [{ "op": "set_theme", "theme": theme_ref("pro") }] } });
    let script = json!({
        "turns": [{ "mcp": [set_theme], "usage": [3, 2, 1], "cost": { "amount": 0.5, "currency": "USD" } }],
        "by_prefix": { "<oku-slides-deck-review>": { "error": "boom", "cost": { "amount": 0.75, "currency": "USD" } } },
    });
    let h = start_deck(script, Deck::File(path)).await;
    let t = h.tab("t-1");
    let mut rx = t.agent.subscribe();
    t.agent.prompt("change le thème".into(), AgentUi::default());
    wait_error(&mut rx).await;
    let r = records(&h, 1).await;
    assert_that!(r).has_length(1);
    // The review failed; the first reply's tokens are still the turn's.
    assert_that!(r[0].tokens.map(|t| t.total)).is_equal_to(Some(3));
    assert_that!(r[0].cost.clone()).is_equal_to(Some(usd(0.75)));
}
