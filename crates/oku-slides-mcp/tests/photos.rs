//! The image bank tools: `illustrations`, and the confirmed, bounded `photo_search` and `photo_use`.
#![expect(clippy::panic, reason = "test failures panic")]
mod common;

use common::*;
use oku_slides_mcp::Licenses;
use oku_slides_session::agent::AttachmentRef;
use serde_json::json;
use speculoos::prelude::*;

#[tokio::test(flavor = "multi_thread")]
async fn illustrations_lists_the_bundled_set_without_asking() {
    let h = start().await;
    let c = server(&h).await;
    let r = call(&c, "illustrations", json!({})).await;
    let list = json_of(&r)["illustrations"].as_array().cloned().unwrap_or_default();
    assert_that!(list.len()).is_equal_to(oku_slides_core::illustrations::ILLUSTRATIONS.len());
    assert_that!(list[0]["name"].as_str()).is_equal_to(Some("growth"));
    assert_that!(h.hub.has_pending_ask()).is_false();
}

#[tokio::test(flavor = "multi_thread")]
async fn search_denied_sends_nothing() {
    let h = start().await;
    let r = guarded(&h, "photo_search", json!({ "query": "fox" }), false).await;
    assert_that!(r.is_error).is_equal_to(Some(true));
    assert_that!(lock(&h.photos.searches).is_empty()).is_true();
}

#[tokio::test(flavor = "multi_thread")]
async fn search_names_the_host_and_the_query_and_defaults_to_free_licenses() {
    let h = start().await;
    let (message, danger, r) = guarded_message(&h, "photo_search", json!({ "query": "red fox" }), true).await;
    assert_that!(message.contains("api.openverse.org")).is_true();
    assert_that!(message.contains("red fox")).is_true();
    assert_that!(danger).is_false();
    assert_that!(lock(&h.photos.searches).clone()).is_equal_to(vec![("red fox".to_owned(), Licenses::Free)]);
    let v = json_of(&r);
    assert_that!(v["untrusted"].as_bool()).is_equal_to(Some(true));
    assert_that!(v["photos"][0]["id"].as_str()).is_equal_to(Some(BY_PHOTO));
}

#[tokio::test(flavor = "multi_thread")]
async fn search_takes_attribution_when_asked() {
    let h = start().await;
    guarded(&h, "photo_search", json!({ "query": "fox", "licenses": "attribution" }), true).await;
    assert_that!(lock(&h.photos.searches).clone()).is_equal_to(vec![("fox".to_owned(), Licenses::Attribution)]);
}

#[tokio::test(flavor = "multi_thread")]
async fn use_denied_downloads_nothing() {
    let h = start().await;
    let r = guarded(&h, "photo_use", json!({ "id": BY_PHOTO }), false).await;
    assert_that!(r.is_error).is_equal_to(Some(true));
    assert_that!(lock(&h.photos.fetched).is_empty()).is_true();
}

#[tokio::test(flavor = "multi_thread")]
async fn use_attaches_the_photo_and_gives_its_credit() {
    let h = start().await;
    let r = guarded(&h, "photo_use", json!({ "id": BY_PHOTO }), true).await;
    assert_that!(r.is_error).is_not_equal_to(Some(true));
    let v = json_of(&r);
    let id = v["image"]["id"].as_str().unwrap_or_default().to_owned();
    assert_that!(id.starts_with("sha256:")).is_true();
    assert_that!(v["photo"]["credit"].as_str()).is_equal_to(Some("Sunrise / Ana / CC BY 4.0"));
    assert_that!(v["photo"]["credit_required"].as_bool()).is_equal_to(Some(true));
    let kept = h.session.lock().unwrap_or_else(std::sync::PoisonError::into_inner).attached(&id);
    assert_that!(matches!(kept, Some((AttachmentRef::Image { .. }, _)))).is_true();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_search_without_a_query_is_refused_without_asking() {
    let h = start().await;
    let c = server(&h).await;
    let r = call(&c, "photo_search", json!({})).await;
    assert_that!(r.is_error).is_equal_to(Some(true));
    assert_that!(h.hub.has_pending_ask()).is_false();
}
