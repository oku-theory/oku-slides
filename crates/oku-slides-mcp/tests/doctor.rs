//! `slide_doctor` over MCP: PNGs then the rubric reply, bounded per call and per turn (t-2186).
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]
mod common;

use common::*;
use serde_json::json;
use speculoos::prelude::*;

/// The reply is the last block: the images come first.
fn reply_of(r: &rust_mcp_sdk::schema::CallToolResult) -> serde_json::Value {
    let blocks = serde_json::to_value(&r.content).unwrap_or_else(|e| panic!("content: {e}"));
    let text = blocks.as_array().and_then(|b| b.last()).and_then(|b| b["text"].as_str()).unwrap_or_default().to_owned();
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("reply is not JSON: {e}: {text}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn doctor_returns_one_png_per_slide_then_the_rubric() {
    let h = start().await;
    h.hub.begin_turn();
    let c = server(&h).await;
    let r = call(&c, "slide_doctor", json!({ "slides": ["s-libre", "s-ch1"] })).await;
    assert_that!(r.is_error).is_not_equal_to(Some(true));
    let blocks = serde_json::to_value(&r.content).unwrap_or_else(|e| panic!("content: {e}"));
    let types: Vec<&str> =
        blocks.as_array().unwrap_or_else(|| panic!("no blocks")).iter().filter_map(|b| b["type"].as_str()).collect();
    assert_that!(types).is_equal_to(vec!["image", "image", "text"]);
    let reply = reply_of(&r);
    assert_that!(reply["untrusted"]).is_equal_to(json!(true));
    assert_that!(reply["rubric"].as_str().unwrap_or_default()).contains("hierarchy");
    assert_that!(reply["slides"].as_array().map(Vec::len)).is_equal_to(Some(2));
    assert_that!(reply["slides"][0]["id"].as_str()).is_equal_to(Some("s-libre"));
    assert_that!(reply["deck"].as_array().map_or(0, Vec::len)).is_greater_than(1);
}

#[tokio::test(flavor = "multi_thread")]
async fn doctor_lists_the_lint_of_its_slide() {
    let h = start().await;
    h.hub.begin_turn();
    let c = server(&h).await;
    let ops = json!({ "ops": [{ "op": "set_param", "target": { "slide": "s-ch1" }, "param": "title", "value": "[Chapter name]" }] });
    call(&c, "apply", ops).await;
    let reply = reply_of(&call(&c, "slide_doctor", json!({ "slides": ["s-ch1"] })).await);
    assert_that!(reply["slides"][0]["lint"].to_string()).contains("[Chapter name]");
}

#[tokio::test(flavor = "multi_thread")]
async fn doctor_refuses_none_and_too_many_slides_without_spending_a_call() {
    let h = start().await;
    h.hub.begin_turn();
    let c = server(&h).await;
    let none = call(&c, "slide_doctor", json!({ "slides": [] })).await;
    assert_that!(none.is_error).is_equal_to(Some(true));
    let many = call(&c, "slide_doctor", json!({ "slides": ["a", "b", "c", "d"] })).await;
    assert_that!(many.is_error).is_equal_to(Some(true));
    let unknown = call(&c, "slide_doctor", json!({ "slides": ["inconnue"] })).await;
    assert_that!(unknown.is_error).is_equal_to(Some(true));
    for _ in 0..2 {
        let ok = call(&c, "slide_doctor", json!({ "slides": ["s-libre"] })).await;
        assert_that!(ok.is_error).is_not_equal_to(Some(true));
    }
    let third = call(&c, "slide_doctor", json!({ "slides": ["s-libre"] })).await;
    assert_that!(third.is_error).is_equal_to(Some(true));
}

#[tokio::test(flavor = "multi_thread")]
async fn doctor_is_limited_to_two_calls_a_turn_with_a_localized_error() {
    let h = start().await;
    let turn = h.hub.begin_turn();
    let c = server(&h).await;
    for _ in 0..2 {
        let r = call(&c, "slide_doctor", json!({ "slides": ["s-libre"] })).await;
        assert_that!(r.is_error).is_not_equal_to(Some(true));
    }
    let third = call(&c, "slide_doctor", json!({ "slides": ["s-libre"] })).await;
    assert_that!(third.is_error).is_equal_to(Some(true));
    assert_that!(text_of(&third)).is_equal_to(h.localizer.tr("agent-error-doctor-limit"));
    assert_that!(h.localizer.tr("agent-error-doctor-limit"))
        .is_not_equal_to(oku_slides_i18n::Localizer::new(Some("en")).tr("agent-error-doctor-limit"));
    h.hub.end_turn(turn, "");
    let next = h.hub.begin_turn();
    assert_that!(next).is_not_equal_to(turn);
    let again = call(&c, "slide_doctor", json!({ "slides": ["s-libre"] })).await;
    assert_that!(again.is_error).is_not_equal_to(Some(true));
}

#[tokio::test(flavor = "multi_thread")]
async fn doctor_outside_a_turn_is_refused() {
    let h = start().await;
    let c = server(&h).await;
    let r = call(&c, "slide_doctor", json!({ "slides": ["s-libre"] })).await;
    assert_that!(r.is_error).is_equal_to(Some(true));
    assert_that!(text_of(&r)).is_equal_to(h.localizer.tr("agent-error-doctor-limit"));
}
