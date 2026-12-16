//! What the session offers the agent: slide images, undo turns, surfaces
//! (forms, variants), context and a tab's session (`Sessions`, `TabSession`,
//! `TabGate`, `TabOpen`). The MCP tools (`oku-slides-mcp`) and the ACP
//! client (`oku-slides-agent`) go through here.
//! Guides of the packs and themes a tab uses: `guides` (`AgentGuides`).
//! Pasted images and, in a deck tab, attached documents: `attachments` (`AttachmentRef`).
//! The focused tab, its window's tabs and windows, for the agent host: `workspace_port` (`AgentWorkspace`).
//! Updates and quitting, asked of the app: `app_port` (`AppPort`).
//! What the agent's tools changed in a turn (elements, knowledge files): `turn_touches`, resolved by `traces` (`Trace`).
//! Charts an agent's change left undrawn, told back to it: `undrawn`.

mod address;
pub mod app_port;
pub mod attachments;
pub mod bounds;
pub mod context;
pub mod conversation;
mod deck_text;
pub mod diff;
pub mod forms;
mod forms_confirm;
pub(crate) mod fulfilment_outline;
mod gone_text;
pub mod guides;
pub mod knowledge_index;
pub mod reason;
pub mod receipt;
pub mod render;
mod replaced_text;
pub(crate) mod sent_blocks;
pub mod spoken;
mod surface_ops;
mod tabs;
#[cfg(test)]
mod text_fixture;
mod traces;
pub mod turn_review;
pub(crate) mod turn_touches;
pub(crate) mod turn_undo;
pub mod turn_view;
mod undrawn;
mod usage_panel;
pub(crate) mod usage_table;
pub mod variants;
mod work_dir;
pub mod workspace_port;

pub use app_port::{AppPort, AppRefusal, UnavailableApp, UpdateAction, UpdateState};
pub use attachments::{AttachLimits, AttachmentRef, PASTE_TYPES, PasteReason, Upload, base64_len};
pub use bounds::{DETAIL_CHARS, LABEL_MAX, NOTE_CHARS, PROMPT_MAX, TEXT_MAX, WHY_MAX, check_options, clip};
pub use context::{AgentUi, TurnOrigin, UI_TEXT_MAX};
pub use conversation::{AsideSession, SavedConversation};
pub use forms::{
    Anchor, AskChoice, AskConfirm, AskRewrite, FieldKind, ParamField, PermissionChoice, PermissionKind, Place,
    ShowParams, ShowVariants, Surface, Variant,
};
pub use fulfilment_outline::FULFILMENT_OUTLINE_CHARS;
pub use guides::AgentGuides;
pub use oku_slides_a2ui::{PromptDocument, PromptImage, ServerMessage, StepStatus, TimelineStep, ToolCallDetail};
pub use reason::AgentFormReason;
pub use receipt::{NextStep, ReceiptSurfaces, Report};
pub use render::Render;
pub use spoken::{SPOKEN_MAX, SpokenFailure, SpokenKind, SpokenText};
pub(crate) use tabs::record_in;
pub use tabs::{Sessions, TabGate, TabOpen, TabSession};
pub use traces::{
    ElementTrace, KNOWLEDGE_TRACE_EVENT, KnowledgeChange, KnowledgeTrace, TRACE_EVENT, TRACES_SHOWN, Trace, TraceName,
};
pub use turn_review::{FulfilmentInput, ITEM_CHARS, Judgement, Missing};
pub use turn_view::{TurnState, TurnView};
pub use usage_panel::usage_panel;
pub use work_dir::{AGENT_CONFIG_NAMES, AgentWorkDir};
pub use workspace_port::{
    AgentWorkspace, CloseScope, CloseTabs, FocusSource, FocusedTab, HELP_HITS, HelpHit, HelpOpen, NoWorkspace,
    TabListing, TabRevision, WorkspaceRefusal,
};

/// Tours gardés au plus par fil (réducteur des tours, hub, reprise).
pub const KEPT_TURNS: usize = 50;

use snafu::OptionExt;

use crate::error::{AgentFormSnafu, NoSlideSnafu};
use crate::{Result, Session};

/// Pixels par point des images pour l'agent : 960 × 540 pour une slide.
const AGENT_PIXEL_PER_PT: f32 = 0.5;

impl Session {
    /// PNG image of slide `id`, so that the agent sees the rendering.
    ///
    /// # Errors
    ///
    /// Fails (`NoSlide`) for an unknown slide, or if rendering the page fails.
    pub fn png(&mut self, id: &str) -> Result<Vec<u8>> {
        let page = self.page_of(id).context(NoSlideSnafu { id })?;
        self.with_compiled(|c| c.png(page - 1, AGENT_PIXEL_PER_PT))
    }
}

/// Rejects a number of entries outside `min..=max` (`AgentForm`).
///
/// # Errors
///
/// Fails (`AgentForm`, `Count`) if `len` falls outside `min..=max`.
pub fn check_len(what: &str, len: usize, (min, max): (usize, usize)) -> Result<()> {
    snafu::ensure!(
        (min..=max).contains(&len),
        AgentFormSnafu { reason: AgentFormReason::Count { at: what.to_owned(), min, max, count: len } }
    );
    Ok(())
}
