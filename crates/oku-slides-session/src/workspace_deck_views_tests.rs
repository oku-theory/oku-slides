use std::path::Path;
use std::sync::Mutex;

use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::super::workspace_fixtures::{ids, view};
use super::super::{Slot, Workspace};
use crate::agent::TabOpen;
use crate::deck_usage::deck_usage_tests::record;
use crate::tab_document::DeckView::{DataCanvas, Knowledge};
use crate::test_support::{apply_ws, fresh_dir, rename_title, resumed_on, workspace_on};
use crate::{DocumentKind, SessionErrorKind, TabDocument, TabInfo};

/// The knowledge tab of `owner`, opened; its id.
fn opened(ws: &Mutex<Workspace>, owner: &str) -> String {
    Workspace::lock(ws).open_view(owner, Knowledge, true).unwrap_or_else(|e| panic!("open_view: {}", e.one_line())).0
}

/// The cached info of `tab`.
fn info(ws: &Mutex<Workspace>, tab: &str) -> TabInfo {
    let v = view(ws);
    let t = v.windows.iter().flat_map(|w| &w.tabs).find(|t| t.id == tab);
    t.unwrap_or_else(|| panic!("{tab} not in the view")).info.clone()
}

/// Whether `tab`'s slot is still a view (no session).
fn is_view(ws: &Mutex<Workspace>, tab: &str) -> bool {
    let slot = Workspace::lock(ws).session(tab).unwrap_or_else(|e| panic!("{tab}: {}", e.one_line()));
    matches!(*super::super::relock(&slot), Slot::View(_))
}

fn tab_ids(ws: &Mutex<Workspace>) -> Vec<String> {
    Workspace::lock(ws).tab_ids()
}

#[test]
fn open_knowledge_new_placed_after_deck_tab() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let (tab, new) = Workspace::lock(&ws).open_view("t-1", Knowledge, true).unwrap();
    let v = view(&ws);
    assert_that!(new).is_true();
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-1", tab.as_str(), "t-2"]);
    assert_that!(v.windows[0].active).is_equal_to(tab.clone());
    assert_that!(info(&ws, &tab).document).is_equal_to(TabDocument::Knowledge { deck_tab: "t-1".to_owned() });
    assert_that!(is_view(&ws, &tab)).is_true();
}

#[test]
fn open_knowledge_twice_focuses_same_tab() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let first = opened(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "activate", "tab": "t-1"})).unwrap();
    apply_ws(&ws, json!({"cmd": "open_knowledge", "tab": "t-1"})).unwrap();
    let (again, new) = Workspace::lock(&ws).open_view("t-1", Knowledge, true).unwrap();
    let v = view(&ws);
    assert_that!((again.as_str(), new)).is_equal_to((first.as_str(), false));
    assert_that!(v.windows[0].tabs).has_length(2);
    assert_that!(v.windows[0].active).is_equal_to(first);
}

#[test]
fn open_knowledge_from_help_tab_refused_wrong_document() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "open_help", "window": "w-1"})).unwrap();
    let help = view(&ws).windows[0].active.clone();
    let refused = Workspace::lock(&ws).open_view(&help, Knowledge, true).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
    assert_that!(tab_ids(&ws)).has_length(2);
}

#[test]
fn open_knowledge_from_knowledge_tab_refused_wrong_document() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    let refused = Workspace::lock(&ws).open_view(&tab, Knowledge, true).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
}

#[test]
fn open_knowledge_owner_closed_meanwhile_unknown_tab() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    apply_ws(&ws, json!({"cmd": "close", "tab": "t-1", "discard": false})).unwrap();
    let refused = apply_ws(&ws, json!({"cmd": "open_knowledge", "tab": "t-1"})).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::UnknownTab);
    assert_that!(tab_ids(&ws)).is_equal_to(vec!["t-2".to_owned()]);
}

#[test]
fn knowledge_tab_session_request_refused_wrong_document() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    let refused = Workspace::with_session(&ws, &tab, |s| s.tab_info()).0.map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
    assert_that!(is_view(&ws, &tab)).is_true();
}

#[test]
fn wrong_document_knowledge_localized_fr() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    let e = Workspace::with_session(&ws, &tab, |s| s.tab_info()).0.err().unwrap_or_else(|| panic!("served"));
    let (fr, en) = (Localizer::new(Some("fr")), Localizer::new(Some("en")));
    let args = [("kind", "knowledge".into())];
    let shown = e.localize(&fr);
    assert_that!(shown.as_str()).is_equal_to(fr.tr_with("session-wrong-document", &args).as_str());
    assert_that!(shown.as_str()).is_not_equal_to(en.tr_with("session-wrong-document", &args).as_str());
    assert_that!(shown.as_str())
        .is_not_equal_to(fr.tr_with("session-wrong-document", &[("kind", "deck".into())]).as_str());
}

#[test]
fn knowledge_tab_title_follows_owner_rename() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    assert_that!(info(&ws, &tab).title).is_equal_to(info(&ws, "t-1").title);
    let op = rename_title("Feuille de route");
    Workspace::with_session(&ws, "t-1", |s| s.apply("x", vec![op], None)).0.unwrap().unwrap();
    let owner = info(&ws, "t-1").title;
    assert_that!(owner.as_str()).contains("Feuille de route");
    assert_that!(info(&ws, &tab).title).is_equal_to(owner);
}

#[test]
fn close_owner_closes_knowledge() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    opened(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "close", "tab": "t-1", "discard": false})).unwrap();
    assert_that!(tab_ids(&ws)).is_equal_to(vec!["t-2".to_owned()]);
}

#[test]
fn close_owner_in_other_window_closes_knowledge() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let tab = opened(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "move_tab", "tab": tab})).unwrap();
    assert_that!(view(&ws).windows).has_length(2);
    apply_ws(&ws, json!({"cmd": "close", "tab": "t-1", "discard": false})).unwrap();
    let v = view(&ws);
    assert_that!(v.windows).has_length(1);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-2"]);
}

/// The last deck and its knowledge tab: both close, as a plain last tab does (the host quits).
#[test]
fn close_owner_with_knowledge_as_last_tabs_closes_both() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    opened(&ws, "t-1");
    let out = apply_ws(&ws, json!({"cmd": "close", "tab": "t-1", "discard": false})).unwrap();
    assert_that!(matches!(out, crate::WorkspaceOutcome::LastWindow(_))).is_false();
    assert_that!(tab_ids(&ws)).is_empty();
}

#[test]
fn close_knowledge_alone_keeps_owner_and_never_prompts() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let tab = opened(&ws, "t-1");
    // Its cached info claims unsaved work: a knowledge tab still closes without a question.
    Workspace::lock(&ws).tabs.get_mut(&tab).unwrap().info.dirty = true;
    apply_ws(&ws, json!({"cmd": "close", "tab": tab, "discard": false})).unwrap();
    let v = view(&ws);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-1", "t-2"]);
    assert_that!(v.windows[0].active.as_str()).is_equal_to("t-1");
}

#[test]
fn view_slot_settle_wake_set_aside_close_all_skipped() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let tab = opened(&ws, "t-1");
    Workspace::wake(&ws, std::slice::from_ref(&tab));
    assert_that!(is_view(&ws, &tab)).is_true();
    // A window closed with the deck and its knowledge tab: nothing asks, both go.
    apply_ws(&ws, json!({"cmd": "move_tab", "tab": "t-1"})).unwrap();
    apply_ws(&ws, json!({"cmd": "move_tab", "tab": tab, "window": "w-2"})).unwrap();
    apply_ws(&ws, json!({"cmd": "close_window", "window": "w-2", "discard": []})).unwrap();
    assert_that!(tab_ids(&ws)).is_equal_to(vec!["t-2".to_owned()]);
    // A set-aside and a settle leave a view slot as it is.
    let other = opened(&ws, "t-2");
    Workspace::settle(&ws);
    assert_that!(is_view(&ws, &other)).is_true();
    let slot = Workspace::lock(&ws).session(&other).unwrap();
    super::super::relock(&slot).stop_resume(&other);
    assert_that!(matches!(*super::super::relock(&slot), Slot::Closed(_))).is_true();
}

#[test]
fn knowledge_tab_never_dirty_and_skipped_by_compaction() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    assert_that!(info(&ws, &tab).dirty).is_false();
    assert_that!(Workspace::schedule_compactions(&ws, &tab)).is_empty();
    assert_that!(Workspace::usage_owner(&ws, &tab)).is_none();
    let refused = Workspace::record_usage(&ws, &tab, record(1)).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
}

/// A resumed workspace whose first tab `t-1` has a written state; the resume dir.
fn resumable(data: &Path) -> (Mutex<Workspace>, std::path::PathBuf) {
    let dir = data.join("resume");
    let ws = resumed_on(data, &dir);
    Workspace::with_session(&ws, "t-1", |s| s.tab_info()).0.unwrap();
    (ws, dir)
}

/// Settles `ws`, lets `forge` change its `workspace.json`, and resumes it.
fn restart(ws: Mutex<Workspace>, data: &Path, dir: &Path, forge: impl FnOnce(&mut Value)) -> Mutex<Workspace> {
    Workspace::settle(&ws);
    drop(ws);
    let file = dir.join("workspace.json");
    let mut layout: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    forge(&mut layout);
    std::fs::write(&file, serde_json::to_vec(&layout).unwrap()).unwrap();
    resumed_on(data, dir)
}

#[test]
fn knowledge_tab_round_trips_workspace_json() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let (ws, dir) = resumable(data.path());
    let tab = opened(&ws, "t-1");
    let ws = restart(ws, data.path(), &dir, |_| {});
    let v = view(&ws);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-1", tab.as_str()]);
    assert_that!(info(&ws, &tab).document).is_equal_to(TabDocument::Knowledge { deck_tab: "t-1".to_owned() });
    assert_that!(is_view(&ws, &tab)).is_true();
    assert_that!(dir.join("tabs").join(&tab).exists()).is_false();
}

/// A forged knowledge entry `id` on `owner`, cited at the end of the first window.
fn cite_knowledge(layout: &mut Value, id: &str, owner: &str) {
    layout["windows"][0]["tabs"].as_array_mut().unwrap().push(json!(id));
    layout["info"][id] = json!({
        "title": "forged", "dirty": true, "pristine": false,
        "document": {"kind": "knowledge", "deck_tab": owner},
    });
}

#[rstest]
#[case::restore_knowledge_with_deck_owner(false, &[("t-7", "t-1")], &["t-1", "t-7"])]
#[case::restore_knowledge_owner_not_deck_dropped(true, &[("t-7", "t-1")], &["t-1"])]
#[case::restore_knowledge_owner_failed_dropped_no_state_read(false, &[("t-7", "t-5")], &["t-1"])]
#[case::restore_second_knowledge_same_owner_dropped(false, &[("t-7", "t-1"), ("t-8", "t-1")], &["t-1", "t-7"])]
#[case::restore_knowledge_owner_is_knowledge_dropped(false, &[("t-7", "t-1"), ("t-8", "t-7")], &["t-1", "t-7"])]
fn restore_knowledge_owner_cases_kept_or_dropped(
    #[case] help_owner: bool,
    #[case] knowledge: &[(&str, &str)],
    #[case] expected: &[&str],
) {
    let data = fresh_dir("oku-slides-knowledge-restore-");
    let (ws, dir) = resumable(data.path());
    let ws = restart(ws, data.path(), &dir, |layout| {
        // The owner reads as a help tab: restored asleep, its state not read.
        if help_owner {
            layout["info"]["t-1"]["document"] = json!({"kind": "help", "locale": "fr"});
        }
        // `t-5` is cited with its info, but has no state: it is not restored.
        layout["windows"][0]["tabs"].as_array_mut().unwrap().push(json!("t-5"));
        layout["info"]["t-5"] = layout["info"]["t-1"].clone();
        for (id, owner) in knowledge {
            cite_knowledge(layout, id, owner);
        }
    });
    assert_that!(ids(&view(&ws).windows[0])).is_equal_to(expected.to_vec());
    if let Some(restored) = expected.get(1) {
        let restored_info = info(&ws, restored);
        assert_that!(restored_info.dirty).is_false();
        assert_that!(restored_info.title).is_equal_to(info(&ws, "t-1").title);
        assert_that!(is_view(&ws, restored)).is_true();
    }
}

#[test]
fn saved_knowledge_tab_has_no_legacy_keys() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let (ws, dir) = resumable(data.path());
    let tab = opened(&ws, "t-1");
    let saved: Value = serde_json::from_slice(&std::fs::read(dir.join("workspace.json")).unwrap()).unwrap();
    let entry = &saved["info"][tab.as_str()];
    assert_that!(entry["document"]).is_equal_to(json!({"kind": "knowledge", "deck_tab": "t-1"}));
    for key in ["path", "deck_uid", "help"] {
        assert_that!(entry.get(key).is_none_or(Value::is_null)).is_true();
    }
}

#[test]
fn agent_open_knowledge_existing_focuses_it() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "activate", "tab": "t-1"})).unwrap();
    let out = Workspace::agent_open_knowledge(&ws, "t-1");
    assert_that!(out).is_ok_containing(TabOpen::Focused { tab: tab.clone(), shown: true });
    assert_that!(view(&ws).windows[0].active).is_equal_to(tab);
}

#[test]
fn agent_open_knowledge_unshown_requester_unshown() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let out = Workspace::agent_open_knowledge(&ws, "t-1").unwrap();
    let TabOpen::Opened { tab, shown } = out else { panic!("not opened: {out:?}") };
    let v = view(&ws);
    assert_that!(shown).is_false();
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-1", tab.as_str(), "t-2"]);
    assert_that!(v.windows[0].active.as_str()).is_equal_to("t-2");
}

#[test]
fn agent_open_knowledge_from_help_tab_refused() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "open_help", "window": "w-1"})).unwrap();
    let help = view(&ws).windows[0].active.clone();
    let out = Workspace::agent_open_knowledge(&ws, &help);
    let kind = out.err().and_then(|r| r.session_error().map(crate::SessionError::kind));
    assert_that!(kind).is_equal_to(Some(SessionErrorKind::WrongDocument));
    assert_that!(tab_ids(&ws)).has_length(2);
}

#[test]
fn open_tab_replacing_pristine_owner_closes_its_knowledge() {
    let data = super::super::workspace_fixtures::Data::new();
    let file = super::super::workspace_fixtures::saved_pdf(&data, "replacing");
    let ws = workspace_on(&data.0);
    let knowledge = opened(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "activate", "tab": "t-1"})).unwrap();
    apply_ws(&ws, json!({"cmd": "open_tab", "window": "w-1", "path": file})).unwrap();
    let ids = tab_ids(&ws);
    assert_that!(ids.contains(&"t-1".to_owned())).is_false();
    assert_that!(ids.contains(&knowledge)).is_false();
    let w = Workspace::lock(&ws);
    let orphans = w.tabs.values().filter(|t| t.info.document.kind() == DocumentKind::Knowledge).count();
    assert_that!(orphans).is_equal_to(0);
}

#[test]
fn tab_list_knowledge_tab_kind_knowledge() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    let listed = Workspace::agent_tabs(&ws, "t-1").unwrap();
    let knowledge = listed.iter().find(|t| t.tab == tab).unwrap_or_else(|| panic!("{tab} not listed"));
    assert_that!(knowledge.kind).is_equal_to(DocumentKind::Knowledge);
    assert_that!(knowledge.title).is_equal_to(info(&ws, "t-1").title);
    assert_that!(knowledge.dirty).is_false();
}

#[test]
fn document_kind_of_knowledge_tab_refused_wrong_document() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    let tab = opened(&ws, "t-1");
    let refused = Workspace::document_kind(&ws, &tab).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
}

/// A restored knowledge entry whose id another tab already holds is dropped, never put over it.
#[test]
fn restore_knowledge_taken_id_dropped_keeps_tab() {
    let data = fresh_dir("oku-slides-knowledge-tab-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let mut restored: std::collections::HashSet<String> = ["t-1".to_owned(), "t-2".to_owned()].into();
    Workspace::lock(&ws).restore_views(vec![("t-2".to_owned(), Knowledge, "t-1".to_owned())], &mut restored);
    assert_that!(is_view(&ws, "t-2")).is_false();
    assert_that!(Workspace::lock(&ws).view_tab_of("t-1", Knowledge)).is_none();
}

/// The data canvas of `owner`, opened through the request; its id.
fn canvas(ws: &Mutex<Workspace>, owner: &str) -> String {
    apply_ws(ws, json!({"cmd": "open_data_canvas", "tab": owner})).unwrap_or_else(|e| panic!("{}", e.one_line()));
    Workspace::lock(ws).view_tab_of(owner, DataCanvas).unwrap_or_else(|| panic!("no data canvas of {owner}"))
}

/// Opens deck tab `owner`'s data canvas and moves it to a new window, as the tab bar does.
fn canvas_apart(ws: &Mutex<Workspace>, owner: &str) -> String {
    let tab = canvas(ws, owner);
    apply_ws(ws, json!({"cmd": "move_tab", "tab": tab})).unwrap_or_else(|e| panic!("{}", e.one_line()));
    tab
}

/// The label of the window holding `tab`.
fn window_of(ws: &Mutex<Workspace>, tab: &str) -> String {
    let v = view(ws);
    let w = v.windows.iter().find(|w| w.tabs.iter().any(|t| t.id == tab));
    w.unwrap_or_else(|| panic!("{tab} in no window")).label.clone()
}

#[test]
fn open_data_canvas_opens_after_its_owner_and_activates_it() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let tab = canvas(&ws, "t-1");
    let v = view(&ws);
    assert_that!(v.windows).has_length(1);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-1", tab.as_str(), "t-2"]);
    assert_that!(v.windows[0].active).is_equal_to(&tab);
    assert_that!(info(&ws, &tab).document).is_equal_to(TabDocument::DataCanvas { deck_tab: "t-1".to_owned() });
    assert_that!(info(&ws, &tab).title).is_equal_to(info(&ws, "t-1").title);
    assert_that!(is_view(&ws, &tab)).is_true();
}

#[test]
fn open_data_canvas_twice_focuses_existing() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas_apart(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "activate", "tab": "t-1"})).unwrap();
    assert_that!(canvas(&ws, "t-1")).is_equal_to(&tab);
    let v = view(&ws);
    assert_that!(v.windows).has_length(2);
    assert_that!(tab_ids(&ws)).has_length(2);
    assert_that!(v.focused).is_equal_to(window_of(&ws, &tab));
    // Moved into the owner's window, it is focused there: no window is added.
    apply_ws(&ws, json!({"cmd": "move_tab", "tab": tab, "window": "w-1"})).unwrap();
    apply_ws(&ws, json!({"cmd": "activate", "tab": "t-1"})).unwrap();
    assert_that!(canvas(&ws, "t-1")).is_equal_to(&tab);
    let v = view(&ws);
    assert_that!(v.windows).has_length(1);
    assert_that!(v.windows[0].active).is_equal_to(&tab);
}

#[rstest]
#[case::help(TabDocument::Help { locale: "fr".to_owned() })]
#[case::preview(TabDocument::DeckPack { deck_tab: "t-1".to_owned(), pack: uuid::Uuid::nil() })]
#[case::pack(TabDocument::Pack { pack: uuid::Uuid::nil() })]
#[case::theme(TabDocument::Theme { theme: uuid::Uuid::nil() })]
#[case::knowledge(TabDocument::Knowledge { deck_tab: "t-1".to_owned() })]
fn data_canvas_refused_on_non_deck_tabs(#[case] document: TabDocument) {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    Workspace::lock(&ws).tabs.get_mut("t-2").unwrap().info.document = document;
    let refused = apply_ws(&ws, json!({"cmd": "open_data_canvas", "tab": "t-2"})).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
    assert_that!(view(&ws).windows).has_length(1);
}

#[test]
fn data_canvas_refused_on_unknown_tab() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let refused = apply_ws(&ws, json!({"cmd": "open_data_canvas", "tab": "t-9"})).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::UnknownTab);
    assert_that!(view(&ws).windows).has_length(1);
}

#[test]
fn deck_has_both_knowledge_and_canvas() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let knowledge = opened(&ws, "t-1");
    let data_canvas = canvas(&ws, "t-1");
    assert_that!(knowledge).is_not_equal_to(&data_canvas);
    let mut gone: Vec<String> = Workspace::lock(&ws).remove_views_of("t-1").into_iter().map(|(id, _)| id).collect();
    gone.sort();
    let mut expected = vec![knowledge, data_canvas];
    expected.sort();
    assert_that!(gone).is_equal_to(expected);
    assert_that!(tab_ids(&ws)).is_equal_to(vec!["t-1".to_owned()]);
    assert_that!(view(&ws).windows).has_length(1);
}

#[test]
fn close_owner_alone_in_other_window_removes_canvas_and_window() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    canvas(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "close", "tab": "t-1", "discard": false})).unwrap();
    let v = view(&ws);
    assert_that!(v.windows).has_length(1);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-2"]);
}

#[test]
fn close_owner_with_canvas_beside_other_tabs_keeps_window() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let tab = canvas_apart(&ws, "t-1");
    let canvas_window = window_of(&ws, &tab);
    apply_ws(&ws, json!({"cmd": "move_tab", "tab": "t-3", "window": canvas_window})).unwrap();
    apply_ws(&ws, json!({"cmd": "close", "tab": "t-1", "discard": false})).unwrap();
    let v = view(&ws);
    assert_that!(v.windows).has_length(2);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-2"]);
    assert_that!(v.windows[1].label).is_equal_to(&canvas_window);
    assert_that!(ids(&v.windows[1])).is_equal_to(vec!["t-3"]);
}

#[test]
fn canvas_window_closed_alone_removes_only_canvas() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas_apart(&ws, "t-1");
    let canvas_window = window_of(&ws, &tab);
    apply_ws(&ws, json!({"cmd": "close_window", "window": canvas_window, "discard": []})).unwrap();
    let v = view(&ws);
    assert_that!(v.windows).has_length(1);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-1"]);
    assert_that!(Workspace::lock(&ws).view_tab_of("t-1", DataCanvas)).is_none();
}

#[test]
fn canvas_title_mirrors_owner_rename() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let knowledge = opened(&ws, "t-1");
    let tab = canvas(&ws, "t-1");
    let op = rename_title("Feuille de route");
    Workspace::with_session(&ws, "t-1", |s| s.apply("x", vec![op], None)).0.unwrap().unwrap();
    let owner = info(&ws, "t-1").title;
    assert_that!(owner.as_str()).contains("Feuille de route");
    assert_that!(info(&ws, &tab).title).is_equal_to(&owner);
    assert_that!(info(&ws, &knowledge).title).is_equal_to(&owner);
}

#[test]
fn canvas_refuses_session_requests() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas(&ws, "t-1");
    let e = Workspace::with_session(&ws, &tab, |s| s.tab_info()).0.err().unwrap_or_else(|| panic!("served"));
    assert_that!(e.kind()).is_equal_to(SessionErrorKind::WrongDocument);
    assert_that!(is_view(&ws, &tab)).is_true();
    // It names a data canvas, in the user's language, not a knowledge tab.
    let fr = Localizer::new(Some("fr"));
    let shown = e.localize(&fr);
    assert_that!(shown.as_str())
        .is_equal_to(fr.tr_with("session-wrong-document", &[("kind", "data_canvas".into())]).as_str());
    assert_that!(shown.as_str())
        .is_not_equal_to(fr.tr_with("session-wrong-document", &[("kind", "knowledge".into())]).as_str());
    let refused = Workspace::record_usage(&ws, &tab, record(1)).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
    assert_that!(Workspace::schedule_compactions(&ws, &tab)).is_empty();
}

#[test]
fn agent_session_refused_on_canvas_tab() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas_apart(&ws, "t-1");
    let refused = Workspace::document_kind(&ws, &tab).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::WrongDocument);
    // In its own window, the deck tab's agent does not list it; its window's listing does.
    let owner_window = Workspace::agent_tabs(&ws, "t-1").unwrap();
    assert_that!(owner_window.iter().any(|t| t.tab == tab)).is_false();
    let own_window = Workspace::agent_tabs(&ws, &tab).unwrap();
    let shown = own_window.iter().find(|t| t.tab == tab).unwrap_or_else(|| panic!("{tab} not listed"));
    assert_that!(shown.kind).is_equal_to(DocumentKind::DataCanvas);
}

#[test]
fn canvas_restored_after_owner_in_its_saved_window() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let (ws, dir) = resumable(data.path());
    let tab = canvas_apart(&ws, "t-1");
    let ws = restart(ws, data.path(), &dir, |_| {});
    let v = view(&ws);
    assert_that!(v.windows).has_length(2);
    assert_that!(ids(&v.windows[0])).is_equal_to(vec!["t-1"]);
    assert_that!(ids(&v.windows[1])).is_equal_to(vec![tab.as_str()]);
    assert_that!(info(&ws, &tab).document).is_equal_to(TabDocument::DataCanvas { deck_tab: "t-1".to_owned() });
    assert_that!(is_view(&ws, &tab)).is_true();
    assert_that!(dir.join("tabs").join(&tab).exists()).is_false();
}

#[test]
fn canvas_dropped_at_resume_without_owner_leaves_no_empty_window() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let (ws, dir) = resumable(data.path());
    let tab = canvas(&ws, "t-1");
    let ws = restart(ws, data.path(), &dir, |layout| {
        layout["info"][tab.as_str()]["document"] = json!({"kind": "data_canvas", "deck_tab": "t-9"});
    });
    let v = view(&ws);
    assert_that!(v.windows).has_length(1);
    assert_that!(tab_ids(&ws)).is_equal_to(vec!["t-1".to_owned()]);
}

#[test]
fn tab_document_data_canvas_serde_round_trip() {
    let document = TabDocument::DataCanvas { deck_tab: "t-1".to_owned() };
    let expected = json!({"kind": "data_canvas", "deck_tab": "t-1"});
    assert_that!(serde_json::to_value(&document).unwrap()).is_equal_to(&expected);
    assert_that!(serde_json::from_value::<TabDocument>(expected).unwrap()).is_equal_to(&document);
    assert_that!(document.kind()).is_equal_to(DocumentKind::DataCanvas);
    assert_that!(document.deck_tab()).is_equal_to(Some("t-1"));
}

#[test]
fn focus_tab_activates_and_focuses_owner_window() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap();
    let tab = canvas_apart(&ws, "t-1");
    assert_that!(view(&ws).focused).is_equal_to(window_of(&ws, &tab));
    apply_ws(&ws, json!({"cmd": "focus_tab", "tab": "t-1"})).unwrap();
    let v = view(&ws);
    assert_that!(v.focused.as_str()).is_equal_to("w-1");
    assert_that!(v.windows[0].active.as_str()).is_equal_to("t-1");
    assert_that!(v.windows).has_length(2);
}

#[rstest]
#[case::unknown(false)]
#[case::settled(true)]
fn focus_tab_refused_on_unknown_tab(#[case] settled: bool) {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = if settled {
        Workspace::settle(&ws);
        "t-1"
    } else {
        "t-9"
    };
    let refused = apply_ws(&ws, json!({"cmd": "focus_tab", "tab": tab})).map_err(|e| e.kind());
    assert_that!(refused).is_err_containing(SessionErrorKind::UnknownTab);
}

/// The canvas selection deck tab `owner`'s session holds.
fn canvas_selection(ws: &Mutex<Workspace>, owner: &str) -> Option<(String, u64, Vec<oku_slides_data::DataId>)> {
    let (got, _) = Workspace::with_session(ws, owner, |s| s.canvas_selection.clone());
    got.unwrap_or_else(|e| panic!("{owner}: {}", e.one_line()))
}

#[rstest]
#[case::tab(false)]
#[case::window(true)]
fn closing_canvas_alone_clears_owner_selection(#[case] by_window: bool) {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas_apart(&ws, "t-1");
    let select = crate::Request::CanvasSelect { canvas: tab.clone(), seq: 1, data: vec!["a".to_owned()] };
    let (sent, _) = Workspace::with_session(&ws, "t-1", |s| s.handle(select));
    sent.unwrap_or_else(|e| panic!("canvas_select: {e:?}")).unwrap_or_else(|e| panic!("canvas_select: {e:?}"));
    assert_that!(canvas_selection(&ws, "t-1")).is_some();
    let close = if by_window {
        json!({"cmd": "close_window", "window": window_of(&ws, &tab), "discard": []})
    } else {
        json!({"cmd": "close", "tab": tab, "discard": false})
    };
    apply_ws(&ws, close).unwrap_or_else(|e| panic!("close: {}", e.one_line()));
    assert_that!(canvas_selection(&ws, "t-1")).is_none();
}

#[test]
fn closing_other_canvas_keeps_owner_selection() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas(&ws, "t-1");
    // A selection a canvas no longer open sent: the open one's close leaves it.
    let select = crate::Request::CanvasSelect { canvas: "t-99".to_owned(), seq: 1, data: vec!["a".to_owned()] };
    let (sent, _) = Workspace::with_session(&ws, "t-1", |s| s.handle(select));
    sent.unwrap_or_else(|e| panic!("canvas_select: {e:?}")).unwrap_or_else(|e| panic!("canvas_select: {e:?}"));
    apply_ws(&ws, json!({"cmd": "close", "tab": tab, "discard": false})).unwrap();
    assert_that!(canvas_selection(&ws, "t-1")).is_some();
}

#[test]
fn views_of_sorts_tab_ids_by_number() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    Workspace::lock(&ws).layout.next_tab = 9;
    let knowledge = opened(&ws, "t-1");
    let data_canvas = canvas(&ws, "t-1");
    assert_that!((knowledge.as_str(), data_canvas.as_str())).is_equal_to(("t-9", "t-10"));
    assert_that!(Workspace::lock(&ws).views_of("t-1")).is_equal_to(vec!["t-9".to_owned(), "t-10".to_owned()]);
}

/// Deck tab `owner`'s canvas selection request from canvas `canvas`, through the workspace.
fn select_through(ws: &Mutex<Workspace>, owner: &str, canvas: &str, seq: u64) -> crate::Result<String> {
    let select = crate::Request::CanvasSelect { canvas: canvas.to_owned(), seq, data: vec!["a".to_owned()] };
    Workspace::request(ws, owner, select).0
}

#[test]
fn canvas_select_from_open_canvas_accepted() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas(&ws, "t-1");
    select_through(&ws, "t-1", &tab, 1).unwrap_or_else(|e| panic!("canvas_select: {}", e.one_line()));
    assert_that!(canvas_selection(&ws, "t-1").map(|(c, _, _)| c)).is_equal_to(Some(tab));
}

#[test]
fn late_canvas_select_after_canvas_closed_refused_and_not_resurrected() {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    let tab = canvas(&ws, "t-1");
    apply_ws(&ws, json!({"cmd": "close", "tab": tab, "discard": false})).unwrap_or_else(|e| panic!("{}", e.one_line()));

    let refused = select_through(&ws, "t-1", &tab, 2);

    let e = refused.err().unwrap_or_else(|| panic!("a closed canvas's selection taken"));
    assert_that!(e.kind()).is_equal_to(SessionErrorKind::UnknownTab);
    let (fr, en) = (Localizer::new(Some("fr")), Localizer::new(Some("en")));
    assert_that!(e.localize(&fr).as_str()).is_equal_to(fr.tr("session-unknown-tab").as_str());
    assert_that!(e.localize(&fr).as_str()).is_not_equal_to(en.tr("session-unknown-tab").as_str());
    assert_that!(canvas_selection(&ws, "t-1")).is_none();
}

#[rstest]
#[case::owner_itself("t-1")]
#[case::knowledge("t-2")]
#[case::other_deck_canvas("t-4")]
#[case::unknown("t-99")]
fn canvas_select_naming_no_canvas_of_owner_refused(#[case] canvas_id: &str) {
    let data = fresh_dir("oku-slides-data-canvas-");
    let ws = workspace_on(data.path());
    assert_that!(opened(&ws, "t-1").as_str()).is_equal_to("t-2");
    apply_ws(&ws, json!({"cmd": "new_tab", "window": "w-1"})).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(canvas(&ws, "t-3").as_str()).is_equal_to("t-4");

    let refused = select_through(&ws, "t-1", canvas_id, 1).map_err(|e| e.kind());

    assert_that!(refused).is_err_containing(SessionErrorKind::UnknownTab);
    assert_that!(canvas_selection(&ws, "t-1")).is_none();
}
