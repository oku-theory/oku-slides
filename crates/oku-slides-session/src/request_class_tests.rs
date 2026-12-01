use std::path::PathBuf;

use rstest::rstest;
use speculoos::prelude::*;
use uuid::Uuid;

use super::Request;
use crate::views::UiState;
use crate::{DataEdit, ExtendsEdit, TokenAction, View};

/// A version of the tests.
fn version() -> oku_slides_core::PackVersion {
    crate::test_support::builtin(crate::BASE_PACK).version.clone()
}

#[rstest]
#[case::apply(Request::Apply { label: "x".into(), ops: Vec::new(), merge: None }, true)]
#[case::edit_theme(Request::EditTheme { id: Uuid::nil(), name: None, ops: Vec::new() }, true)]
#[case::undo(Request::Undo, true)]
#[case::redo(Request::Redo, true)]
#[case::undo_turn(Request::UndoTurn { turn: 1 }, true)]
#[case::chart_kind(Request::ChartKind { label: "x".into(), slide: "s".into(), element: "e".into(), kind: oku_slides_chart::SeriesType::Bar }, true)]
#[case::show_as(Request::ShowAs { label: "x".into(), slide: "s".into(), element: "e".into(), view: View::Table }, true)]
#[case::data_edit(Request::DataEdit { slide: "s".into(), element: "e".into(), edit: DataEdit::Stack { stacked: true } }, true)]
#[case::data_edit_row_color(Request::DataEdit { slide: "s".into(), element: "e".into(), edit: DataEdit::RowColor { row: "r1".into(), color: None } }, true)]
#[case::element_param(Request::ElementParam { slide: "s".into(), element: "e".into(), key: "k".into(), value: serde_json::Value::Null }, true)]
#[case::element_list(Request::ElementList { slide: "s".into(), element: "e".into(), key: "k".into(), change: oku_slides_core::ListOp::Remove { item: "i".into() } }, true)]
#[case::element_bind(Request::ElementBind { slide: "s".into(), element: "e".into(), key: "k".into(), data: "d".into() }, true)]
#[case::host_token(Request::HostToken { path: vec!["color".into()], action: TokenAction::Reset, value: None }, true)]
#[case::save_pack(Request::SavePack { as_new: false }, true)]
#[case::save_pack_as_new(Request::SavePack { as_new: true }, false)]
#[case::save_theme(Request::SaveTheme { as_new: false }, true)]
#[case::save_theme_as_new(Request::SaveTheme { as_new: true }, false)]
#[case::set_edited_theme_extends(Request::SetEditedThemeExtends { extends: Vec::new() }, true)]
#[case::edit_theme_extends(Request::EditThemeExtends { edit: ExtendsEdit::Add { theme: crate::test_support::ns("pro") } }, true)]
#[case::rename_edited_theme(Request::RenameEditedTheme { name: "x".into() }, true)]
#[case::set_widget(Request::SetWidget { pack: None, name: "w".into(), source: String::new() }, true)]
#[case::remove_widget(Request::RemoveWidget { pack: None, name: "w".into() }, true)]
#[case::rename_widget(Request::RenameWidget { pack: None, from: "a".into(), to: "b".into() }, true)]
#[case::duplicate_widget(Request::DuplicateWidget { pack: None, from: "a".into(), to: None }, true)]
#[case::reorder_widgets(Request::ReorderWidgets { pack: None, order: Vec::new() }, true)]
#[case::set_example_value(Request::SetExampleValue { name: "w".into(), param: "p".into(), value: serde_json::Value::Null }, true)]
#[case::edit_example_list(Request::EditExampleList { name: "w".into(), param: "p".into(), change: oku_slides_core::ListOp::Remove { item: "i".into() } }, true)]
#[case::snapshot(Request::Snapshot, false)]
#[case::save(Request::Save { path: None, overwrite: false }, false)]
#[case::slide(Request::Slide { id: "s".into() }, false)]
#[case::search(Request::Search { query: "q".into() }, false)]
#[case::svg(Request::Svg { id: "s".into() }, false)]
#[case::schema(Request::Schema, false)]
#[case::widgets(Request::Widgets, false)]
#[case::host_settings(Request::HostSettings { widget: None }, false)]
#[case::host_theme(Request::HostTheme { filter: String::new() }, false)]
#[case::data_panel(Request::DataPanel { slide: "s".into(), element: "e".into() }, false)]
#[case::element_panel(Request::ElementPanel { slide: "s".into(), element: "e".into() }, false)]
#[case::layouts(Request::Layouts, false)]
#[case::packs(Request::Packs { kind: oku_slides_core::PackKind::Widgets }, false)]
#[case::delete_pack(Request::DeletePack { pack: Uuid::nil() }, false)]
#[case::ui(Request::Ui { ui: UiState::default(), order: None }, false)]
#[case::merge(Request::Merge { path: PathBuf::from("/x") }, false)]
#[case::history_open(Request::HistoryOpen, false)]
#[case::history_seek(Request::HistorySeek { index: 0 }, false)]
#[case::history_restore(Request::HistoryRestore, false)]
#[case::history_close(Request::HistoryClose, false)]
#[case::history_versions(Request::HistoryVersions, false)]
#[case::move_to(Request::Move { path: PathBuf::from("/x") }, false)]
#[case::save_copy(Request::SaveCopy { path: PathBuf::from("/x") }, false)]
#[case::widget_status(Request::WidgetStatus { pack: None }, false)]
#[case::widget_source(Request::WidgetSource { pack: None, name: "w".into() }, false)]
#[case::preview_widget(Request::PreviewWidget { pack: None, name: "w".into(), params: serde_json::Map::new(), span: crate::PreviewSpan::Full }, false)]
#[case::use_pack_version(Request::UsePackVersion { pack: Uuid::nil(), version: version(), deck_uid: "d".into() }, false)]
#[case::use_pack_copy(Request::UsePackCopy { from: Uuid::nil(), pack: Uuid::nil(), version: version(), deck_uid: "d".into() }, false)]
#[case::use_theme_version(Request::UseThemeVersion { theme: Uuid::nil(), version: version(), deck_uid: "d".into() }, false)]
fn writes_edited_draft_classifies_every_request(#[case] request: Request, #[case] writes: bool) {
    assert_that!(request.writes_edited_draft()).is_equal_to(writes);
}

#[rstest]
#[case::snapshot(Request::Snapshot, true)]
#[case::slide(Request::Slide { id: "s".into() }, true)]
#[case::search(Request::Search { query: "q".into() }, true)]
#[case::svg(Request::Svg { id: "s".into() }, true)]
#[case::schema(Request::Schema, true)]
#[case::widgets(Request::Widgets, true)]
#[case::host_theme(Request::HostTheme { filter: String::new() }, true)]
#[case::host_token(Request::HostToken { path: vec!["color".into()], action: TokenAction::Reset, value: None }, true)]
#[case::ui(Request::Ui { ui: UiState::default(), order: None }, true)]
#[case::apply(Request::Apply { label: "x".into(), ops: Vec::new(), merge: None }, true)]
#[case::undo(Request::Undo, true)]
#[case::redo(Request::Redo, true)]
#[case::undo_turn(Request::UndoTurn { turn: 1 }, true)]
#[case::rename_edited_theme(Request::RenameEditedTheme { name: "x".into() }, true)]
#[case::set_edited_theme_extends(Request::SetEditedThemeExtends { extends: Vec::new() }, true)]
#[case::edit_theme_extends(Request::EditThemeExtends { edit: ExtendsEdit::Add { theme: crate::test_support::ns("pro") } }, true)]
#[case::save_theme(Request::SaveTheme { as_new: false }, true)]
#[case::save_theme_as_new(Request::SaveTheme { as_new: true }, true)]
#[case::save(Request::Save { path: None, overwrite: false }, false)]
#[case::save_pack(Request::SavePack { as_new: false }, false)]
#[case::edit_theme(Request::EditTheme { id: Uuid::nil(), name: None, ops: Vec::new() }, false)]
#[case::element_panel(Request::ElementPanel { slide: "s".into(), element: "e".into() }, false)]
#[case::element_param(Request::ElementParam { slide: "s".into(), element: "e".into(), key: "k".into(), value: serde_json::Value::Null }, false)]
#[case::element_list(Request::ElementList { slide: "s".into(), element: "e".into(), key: "k".into(), change: oku_slides_core::ListOp::Remove { item: "i".into() } }, false)]
#[case::element_bind(Request::ElementBind { slide: "s".into(), element: "e".into(), key: "k".into(), data: "d".into() }, false)]
#[case::host_settings(Request::HostSettings { widget: None }, false)]
#[case::layouts(Request::Layouts, false)]
#[case::packs(Request::Packs { kind: oku_slides_core::PackKind::Widgets }, false)]
#[case::widget_status(Request::WidgetStatus { pack: None }, false)]
#[case::widget_source(Request::WidgetSource { pack: None, name: "w".into() }, false)]
#[case::preview_widget(Request::PreviewWidget { pack: None, name: "w".into(), params: serde_json::Map::new(), span: crate::PreviewSpan::Full }, false)]
#[case::history_versions(Request::HistoryVersions, false)]
#[case::history_open(Request::HistoryOpen, false)]
#[case::save_copy(Request::SaveCopy { path: PathBuf::from("/x") }, false)]
#[case::use_pack_copy(Request::UsePackCopy { from: Uuid::nil(), pack: Uuid::nil(), version: version(), deck_uid: "d".into() }, false)]
#[case::use_theme_version(Request::UseThemeVersion { theme: Uuid::nil(), version: version(), deck_uid: "d".into() }, false)]
#[case::accept_received(Request::AcceptReceived { versions: Vec::new() }, false)]
#[case::later_received(Request::LaterReceived { versions: Vec::new() }, true)]
fn theme_tab_allows_only_the_draft_requests(#[case] request: Request, #[case] allows: bool) {
    assert_that!(request.theme_tab_allows()).is_equal_to(allows);
}

#[rstest]
#[case::accept_received(Request::AcceptReceived { versions: Vec::new() }, true)]
#[case::later_received(Request::LaterReceived { versions: Vec::new() }, false)]
#[case::approve_guides(Request::ApproveGuides { versions: Vec::new() }, false)]
fn changes_deck_of_received_review_requests_refreshes_only_after_install(
    #[case] request: Request,
    #[case] changes: bool,
) {
    assert_that!(request.changes_deck()).is_equal_to(changes);
}

/// The three knowledge review requests, each once.
fn knowledge_requests() -> [Request; 3] {
    [
        Request::KnowledgeReview,
        Request::KnowledgeText { id: "0".repeat(32) },
        Request::ApproveKnowledge {
            files: vec![crate::KnowledgeApproval { id: "0".repeat(32), hash: "sha256:00".into() }],
        },
    ]
}

#[test]
fn knowledge_reading_requests_change_no_deck() {
    let requests = [
        Request::KnowledgeTree,
        Request::KnowledgePage { id: "0".repeat(32) },
        Request::KnowledgeAsset { id: "0".repeat(32), asset: "sha256:00".into() },
    ];
    for request in requests {
        assert_that!(request.changes_deck()).is_false();
        assert_that!(request.writes_edited_draft()).is_false();
        assert_that!(request.theme_tab_allows()).is_false();
        assert_that!(request.edits()).is_false();
        assert_that!(request.ends_widget_session()).is_false();
        assert_that!(request.reviews_deck_knowledge()).is_true();
    }
}

#[test]
fn knowledge_review_requests_change_no_deck_and_fit_no_theme_tab() {
    for request in knowledge_requests() {
        assert_that!(request.changes_deck()).is_false();
        assert_that!(request.writes_edited_draft()).is_false();
        assert_that!(request.theme_tab_allows()).is_false();
        assert_that!(request.edits()).is_false();
        assert_that!(request.ends_widget_session()).is_false();
        assert_that!(request.reviews_deck_knowledge()).is_true();
    }
}

#[rstest]
#[case::snapshot(Request::Snapshot)]
#[case::apply(Request::Apply { label: "x".into(), ops: Vec::new(), merge: None })]
#[case::approve_guides(Request::ApproveGuides { versions: Vec::new() })]
fn reviews_deck_knowledge_of_other_requests_is_false(#[case] request: Request) {
    assert_that!(request.reviews_deck_knowledge()).is_false();
}

#[test]
fn data_graph_is_a_read() {
    let request = Request::DataGraph;
    assert_that!(request.changes_deck()).is_false();
    assert_that!(request.writes_edited_draft()).is_false();
    assert_that!(request.theme_tab_allows()).is_false();
    assert_that!(request.edits()).is_false();
    let parsed: Request = serde_json::from_value(serde_json::json!({ "cmd": "data_graph" }))
        .unwrap_or_else(|e| panic!("data_graph: {e}"));
    assert_that!(matches!(parsed, Request::DataGraph)).is_true();
}

#[test]
fn canvas_select_is_neither_an_edit_nor_a_draft_write() {
    let parsed: Request =
        serde_json::from_value(serde_json::json!({ "cmd": "canvas_select", "canvas": "t-2", "seq": 3, "data": ["a"] }))
            .unwrap_or_else(|e| panic!("canvas_select: {e}"));
    assert_that!(parsed.changes_deck()).is_false();
    assert_that!(parsed.writes_edited_draft()).is_false();
    assert_that!(parsed.theme_tab_allows()).is_false();
    assert_that!(parsed.edits()).is_false();
    assert_that!(parsed.reviews_deck_knowledge()).is_false();
    let Request::CanvasSelect { canvas, seq, data } = parsed else { panic!("not a canvas_select") };
    assert_that!((canvas.as_str(), seq, data)).is_equal_to(("t-2", 3, vec!["a".to_owned()]));
}
