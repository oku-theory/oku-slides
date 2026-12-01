use serde_json::json;
use speculoos::prelude::*;
use tokio::sync::mpsc;

use super::*;

fn routed(tab: &str, lines: &[(&'static str, &str)]) -> Vec<TabEvent> {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let sink = route(tab.to_owned(), tx);
    for (channel, line) in lines {
        sink(channel, (*line).to_owned());
    }
    std::iter::from_fn(|| rx.try_recv().ok()).collect()
}

/// A turn surface as `turn_surface` sends it: its whole data model last.
fn turn_surface(n: u32, model: &Value) -> Value {
    let id = format!("turn-{n}");
    json!({"id": id, "turn": n, "messages": [
        {"version": "v0.9", "createSurface": {"surfaceId": id}},
        {"version": "v0.9", "updateDataModel": {"surfaceId": id, "value": model}},
    ]})
}

/// A turn surface's patch, one write per key, as `turn_patches` sends it.
fn turn_patch(n: u32, keys: &[(&str, Value)]) -> TabEvent {
    let id = format!("turn-{n}");
    let messages: Vec<Value> = keys
        .iter()
        .map(|(path, value)| json!({"version": "v0.9", "updateDataModel": {"surfaceId": id, "path": path, "value": value}}))
        .collect();
    TabEvent::Mcp(json!({"kind": "surface_patch", "id": id, "messages": messages}))
}

#[test]
fn events_other_tab_is_dropped() {
    let status = r#"{"kind":"status","state":"idle"}"#;
    let got = routed(
        "t1",
        &[
            ("agent", &format!(r#"{{"tab":"t2","event":{status}}}"#)),
            ("agent", &format!(r#"{{"tab":"t1","event":{status}}}"#)),
        ],
    );
    assert_that!(got).is_equal_to(vec![TabEvent::Agent(json!({"kind":"status","state":"idle"}))]);
}

#[test]
fn events_malformed_json_is_dropped_and_logged() {
    let got = routed(
        "t1",
        &[
            ("agent", "not json"),
            ("agent", r#"{"tab":"t1"}"#),
            ("speech", r#"{"tab":"t1","event":{"kind":"x"}}"#),
            ("mcp", r#"{"tab":"t1","event":{"kind":"changed"}}"#),
        ],
    );
    assert_that!(got).is_equal_to(vec![TabEvent::Mcp(json!({"kind":"changed"}))]);
}

#[test]
fn events_turn_surface_opening_is_read_as_opened() {
    let opened = turn_surface(3, &json!({"running": true, "stop": "", "outcome": ""}));
    let event = TabEvent::Mcp(json!({"kind": "surface", "surface": opened}));
    assert_that!(event.signals()).is_equal_to(vec![Signal::Opened(3)]);
}

#[test]
fn events_turn_patch_ending_is_read_with_its_stop() {
    let ended = turn_patch(3, &[("/running", json!(false)), ("/outcome", json!("")), ("/stop", json!("max_tokens"))]);
    assert_that!(ended.signals()).is_equal_to(vec![Signal::Ended { turn: 3, stop: "max_tokens".into() }]);
    let progress = turn_patch(3, &[("/narration", json!("Je lis"))]);
    assert_that!(progress.signals()).is_equal_to(vec![Signal::Opened(3)]);
}

#[test]
fn events_failed_turn_is_read_with_its_message() {
    let failed =
        turn_patch(4, &[("/running", json!(false)), ("/outcome", json!("refused")), ("/stop", json!("error"))]);
    assert_that!(failed.signals()).is_equal_to(vec![Signal::Failed { turn: 4, message: "refused".into() }]);
    let aloud = turn_surface(4, &json!({"running": false, "stop": "error", "outcome": "refused"}));
    let event = TabEvent::Mcp(json!({"kind": "surface", "surface": aloud}));
    assert_that!(event.signals()).is_equal_to(vec![Signal::Failed { turn: 4, message: "refused".into() }]);
}

#[test]
fn events_surface_list_gives_turn_ends_and_the_surfaces() {
    let ask = json!({"id": "ask-1"});
    let done = turn_surface(2, &json!({"running": false, "stop": "end_turn", "outcome": ""}));
    let list = TabEvent::Mcp(json!({"kind": "surfaces", "list": [done.clone(), ask.clone()]}));
    assert_that!(list.signals()).is_equal_to(vec![
        Signal::Ended { turn: 2, stop: "end_turn".into() },
        Signal::Surfaces(vec![done, ask.clone()]),
    ]);
    let one = TabEvent::Mcp(json!({"kind": "surface", "surface": ask}));
    assert_that!(one.signals()).is_equal_to(vec![Signal::Surfaces(vec![json!({"id": "ask-1"})])]);
}

#[test]
fn events_other_events_give_no_signal() {
    assert_that!(TabEvent::Mcp(json!({"kind": "changed"})).signals()).is_empty();
    assert_that!(TabEvent::Agent(json!({"kind": "status", "state": "idle"})).signals()).is_empty();
}

#[test]
fn events_transcript_keeps_channel_and_event() {
    let line = TabEvent::Mcp(json!({"kind":"changed"})).transcript_line();
    assert_that!(line).is_equal_to(json!({"channel":"mcp","event":{"kind":"changed"}}));
}
