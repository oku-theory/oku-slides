//! The MCP server: the tab kind's tool list and calls, logged (name and duration).

use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use rust_mcp_sdk::McpServer;
use rust_mcp_sdk::mcp_server::ServerHandler;
use rust_mcp_sdk::schema::{
    CallToolRequestParams, CallToolResult, ListToolsResult, PaginatedRequestParams, RpcError,
    schema_utils::CallToolError,
};
use serde_json::Value;

use crate::tool_error::UnknownToolSnafu;
use crate::tools::{Tools, kinds_of};
use crate::undo_tools::Direction;

#[async_trait]
impl ServerHandler for Tools {
    async fn handle_list_tools_request(
        &self,
        _params: Option<PaginatedRequestParams>,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<ListToolsResult, RpcError> {
        Ok(ListToolsResult { tools: self.listed(), meta: None, next_cursor: None })
    }

    async fn handle_call_tool_request(
        &self,
        params: CallToolRequestParams,
        _runtime: Arc<dyn McpServer>,
    ) -> std::result::Result<CallToolResult, CallToolError> {
        let started = Instant::now();
        let name = params.name.clone();
        let args = Value::Object(params.arguments.unwrap_or_default());
        let result = self.call(&name, args).await;
        tracing::debug!(tool = %name, ms = started.elapsed().as_millis(), error = result.is_error == Some(true), "outil de l'agent");
        Ok(result)
    }
}

impl Tools {
    /// A tool call; an error goes back to the agent as `isError`.
    ///
    /// A tool the tab's kind does not list is `UnknownTool`, as the agent never saw it.
    /// The call's turn is read here, before any work: the thread surfaces it creates are
    /// filed in it, even if another turn opened since (see `SurfaceHub::turn`).
    #[expect(clippy::too_many_lines, reason = "dispatch table: one arm per tool")]
    pub(crate) async fn call(&self, name: &str, args: Value) -> CallToolResult {
        if !kinds_of(name).is_some_and(|k| k.has(self.kind)) {
            return self.fail_with(&UnknownToolSnafu { name }.build());
        }
        let turn = self.hub.turn();
        match name {
            "deck_outline" => self.deck_outline().await,
            "theme_tokens" => self.theme_tokens(args).await,
            "widgets" => self.widgets().await,
            "illustrations" => self.illustrations(),
            "photo_search" => self.photo_search(args).await,
            "photo_use" => self.photo_use(args).await,
            "slide" => self.slide(args).await,
            "render_slide" => self.render_slide(args).await,
            "slide_doctor" => self.slide_doctor(turn, args).await,
            "packs" => self.packs(args).await,
            "layouts" => self.layouts().await,
            "knowledge_list" => self.knowledge_list(args).await,
            "knowledge_read" => self.knowledge_read(args).await,
            "knowledge_search" => self.knowledge_search(args).await,
            "knowledge_write" => self.knowledge_write(args).await,
            "knowledge_edit" => self.knowledge_edit(args).await,
            "knowledge_move" => self.knowledge_move(args).await,
            "knowledge_delete" => self.knowledge_delete(args).await,
            "knowledge_import" => self.knowledge_import(args).await,
            "open_knowledge" => self.open_knowledge(turn).await,
            "settings" => self.settings().await,
            "apply" => self.apply(args).await,
            "chart_kind" => self.chart_kind(args).await,
            "data_list" => self.data_list().await,
            "data_read" => self.data_read(args).await,
            "tags_list" => self.tags_list().await,
            "query_preview" => self.query_preview(args).await,
            "show_as" => self.show_as(args).await,
            "open_pack" => self.open_pack(turn, args).await,
            "open_theme" => self.open_theme(turn, args).await,
            "add_pack" => self.add_pack(args).await,
            "remove_pack" => self.remove_pack(args).await,
            "set_theme_extends" => self.set_theme_extends(args).await,
            "widget_sources" => self.widget_sources(args).await,
            "widget_source" => self.widget_source(args).await,
            "set_widget" => self.set_widget(turn, args).await,
            "remove_widget" => self.remove_widget(turn, args).await,
            "duplicate_widget" => self.duplicate_widget(turn, args).await,
            "reorder_widgets" => self.reorder_widgets(turn, args).await,
            "preview_widget" => self.preview_widget(args).await,
            "set_widget_trial" => self.set_widget_trial(args).await,
            "import_report" => self.import_report().await,
            "import_diff" => self.import_diff(args).await,
            "import" => self.import(turn, args).await,
            "tabs" => self.tabs().await,
            "tab" => self.tab(turn, args).await,
            "window" => self.window(turn, args).await,
            "help" => self.help(turn, args).await,
            "new_conversation" => self.new_conversation(turn),
            "quit" => self.quit(turn).await,
            "focus" => self.focus(args),
            "undo" => self.undo_redo(Direction::Undo, args).await,
            "redo" => self.undo_redo(Direction::Redo, args).await,
            "undo_turn" => self.undo_turn(turn, args).await,
            "a2ui_examples" => self.a2ui_examples(args),
            "ask_choice" => self.ask_choice(turn, args).await,
            "ask_confirm" => self.ask_confirm(args).await,
            "ask_rewrite" => self.ask_rewrite(args).await,
            "show_params" => self.show_params(turn, args).await,
            "show_variants" => self.show_variants(args).await,
            "show_themes" => self.show_themes(turn, args).await,
            "show_packs" => self.show_packs(turn).await,
            "report" => self.report(turn, args).await,
            "render" => self.render(turn, args),
            "diagnose" => self.diagnose().await,
            "usage" => self.usage(args).await,
            "show_usage" => self.show_usage(turn, args).await,
            "save" => self.save(args).await,
            "open" => self.open(args).await,
            "new" => self.new_deck().await,
            "save_pack" => self.save_pack().await,
            "select_item" => self.select_item(args).await,
            "set_preview_theme" => self.set_preview_theme(args).await,
            "rename_theme" => self.rename_theme(args).await,
            "set_guide" => self.set_guide(turn, args).await,
            "save_theme" => self.save_theme().await,
            "delete_pack" => self.delete_pack(args).await,
            "edit_theme" => self.edit_theme(args).await,
            "set_setting" => self.set_setting(args).await,
            "update" => self.update(turn, args).await,
            "pack_update" => self.pack_update(args).await,
            "show_dictation" => self.show_dictation(turn).await,
            "set_dictation" => self.set_dictation(args).await,
            "set_speech" => self.set_speech(args).await,
            "download_dictation_model" => self.download_dictation_model(args).await,
            "cancel_dictation_download" => self.cancel_dictation_download().await,
            "move" => self.move_file(args).await,
            "merge" => self.merge(args).await,
            "history" => self.history(args).await,
            "present" => self.present(args).await,
            "set_interface" => self.set_interface(args).await,
            "save_copy" => self.save_copy(args).await,
            _ => self.fail_with(&UnknownToolSnafu { name }.build()),
        }
    }
}
