//! The fulfilment judge: before a deck turn's review, it reads the request and the deck's outline
//! and lists what is missing.
//!
//! Each judgement is one fresh ACP session on the judge's own agent process
//! ([`FULFILMENT_PROCESS_DIR`]), confined (no tool, no MCP server, no setting source, the
//! instructions as its system prompt) and working in an empty `fulfilment-work/<uuid>` folder,
//! removed after it. The whole judgement is bounded by one deadline; cleanup has its own bound.
//! Failures give the judge up: at once for a launch failure or a tool call (for good), after
//! three in a row otherwise, re-armed [`REARM_AFTER`] later. "In a row" is approximate: tabs
//! judged at once share the count.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_client_protocol::schema::v1::{
    CancelNotification, CloseSessionRequest, ContentBlock, Meta, NewSessionRequest, PromptRequest, SessionId,
    TextContent, Usage,
};
use agent_client_protocol::{Agent, ConnectionTo};
use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome, FulfilmentUsage};
use oku_slides_platform::config::{AgentPreset, Confinement};
use oku_slides_platform::storage::Storage;
use oku_slides_session::{FulfilmentInput, Judgement, Platform};
use serde_json::{Value, json};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::fulfilment_answer::{ANSWER_CHARS, fulfilment_prompt, parse_answer};
use crate::fulfilment_route::FulfilmentUpdate;
use crate::give_up::GiveUp;
use crate::instructions::Instructions;
use crate::link::Link;
use crate::session_model::{ensure_model, model_options};
use crate::usage_board::tokens_of;

/// The judge's agent process folder, under the data folder.
pub(crate) const FULFILMENT_PROCESS_DIR: &str = "fulfilment-agent";

/// The judgements' work folders, under the data folder: one empty `<uuid>` each.
const FULFILMENT_WORK_DIR: &str = "fulfilment-work";

/// The longest a judgement takes, launch included.
pub(crate) const FULFILMENT_TIMEOUT: Duration = Duration::from_secs(20);

/// The longest each step of a judgement's cleanup takes (the close, the folder removal).
pub(crate) const CLEANUP_WITHIN: Duration = Duration::from_secs(2);

/// How long a judge given up after failures stays given up.
pub(crate) const REARM_AFTER: Duration = Duration::from_secs(600);

/// The id prefix of the judgement's event in a turn (`<prefix><turn>`).
pub(crate) const FULFILMENT_EVENT_PREFIX: &str = "oku-fulfilment-";

/// Failures in a row that give the judge up for [`REARM_AFTER`].
const FAILURES_TO_GIVE_UP: u32 = 3;

/// The fulfilment judge of a stack; its clones share its give-up state.
#[derive(Debug, Clone)]
pub struct Fulfilment {
    link: Link,
    /// The model asked of each judge session; `None`: the agent's.
    model: Option<String>,
    confine: Confinement,
    /// Where each judgement's empty work folder is made.
    work_root: PathBuf,
    storage: Storage,
    /// The system prompt (`fulfilment.md`).
    instructions: Arc<str>,
    timeout: Duration,
    rearm: Duration,
    health: Arc<Health>,
    /// The newest launch whose leftover work folders were swept, swept again at each newer launch.
    swept: Arc<tokio::sync::Mutex<Option<u64>>>,
}

/// Whether the judge is given up, and why.
#[derive(Debug, Default)]
struct Health {
    give_up: GiveUp,
    /// Given up for good (launch failure, tool call): never re-armed.
    permanent: AtomicBool,
    /// When the failures gave it up.
    given_up_at: Mutex<Option<Instant>>,
    /// Failures since the last answer.
    failures: AtomicU32,
}

/// What a judgement came to: the review's input and the usage record's.
#[derive(Debug, Clone)]
pub struct JudgeRun {
    /// What the review is told.
    pub judged: Judgement,
    /// What the usage record keeps.
    pub usage: FulfilmentUsage,
}

/// What a judgement opened, kept for its cleanup whatever stopped it.
#[derive(Debug, Default)]
struct Opened {
    /// The connection and its launch.
    live: Option<(ConnectionTo<Agent>, u64)>,
    /// The work folder, once its path is chosen.
    folder: Option<PathBuf>,
    /// `session/new` was sent: from then on a model may have been asked, so the cost counts.
    session_sent: bool,
    /// The session, once `session/new` answered.
    id: Option<SessionId>,
    /// The prompt was sent and not answered: the session is cancelled, not closed.
    prompting: bool,
    /// The prompt reply's usage.
    usage: Option<Usage>,
}

impl Fulfilment {
    /// The judge of the settings' `fulfilment_judge` target, with its own process folder;
    /// `None` without a judge (or, logged, a target naming no confinable preset).
    pub(crate) fn from_settings(platform: &Platform, instructions: &Instructions) -> Option<Self> {
        let agent = &platform.settings.agent;
        let target = agent.fulfilment_judge()?;
        // The settings refuse a judge on an unconfined preset: this is only a guard.
        let Some(confine) = agent.preset(&target.preset).and_then(AgentPreset::confine) else {
            tracing::warn!(preset = %target.preset, "fulfilment judge: its preset cannot be confined, not started");
            return None;
        };
        let link = Link::own(platform, target, FULFILMENT_PROCESS_DIR)?;
        Some(Self::new(
            link,
            target.model.clone(),
            confine,
            platform.settings.paths.data().join(FULFILMENT_WORK_DIR),
            platform.storage.clone(),
            instructions.fulfilment().to_owned(),
            FULFILMENT_TIMEOUT,
            REARM_AFTER,
        ))
    }

    /// A judge on `link` asking `model`, its work folders under `work_root`.
    #[must_use]
    #[expect(clippy::too_many_arguments, reason = "the tests set each bound; the app goes through from_settings")]
    pub fn new(
        link: Link,
        model: Option<String>,
        confine: Confinement,
        work_root: PathBuf,
        storage: Storage,
        instructions: String,
        timeout: Duration,
        rearm: Duration,
    ) -> Self {
        Self {
            link,
            model,
            confine,
            work_root,
            storage,
            instructions: instructions.into(),
            timeout,
            rearm,
            health: Arc::default(),
            swept: Arc::default(),
        }
    }

    /// The judge's link, stopped with the stack.
    pub(crate) fn link(&self) -> &Link {
        &self.link
    }

    /// Whether the judge is given up; one given up after failures is re-armed once
    /// [`REARM_AFTER`] passed (count reset).
    #[must_use]
    pub fn given_up(&self) -> bool {
        let health = &self.health;
        if !health.give_up.given_up() {
            return false;
        }
        if health.permanent.load(Ordering::Acquire) {
            return true;
        }
        let mut at = health.given_up_at.lock().unwrap_or_else(PoisonError::into_inner);
        if at.is_some_and(|at| at.elapsed() >= self.rearm) {
            *at = None;
            health.failures.store(0, Ordering::Release);
            health.give_up.rearm();
            tracing::info!("fulfilment judge re-armed");
            return false;
        }
        true
    }

    /// The run of a judgement not tried: the judge is given up.
    pub(crate) fn given_up_run(&self) -> JudgeRun {
        self.run_of(FulfilmentOutcome::Failed(FulfilmentFailure::GivenUp), None, None, Some(no_cost()))
    }

    /// Judges `input`: what is missing from the deck, and what it cost.
    ///
    /// `cancel` cuts it (the turn was stopped). Never fails: a failure is an outcome, and
    /// [`Judgement::Failed`] for the review.
    pub async fn judge(&self, input: &FulfilmentInput, cancel: &CancellationToken) -> JudgeRun {
        if self.given_up() {
            return self.given_up_run();
        }
        let mut opened = Opened::default();
        let deadline = Instant::now() + self.timeout;
        let answered = tokio::select! {
            biased;
            () = cancel.cancelled() => Err(FulfilmentFailure::Cut),
            r = tokio::time::timeout_at(deadline, self.attempt(input, deadline, &mut opened)) => {
                r.unwrap_or(Err(FulfilmentFailure::Timeout))
            }
        };
        let outcome = match &answered {
            Ok(Judgement::Found(items)) => FulfilmentOutcome::Found(u32::try_from(items.len()).unwrap_or(u32::MAX)),
            Ok(_) => FulfilmentOutcome::Nothing,
            Err(why) => FulfilmentOutcome::Failed(*why),
        };
        let (model, cost) = self.clean_up(&opened).await;
        // No session asked: no prompt reached a model, so the spend is a known zero. After one,
        // the cost is the agent's, unknown when it sent none (never invented).
        let cost = if opened.session_sent { cost } else { Some(no_cost()) };
        self.settle(&outcome);
        tracing::debug!(?outcome, "fulfilment judged");
        let run = self.run_of(outcome, model, opened.usage.as_ref(), cost);
        JudgeRun { judged: answered.unwrap_or(Judgement::Failed), ..run }
    }

    /// Connect, open a confined session in a fresh folder, ask the model, then prompt; what
    /// it opened goes to `opened` as it goes, for the cleanup.
    async fn attempt(
        &self,
        input: &FulfilmentInput,
        deadline: Instant,
        opened: &mut Opened,
    ) -> Result<Judgement, FulfilmentFailure> {
        let live = match self.link.connect(|| false).await {
            Ok(Some(live)) => live,
            // `connect(|| false)` never gives up before launching, so this cannot happen; should it
            // ever, the judge is given up as for a failed launch, loudly.
            Ok(None) => {
                tracing::error!("fulfilment judge: connect gave up without a launch, which cannot happen");
                return Err(FulfilmentFailure::Launch);
            }
            Err(e) => {
                tracing::warn!(error = %e, "fulfilment judge: its agent did not start");
                return Err(FulfilmentFailure::Launch);
            }
        };
        let (cx, generation) = (live.cx.clone(), live.generation);
        opened.live = Some((cx.clone(), generation));
        let folder = self.work_root.join(uuid::Uuid::new_v4().to_string());
        opened.folder = Some(folder.clone());
        self.prepare(generation, folder.clone()).await?;
        let request = match self.confine {
            Confinement::ClaudeCode => {
                NewSessionRequest::new(folder).mcp_servers(Vec::new()).meta(confine_meta(&self.instructions))
            }
        };
        opened.session_sent = true;
        let session = cx.send_request(request).block_task().await.map_err(|e| {
            tracing::warn!(error = %e, "fulfilment judge: session/new refused");
            FulfilmentFailure::Error
        })?;
        let id = session.session_id;
        opened.id = Some(id.clone());
        if let Some(options) = session.config_options.as_deref() {
            self.link.models().told(generation, &id, model_options(options));
        }
        let mut updates = self.link.watch_fulfilment(generation, id.clone());
        let remaining = deadline.saturating_duration_since(Instant::now());
        ensure_model(&cx, &self.link, (&id, generation), self.model.clone(), remaining, "fulfilment").await;
        let prompt = vec![ContentBlock::Text(TextContent::new(fulfilment_prompt(input)))];
        opened.prompting = true;
        let request = cx.send_request(PromptRequest::new(id, prompt)).block_task();
        tokio::pin!(request);
        let mut answer = Answer::default();
        let reply = loop {
            tokio::select! {
                biased;
                Some(update) = updates.recv() => answer.take(update)?,
                r = &mut request => break r,
            }
        };
        // What arrived just before the reply belongs to the answer.
        while let Ok(update) = updates.try_recv() {
            answer.take(update)?;
        }
        // Answered, even with an error: the session is closed, not cancelled.
        opened.prompting = false;
        let reply = reply.map_err(|e| {
            tracing::warn!(error = %e, "fulfilment judge: prompt refused");
            FulfilmentFailure::Error
        })?;
        opened.usage = reply.usage;
        parse_answer(&answer.text).map_err(|e| {
            tracing::warn!(error = %e, "fulfilment judge: answer refused");
            FulfilmentFailure::Invalid
        })
    }

    /// Makes `folder` empty, after sweeping what earlier launches left under the work root.
    async fn prepare(&self, generation: u64, folder: PathBuf) -> Result<(), FulfilmentFailure> {
        let mut swept = self.swept.lock().await;
        // Only a newer launch sweeps: an older one reaching here late must not delete the live folder of a newer.
        let sweep = swept.is_none_or(|last| generation > last).then(|| self.work_root.clone());
        let storage = self.storage.clone();
        let made = tokio::task::spawn_blocking(move || {
            if let Some(root) = sweep {
                storage.delete_dir(&root)?;
            }
            storage.create_dir_all(&folder)
        })
        .await;
        match made {
            Ok(Ok(())) => {
                *swept = Some(swept.map_or(generation, |last| last.max(generation)));
                Ok(())
            }
            Ok(Err(e)) => {
                tracing::warn!(error = %e, "fulfilment judge: work folder not made");
                Err(FulfilmentFailure::Error)
            }
            Err(e) => {
                tracing::warn!(error = %e, "fulfilment judge: work folder task lost");
                Err(FulfilmentFailure::Error)
            }
        }
    }

    /// Ends what the judgement opened, each step (the close, the folder removal) within
    /// [`CLEANUP_WITHIN`]: the session is closed
    /// (answered) or cancelled, forgotten, and its folder removed. Returns its model and cost.
    async fn clean_up(&self, opened: &Opened) -> (Option<String>, Option<oku_slides_core::UsageCost>) {
        let mut told = (None, None);
        if let (Some((cx, generation)), Some(id)) = (&opened.live, &opened.id) {
            if opened.prompting {
                if let Err(e) = cx.send_notification(CancelNotification::new(id.clone())) {
                    tracing::debug!(error = %e, "fulfilment judge: session/cancel not sent");
                }
            } else {
                let closed = cx.send_request(CloseSessionRequest::new(id.clone())).block_task();
                match tokio::time::timeout(CLEANUP_WITHIN, closed).await {
                    Ok(Ok(_)) => {}
                    Ok(Err(e)) => tracing::debug!(error = %e, "fulfilment judge: session/close refused"),
                    Err(_) => tracing::debug!("fulfilment judge: session/close unanswered"),
                }
            }
            // Read before `forget`, which drops them.
            let model = self.link.models().session(*generation, id).map(|o| o.current);
            told = (model, self.link.usage().take_turn_cost(*generation, id));
            self.link.forget(*generation, id.clone());
        }
        if let Some(folder) = opened.folder.clone() {
            let storage = self.storage.clone();
            let removed = tokio::task::spawn_blocking(move || storage.delete_dir(&folder));
            match tokio::time::timeout(CLEANUP_WITHIN, removed).await {
                Ok(Ok(Ok(()))) => {}
                Ok(Ok(Err(e))) => tracing::warn!(error = %e, "fulfilment judge: work folder not removed"),
                Ok(Err(e)) => tracing::warn!(error = %e, "fulfilment judge: work folder task lost"),
                Err(_) => tracing::warn!("fulfilment judge: work folder not removed in time"),
            }
        }
        told
    }

    /// Counts `outcome` toward giving the judge up.
    pub(crate) fn settle(&self, outcome: &FulfilmentOutcome) {
        let health = &self.health;
        match outcome {
            FulfilmentOutcome::Found(_) | FulfilmentOutcome::Nothing => health.failures.store(0, Ordering::Release),
            FulfilmentOutcome::Failed(FulfilmentFailure::Launch | FulfilmentFailure::ToolCall) => {
                health.permanent.store(true, Ordering::Release);
                if health.give_up.give_up() {
                    tracing::warn!(?outcome, "fulfilment judge given up for the app run");
                }
            }
            FulfilmentOutcome::Failed(
                FulfilmentFailure::Timeout | FulfilmentFailure::Error | FulfilmentFailure::Invalid,
            ) => {
                let n = health.failures.fetch_add(1, Ordering::AcqRel).saturating_add(1);
                if n >= FAILURES_TO_GIVE_UP {
                    *health.given_up_at.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
                    if health.give_up.give_up() {
                        tracing::warn!(failures = n, "fulfilment judge given up for a while");
                    }
                }
            }
            FulfilmentOutcome::Failed(
                FulfilmentFailure::Cut | FulfilmentFailure::Stale | FulfilmentFailure::GivenUp,
            ) => {}
            // Only a newer app's ledger holds one; this build's judge never settles it.
            FulfilmentOutcome::Unknown(_) => {
                tracing::error!(?outcome, "fulfilment judge: outcome unknown to this build");
            }
        }
    }

    /// The run of `outcome`: the review's judgement follows from it, failures being
    /// [`Judgement::Failed`].
    fn run_of(
        &self,
        outcome: FulfilmentOutcome,
        model: Option<String>,
        usage: Option<&Usage>,
        cost: Option<oku_slides_core::UsageCost>,
    ) -> JudgeRun {
        // A judge link is always built for a preset; one built for tests records no name.
        let agent = self.link.preset().unwrap_or_default();
        let usage = FulfilmentUsage { agent, model, tokens: usage.map(tokens_of), cost, outcome };
        JudgeRun { judged: Judgement::Failed, usage }
    }
}

/// The cost of a judgement that asked no model: a known zero, not an unknown.
fn no_cost() -> oku_slides_core::UsageCost {
    oku_slides_core::UsageCost { amount: 0.0, currency: "USD".to_owned() }
}

/// The answer as it streams, bounded by [`ANSWER_CHARS`].
#[derive(Debug, Default)]
struct Answer {
    text: String,
    chars: usize,
}

impl Answer {
    /// Adds `update`; a tool call or an answer past the bound fails the judgement.
    fn take(&mut self, update: FulfilmentUpdate) -> Result<(), FulfilmentFailure> {
        match update {
            FulfilmentUpdate::ToolCall => {
                tracing::warn!("fulfilment judge: its session called a tool");
                Err(FulfilmentFailure::ToolCall)
            }
            FulfilmentUpdate::Text(text) => {
                self.chars = self.chars.saturating_add(text.chars().count());
                if self.chars > ANSWER_CHARS {
                    tracing::warn!("fulfilment judge: answer too long");
                    return Err(FulfilmentFailure::Invalid);
                }
                self.text.push_str(&text);
                Ok(())
            }
        }
    }
}

/// The `_meta` of a confined claude-agent-acp session: `system` as its system prompt, no tool,
/// no setting source (no user rule, hook, skill or plugin), no MCP server, nothing persisted.
pub(crate) fn confine_meta(system: &str) -> Meta {
    let options = json!({ "tools": [], "settingSources": [], "mcpServers": {}, "persistSession": false });
    let mut claude_code = serde_json::Map::new();
    claude_code.insert("options".to_owned(), options);
    let mut meta = Meta::new();
    meta.insert("systemPrompt".to_owned(), Value::String(system.to_owned()));
    meta.insert("claudeCode".to_owned(), Value::Object(claude_code));
    meta
}

#[cfg(test)]
#[path = "fulfilment_tests.rs"]
mod fulfilment_tests;
