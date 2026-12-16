use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agent_client_protocol::schema::v1::{
    ContentBlock, ContentChunk, Cost, SessionId, SessionNotification, SessionUpdate, TextContent, ToolCall, UsageUpdate,
};
use oku_slides_session::agent::TabSession;
use oku_slides_session::{Fonts, Platform, Session, Settings};
use speculoos::prelude::*;

use super::FulfilmentUpdate;
use crate::link::{Route, TabRoute};
use crate::{Launch, Link};

/// One storage for every test link, never dropped: dropping its runtime in an async test panics.
static STORAGE: std::sync::LazyLock<oku_slides_platform::storage::Storage> =
    std::sync::LazyLock::new(|| oku_slides_platform::storage::Storage::local().unwrap());

/// A link that never launches in these tests, its process folder in `data`.
fn link(data: &std::path::Path) -> Link {
    let launch = Launch {
        command: "true".into(),
        args: Vec::new(),
        path: None,
        process_dir: data.join("fulfilment-agent"),
        ready_within: Duration::from_secs(5),
    };
    Link::new(launch, STORAGE.clone())
}

fn text(id: &SessionId, text: &str) -> SessionNotification {
    let chunk = ContentChunk::new(ContentBlock::Text(TextContent::new(text)));
    SessionNotification::new(id.clone(), SessionUpdate::AgentMessageChunk(chunk))
}

#[tokio::test]
async fn text_and_tool_call_reach_the_watcher() {
    let data = tempfile::Builder::new().prefix("oku-slides-fulfilment-route-").tempdir().unwrap();
    let link = link(data.path());
    let id = SessionId::new("sess-1");
    let mut rx = link.watch_fulfilment(1, id.clone());
    link.notify(1, text(&id, "{\"missing\""));
    link.notify(1, SessionNotification::new(id.clone(), SessionUpdate::ToolCall(ToolCall::new("t-1", "Read"))));
    let cost = UsageUpdate::new(0, 200_000).cost(Cost::new(0.25, "USD".to_owned()));
    link.notify(1, SessionNotification::new(id.clone(), SessionUpdate::UsageUpdate(cost)));
    assert_that!(rx.try_recv().ok()).is_equal_to(Some(FulfilmentUpdate::Text("{\"missing\"".into())));
    assert_that!(rx.try_recv().ok()).is_equal_to(Some(FulfilmentUpdate::ToolCall));
    assert_that!(rx.try_recv().is_err()).is_true();
    // A judge session never replays: its cost counts.
    assert_that!(link.usage().take_turn_cost(1, &id).map(|c| c.amount)).is_equal_to(Some(0.25));
}

#[tokio::test(flavor = "multi_thread")]
async fn tab_and_judge_routes_do_not_collide() {
    let data = tempfile::Builder::new().prefix("oku-slides-fulfilment-route-").tempdir().unwrap();
    let dir = data.path().to_owned();
    // Storage is blocking: off the runtime's thread.
    let (platform, session) = tokio::task::spawn_blocking(move || {
        let mut settings = Settings::defaults().unwrap();
        settings.paths.decks = Some(dir.join("decks"));
        settings.paths.data = Some(dir);
        let platform = Platform::with_settings(settings).unwrap();
        let session = Session::new(Fonts::default(), &platform).unwrap();
        (platform, session)
    })
    .await
    .unwrap();
    let tab = TabSession::new("t-1", Arc::new(Mutex::new(session)));
    let hub = oku_slides_mcp::SurfaceHub::new(tab, platform.live_localizer.clone(), Arc::new(oku_slides_mcp::NoVoice));
    let link = link(data.path());
    let (tab_id, judge_id) = (SessionId::new("sess-1"), SessionId::new("sess-2"));
    let (events, mut tab_events) = tokio::sync::broadcast::channel(8);
    let replaying = Arc::new(AtomicBool::new(false));
    link.route(1, tab_id.clone(), Route::Tab(TabRoute { events, hub: hub.clone(), replaying }));
    let mut judge = link.watch_fulfilment(1, judge_id.clone());
    let turn = hub.begin_turn();
    link.notify(1, text(&tab_id, "tab"));
    link.notify(1, text(&judge_id, "judge"));
    assert_that!(judge.try_recv().ok()).is_equal_to(Some(FulfilmentUpdate::Text("judge".into())));
    assert_that!(judge.try_recv().is_err()).is_true();
    let tab_event = tab_events.try_recv().ok();
    assert_that!(tab_event).is_equal_to(Some(crate::AgentEvent::Chunk { turn, text: "tab".into() }));
    assert_that!(tab_events.try_recv().is_err()).is_true();
    link.forget(1, judge_id.clone());
    assert_that!(link.routed(1, &judge_id)).is_false();
    assert_that!(link.routed(1, &tab_id)).is_true();
    link.forget(1, tab_id.clone());
    assert_that!(link.routed(1, &tab_id)).is_false();
    tokio::task::spawn_blocking(move || drop((hub, platform))).await.unwrap();
}
