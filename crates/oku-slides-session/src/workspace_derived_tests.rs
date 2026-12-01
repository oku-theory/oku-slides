use std::sync::Mutex;

use serde_json::{Value, json};
use speculoos::prelude::*;

use super::super::workspace_fixtures::view;
use super::super::{Slot, Workspace, relock};
use crate::derived::derived_tests::{TOP, apply, landed, ventes, workspace_with_sink};
use crate::tab_document::DeckView::DataCanvas;
use crate::test_support::{fresh_dir, rename_title, resumed_on, workspace_on};
use crate::{DataRevision, Session};

/// Adds the manual data `m` (`ventes`) and the query data `q` (`top`) over it to `s`.
fn add_query(s: &mut Session) {
    apply(
        s,
        vec![
            json!({ "op": "add_data", "id": "m", "name": "ventes", "table": ventes(&[("x", 1.0), ("y", 2.0)]) }),
            json!({ "op": "add_data", "id": "q", "name": "top", "sql": TOP }),
        ],
    );
}

/// The first tab of `ws`, woken.
fn awake(ws: &Mutex<Workspace>) -> String {
    let tab = view(ws).windows[0].tabs[0].id.clone();
    Workspace::with_session(ws, &tab, |s| s.tab_info()).0.unwrap_or_else(|e| panic!("{}", e.one_line()));
    tab
}

/// `f` on `tab`'s session, straight through its slot: the workspace notes nothing, schedules nothing.
fn on_slot<R>(ws: &Mutex<Workspace>, tab: &str, f: impl FnOnce(&mut Session) -> R) -> R {
    let slot = Workspace::lock(ws).session(tab).unwrap_or_else(|e| panic!("{tab}: {}", e.one_line()));
    let mut guard = relock(&slot);
    let Slot::Ready(session) = &mut *guard else { panic!("{tab} not awake") };
    f(session)
}

/// The data revision the workspace holds for `tab`.
fn cached(ws: &Mutex<Workspace>, tab: &str) -> Option<DataRevision> {
    let v = view(ws);
    let t = v.windows.iter().flat_map(|w| &w.tabs).find(|t| t.id == tab);
    t.unwrap_or_else(|| panic!("{tab} not in the view")).info.data
}

#[test]
fn results_landing_changes_data_revision() {
    let data = fresh_dir("oku-slides-ws-data-revision-");
    let (ws, tab, rx) = workspace_with_sink(data.path());

    let pending = Workspace::with_session(&ws, &tab, |s| {
        add_query(s);
        s.tab_info().data
    });
    let pending = pending.0.unwrap_or_else(|e| panic!("{}", e.one_line()));
    landed(&rx, &tab);

    // Noted before the host's sink was told: the host reads it with the tab's views.
    let noted = cached(&ws, &tab);
    assert_that!(noted.map(|d| d.graph)).is_not_equal_to(pending.map(|d| d.graph));
    let (fresh, changed) = Workspace::with_session(&ws, &tab, |s| s.tab_info().data);
    assert_that!(fresh.unwrap_or_else(|e| panic!("{}", e.one_line()))).is_equal_to(noted);
    assert_that!(changed).is_false();
}

#[test]
fn refresh_info_unchanged_returns_false() {
    let data = fresh_dir("oku-slides-ws-data-revision-");
    let ws = workspace_on(data.path());
    let tab = awake(&ws);
    let before = cached(&ws, &tab);
    on_slot(&ws, &tab, |s| {
        add_query(s);
        s.settle_queries();
    });

    assert_that!(Workspace::refresh_info(&ws, &tab)).is_true();
    assert_that!(cached(&ws, &tab)).is_not_equal_to(before);
    assert_that!(Workspace::refresh_info(&ws, &tab)).is_false();
}

#[test]
fn refresh_info_busy_slot_returns_false() {
    let data = fresh_dir("oku-slides-ws-data-revision-");
    let ws = workspace_on(data.path());
    let tab = awake(&ws);
    let slot = Workspace::lock(&ws).session(&tab).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let mut guard = relock(&slot);
    let Slot::Ready(session) = &mut *guard else { panic!("{tab} not awake") };
    add_query(session);

    // Its own request refreshes it once done.
    assert_that!(Workspace::refresh_info(&ws, &tab)).is_false();
}

#[test]
fn refresh_info_view_slot_returns_false() {
    let data = fresh_dir("oku-slides-ws-data-revision-");
    let ws = workspace_on(data.path());
    let tab = awake(&ws);
    let (canvas, _) =
        Workspace::lock(&ws).open_view(&tab, DataCanvas, true).unwrap_or_else(|e| panic!("{}", e.one_line()));

    assert_that!(Workspace::refresh_info(&ws, &canvas)).is_false();
    assert_that!(cached(&ws, &canvas)).is_none();
}

#[test]
fn saved_layout_has_no_data_revision() {
    let data = fresh_dir("oku-slides-ws-data-revision-");
    let dir = data.path().join("resume");
    let ws = resumed_on(data.path(), &dir);
    let tab = awake(&ws);
    let renamed = Workspace::with_session(&ws, &tab, |s| s.apply("x", vec![rename_title("Avant")], None));
    renamed.0.unwrap_or_else(|e| panic!("{}", e.one_line())).unwrap_or_else(|e| panic!("{}", e.one_line()));

    let shown = serde_json::to_value(view(&ws)).unwrap_or_else(|e| panic!("{e}"));
    let saved: Value =
        serde_json::from_slice(&std::fs::read(dir.join("workspace.json")).unwrap_or_else(|e| panic!("{e}")))
            .unwrap_or_else(|e| panic!("{e}"));

    assert_that!(shown["windows"][0]["tabs"][0]["data"]["graph"].is_string()).is_true();
    let entry = saved["info"][tab.as_str()].as_object().unwrap_or_else(|| panic!("no saved info for {tab}"));
    assert_that!(entry.contains_key("title")).is_true();
    assert_that!(entry.contains_key("data")).is_false();
}
