use speculoos::prelude::*;

use std::net::IpAddr;

use super::{reachable_from_network, results_landed, stays_inside, token_url};
use crate::guard::Token;

#[test]
fn stays_inside_accepts_plain_relative_paths() {
    for rel in ["index.html", "assets/app.js", "assets/fonts/a.woff2", "dir/"] {
        assert_that!(stays_inside(rel)).named(rel).is_true();
    }
}

#[test]
fn stays_inside_refuses_paths_that_climb_or_jump() {
    for rel in ["..", "../secret.txt", "a/../../secret.txt", "./index.html", "/etc/passwd"] {
        assert_that!(stays_inside(rel)).named(rel).is_false();
    }
}

#[cfg(windows)]
#[test]
fn stays_inside_refuses_windows_climbs_and_prefixes() {
    for rel in [r"..\secret.txt", r"a\..\..\secret.txt", "C:/Windows/win.ini", r"C:\Windows", r"\\server\share\x"] {
        assert_that!(stays_inside(rel)).named(rel).is_false();
    }
}

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap_or_else(|e| panic!("{text} : {e}"))
}

#[test]
fn loopback_addresses_are_not_reachable_from_the_network() {
    for addr in ["127.0.0.1", "127.0.0.2", "::1", "::ffff:127.0.0.1"] {
        assert_that!(reachable_from_network(ip(addr))).named(addr).is_false();
    }
}

#[test]
fn wildcard_and_network_addresses_are_reachable_from_the_network() {
    for addr in ["0.0.0.0", "::", "192.168.1.10", "10.0.0.2", "fe80::1", "::ffff:192.168.1.10"] {
        assert_that!(reachable_from_network(ip(addr))).named(addr).is_true();
    }
}

#[rstest::rstest]
#[case::network_address("192.168.1.20", "http://192.168.1.20:4870/?token=")]
#[case::wildcard_v4("0.0.0.0", "http://localhost:4870/?token=")]
#[case::wildcard_v6("::", "http://localhost:4870/?token=")]
#[case::ipv6_address("fe80::1", "http://[fe80::1]:4870/?token=")]
fn token_url_names_a_host_the_guard_accepts(#[case] host: &str, #[case] prefix: &str) {
    let token = Token::generate(4870).unwrap_or_else(|e| panic!("jeton : {e}"));
    assert_that!(token_url(host, 4870, &token)).is_equal_to(format!("{prefix}{}", token.secret()));
}

/// A server's shared state on a fresh workspace under `data`, and the runtime its agent stack uses.
fn shared_on(data: &std::path::Path) -> (super::Shared, tokio::runtime::Runtime) {
    use std::sync::Arc;
    let mut settings = oku_slides_session::Settings::defaults().unwrap_or_else(|e| panic!("settings: {e}"));
    settings.paths.data = Some(data.to_owned());
    settings.paths.decks = Some(data.join("decks"));
    settings.i18n.locale = Some("fr".into());
    let platform = super::Platform::with_settings(settings).unwrap_or_else(|e| panic!("platform: {e}"));
    let opts = crate::host::HostOptions { fonts: super::Fonts::default(), input: None, dir: None, speaker: false };
    let crate::host::Host { stack, workspace, stt, runtime } =
        crate::host::Host::start(&platform, opts).unwrap_or_else(|e| panic!("{e}"));
    let shared = super::Shared {
        workspace,
        stack,
        stt,
        clients: crate::sse::Clients::default(),
        platform,
        ui: std::path::PathBuf::new(),
        host: "127.0.0.1".to_owned(),
        token: None,
        one_at_a_time: Arc::new(tokio::sync::Mutex::new(())),
    };
    (shared, runtime)
}

/// Imports `fixtures/import/alto-wealth.pptx` in hi-fi over the blank tab: the imported deck's tab.
fn import_alto(s: &super::Shared) -> String {
    let pptx = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/import/alto-wealth.pptx");
    let req = serde_json::json!({ "cmd": "import_tab", "window": "w-1", "path": pptx, "mode": "hifi" });
    let (status, body) = s.api("/api/workspace", req.to_string().as_bytes(), None);
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::OK);
    super::Workspace::lock(&s.workspace).tab_ids().into_iter().next().unwrap_or_else(|| panic!("a tab"))
}

/// Opens the deck-only layouts pack of `deck` in its deck-pack tab: that tab.
fn open_deck_pack(s: &super::Shared, deck: &str) -> String {
    let pack = super::Workspace::with_session(&s.workspace, deck, |s| {
        s.deck().layouts.get(&oku_slides_core::Namespace::deck_layouts()).map(|p| p.id)
    })
    .0
    .ok()
    .flatten()
    .unwrap_or_else(|| panic!("the import's deck pack"));
    let req = serde_json::json!({ "cmd": "open_pack", "tab": deck, "pack": pack });
    let (status, body) = s.api("/api/workspace", req.to_string().as_bytes(), None);
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::OK);
    let tabs = super::Workspace::lock(&s.workspace).tab_ids();
    tabs.into_iter().find(|t| t != deck).unwrap_or_else(|| panic!("a deck-pack tab"))
}

#[test]
fn api_forward_runs_after_change_on_the_owner() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let deck = import_alto(&s);
    let tab = open_deck_pack(&s, &deck);
    let rename = serde_json::json!({ "op": "set_deck_param", "key": "title", "value": "Modèles" });
    let edit = serde_json::json!({ "tab": tab, "req": { "cmd": "apply", "label": "Nom", "ops": [rename] } });
    assert_that!(s.api("/api", edit.to_string().as_bytes(), None).0).is_equal_to(super::StatusCode::OK);
    // `api` itself, minus the agent: the request, then `drain_owners` handing each owner to `after_change`.
    let save = serde_json::from_value(serde_json::json!({ "cmd": "save_pack", "as_new": false })).unwrap();
    let (result, _) = super::Workspace::request(&s.workspace, &tab, save);
    assert_that!(result.is_ok()).is_true();
    let mut owners = Vec::new();
    super::drain_owners(&s.workspace, |owner| owners.push(owner.to_owned()));
    super::drain_owners(&s.workspace, |owner| owners.push(owner.to_owned()));
    assert_that!(owners).is_equal_to(vec![deck]);
    rt.block_on(s.stack.shutdown());
}

#[test]
fn close_of_an_owner_whose_links_are_all_tabs_is_409() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let deck = import_alto(&s);
    let tab = open_deck_pack(&s, &deck);
    let close = serde_json::json!({ "cmd": "close", "tab": deck });
    let (status, _) = s.api("/api/workspace", close.to_string().as_bytes(), None);
    assert_that!(status).is_equal_to(super::StatusCode::CONFLICT);
    assert_that!(super::Workspace::lock(&s.workspace).tab_ids()).is_equal_to(vec![deck, tab]);
    rt.block_on(s.stack.shutdown());
}

#[test]
fn serve_focus_is_page_reported() {
    use oku_slides_session::agent::{AgentWorkspace, FocusSource};
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let from = oku_slides_agent::ReportFrom::Holder { window: "w-1".into() };
    let report = |seq: u64, has_focus: bool| {
        let v =
            serde_json::json!({ "cmd": "context", "tab": "t-1", "page": "p-1", "seq": seq, "has_focus": has_focus });
        serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"))
    };
    assert_that!(s.workspace.focused_tab()).is_none();
    assert_that!(s.stack.handle_from(report(1, true), &from)).is_ok();
    let focused = || s.workspace.focused_tab().map(|f| (f.tab, f.source, f.focused));
    assert_that!(focused()).is_equal_to(Some(("t-1".to_owned(), FocusSource::PageReported, true)));
    // The page lost the focus: its tab stays the one the user left, unfocused.
    assert_that!(s.stack.handle_from(report(2, false), &from)).is_ok();
    assert_that!(focused()).is_equal_to(Some(("t-1".to_owned(), FocusSource::PageReported, false)));
    rt.block_on(s.stack.shutdown());
}

#[test]
fn serve_context_from_window_holding_tab_is_accepted_and_from_another_refused() {
    use oku_slides_session::agent::{AgentWorkspace, FocusSource};
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let new_window = serde_json::json!({ "cmd": "new_window" }).to_string();
    assert_that!(s.api("/api/workspace", new_window.as_bytes(), None).0).is_equal_to(super::StatusCode::OK);
    let report = |seq: u64| {
        serde_json::json!({ "cmd": "context", "tab": "t-1", "page": "p-1", "seq": seq, "has_focus": true }).to_string()
    };
    // `w-2` holds `t-2`, not `t-1`: refused, and the focus stays unknown.
    let (status, body) = s.api("/api/agent", report(1).as_bytes(), Some("w-2"));
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::BAD_REQUEST);
    assert_that!(s.workspace.focused_tab()).is_none();
    // Naming no window is refused the same way.
    assert_that!(s.api("/api/agent", report(2).as_bytes(), None).0).is_equal_to(super::StatusCode::BAD_REQUEST);
    let (status, body) = s.api("/api/agent", report(3).as_bytes(), Some("w-1"));
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::OK);
    let focused = s.workspace.focused_tab().map(|f| (f.tab, f.source));
    assert_that!(focused).is_equal_to(Some(("t-1".to_owned(), FocusSource::PageReported)));
    rt.block_on(s.stack.shutdown());
}

#[test]
fn serve_context_for_tab_no_window_holds_is_ignored_with_200() {
    use oku_slides_session::agent::AgentWorkspace;
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    // A report that flew while its tab closed: no window holds `t-9`.
    let report = serde_json::json!({ "cmd": "context", "tab": "t-9", "page": "p-1", "seq": 1, "has_focus": true });
    let (status, body) = s.api("/api/agent", report.to_string().as_bytes(), Some("w-1"));
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::OK);
    assert_that!(s.workspace.focused_tab()).is_none();
    rt.block_on(s.stack.shutdown());
}

#[rstest::rstest]
#[case::named(Some("w-1"), Some("w-1"))]
#[case::absent(None, None)]
#[case::too_long(Some("w-0123456789012345678901234567890123456789012345678901234567890123"), None)]
fn page_window_reads_a_short_label_only(#[case] header: Option<&str>, #[case] expected: Option<&str>) {
    let mut headers = axum::http::HeaderMap::new();
    if let Some(label) = header {
        headers.insert(super::WINDOW_HEADER, label.parse().unwrap_or_else(|e| panic!("{e}")));
    }
    assert_that!(super::page_window(&headers)).is_equal_to(expected.map(str::to_owned));
}

#[rstest::rstest]
#[case::no_window(r#"{"id":"0b0c4b52-2b7c-4a43-9df2-6c2b8f0e6b11"}"#, None)]
#[case::unknown_id(r#"{"id":"0b0c4b52-2b7c-4a43-9df2-6c2b8f0e6b11"}"#, Some("w-1"))]
#[case::not_an_id(r#"{"id":"t-1"}"#, Some("w-1"))]
fn serve_close_decision_nobody_stored_is_null(#[case] body: &str, #[case] window: Option<&str>) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(dir.path());
    let (status, reply) = s.api("/api/close-decision", body.as_bytes(), window);
    assert_that!(status).is_equal_to(super::StatusCode::OK);
    assert_that!(reply.as_str()).is_equal_to("null");
    rt.block_on(s.stack.shutdown());
}

#[test]
fn serve_close_decision_with_an_unknown_field_is_a_bad_request() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(dir.path());
    let body = r#"{"id":"x","discard":true}"#;
    assert_that!(s.api("/api/close-decision", body.as_bytes(), Some("w-1")).0)
        .is_equal_to(super::StatusCode::BAD_REQUEST);
    rt.block_on(s.stack.shutdown());
}

#[rstest::rstest]
#[case::new_window(serde_json::json!({ "cmd": "new_window" }))]
#[case::new_tab(serde_json::json!({ "cmd": "new_tab", "window": "w-1" }))]
#[case::close_last_tab(serde_json::json!({ "cmd": "close", "tab": "t-1", "discard": true }))]
fn serve_workspace_request_from_the_agent_window_outside_its_allowlist_is_refused(#[case] req: serde_json::Value) {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let before = super::Workspace::lock(&s.workspace).view().windows;
    let (status, body) = s.api("/api/workspace", req.to_string().as_bytes(), Some(super::AGENT_WINDOW_LABEL));
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::BAD_REQUEST);
    let fr = oku_slides_session::Localizer::new(Some("fr"));
    let expected = serde_json::json!({ "error": fr.tr("session-agent-window-forbidden") }).to_string();
    assert_that!(body).is_equal_to(expected);
    assert_that!(super::Workspace::lock(&s.workspace).view().windows).is_equal_to(before);
    rt.block_on(s.stack.shutdown());
}

#[test]
fn serve_workspace_view_from_the_agent_window_is_answered() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let view = serde_json::json!({ "cmd": "view" }).to_string();
    let (status, body) = s.api("/api/workspace", view.as_bytes(), Some(super::AGENT_WINDOW_LABEL));
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::OK);
    rt.block_on(s.stack.shutdown());
}

#[test]
fn serve_new_window_from_a_workspace_window_is_still_applied() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let new_window = serde_json::json!({ "cmd": "new_window" }).to_string();
    let (status, body) = s.api("/api/workspace", new_window.as_bytes(), Some("w-1"));
    assert_that!(status).named(&body).is_equal_to(super::StatusCode::OK);
    assert_that!(super::Workspace::lock(&s.workspace).view().windows.len()).is_equal_to(2);
    rt.block_on(s.stack.shutdown());
}

#[rstest::rstest]
#[case::save(serde_json::json!({ "cmd": "save" }))]
#[case::save_copy(serde_json::json!({ "cmd": "save_copy", "path": "copy.okuslides.pdf" }))]
#[case::apply(serde_json::json!({ "cmd": "apply", "label": "x", "ops": [] }))]
#[case::add_images(serde_json::json!({ "cmd": "add_images", "label": "x", "images": [], "ops": [] }))]
#[case::knowledge_tree(serde_json::json!({ "cmd": "knowledge_tree" }))]
#[case::knowledge_page(serde_json::json!({ "cmd": "knowledge_page", "id": "00000000000000000000000000000000" }))]
#[case::knowledge_asset(serde_json::json!({ "cmd": "knowledge_asset", "id": "00000000000000000000000000000000", "asset": "sha256:00" }))]
fn serve_tab_request_from_the_agent_window_outside_its_allowlist_is_refused(#[case] mut req: serde_json::Value) {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    // A path, if any, stays in the test's own folder: a regression writes nothing elsewhere.
    if let Some(path) = req.get("path").and_then(serde_json::Value::as_str) {
        req["path"] = serde_json::json!(data.path().join(path));
    }
    let body = serde_json::json!({ "tab": "t-1", "req": req }).to_string();
    let (status, reply) = s.api("/api", body.as_bytes(), Some(super::AGENT_WINDOW_LABEL));
    assert_that!(status).named(&reply).is_equal_to(super::StatusCode::BAD_REQUEST);
    let fr = oku_slides_session::Localizer::new(Some("fr"));
    assert_that!(reply)
        .is_equal_to(serde_json::json!({ "error": fr.tr("session-agent-window-forbidden") }).to_string());
    rt.block_on(s.stack.shutdown());
}

#[test]
fn serve_snapshot_from_the_agent_window_is_answered() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    let body = serde_json::json!({ "tab": "t-1", "req": { "cmd": "snapshot" } }).to_string();
    let (status, reply) = s.api("/api", body.as_bytes(), Some(super::AGENT_WINDOW_LABEL));
    assert_that!(status).named(&reply).is_equal_to(super::StatusCode::OK);
    rt.block_on(s.stack.shutdown());
}

#[test]
fn results_landed_tells_the_tab_page_its_deck_changed() {
    let clients = crate::sse::Clients::default();
    let reader = clients.subscribe().unwrap_or_else(|| panic!("a reader"));
    results_landed(clients.clone())("t-1");
    clients.close();
    // `close` drops the senders: the stream ends after what was sent before.
    let frames = crate::sse::sse_tests::read_to_end(reader);
    assert_that!(frames.as_str())
        .is_equal_to("event: mcp\ndata: {\"tab\":\"t-1\",\"event\":{\"kind\":\"changed\"}}\n\n");
}

#[test]
fn api_tab_change_pings_every_page_to_reread_the_view() {
    let data = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (s, rt) = shared_on(data.path());
    // Two pages: the deck's, and a data canvas page that holds no App of the deck tab.
    let readers = [s.clients.subscribe(), s.clients.subscribe()].map(|r| r.unwrap_or_else(|| panic!("a reader")));
    let add = serde_json::json!({ "tab": "t-1", "req": { "cmd": "data_action", "action": { "action": "add" } } });
    let (status, reply) = s.api("/api", add.to_string().as_bytes(), None);
    assert_that!(status).named(&reply).is_equal_to(super::StatusCode::OK);
    // A read changes no tab's info: no ping.
    let read = serde_json::json!({ "tab": "t-1", "req": { "cmd": "snapshot" } });
    assert_that!(s.api("/api", read.to_string().as_bytes(), None).0).is_equal_to(super::StatusCode::OK);
    s.clients.close();
    for reader in readers {
        let frames = crate::sse::sse_tests::read_to_end(reader);
        assert_that!(frames.as_str()).is_equal_to("event: workspace\ndata: {}\n\n");
    }
    rt.block_on(s.stack.shutdown());
}

#[test]
fn results_landed_reaches_every_page_not_only_the_tab_page() {
    let clients = crate::sse::Clients::default();
    let readers = [clients.subscribe(), clients.subscribe()].map(|r| r.unwrap_or_else(|| panic!("a reader")));
    results_landed(clients.clone())("t-1");
    clients.close();
    // A data canvas page in another window rereads its view on any tab's `changed`.
    for reader in readers {
        let frames = crate::sse::sse_tests::read_to_end(reader);
        assert_that!(frames.as_str())
            .is_equal_to("event: mcp\ndata: {\"tab\":\"t-1\",\"event\":{\"kind\":\"changed\"}}\n\n");
    }
}
