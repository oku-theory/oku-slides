//! One turn: its undo group, context, `session/prompt`, and what arrives
//! while it runs (a cancel, a new instruction).

use agent_client_protocol::schema::v1::{
    CancelNotification, ContentBlock, PromptRequest, PromptResponse, SessionId, StopReason, TextContent, Usage,
};
use agent_client_protocol::{Agent, ConnectionTo};
use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome, FulfilmentUsage};
use oku_slides_session::{DocumentKind, FulfilmentInput, Judgement};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::events::as_text;
use crate::fulfilment::{FULFILMENT_EVENT_PREFIX, Fulfilment, JudgeRun};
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

/// What a turn leaves: what happened during it, its replies' usage and its judgement's.
#[derive(Debug)]
pub(crate) struct TurnRun {
    /// What happened during the turn, handled next even when the turn failed (t-1823).
    pub pending: Pending,
    /// How the agent's replies ended.
    pub agent: agent_client_protocol::Result<()>,
    /// The replies' summed token usage, a failed turn's too (the replies it got before failing);
    /// `None` when the agent sent none.
    pub usage: Option<Usage>,
    /// The fulfilment judge's usage, whatever the agent's result; `None` when no judge was asked.
    pub fulfilment: Option<FulfilmentUsage>,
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
/// Returns what happened during the turn, the replies' usage and the judge's ([`TurnRun`]).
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
) -> TurnRun {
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
        Err(e) => return TurnRun { pending: Pending::default(), agent: Err(e), usage: None, fulfilment: None },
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
    // Summed as the replies come, so a failed review keeps the first reply's (t-2245).
    let mut usage = response.as_mut().ok().and_then(|r| r.usage.take());
    let mut fulfilment = None;
    // One deck-wide review per turn, outside the reply loop: its own reply ends the turn (t-1974).
    // At most one judgement before it, only for that review.
    if let Ok(first) = &response
        && !pending.cut
        && first.stop_reason == StopReason::EndTurn
        && ctx.kind == DocumentKind::Deck
    {
        let (judged, judge_usage) = judge(ctx, rx, turn, &mut pending).await;
        fulfilment = judge_usage;
        let review = if pending.cut { None } else { turn_review(ctx, &judged).await };
        if let Some(review) = review {
            tracing::debug!(tab = %ctx.tab.tab(), turn, "agent turn: deck review sent");
            let block = vec![ContentBlock::Text(TextContent::new(review))];
            response = reply(ctx, cx, rx, &session, block, &mut pending).await;
            if let Ok(r) = response.as_mut() {
                usage = add_usage(usage, r.usage.take());
            }
        }
    }
    ctx.end_turn(turn).await;
    let response = match response {
        Ok(response) => response,
        Err(e) => {
            forget_sent_blocks(ctx).await;
            return TurnRun { pending, agent: Err(e), usage, fulfilment };
        }
    };
    ctx.emit(AgentEvent::TurnEnded { turn, stop: as_text(&response.stop_reason) });
    ctx.emit(AgentEvent::idle());
    TurnRun { pending, agent: Ok(()), usage, fulfilment }
}

/// The fulfilment judgement of turn `turn`, and its usage; [`Judgement::Off`] without a judge or
/// without a request to check, and, its usage recorded, when the judge is given up.
///
/// Shown as one tool call of the turn, settled whatever the end. A command meanwhile stops the
/// turn as during a reply, and cuts the judgement; the main session, idle since its reply, gets
/// no `session/cancel`. A deck that moved while the judge read it makes
/// the judgement `Stale`: its findings are dropped.
async fn judge(
    ctx: &Ctx,
    rx: &mut mpsc::UnboundedReceiver<Command>,
    turn: u32,
    pending: &mut Pending,
) -> (Judgement, Option<FulfilmentUsage>) {
    let Some(judge) = &ctx.fulfilment else { return (Judgement::Off, None) };
    let Some(input) = fulfilment_input(ctx).await else { return (Judgement::Off, None) };
    if judge.given_up() {
        tracing::debug!(tab = %ctx.tab.tab(), turn, "fulfilment judge given up: not asked");
        return (Judgement::Off, Some(judge.given_up_run().usage));
    }
    let id = format!("{FULFILMENT_EVENT_PREFIX}{turn}");
    let title = ctx.localizer.current().tr("agent-fulfilment-checking");
    ctx.emit(AgentEvent::ToolCall {
        turn,
        id: id.clone(),
        title,
        status: "in_progress".to_owned(),
        input: None,
        output: None,
    });
    let JudgeRun { judged, mut usage } = judging(ctx, judge, &input, rx, pending).await;
    let judged = if pending.cut || !matches!(judged, Judgement::Found(_) | Judgement::Nothing) {
        judged
    } else if deck_moved_since(ctx, input.deck_stamp).await {
        tracing::debug!(tab = %ctx.tab.tab(), turn, "fulfilment judge: the deck moved meanwhile, findings dropped");
        usage.outcome = FulfilmentOutcome::Failed(FulfilmentFailure::Stale);
        Judgement::Failed
    } else {
        judged
    };
    // A failed judgement gets no notice (the t-2194 review follows): only a cut step fails.
    let settled = if pending.cut { "failed" } else { "completed" };
    ctx.emit(AgentEvent::ToolUpdate {
        turn,
        id,
        title: None,
        status: Some(settled.to_owned()),
        input: None,
        output: None,
    });
    (judged, Some(usage))
}

/// Runs `judge` on `input` while serving the turn's commands, all of them (a cancel after a
/// prompt clears it, as during a reply); the first one cuts the judgement.
async fn judging(
    ctx: &Ctx,
    judge: &Fulfilment,
    input: &FulfilmentInput,
    rx: &mut mpsc::UnboundedReceiver<Command>,
    pending: &mut Pending,
) -> JudgeRun {
    let token = CancellationToken::new();
    let judgement = judge.judge(input, &token);
    tokio::pin!(judgement);
    let mut open = true;
    loop {
        tokio::select! {
            biased;
            run = &mut judgement => break run,
            cmd = rx.recv(), if open => {
                open = cmd.is_some();
                on_command(ctx, None, cmd, pending);
                token.cancel();
            }
        }
    }
}

/// The open turn's request and outline for the judge, read off the async thread.
async fn fulfilment_input(ctx: &Ctx) -> Option<FulfilmentInput> {
    let tab = ctx.tab.clone();
    match tokio::task::spawn_blocking(move || tab.with(oku_slides_session::Session::fulfilment_input)).await {
        Ok(Ok(input)) => input,
        Ok(Err(e)) => {
            tracing::warn!(error = %e.one_line(), "fulfilment input not built: tab session not found");
            None
        }
        Err(e) => {
            tracing::warn!(error = %e, "fulfilment input not built: blocking task lost");
            None
        }
    }
}

/// Whether the deck moved since `stamp`; an unanswered check counts as moved (logged): the
/// findings are then dropped, never applied to another deck.
async fn deck_moved_since(ctx: &Ctx, stamp: u64) -> bool {
    let tab = ctx.tab.clone();
    match tokio::task::spawn_blocking(move || tab.with(|s| s.deck_moved_since(stamp))).await {
        Ok(Ok(moved)) => moved,
        Ok(Err(e)) => {
            tracing::warn!(error = %e.one_line(), "deck not checked after the judge: tab session not found");
            true
        }
        Err(e) => {
            tracing::warn!(error = %e, "deck not checked after the judge: blocking task lost");
            true
        }
    }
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
                open = cmd.is_some();
                on_command(ctx, Some((cx, session)), cmd, pending);
            }
        }
    }
}

/// A command received during the turn (`None`: the actor's handle is gone): the first stops the
/// turn once (`pending.cut`, and `session/cancel` to `replying`, the session whose reply is
/// awaited, if any), each is kept for after it.
fn on_command(
    ctx: &Ctx,
    replying: Option<(&ConnectionTo<Agent>, &SessionId)>,
    cmd: Option<Command>,
    pending: &mut Pending,
) {
    if !pending.cut {
        // Its questions too, those still on their way included.
        ctx.hub.cut_turn();
        // Connection over: the turn will fail on its own.
        if let Some((cx, session)) = replying
            && let Err(e) = cx.send_notification(CancelNotification::new(session.clone()))
        {
            tracing::debug!(error = %e, "session/cancel not sent");
        }
        pending.cut = true;
    }
    match cmd {
        None => {}
        Some(Command::Cancel) => pending.prompt = None,
        Some(Command::NewConversation) => pending.new_conversation = true,
        Some(Command::Prompt(next)) => pending.prompt = Some(next),
    }
}

/// The session's deck review of the open turn ([`oku_slides_session::Session::turn_review`]) after
/// `judged`, worded in the current interface language; `None` when there is nothing to review.
async fn turn_review(ctx: &Ctx, judged: &Judgement) -> Option<String> {
    let tab = ctx.tab.clone();
    let l = ctx.localizer.current();
    let judged = judged.clone();
    match tokio::task::spawn_blocking(move || tab.with(|s| s.turn_review(&l, &judged))).await {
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
