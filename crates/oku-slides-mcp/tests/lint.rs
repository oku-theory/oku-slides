//! Slide lint over MCP: a write's reply lists the errors and warnings it brought, `deck_outline` of every slide's.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]
mod common;

use common::*;
use serde_json::json;
use speculoos::prelude::*;

fn placeholder_title() -> serde_json::Value {
    json!({ "ops": [{ "op": "set_param", "target": { "slide": "s-ch1" }, "param": "title", "value": "[Chapter name]" }] })
}

#[tokio::test(flavor = "multi_thread")]
async fn apply_placeholder_title_reply_warns_untrusted() {
    let h = start().await;
    let c = server(&h).await;
    let reply = json_of(&call(&c, "apply", placeholder_title()).await);
    assert_that!(reply["untrusted"]).is_equal_to(json!(true));
    // A placeholder left in is blocking: an error, not an advisory warning.
    assert_that!(reply.get("warnings").is_none()).is_true();
    let errors = reply["errors"].as_array().unwrap_or_else(|| panic!("no errors: {reply}"));
    let text: Vec<&str> = errors.iter().filter_map(|w| w.as_str()).collect();
    assert_that!(text.iter().any(|w| w.contains("s-ch1") && w.contains("[Chapter name]"))).is_true();
}

#[tokio::test(flavor = "multi_thread")]
async fn apply_elsewhere_does_not_repeat_an_old_warning() {
    let h = start().await;
    let c = server(&h).await;
    call(&c, "apply", placeholder_title()).await;
    let other =
        json!({ "ops": [{ "op": "set_param", "target": { "slide": "s-libre" }, "param": "title", "value": "Plain" }] });
    let reply = json_of(&call(&c, "apply", other).await);
    let repeated =
        reply["errors"].as_array().is_some_and(|w| w.iter().any(|w| w.to_string().contains("[Chapter name]")));
    assert_that!(repeated).is_false();
}

#[tokio::test(flavor = "multi_thread")]
async fn deck_outline_lists_a_slides_warnings() {
    let h = start().await;
    let c = server(&h).await;
    call(&c, "apply", placeholder_title()).await;
    let outline = json_of(&call(&c, "deck_outline", json!({})).await);
    assert_that!(outline["untrusted"]).is_equal_to(json!(true));
    let slides = outline["slides"].as_array().unwrap_or_else(|| panic!("no slides: {outline}"));
    let ch1 = slides.iter().find(|s| s["id"] == "s-ch1").unwrap_or_else(|| panic!("no s-ch1"));
    assert_that!(ch1["errors"].to_string()).contains("[Chapter name]");
}

#[tokio::test(flavor = "multi_thread")]
async fn apply_invisible_param_reply_says_unchanged() {
    let h = start().await;
    let c = server(&h).await;
    let ops =
        json!({ "ops": [{ "op": "set_param", "target": { "slide": "s-ch2" }, "param": "tone", "value": "default" }] });
    let reply = json_of(&call(&c, "apply", ops).await);
    assert_that!(reply["untrusted"]).is_equal_to(json!(true));
    let unchanged = reply["unchanged"].as_str().unwrap_or_else(|| panic!("no unchanged: {reply}"));
    assert_that!(unchanged).contains("s-ch2");
    assert_that!(reply.get("slides").is_none()).is_true();
}

#[tokio::test(flavor = "multi_thread")]
async fn undo_of_a_slide_move_reply_lists_the_numbers() {
    let h = start().await;
    let c = server(&h).await;
    let moved = json!({ "ops": [{ "op": "move_slide", "slide": "s-ch2", "index": 0 }] });
    let reply = json_of(&call(&c, "apply", moved).await);
    assert_that!(reply["slides"][0]).is_equal_to(json!("1 \"s-ch2\""));
    let reply = json_of(&call(&c, "undo", json!({ "steps": 1 })).await);
    let slides = reply["slides"].as_array().unwrap_or_else(|| panic!("no slides: {reply}"));
    assert_that!(slides[0]).is_equal_to(json!("1 \"s-title\""));
    assert_that!(reply.get("unchanged").is_none()).is_true();
}
