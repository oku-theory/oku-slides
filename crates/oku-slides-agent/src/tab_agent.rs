//! A tab's agent: a tokio task that receives its commands.
//!
//! It opens or resumes the tab's ACP session on the shared connection and plays
//! its turns.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use agent_client_protocol::schema::v1::{
    HttpHeader, LoadSessionRequest, McpServer, McpServerHttp, NewSessionRequest, ResumeSessionRequest,
    SessionConfigOption, SessionId, SetSessionConfigOptionRequest,
};
use oku_slides_i18n::{LiveLocalizer, Localize};
use oku_slides_mcp::SurfaceHub;
use oku_slides_platform::config::PromptImageLimits;
use oku_slides_session::agent::{AgentUi, AttachmentRef, TabSession, TurnOrigin};
use oku_slides_session::{DocumentKind, Session};
use snafu::IntoError;
use tokio::sync::{broadcast, mpsc};

use crate::after_turn::AfterTx;
use crate::error::{AgentError, RequestSnafu, StoppedSnafu, WorkDirSnafu, WorkDirTaskSnafu};
use crate::instructions::InstructionSource;
use crate::keeper::{Keep, Keeper};
use crate::link::{Link, Live, Route};
use crate::recap::{TurnLog, reply_of};
use crate::routing::{Lane, Routed, Routing};
use crate::session_model::{Offered, model_options};
use crate::{AgentEvent, AgentState};

/// Wait for the connection's end after a failed request: ACP fails pending requests before
/// signalling the end, and the next prompt must relaunch the agent, not reuse the old connection.
const CLOSE_GRACE: Duration = Duration::from_secs(1);

/// Beyond this, a model request goes unanswered: the turn goes on with the session's model.
const MODEL_WITHIN: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub(crate) enum Command {
    Prompt(Instruction),
    Cancel,
    NewConversation,
}

/// Une consigne à jouer en un tour, dans la conversation de l'onglet.
#[derive(Debug)]
pub(crate) struct Instruction {
    /// Le texte montré dans le fil et envoyé en dernier bloc du prompt.
    pub text: String,
    pub ui: AgentUi,
    /// Tour de fine-tuning d'un import : les consignes d'import partent, cachées, avant le contexte.
    pub tune: bool,
    /// The images and documents attached to the instruction.
    pub attachments: Vec<AttachmentRef>,
    /// How the turn began: typed, a hands-free utterance, or one after the wake phrase.
    pub origin: TurnOrigin,
}

/// Where to reach the tab's MCP tool server.
#[derive(Clone)]
pub struct ToolsAccess {
    /// URL of the tab's MCP endpoint.
    pub url: String,
    /// `Authorization` header for the tools; never logged.
    pub authorization: String,
}

impl std::fmt::Debug for ToolsAccess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToolsAccess").field("url", &self.url).finish_non_exhaustive()
    }
}

/// What a tab and its turns share.
#[derive(Debug, Clone)]
pub(crate) struct Ctx {
    pub tab: TabSession,
    pub hub: Arc<SurfaceHub>,
    /// The interface's current language, read again for each text.
    pub localizer: LiveLocalizer,
    pub events: broadcast::Sender<AgentEvent>,
    pub keeper: Keeper,
    /// Bounds of the images sent as image blocks (`[paste] prompt_*`).
    pub prompt_limits: PromptImageLimits,
    /// The tab's document kind, read once when its agent started (its tools are that kind's).
    pub kind: DocumentKind,
    /// Where ended turns' quit or install go; `None` outside the stack (logged and dropped).
    pub after: Option<AfterTx>,
    /// Where the instruction texts are read, at each first or fine-tuning turn.
    pub instructions: InstructionSource,
}

/// What a tab's actor starts from.
pub(crate) struct ActorParts {
    /// The tab.
    pub tab: TabSession,
    /// Its surfaces.
    pub hub: Arc<SurfaceHub>,
    /// Where to reach its MCP tools.
    pub tools: ToolsAccess,
    /// The shared ACP connection.
    pub link: Link,
    /// The interface's current language.
    pub localizer: LiveLocalizer,
    /// The keeper of its conversations.
    pub keeper: Keeper,
    /// Bounds of the images sent as image blocks.
    pub prompt_limits: PromptImageLimits,
    /// The tab's document kind, the one its tools were built for.
    pub kind: DocumentKind,
    /// Where its ended turns' quit or install go; `None` outside the stack.
    pub after: Option<AfterTx>,
    /// Where the instruction texts are read.
    pub instructions: InstructionSource,
    /// What routes its turns; `None` when both targets are the same.
    pub routing: Option<Routing>,
}

impl Ctx {
    pub fn emit(&self, event: AgentEvent) {
        let _ = self.events.send(event);
    }

    /// Closes undo turn `turn`, whatever happened (synchronous lock: off the async thread).
    ///
    /// Its traces go to the hub before `TurnEnded` is emitted: its fallback receipt lists them.
    pub async fn end_turn(&self, turn: u32) {
        // The received-guide note belongs to the turn: every exit path ends here.
        self.hub.set_permission_note(None);
        let tab = self.tab.clone();
        match tokio::task::spawn_blocking(move || tab.with(Session::end_turn)).await {
            Ok(Ok(traces)) => self.hub.note_turn_traces(turn, traces),
            Ok(Err(e)) => {
                tracing::warn!(tab = %self.tab.tab(), error = %e.one_line(), "fin de tour : session introuvable");
            }
            Err(e) => tracing::warn!(tab = %self.tab.tab(), error = %e, "fin de tour : tâche interrompue"),
        }
    }
}

/// L'agent d'un onglet vu par l'hôte ; chaque méthode rend la main tout de suite.
#[derive(Debug, Clone)]
pub struct AgentHandle {
    tx: mpsc::UnboundedSender<Command>,
    events: broadcast::Sender<AgentEvent>,
}

impl AgentHandle {
    /// Starts the agent of tab `tab`, a tab of `kind`, in the current tokio runtime, with the
    /// embedded instructions (the stack's agents read the override folder too).
    ///
    /// The shared agent (`link`) is started on the first prompt. Its conversation
    /// goes through `keeper`. With `routing`, each turn runs on the target its router picks.
    /// Dropping every clone stops the actor (current turn cancelled, routes of its sessions
    /// forgotten).
    #[expect(
        clippy::too_many_arguments,
        reason = "each parameter is a distinct dependency of the actor; grouping them would add a type with no other use"
    )]
    pub fn spawn(
        tab: TabSession,
        hub: Arc<SurfaceHub>,
        tools: ToolsAccess,
        link: Link,
        localizer: LiveLocalizer,
        keeper: Keeper,
        prompt_limits: PromptImageLimits,
        kind: DocumentKind,
        routing: Option<Routing>,
    ) -> Self {
        let instructions = InstructionSource::Embedded;
        let after = None;
        Self::from_parts(ActorParts {
            tab,
            hub,
            tools,
            link,
            localizer,
            keeper,
            prompt_limits,
            kind,
            after,
            instructions,
            routing,
        })
    }

    /// The agent of a tab, from the parts its tools left ready.
    pub(crate) fn from_parts(parts: ActorParts) -> Self {
        let ActorParts { tab, hub, tools, link, localizer, keeper, prompt_limits, kind, after, instructions, routing } =
            parts;
        let (tx, rx) = mpsc::unbounded_channel();
        let (events, _) = broadcast::channel(256);
        let ctx = Ctx { tab, hub, localizer, events: events.clone(), keeper, prompt_limits, kind, after, instructions };
        let log = TurnLog::default();
        tokio::spawn(TabAgent { ctx, tools, link, routing, log, live: HashMap::new() }.run(rx));
        Self { tx, events }
    }

    /// Une consigne pour la conversation de l'onglet.
    pub fn prompt(&self, text: String, ui: AgentUi) {
        self.instruct(Instruction { text, ui, tune: false, attachments: Vec::new(), origin: TurnOrigin::Typed });
    }

    /// Une consigne, ordinaire ou de fine-tuning.
    pub(crate) fn instruct(&self, instruction: Instruction) {
        // Acteur arrêté (onglet fermé) : la consigne est sans objet.
        let _ = self.tx.send(Command::Prompt(instruction));
    }

    /// Arrête le tour en cours (`session/cancel`).
    pub fn cancel(&self) {
        // Acteur arrêté : plus rien à annuler.
        let _ = self.tx.send(Command::Cancel);
    }

    /// Nouvelle conversation : nouvelle session ACP au prochain prompt, fil effacé.
    pub fn new_conversation(&self) {
        // Acteur arrêté (onglet fermé) : plus de conversation à recommencer.
        let _ = self.tx.send(Command::NewConversation);
    }

    /// One more subscriber to the tab's agent events.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<AgentEvent> {
        self.events.subscribe()
    }
}

/// Ce qu'est devenue une session connue au premier prompt après le lancement de l'agent.
#[derive(Debug)]
enum Reopened {
    /// Reprise (`session/resume` ou `session/load`) : la conversation continue.
    Resumed(SessionId),
    /// Reprise non tentée : autre agent, ou agent qui ne sait rien reprendre.
    NotTried,
    /// Reprise tentée et refusée par l'agent (session inconnue de lui).
    Refused,
}

/// What a tab's ACP session is opened with: its working folder and tool server.
#[derive(Debug, Clone)]
struct Setup {
    /// The tab's working folder, the session's `cwd`.
    cwd: PathBuf,
    /// The tab's MCP tool server.
    tools: McpServer,
}

/// L'acteur de l'onglet.
struct TabAgent {
    ctx: Ctx,
    tools: ToolsAccess,
    /// The complex target's link, the stack's.
    link: Link,
    /// What routes the turns; `None`: every turn runs on `link`.
    routing: Option<Routing>,
    /// The turns since the agent started or the conversation was renewed; kept only when routed.
    log: TurnLog,
    /// Live ACP sessions: (link, agent launch, id), with the model the session told when it
    /// opened; a relaunched agent may reuse an id, and each link counts its launches.
    live: HashMap<(usize, u64, String), Option<String>>,
}

impl TabAgent {
    async fn run(mut self, mut rx: mpsc::UnboundedReceiver<Command>) {
        // Le fil relu est au hub avant le premier tour (numéros de tour après les leurs).
        self.ctx.keeper.restored().await;
        let mut next = None;
        loop {
            let cmd = match next.take() {
                Some(c) => c,
                None => match rx.recv().await {
                    Some(c) => c,
                    None => break,
                },
            };
            match cmd {
                Command::Cancel => self.ctx.hub.cancel_asks(),
                Command::NewConversation => self.new_conversation().await,
                Command::Prompt(instruction) => next = self.prompt(&mut rx, instruction).await,
            }
        }
        // `AgentHandle` lâché : un tour en cours a déjà reçu `session/cancel` (voir `turn`).
        self.forget_live();
        self.ctx.hub.cancel_asks();
    }

    /// New conversation: forgotten by the keeper (its thread too), with the routes of every
    /// session the tab opened and its turn log.
    async fn new_conversation(&mut self) {
        let _forgotten = self.ctx.keeper.forget().await;
        self.forget_live();
        self.log.clear();
        self.ctx.emit(AgentEvent::Conversation);
    }

    /// Forgets the route of every live session, on the link that opened it.
    fn forget_live(&mut self) {
        let simple = self.routing.as_ref().map(|r| &r.simple);
        for ((key, generation, id), _) in self.live.drain() {
            let link = simple.filter(|l| l.key() == key).unwrap_or(&self.link);
            link.forget(generation, SessionId::new(id));
        }
    }

    /// Joue un tour ; rend la consigne arrivée pendant le tour, à jouer ensuite.
    async fn prompt(&mut self, rx: &mut mpsc::UnboundedReceiver<Command>, instruction: Instruction) -> Option<Command> {
        // Le tour existe avant toute étape qui peut échouer (connexion, session) : son erreur s'y affiche.
        let n = self.ctx.hub.begin_turn_from(instruction.origin);
        self.ctx.emit(AgentEvent::UserText {
            turn: n,
            text: instruction.text.clone(),
            images: instruction.attachments.iter().filter_map(AttachmentRef::shown).collect(),
            documents: instruction.attachments.iter().filter_map(AttachmentRef::shown_document).collect(),
        });
        let lane =
            match crate::routing::route(&self.ctx, &self.link, self.routing.as_ref(), &self.log, (n, &instruction), rx)
                .await
            {
                Routed::Run(lane) => lane,
                Routed::Dropped(next) => return next,
            };
        let (lane, known, live) = self.connect(lane, n).await?;
        let link = lane.link.clone();
        let opened = match known {
            Some((id, _)) if self.live.contains_key(&(link.key(), live.generation, id.clone())) => {
                Ok((SessionId::new(id), false))
            }
            known => {
                // No working folder: the turn fails, never another folder in its place.
                let setup = match self.setup().await {
                    Ok(setup) => setup,
                    Err(e) => {
                        self.failed(n, &e);
                        return None;
                    }
                };
                self.open_or_reopen(&link, &live, n, known, &setup).await
            }
        };
        let (id, fresh) = match opened {
            Ok(x) => x,
            Err(e) => {
                self.request_failed(n, &live, e).await;
                return None;
            }
        };
        // A routed lane without a model of its own asks the session's back: on a shared session
        // the other lane may have switched it.
        let own = || self.live.get(&(link.key(), live.generation, id.0.to_string())).cloned().flatten();
        let wanted = if self.routing.is_some() { lane.model.or_else(own) } else { lane.model };
        self.ensure_model(&link, &live, &id, wanted).await;
        let agent = agent_label(&link, &live, &id);
        let prompting = || link.prompting(live.generation, &id);
        let images = live.caps.image;
        // The reply goes to the turn log: read from the tab's events, only when routed.
        let mut replies = self.routing.is_some().then(|| self.ctx.events.subscribe());
        let user = self.routing.is_some().then(|| instruction.text.clone());
        let (mut pending, outcome) = crate::turn::run(
            &self.ctx,
            &live.cx,
            rx,
            (n, id.clone()),
            instruction,
            lane.recap,
            fresh,
            images,
            agent,
            prompting,
        )
        .await;
        match outcome {
            Ok(usage) => {
                let usage = usage.as_ref();
                crate::usage_board::record_turn(&self.ctx, &link, (live.generation, &id), usage, lane.route).await;
                if let (Some(user), Some(replies)) = (user, replies.as_mut()) {
                    self.log.push(&lane.target, &user, &reply_of(replies, n));
                }
                // The one drain point of the turn's after-turn list: its reply is out. A tool's new
                // conversation joins the turn's own `Pending`, as the user's does.
                let (hub, after, tab) = (&self.ctx.hub, self.ctx.after.as_ref(), self.ctx.tab.tab());
                pending.new_conversation |=
                    crate::after_turn::drain_after_reply(hub, after, tab, n, !pending.cut).await;
            }
            // What the user sent during the failed turn still plays (t-1823).
            Err(e) => self.request_failed(n, &live, e).await,
        }
        if pending.new_conversation {
            self.new_conversation().await;
        }
        pending.prompt.map(Command::Prompt)
    }

    /// Connects the agent of `lane` for turn `n`, with the session it knows.
    ///
    /// A simple target that cannot start hands the turn to its complex lane, recorded as a
    /// fallback, and is given up for the app run (the user told once, in this turn); `None` when
    /// no agent could start (the error shows in the turn).
    async fn connect(&self, mut lane: Lane, n: u32) -> Option<(Lane, Option<(String, Option<String>)>, Live)> {
        loop {
            let known = self.known_session(&lane.link).await;
            // A simple target given up since this turn was routed (another tab's turn, maybe while
            // this one waited for its launch) is not launched again.
            let fallible = lane.instead.is_some();
            let given_up = || fallible && self.routing.as_ref().is_some_and(Routing::simple_unusable);
            let e = match lane.link.connect(given_up).await {
                Ok(Some(live)) => return Some((lane, known, live)),
                Ok(None) => {
                    tracing::debug!(tab = %self.ctx.tab.tab(), turn = n, "router: simple target given up meanwhile, turn goes complex");
                    if let Some(complex) = lane.instead.take() {
                        lane = *complex;
                    }
                    continue;
                }
                Err(e) => e,
            };
            let Some(complex) = lane.instead.take() else {
                self.connect_failed(n, &e);
                return None;
            };
            // The app quitting is no failure of the simple target.
            if lane.link.is_shut_down() {
                tracing::debug!(tab = %self.ctx.tab.tab(), turn = n, "router: simple target shut down, turn goes complex");
            } else if self.routing.as_ref().is_some_and(Routing::give_up_simple) {
                tracing::warn!(tab = %self.ctx.tab.tab(), turn = n, error = %e.one_line(), "router: simple target unusable, given up until restart");
                let text = self.ctx.localizer.current().tr("agent-simple-target-unusable");
                self.ctx.hub.turn_notice(n, &text);
            } else {
                tracing::info!(tab = %self.ctx.tab.tab(), turn = n, error = %e.one_line(), "router: simple target already given up, turn goes complex");
            }
            lane = *complex;
        }
    }

    /// The session known for the agent `link` runs now; `Starting` shows unless it is live.
    async fn known_session(&self, link: &Link) -> Option<(String, Option<String>)> {
        let agent = link.agent_id();
        let session = self.ctx.keeper.lookup(&agent).await;
        let current = link.current_generation();
        let alive = session
            .as_ref()
            .zip(current)
            .is_some_and(|((id, _), g)| self.live.contains_key(&(link.key(), g, id.clone())));
        if !alive {
            self.ctx.emit(AgentEvent::Status { state: AgentState::Starting });
        }
        session
    }

    /// The tab's ACP session for turn `turn`: resumed if `known` and the agent can, else a new one.
    ///
    /// Returns it and whether it is new.
    async fn open_or_reopen(
        &mut self,
        link: &Link,
        live: &Live,
        turn: u32,
        known: Option<(String, Option<String>)>,
        setup: &Setup,
    ) -> agent_client_protocol::Result<(SessionId, bool)> {
        let Some((id, agent)) = known else { return self.open(link, live, turn, setup).await.map(|id| (id, true)) };
        match self.reopen(link, live, (turn, &id), agent.as_deref(), setup).await? {
            Reopened::Resumed(id) => Ok((id, false)),
            Reopened::NotTried => self.open(link, live, turn, setup).await.map(|id| (id, true)),
            Reopened::Refused => {
                self.memory_lost(turn);
                self.open(link, live, turn, setup).await.map(|id| (id, true))
            }
        }
    }

    /// The conversation's working folder (the session's `cwd`) and tool server.
    ///
    /// The folder is the conversation's own, empty at first (`Session::agent_work_dir`), never the
    /// deck's folder nor the data folder: what sits next to a deck never configures the agent.
    /// Before each new, resumed or loaded session, the config names an earlier turn may have
    /// written there are removed (`AgentWorkDir::prepare`), once the session lock is released.
    async fn setup(&self) -> Result<Setup, AgentError> {
        let tab = self.ctx.tab.clone();
        let prepared = tokio::task::spawn_blocking(move || {
            tab.with(Session::agent_work_dir).and_then(|work| work).and_then(|work| work.prepare())
        });
        let cwd = match prepared.await {
            Ok(Ok(dir)) => dir,
            Ok(Err(source)) => return Err(WorkDirSnafu.into_error(source).into()),
            Err(source) => return Err(WorkDirTaskSnafu.into_error(source).into()),
        };
        let tools = McpServer::Http(
            McpServerHttp::new("oku-slides", self.tools.url.clone())
                .headers(vec![HttpHeader::new("Authorization", self.tools.authorization.clone())]),
        );
        Ok(Setup { cwd, tools })
    }

    /// Nouvelle session ACP de l'onglet, ouverte pour le tour `turn`.
    async fn open(
        &mut self,
        link: &Link,
        live: &Live,
        turn: u32,
        setup: &Setup,
    ) -> agent_client_protocol::Result<SessionId> {
        let request = NewSessionRequest::new(setup.cwd.clone()).mcp_servers(vec![setup.tools.clone()]);
        let r = live.cx.send_request(request).block_task().await?;
        self.adopt(link, live, (turn, &r.session_id), false, r.config_options.as_deref());
        Ok(r.session_id)
    }

    /// Asks session `id` of `link` for model `wanted`, if the agent offers it and the session
    /// uses another; `None` keeps the session's.
    ///
    /// A refusal is logged and the turn goes on with the session's model; the box shows it.
    async fn ensure_model(&mut self, link: &Link, live: &Live, id: &SessionId, wanted: Option<String>) {
        let Some(wanted) = wanted else { return };
        let board = link.models();
        let not_offered =
            || tracing::warn!(tab = %self.ctx.tab.tab(), model = %wanted, "modèle de l'agent non proposé");
        let (config_id, before) = match board.session(live.generation, id) {
            Some(o) if o.current == wanted => return,
            Some(o) if o.offers(&wanted) => (o.config_id, o.current),
            Some(_) => return not_offered(),
            // Its reply told no options: the offer of the agent's other sessions stands in.
            None => match board.offered() {
                Offered::Models(o) if o.offers(&wanted) => (o.config_id, o.current),
                Offered::Models(_) => return not_offered(),
                Offered::NoChoice | Offered::Unknown => return,
            },
        };
        let asked = SetSessionConfigOptionRequest::new(id.clone(), config_id, wanted.as_str());
        match tokio::time::timeout(MODEL_WITHIN, live.cx.send_request(asked).block_task()).await {
            Ok(Ok(r)) => {
                board.told(live.generation, id, model_options(&r.config_options));
                // A session whose own model was never told keeps the one it ran before the
                // switch: a lane without a model of its own asks it back.
                if let Some(own @ None) = self.live.get_mut(&(link.key(), live.generation, id.0.to_string())) {
                    *own = Some(before);
                }
            }
            Ok(Err(e)) => {
                tracing::warn!(tab = %self.ctx.tab.tab(), model = %wanted, error = %e, "modèle de l'agent refusé");
            }
            Err(_) => tracing::warn!(tab = %self.ctx.tab.tab(), model = %wanted, "modèle de l'agent sans réponse"),
        }
    }

    /// Reprend la session `id`, si l'agent le peut.
    ///
    /// Autre agent ou aucune capacité : reprise non tentée ; session inconnue de l'agent :
    /// reprise refusée. Dans les deux cas, le tour en ouvre une autre.
    async fn reopen(
        &mut self,
        link: &Link,
        live: &Live,
        (turn, id): (u32, &str),
        agent: Option<&str>,
        setup: &Setup,
    ) -> agent_client_protocol::Result<Reopened> {
        if agent != Some(link.agent_id().as_str()) || !(live.caps.resume || live.caps.load) {
            return Ok(Reopened::NotTried);
        }
        let id = SessionId::new(id.to_owned());
        let Setup { cwd, tools } = setup.clone();
        // La route n'est posée qu'après la réponse : le rejeu de `session/load` est ignoré
        // (et, s'il arrive après, par la garde de la route jusqu'au premier prompt).
        let asked = if live.caps.resume {
            live.cx
                .send_request(ResumeSessionRequest::new(id.clone(), cwd).mcp_servers(vec![tools]))
                .block_task()
                .await
                .map(|r| r.config_options)
        } else {
            live.cx
                .send_request(LoadSessionRequest::new(id.clone(), cwd).mcp_servers(vec![tools]))
                .block_task()
                .await
                .map(|r| r.config_options)
        };
        match asked {
            Ok(options) => {
                // Un rejeu tardif (agent non conforme) reste hors du tour jusqu'au premier prompt (t-612).
                self.adopt(link, live, (turn, &id), !live.caps.resume, options.as_deref());
                link.usage().resumed(live.generation, &id);
                Ok(Reopened::Resumed(id))
            }
            Err(e) if agent_client_protocol::is_incoming_transport_closed(&e) || live.closed.is_cancelled() => Err(e),
            Err(e) => {
                tracing::info!(tab = %self.ctx.tab.tab(), error = %e, "session de l'agent non reprise");
                Ok(Reopened::Refused)
            }
        }
    }

    /// Session `id` serves the tab from turn `turn`: routed, live, handed to the keeper.
    ///
    /// Its config `options` tell the models it offers. The keeper keeps it only if the turn is
    /// still in the thread (no new conversation meanwhile).
    fn adopt(
        &mut self,
        link: &Link,
        live: &Live,
        (turn, id): (u32, &SessionId),
        replaying: bool,
        options: Option<&[SessionConfigOption]>,
    ) {
        // A reply without options tells nothing: optional in ACP, it does not mean no choice.
        if let Some(options) = options {
            link.models().told(live.generation, id, model_options(options));
        }
        link.route(
            live.generation,
            id.clone(),
            Route {
                events: self.ctx.events.clone(),
                hub: self.ctx.hub.clone(),
                replaying: Arc::new(AtomicBool::new(replaying)),
            },
        );
        let key = id.0.to_string();
        let own = link.models().session(live.generation, id).map(|o| o.current);
        self.live.insert((link.key(), live.generation, key.clone()), own);
        self.ctx.keeper.send(Keep::Session { turn, id: key, agent: link.agent_id() });
    }

    /// L'agent a refusé de reprendre la conversation : une carte le dit dans le tour.
    ///
    /// Seulement après un refus (t-611) : un agent qui ne sait rien reprendre repart de zéro
    /// après chaque arrêt, la carte n'apprendrait rien de plus à chaque fois.
    fn memory_lost(&self, turn: u32) {
        let id = self.ctx.hub.next_id("note");
        let l = self.ctx.localizer.current();
        let text = l.tr("agent-memory-lost");
        if let Some(card) = oku_slides_session::agent::receipt::fallback(&id, &text, &[], &[], &l) {
            if !self.ctx.hub.show_static(turn, card) {
                tracing::debug!(turn, "carte « mémoire perdue » refusée : tour déjà clos");
            }
        } else {
            tracing::debug!("carte « mémoire perdue » vide : non montrée");
        }
    }

    /// Une requête du tour `turn` a échoué. Connexion finie : l'agent est arrêté ; la session
    /// reste connue du gardien (ses routes partent avec le lancement), elle sera reprise.
    /// Sinon l'agent a refusé la requête : erreur montrée, session gardée.
    async fn request_failed(&mut self, turn: u32, live: &Live, e: agent_client_protocol::Error) {
        if agent_client_protocol::is_incoming_transport_closed(&e) || live.closed.is_cancelled() {
            let _ = tokio::time::timeout(CLOSE_GRACE, live.closed.cancelled()).await;
            self.failed(turn, &StoppedSnafu { message: e.to_string() }.build().into());
        } else {
            self.failed(turn, &RequestSnafu { message: e.to_string() }.build().into());
        }
    }

    /// The complex agent could not start: the error shows in turn `n`, and an unusable agent
    /// says so to the tab (a simple target of its own falls back to it instead).
    fn connect_failed(&self, n: u32, e: &AgentError) {
        self.failed(n, e);
        // An open import dialog, which only the complex agent serves, says so without asking
        // again, in the same text as `Stack::availability`.
        if let Some(u) = e.unusable() {
            let unusable = Some(u.localize(&self.ctx.localizer.current()));
            self.ctx.emit(AgentEvent::Availability { unusable });
        }
    }

    /// Le tour `turn` a échoué : l'erreur s'affiche dans ce tour.
    fn failed(&self, turn: u32, e: &AgentError) {
        tracing::warn!(tab = %self.ctx.tab.tab(), error = %e.one_line(), "agent : échec");
        // A failed turn runs nothing it recorded.
        self.ctx.hub.drop_after_turn();
        self.ctx.hub.cancel_asks();
        let message = e.localize(&self.ctx.localizer.current());
        self.ctx.emit(AgentEvent::Error { turn, message, spoken: e.spoken() });
        self.ctx.emit(AgentEvent::idle());
    }
}

/// The agent the turn's knowledge stamps name: the preset, then ` / <model>` when session `id`
/// told its model; `None` for a link built without a preset.
fn agent_label(link: &Link, live: &Live, id: &SessionId) -> Option<String> {
    let preset = link.preset()?;
    Some(match link.models().session(live.generation, id) {
        Some(options) => format!("{preset} / {}", options.current),
        None => preset,
    })
}
