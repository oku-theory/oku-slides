//! One turn: its undo group, context, `session/prompt`, and what arrives
//! while it runs (a cancel, a new instruction).

use agent_client_protocol::schema::v1::{
    CancelNotification, ContentBlock, PromptRequest, PromptResponse, SessionId, StopReason, TextContent, Usage,
};
use agent_client_protocol::{Agent, ConnectionTo};
use oku_slides_session::DocumentKind;
use tokio::sync::mpsc;

use crate::events::as_text;
use crate::instructions::Instructions;
use crate::tab_agent::{Command, Ctx, Instruction};
use crate::{AgentEvent, AgentState};

/// What happened during the turn, applied by the tab's agent once it ends.
///
/// That is a new conversation (once, even if an instruction follows) and/or the
/// last instruction received (a later `Cancel` cancels it, but not the new
/// conversation). The `new_conversation` tool's, drained once the reply is out, joins it.
#[derive(Debug, Default)]
pub(crate) struct Pending {
    /// The conversation starts over after the turn: asked by the user or the agent's tool.
    pub new_conversation: bool,
    /// The last instruction received during the turn, played next.
    pub prompt: Option<Instruction>,
    /// The turn was stopped (a cancel, or a new instruction): its after-turn actions are dropped.
    pub cut: bool,
}

/// The instruction blocks that open a turn: the first turn's, then a fine-tuning turn's import text.
fn instruction_blocks(
    texts: Result<Option<Instructions>, tokio::task::JoinError>,
    kind: DocumentKind,
    first: bool,
    tune: bool,
) -> agent_client_protocol::Result<Vec<ContentBlock>> {
    let texts = texts.map_err(|e| {
        tracing::error!(error = %e, "agent instructions: blocking task lost");
        agent_client_protocol::util::internal_error("agent instructions: blocking task lost")
    })?;
    let mut blocks = Vec::with_capacity(9);
    if let Some(texts) = texts.as_ref().filter(|_| first) {
        blocks.extend(first_turn_blocks(texts, kind)?);
    }
    if let Some(texts) = texts.as_ref().filter(|_| tune) {
        blocks.push(ContentBlock::Text(TextContent::new(texts.import())));
    }
    Ok(blocks)
}

/// The blocks only a session's first turn carries: the core, the tab kind's paragraph, then the
/// widget text outside a theme tab and the kind's design text.
fn first_turn_blocks(texts: &Instructions, kind: DocumentKind) -> agent_client_protocol::Result<Vec<ContentBlock>> {
    let mut blocks = vec![ContentBlock::Text(TextContent::new(texts.core()))];
    blocks.push(ContentBlock::Text(TextContent::new(kind_paragraph(texts, kind)?)));
    // A theme tab writes no widget.
    if kind != DocumentKind::Theme {
        blocks.push(ContentBlock::Text(TextContent::new(texts.widgets())));
    }
    if let Some(design) = texts.design_for(kind) {
        blocks.push(ContentBlock::Text(TextContent::new(design)));
    }
    Ok(blocks)
}

/// Plays turn `turn` of `instruction`.
///
/// Returns what happened during the turn, handled next even when the turn failed (t-1823), and
/// the reply's token usage, `None` when the agent sent none.
///
/// The prompt: the instructions (the session's first turn: the core, the tab kind's
/// paragraph, then the widget text outside a theme tab), the import's (a fine-tuning
/// turn), the `recap` of the turns another target ran, the context, the attached images,
/// the attached documents' block, then the instruction's text, always last.
/// `see_images`: the agent gets image blocks. `agent` names the agent in the knowledge stamps.
/// `prompting` is called just before `session/prompt` is sent.
#[expect(
    clippy::too_many_arguments,
    reason = "the parameters come from the ACP connection; grouping them would add a type with no other use"
)]
pub(crate) async fn run(
    ctx: &Ctx,
    cx: &ConnectionTo<Agent>,
    rx: &mut mpsc::UnboundedReceiver<Command>,
    (turn, session): (u32, SessionId),
    instruction: Instruction,
    recap: Option<String>,
    first: bool,
    see_images: bool,
    agent: Option<String>,
    prompting: impl FnOnce(),
) -> (Pending, agent_client_protocol::Result<Option<Usage>>) {
    let Instruction { text, ui, tune, attachments, .. } = instruction;
    let tab = ctx.tab.clone();
    let text_for_begin = text.clone();
    // The guides and the knowledge index are sent again to an ACP session that does not hold them.
    let acp = session.0.to_string();
    // Read at each first or fine-tuning turn: an edited override applies to the next session.
    let source = (first || tune).then(|| ctx.instructions.clone());
    // A lost task fails the turn below, once it has begun: the overrides are never dropped unseen.
    let texts = tokio::task::spawn_blocking(move || source.map(|s| s.load())).await;
    let blocking = tokio::task::spawn_blocking(move || {
        tab.with(|s| {
            s.begin_turn(turn, &text_for_begin);
            // Named in the stamps of the knowledge files the turn writes; `end_turn` clears it.
            s.set_agent_label(agent.as_deref());
            let pasted: Vec<_> = attachments
                .into_iter()
                .map(|r| {
                    let bytes = s.attached(r.id()).map(|(_, b)| b);
                    (r, bytes)
                })
                .collect();
            (
                s.agent_context(&ui),
                s.agent_guides(&acp, first),
                s.agent_knowledge(&acp, first),
                s.active_received_guides(),
                pasted,
            )
        })
    })
    .await;
    // Without a session the turn has no context and no images: there is nothing to read them from.
    let (context, guides, knowledge, received, pasted) = match blocking {
        Ok(Ok(x)) => x,
        Ok(Err(e)) => {
            tracing::warn!(error = %e.one_line(), "agent context: tab session not found, empty context");
            (String::new(), None, None, Vec::new(), Vec::new())
        }
        Err(e) => {
            tracing::warn!(error = %e, "agent context: blocking task lost, empty context");
            (String::new(), None, None, Vec::new(), Vec::new())
        }
    };
    // The note names the active received guides of the current list, taken at turn start; one sent
    // in an earlier turn and since dropped from the list is not named. It shows with each
    // permission request until `end_turn` clears it, whichever way the turn ends.
    ctx.hub.set_permission_note(permission_note(&received, &ctx.localizer.current()));
    ctx.emit(AgentEvent::Status { state: AgentState::Working });
    tracing::debug!(tab = %ctx.tab.tab(), kind = ctx.kind.as_str(), turn, "agent turn starts");
    let mut blocks = match instruction_blocks(texts, ctx.kind, first, tune) {
        Ok(blocks) => blocks,
        Err(e) => return (Pending::default(), Err(e)),
    };
    // What the session missed while another target ran: before the turn's own blocks.
    if let Some(recap) = recap {
        blocks.push(ContentBlock::Text(TextContent::new(recap)));
    }
    // Guides are untrusted advice, framed by the session; they come before the context on every turn they are sent.
    if let Some(guides) = guides {
        blocks.push(ContentBlock::Text(TextContent::new(guides.block)));
    }
    // The deck's knowledge index, framed and sanitized by the session, right after the guides.
    if let Some(knowledge) = knowledge {
        blocks.push(ContentBlock::Text(TextContent::new(knowledge)));
    }
    blocks.push(ContentBlock::Text(TextContent::new(context)));
    blocks.extend(crate::prompt_images::image_blocks(&pasted, see_images, ctx.prompt_limits));
    blocks.extend(crate::prompt_images::document_block(&pasted));
    blocks.push(ContentBlock::Text(TextContent::new(text)));
    prompting();
    let mut pending = Pending::default();
    let mut response = reply(ctx, cx, rx, &session, blocks, &mut pending).await;
    // One deck-wide review per turn, outside the reply loop: its own reply ends the turn (t-1974).
    if let Ok(first) = &response
        && !pending.cut
        && first.stop_reason == StopReason::EndTurn
        && ctx.kind == DocumentKind::Deck
        && let Some(review) = turn_review(ctx).await
    {
        let usage = first.usage.clone();
        tracing::debug!(tab = %ctx.tab.tab(), turn, "agent turn: deck review sent");
        let block = vec![ContentBlock::Text(TextContent::new(review))];
        response = reply(ctx, cx, rx, &session, block, &mut pending).await.map(|mut r| {
            r.usage = add_usage(usage, r.usage.take());
            r
        });
    }
    ctx.end_turn(turn).await;
    let response = match response {
        Ok(response) => response,
        Err(e) => {
            forget_sent_blocks(ctx).await;
            return (pending, Err(e));
        }
    };
    ctx.emit(AgentEvent::TurnEnded { turn, stop: as_text(&response.stop_reason) });
    ctx.emit(AgentEvent::idle());
    (pending, Ok(response.usage))
}

/// Sends `blocks` as one `session/prompt` and waits for its reply. Any command meanwhile stops
/// the turn once (`pending.cut`): an instruction or a new conversation is applied afterwards.
async fn reply(
    ctx: &Ctx,
    cx: &ConnectionTo<Agent>,
    rx: &mut mpsc::UnboundedReceiver<Command>,
    session: &SessionId,
    blocks: Vec<ContentBlock>,
    pending: &mut Pending,
) -> agent_client_protocol::Result<PromptResponse> {
    let request = cx.send_request(PromptRequest::new(session.clone(), blocks)).block_task();
    tokio::pin!(request);
    let mut open = true;
    loop {
        tokio::select! {
            r = &mut request => break r,
            cmd = rx.recv(), if open => {
                if !pending.cut {
                    // Its questions too, those still on their way included.
                    ctx.hub.cut_turn();
                    // Connection over: the turn will fail on its own.
                    if let Err(e) = cx.send_notification(CancelNotification::new(session.clone())) {
                        tracing::debug!(error = %e, "session/cancel not sent");
                    }
                    pending.cut = true;
                }
                match cmd {
                    None => open = false,
                    Some(Command::Cancel) => pending.prompt = None,
                    Some(Command::NewConversation) => pending.new_conversation = true,
                    Some(Command::Prompt(next)) => pending.prompt = Some(next),
                }
            }
        }
    }
}

/// The session's deck review of the open turn ([`oku_slides_session::Session::turn_review`]),
/// worded in the current interface language; `None` when there is nothing to review.
async fn turn_review(ctx: &Ctx) -> Option<String> {
    let tab = ctx.tab.clone();
    let l = ctx.localizer.current();
    match tokio::task::spawn_blocking(move || tab.with(|s| s.turn_review(&l))).await {
        Ok(Ok(review)) => review,
        Ok(Err(e)) => {
            tracing::warn!(error = %e.one_line(), "deck review not built: tab session not found");
            None
        }
        Err(e) => {
            tracing::warn!(error = %e, "deck review not built: blocking task lost");
            None
        }
    }
}

/// The token usage of two replies of one turn, summed; `None` when neither had any.
fn add_usage(a: Option<Usage>, b: Option<Usage>) -> Option<Usage> {
    let (mut a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        (a, b) => return a.or(b),
    };
    let opt = |x: Option<u64>, y: Option<u64>| x.or(y).map(|_| x.unwrap_or(0) + y.unwrap_or(0));
    a.total_tokens += b.total_tokens;
    a.input_tokens += b.input_tokens;
    a.output_tokens += b.output_tokens;
    a.thought_tokens = opt(a.thought_tokens, b.thought_tokens);
    a.cached_read_tokens = opt(a.cached_read_tokens, b.cached_read_tokens);
    a.cached_write_tokens = opt(a.cached_write_tokens, b.cached_write_tokens);
    Some(a)
}

/// The paragraph of the tab kind; a refusal for a kind that starts no agent.
///
/// A knowledge tab starts no agent (`Workspace::document_kind` refuses it): a turn there is a bug.
fn kind_paragraph(texts: &Instructions, kind: DocumentKind) -> agent_client_protocol::Result<String> {
    texts.for_kind(kind).ok_or_else(|| {
        tracing::error!(kind = kind.as_str(), "agent turn in a tab kind that starts no agent");
        agent_client_protocol::Error::invalid_request()
    })
}

/// The permission note naming the received guides the turn carries, `None` without any.
fn permission_note(received: &[String], l: &oku_slides_i18n::Localizer) -> Option<String> {
    (!received.is_empty())
        .then(|| l.tr_with("agent-surface-permission-guides", &[("names", received.join(", ").into())]))
}

/// Forgets the blocks sent with a failed `session/prompt`: the agent may never have received them.
async fn forget_sent_blocks(ctx: &Ctx) {
    let tab = ctx.tab.clone();
    match tokio::task::spawn_blocking(move || tab.with(oku_slides_session::Session::forget_sent_blocks)).await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => tracing::warn!(error = %e.one_line(), "sent blocks not forgotten: tab session not found"),
        Err(e) => tracing::warn!(error = %e, "sent blocks not forgotten: blocking task lost"),
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod turn_tests;
