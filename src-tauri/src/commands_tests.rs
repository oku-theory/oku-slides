use oku_slides_session::WorkspaceRequest;
use rstest::rstest;
use speculoos::prelude::*;

use super::*;

fn req(v: serde_json::Value) -> WorkspaceRequest {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("requête invalide : {e}"))
}

#[test]
fn classify_view_and_messages_never_touch_windows() {
    assert_that!(classify(&req(serde_json::json!({"cmd": "view"})))).is_equal_to((false, false));
    assert_that!(classify(&req(serde_json::json!({"cmd": "messages"})))).is_equal_to((false, false));
}

#[test]
fn classify_same_deck_returns_its_own_reply() {
    let same = req(serde_json::json!({"cmd": "same_deck", "path": "/d/x.oku-slides.pdf"}));
    assert_that!(classify(&same)).is_equal_to((false, false));
}

#[test]
fn classify_paste_element_changes_the_deck() {
    let paste = req(serde_json::json!({"cmd": "paste_element", "from": "t-1", "to": "t-2", "label": "x", "ops": []}));
    assert_that!((classify(&paste), broadcast(&paste), paste.changed_deck())).is_equal_to((
        (false, false),
        None,
        Some("t-2"),
    ));
}

#[test]
fn classify_structural_requests_resync_without_forcing_focus() {
    for v in [
        serde_json::json!({"cmd": "new_tab", "window": "w-1"}),
        serde_json::json!({"cmd": "activate", "tab": "t-1"}),
        serde_json::json!({"cmd": "close", "tab": "t-1"}),
        serde_json::json!({"cmd": "reorder", "tab": "t-1", "index": 0}),
        serde_json::json!({"cmd": "close_window", "window": "w-1"}),
        // Le choix d'import oublié : chaque fenêtre reçoit la vue sans lui.
        serde_json::json!({"cmd": "import_picked", "id": 1}),
        // Dismissed picks: every window gets the view without them.
        serde_json::json!({"cmd": "dismiss_import_picks", "window": "w-1", "through": 3}),
    ] {
        assert_that!(classify(&req(v))).is_equal_to((true, false));
    }
}

#[test]
fn classify_requests_that_move_a_tab_also_force_focus() {
    for v in [
        serde_json::json!({"cmd": "open_tab", "window": "w-1", "path": "/a"}),
        serde_json::json!({"cmd": "new_window"}),
        serde_json::json!({"cmd": "move_tab", "tab": "t-1"}),
    ] {
        assert_that!(classify(&req(v))).is_equal_to((true, true));
    }
}

#[test]
fn is_newer_only_when_strictly_greater_than_the_last_applied() {
    assert_that!(is_newer(2, 1)).is_true();
    assert_that!(is_newer(1, 1)).is_false();
    assert_that!(is_newer(0, 1)).is_false();
    // Un focus arrivé après, mais dont la tâche termine avant, reste refusé
    // une fois qu'un focus plus récent a déjà été appliqué.
    assert_that!(is_newer(5, 10)).is_false();
}

#[test]
fn broadcast_set_scheme_reaches_every_window() {
    assert_that!(broadcast(&req(serde_json::json!({"cmd": "set_scheme", "scheme": "dark"}))))
        .is_equal_to(Some("scheme"));
}

#[test]
fn broadcast_set_clip_reaches_every_window_as_clip() {
    let clip =
        serde_json::json!({"tab": "t-1", "text": "Un", "element": {"id": "e", "kind": "base/text"}, "origin": "w-1"});
    assert_that!(broadcast(&req(serde_json::json!({"cmd": "set_clip", "clip": clip})))).is_equal_to(Some("clip"));
}

#[test]
fn classify_clip_returns_its_own_reply() {
    assert_that!(classify(&req(serde_json::json!({"cmd": "clip"})))).is_equal_to((false, false));
}

#[test]
fn broadcast_clip_read_stays_with_its_window() {
    assert_that!(broadcast(&req(serde_json::json!({"cmd": "clip"})))).is_none();
}

#[test]
fn classify_set_clip_returns_its_own_reply() {
    let clip =
        serde_json::json!({"tab": "t-1", "text": "Un", "element": {"id": "e", "kind": "base/text"}, "origin": "w-1"});
    assert_that!(classify(&req(serde_json::json!({"cmd": "set_clip", "clip": clip})))).is_equal_to((false, false));
}

#[test]
fn broadcast_set_locale_reaches_every_window_as_messages() {
    assert_that!(broadcast(&req(serde_json::json!({"cmd": "set_locale", "locale": "de"}))))
        .is_equal_to(Some("messages"));
}

#[test]
fn broadcast_only_requests_that_leave_windows_unsynced() {
    // `workspace` ne diffuse que dans la branche sans resynchronisation des fenêtres.
    for json in [
        serde_json::json!({"cmd": "set_locale", "locale": "de"}),
        serde_json::json!({"cmd": "set_scheme", "scheme": "dark"}),
        serde_json::json!({"cmd": "set_clip", "clip": {"tab": "t-1", "text": "Un", "element": {"id": "e", "kind": "base/text"}, "origin": "w-1"}}),
    ] {
        let r = req(json);
        assert_that!(classify(&r).0).is_false();
    }
}

#[test]
fn broadcast_messages_read_stays_with_its_window() {
    assert_that!(broadcast(&req(serde_json::json!({"cmd": "messages"})))).is_none();
}

#[test]
fn broadcast_scheme_read_stays_with_its_window() {
    assert_that!(broadcast(&req(serde_json::json!({"cmd": "scheme"})))).is_none();
}

/// `open_pack`, `open_theme`, `new_pack`, `new_theme`, `open_knowledge`, `open_data_canvas` and
/// `focus_tab` change the windows and focus like `open_tab`;
/// `pack_opener` answers like `messages`.
#[rstest]
#[case::open_pack(
    serde_json::json!({"cmd": "open_pack", "tab": "t-1", "pack": "6f9619ff-8b86-4011-b42d-00c04fc964ff"}),
    (true, true)
)]
#[case::open_theme(
    serde_json::json!({"cmd": "open_theme", "tab": "t-1", "theme": "6f9619ff-8b86-4011-b42d-00c04fc964ff"}),
    (true, true)
)]
#[case::new_pack(serde_json::json!({"cmd": "new_pack", "tab": "t-1", "kind": "layouts"}), (true, true))]
#[case::new_theme(serde_json::json!({"cmd": "new_theme", "tab": "t-1"}), (true, true))]
#[case::pack_opener(serde_json::json!({"cmd": "pack_opener", "tab": "t-2"}), (false, false))]
#[case::open_knowledge(serde_json::json!({"cmd": "open_knowledge", "tab": "t-1"}), (true, true))]
#[case::open_data_canvas(serde_json::json!({"cmd": "open_data_canvas", "tab": "t-1"}), (true, true))]
#[case::focus_tab(serde_json::json!({"cmd": "focus_tab", "tab": "t-1"}), (true, true))]
fn classify_pack_requests(#[case] v: serde_json::Value, #[case] expected: (bool, bool)) {
    let r = req(v);
    assert_that!((classify(&r), broadcast(&r))).is_equal_to((expected, None));
}

#[test]
fn validate_link_object_accepts() {
    let hello = serde_json::json!({"to": "main", "kind": "hello", "tab": "t-1"});
    assert_that!(validate_link(&hello)).is_ok();
}

#[test]
fn validate_link_array_refuses() {
    assert_that!(validate_link(&serde_json::json!([{"to": "main", "kind": "hello", "tab": "t-1"}]))).is_err();
}

#[test]
fn validate_link_oversized_refuses() {
    let text = "a".repeat(MAX_LINK_BYTES);
    let insert = serde_json::json!({"to": "main", "kind": "insert", "tab": "t-1", "id": "i-1", "text": text});
    assert_that!(validate_link(&insert)).is_err();
}

/// The longest draft, every byte escaped to six in JSON, still goes through: inserting it must work.
#[test]
fn validate_link_largest_insert_accepts() {
    let text = "\u{1}".repeat(oku_slides_agent::MAX_DRAFT_BYTES);
    let insert = serde_json::json!({"to": "main", "kind": "insert", "tab": "t-1", "id": "i-1", "text": text});
    assert_that!(validate_link(&insert)).is_ok();
}

/// `{"cmd": <cmd>, "pad": "x…"}`, whose JSON takes exactly `bytes` bytes.
fn padded(cmd: &str, bytes: usize) -> serde_json::Value {
    let len = serde_json::to_vec(&serde_json::json!({ "cmd": cmd, "pad": "" })).map_or(0, |v| v.len());
    serde_json::json!({ "cmd": cmd, "pad": "x".repeat(bytes - len) })
}

/// The French size refusal, as `AppState::refuse` gives it.
fn refuse_fr(e: &oku_slides_session::SessionError) -> String {
    use oku_slides_session::Localize;
    assert_that!(e.kind()).is_equal_to(oku_slides_session::SessionErrorKind::RequestTooLarge);
    e.localize(&oku_slides_session::Localizer::new(Some("fr")))
}

fn too_large_fr() -> String {
    oku_slides_session::Localizer::new(Some("fr")).tr_with("session-request-too-large", &[("mib", 8.into())])
}

#[test]
fn request_command_reads_a_request_at_the_apply_cap() {
    let read = read_capped::<Request>(padded("snapshot", oku_slides_session::MAX_APPLY_BYTES), |_| {
        panic!("a request at the cap is not refused")
    });
    assert_that!(matches!(read, Ok(Request::Snapshot))).is_true();
}

#[test]
fn request_command_refuses_a_request_past_the_apply_cap_localized() {
    let read = read_capped::<Request>(padded("snapshot", oku_slides_session::MAX_APPLY_BYTES + 1), refuse_fr);
    assert_that!(read.err()).is_equal_to(Some(too_large_fr()));
}

#[test]
fn workspace_command_reads_a_request_at_the_apply_cap() {
    let read = read_capped::<WorkspaceRequest>(padded("view", oku_slides_session::MAX_APPLY_BYTES), |_| {
        panic!("a request at the cap is not refused")
    });
    assert_that!(read.map(|r| classify(&r))).is_equal_to(Ok((false, false)));
}

#[test]
fn workspace_command_refuses_a_request_past_the_apply_cap_localized() {
    let read = read_capped::<WorkspaceRequest>(padded("view", oku_slides_session::MAX_APPLY_BYTES + 1), refuse_fr);
    assert_that!(read.err()).is_equal_to(Some(too_large_fr()));
}
