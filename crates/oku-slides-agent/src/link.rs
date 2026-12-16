//! La connexion ACP d'un agent, partagée par tous les onglets : un seul sous-processus,
//! lancé à la première demande et relancé après un arrêt ; notifications et
//! demandes de permission routées vers l'onglet de leur `SessionId`.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex, PoisonError};
use std::time::{Duration, Instant};

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::schema::v1::{
    ClientCapabilities, FileSystemCapabilities, InitializeRequest, RequestPermissionOutcome, RequestPermissionRequest,
    RequestPermissionResponse, SelectedPermissionOutcome, SessionId, SessionNotification, SessionUpdate,
};
use agent_client_protocol::{Agent, Client, ConnectionTo};
use oku_slides_mcp::SurfaceHub;
use oku_slides_platform::config::Target;
use oku_slides_platform::storage::Storage;
use oku_slides_session::Platform;
use sha2::{Digest, Sha256};
use snafu::IntoError;
use tokio::process::Child;
use tokio::sync::{Mutex, broadcast, mpsc, oneshot};
use tokio_util::compat::{TokioAsyncReadCompatExt, TokioAsyncWriteCompatExt};
use tokio_util::sync::CancellationToken;

use crate::choice::AgentChoice;
use crate::error::{
    AgentError, NoHttpSnafu, NotFoundSnafu, ProcessDirSnafu, ProcessDirTaskSnafu, SpawnSnafu, StoppedSnafu, Unusable,
};
use crate::events::from_update;
use crate::fulfilment_route::{FulfilmentRoute, FulfilmentUpdate};
use crate::permission::choice;
use crate::session_model::{ModelBoard, model_options};
use crate::stderr_tail::{StderrTail, forward};
use crate::usage_board::{UsageBoard, tells};
use crate::{AgentEvent, Launch};

/// Nom du client annoncé à l'agent.
const CLIENT_NAME: &str = "oku-slides";

/// La connexion vivante : à utiliser tant que `closed` n'est pas annulé.
#[derive(Debug, Clone)]
pub(crate) struct Live {
    pub cx: ConnectionTo<Agent>,
    /// Numéro du lancement : une session ACP ne vaut que pour le sien.
    pub generation: u64,
    /// Annulé quand la connexion est finie (arrêt de l'agent, pile lâchée).
    pub closed: CancellationToken,
    /// Ce que l'agent sait faire d'une session existante.
    pub caps: SessionCaps,
}

/// Ce que l'agent sait faire d'une session existante.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SessionCaps {
    /// `session/load` (rejoue l'historique).
    pub load: bool,
    /// `session/resume` (sans rejeu).
    pub resume: bool,
    /// `ContentBlock::Image` dans un prompt.
    pub image: bool,
}

/// The fingerprint of an agent: its preset id and its launch; the arguments never show in it.
///
/// Two presets with the same launch are two agents: each keeps its own session.
#[must_use]
pub fn agent_fingerprint(preset: &str, command: &str, args: &[String]) -> String {
    let mut h = Sha256::new();
    h.update(preset.as_bytes());
    h.update([0u8]);
    h.update(command.as_bytes());
    for a in args {
        h.update([0u8]);
        h.update(a.as_bytes());
    }
    hex::encode(h.finalize())
}

/// The role qualifying a simple target's fingerprint on a shared link.
const SIMPLE_ROLE: &str = "simple";

/// Où livrer ce qui arrive pour une session : le fil et les surfaces de son onglet.
#[derive(Debug, Clone)]
pub(crate) struct TabRoute {
    pub events: broadcast::Sender<AgentEvent>,
    pub hub: Arc<SurfaceHub>,
    /// Session reprise par `session/load` dont le premier `session/prompt` n'est pas parti :
    /// ce qui rejoue l'historique est ignoré (voir [`is_replay`]).
    pub replaying: Arc<AtomicBool>,
}

/// Where a session's traffic goes.
#[derive(Debug, Clone)]
pub(crate) enum Route {
    /// A tab's session.
    Tab(TabRoute),
    /// A fulfilment judge's session: never replayed, no turn, no hub.
    Fulfilment(FulfilmentRoute),
}

/// Une mise à jour qui rejoue l'historique d'une session (`session/load`).
///
/// ACP envoie le rejeu avant la réponse à `session/load`, quand la route n'est pas encore
/// posée ; un agent non conforme qui l'envoie après la ferait entrer dans le tour (t-612).
/// Les autres mises à jour (commandes disponibles, mode…) décrivent l'état de la session.
fn is_replay(update: &SessionUpdate) -> bool {
    matches!(
        update,
        SessionUpdate::UserMessageChunk(_)
            | SessionUpdate::AgentMessageChunk(_)
            | SessionUpdate::AgentThoughtChunk(_)
            | SessionUpdate::ToolCall(_)
            | SessionUpdate::ToolCallUpdate(_)
            | SessionUpdate::Plan(_)
    )
}

/// Routes par lancement et session : un agent relancé peut réutiliser un
/// identifiant de session, qui ne doit pas atteindre l'onglet d'un autre lancement.
/// Durée pendant laquelle un échec de lancement retenu rend l'agent inutilisable.
pub(crate) const FAILURE_TTL: Duration = Duration::from_secs(30);

/// Un échec de lancement retenu : sa date, sa raison.
#[derive(Debug)]
struct Failure {
    at: Instant,
    unusable: Unusable,
}

type Routes = Arc<StdMutex<HashMap<(u64, SessionId), Route>>>;

/// La connexion partagée, vue par les onglets ; lâcher le dernier clone
/// arrête l'agent.
#[derive(Debug, Clone)]
pub struct Link {
    inner: Arc<Inner>,
}

/// The launch, its preset and the model asked of its sessions.
#[derive(Debug, Clone)]
struct Current {
    launch: Launch,
    /// The agent preset id (an `[agent.presets]` key); `None`: a link built for tests.
    preset: Option<String>,
    /// The model value asked of each session (`session/set_config_option`); `None`: the agent's.
    model: Option<String>,
}

#[derive(Debug)]
struct Inner {
    /// Le lancement, son préréglage et son modèle : fixés à la création du lien.
    launch: Current,
    /// Le dernier échec de lancement qui rend l'agent inutilisable.
    ///
    /// Effacé par un lancement réussi, périmé après [`FAILURE_TTL`].
    failure: StdMutex<Option<Failure>>,
    state: Mutex<State>,
    routes: Routes,
    /// The models the sessions told, by launch and session.
    models: Arc<ModelBoard>,
    /// The cost the sessions told, by launch and session.
    usage: Arc<UsageBoard>,
    /// The last lines of the agent's stderr, from its current launch.
    stderr: StderrTail,
    /// Arrête la connexion courante quand `Inner` est lâché.
    shutdown: CancellationToken,
    /// Empties each launch's process folder (`Launch.process_dir`).
    storage: Storage,
}

#[derive(Debug, Default)]
struct State {
    live: Option<Live>,
    generation: u64,
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

impl Link {
    /// A link that launches nothing before the first [`Link::connect`]; sessions keep the agent's model.
    ///
    /// Without a preset id, its turns record no usage (tests).
    #[must_use]
    pub fn new(launch: Launch, storage: Storage) -> Self {
        Self::build(None, launch, None, storage)
    }

    /// The link of preset `preset`, asking each session for `model`.
    ///
    /// The model is used only if the agent offers it.
    #[must_use]
    pub fn for_preset(preset: &str, launch: Launch, model: Option<String>, storage: Storage) -> Self {
        Self::build(Some(preset.to_owned()), launch, model, storage)
    }

    /// The link of `target`'s preset with a process folder of its own, `process_dir` under the
    /// data folder: two agents may run at once. `None`, logged, when the target names no preset.
    pub(crate) fn own(platform: &Platform, target: &Target, process_dir: &str) -> Option<Link> {
        // The settings check each target names a preset: this is only a guard.
        let Some(preset) = platform.settings.agent.preset(&target.preset) else {
            tracing::warn!(preset = %target.preset, "agent: the target names no preset, not started");
            return None;
        };
        let launch = Launch {
            process_dir: platform.settings.paths.data().join(process_dir),
            ..AgentChoice::launch_of(preset, platform)
        };
        Some(Self::for_preset(&target.preset, launch, target.model.clone(), platform.storage.clone()))
    }

    fn build(preset: Option<String>, launch: Launch, model: Option<String>, storage: Storage) -> Self {
        let models = Arc::new(ModelBoard::default());
        Self {
            inner: Arc::new(Inner {
                launch: Current { launch, preset, model },
                failure: StdMutex::default(),
                state: Mutex::new(State::default()),
                routes: Routes::default(),
                models,
                usage: Arc::default(),
                stderr: StderrTail::new(oku_slides_platform::telemetry::home().map(str::to_owned)),
                shutdown: CancellationToken::new(),
                storage,
            }),
        }
    }

    /// Whether `other` is this link or one of its clones.
    #[must_use]
    pub(crate) fn shares(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// This link's identity, shared by its clones: each link counts its own launches.
    pub(crate) fn key(&self) -> usize {
        Arc::as_ptr(&self.inner) as usize
    }

    /// L'empreinte de l'agent lancé : une session ne se reprend qu'avec le même.
    #[must_use]
    pub fn agent_id(&self) -> String {
        let launch = &self.inner.launch.launch;
        agent_fingerprint(self.inner.launch.preset.as_deref().unwrap_or_default(), &launch.command, &launch.args)
    }

    /// The fingerprint a simple target sharing this link keeps its own session under.
    ///
    /// Different from [`Self::agent_id`], so each target of one agent resumes only its own
    /// session: the hash of the role and the agent's fingerprint, not of a command.
    pub(crate) fn simple_agent_id(&self) -> String {
        agent_fingerprint(SIMPLE_ROLE, &self.agent_id(), &[])
    }

    /// The model asked of each session of the agent; `None`: the agent's own.
    pub(crate) fn wanted_model(&self) -> Option<String> {
        self.inner.launch.model.clone()
    }

    /// The models told by the sessions, shared with the tab actors.
    pub(crate) fn models(&self) -> &ModelBoard {
        &self.inner.models
    }

    /// The preset id of the agent; `None`: a link built for tests.
    pub(crate) fn preset(&self) -> Option<String> {
        self.inner.launch.preset.clone()
    }

    /// The cost told by the sessions, shared with the tab actors.
    pub(crate) fn usage(&self) -> &UsageBoard {
        &self.inner.usage
    }

    /// The last lines (at most 40) the agent wrote to stderr since its last launch, `~` for home.
    #[must_use]
    pub fn stderr_tail(&self) -> Vec<String> {
        self.inner.stderr.lines()
    }

    /// Pourquoi le dernier lancement de l'agent courant a échoué, s'il le rend inutilisable.
    ///
    /// Programme non lançable ou agent sans MCP en HTTP, depuis moins de [`FAILURE_TTL`] ;
    /// jamais un arrêt, ni un programme introuvable (revérifié en direct par la pile).
    pub(crate) fn failure(&self) -> Option<Unusable> {
        let failure = self.inner.failure.lock().unwrap_or_else(PoisonError::into_inner);
        failure.as_ref().filter(|f| f.at.elapsed() < FAILURE_TTL).map(|f| f.unusable.clone())
    }

    /// Retient l'issue d'un lancement : son échec, ou rien après un succès.
    fn remember(&self, failure: Option<Unusable>) {
        self.remember_at(failure, Instant::now());
    }

    /// Comme `remember`, l'échec daté de `at` ; un programme introuvable n'est pas retenu.
    pub(crate) fn remember_at(&self, failure: Option<Unusable>, at: Instant) {
        let failure =
            failure.filter(|u| !matches!(u, Unusable::NotFound { .. })).map(|unusable| Failure { at, unusable });
        *self.inner.failure.lock().unwrap_or_else(PoisonError::into_inner) = failure;
    }

    /// The live launch, if any; `None` also during a launch (lock taken).
    pub(crate) fn current_generation(&self) -> Option<u64> {
        let state = self.inner.state.try_lock().ok()?;
        state.live.as_ref().filter(|l| !l.closed.is_cancelled()).map(|l| l.generation)
    }

    /// Whether the link was shut down for good (`shutdown`, the app's end).
    pub(crate) fn is_shut_down(&self) -> bool {
        self.inner.shutdown.is_cancelled()
    }

    /// The current connection, or a new one (child launched, handshake done) if the last ended.
    ///
    /// `Ok(None)` when `skip` holds once the link is free: a caller that waited for another's
    /// launch gives up without launching again.
    pub(crate) async fn connect(&self, skip: impl Fn() -> bool) -> Result<Option<Live>, AgentError> {
        let mut state = self.inner.state.lock().await;
        if skip() {
            return Ok(None);
        }
        // Arrêtée pour de bon (`shutdown`) : plus aucun lancement.
        if self.inner.shutdown.is_cancelled() {
            return Err(StoppedSnafu { message: "shut down".to_owned() }.build().into());
        }
        if let Some(live) = &state.live
            && !live.closed.is_cancelled()
        {
            return Ok(Some(live.clone()));
        }
        state.live = None;
        state.generation += 1;
        match self.launch(state.generation, self.inner.launch.launch.clone()).await {
            Ok(live) => {
                self.remember(None);
                state.live = Some(live.clone());
                Ok(Some(live))
            }
            Err(e) => {
                if let Some(unusable) = e.unusable() {
                    self.remember(Some(unusable));
                }
                Err(e)
            }
        }
    }

    /// Arrête l'agent pour de bon (fin de l'app) : le sous-processus est tué,
    /// aucun autre ne sera lancé. Attend la fin de la connexion au plus
    /// `within` ; un lancement en cours n'est pas attendu (sa poignée de main
    /// s'interrompt, et son sous-processus avec).
    pub async fn shutdown(&self, within: Duration) {
        self.inner.shutdown.cancel();
        let live = self.inner.state.try_lock().ok().and_then(|s| s.live.clone());
        if let Some(live) = live
            && tokio::time::timeout(within, live.closed.cancelled()).await.is_err()
        {
            tracing::warn!(generation = live.generation, "agent pas arrêté à temps");
        }
    }

    /// Livre à `route` ce qui arrive pour la session `id` du lancement `generation`.
    pub(crate) fn route(&self, generation: u64, id: SessionId, route: Route) {
        self.inner.routes.lock().unwrap_or_else(PoisonError::into_inner).insert((generation, id), route);
    }

    /// Le premier `session/prompt` de la session `id` part : fin de son rejeu.
    pub(crate) fn prompting(&self, generation: u64, id: &SessionId) {
        if let Some(route) =
            self.inner.routes.lock().unwrap_or_else(PoisonError::into_inner).get(&(generation, id.clone()))
            && let Route::Tab(tab) = route
        {
            tab.replaying.store(false, Ordering::Release);
        }
    }

    /// Routes judge session `id` of launch `generation` to the receiver returned.
    pub(crate) fn watch_fulfilment(&self, generation: u64, id: SessionId) -> mpsc::UnboundedReceiver<FulfilmentUpdate> {
        let (route, rx) = FulfilmentRoute::new();
        self.route(generation, id, Route::Fulfilment(route));
        rx
    }

    /// Hands `n` to its route as if launch `generation` sent it.
    #[cfg(test)]
    pub(crate) fn notify(&self, generation: u64, n: SessionNotification) {
        on_notification(&self.inner.routes, &self.inner.models, &self.inner.usage, generation, n);
    }

    /// Whether session `id` of launch `generation` is routed.
    #[cfg(test)]
    pub(crate) fn routed(&self, generation: u64, id: &SessionId) -> bool {
        self.inner.routes.lock().unwrap_or_else(PoisonError::into_inner).contains_key(&(generation, id.clone()))
    }

    /// Oublie la session `id` du lancement `generation` : ce qui arrive encore
    /// pour elle est ignoré ; la même session d'un autre lancement reste routée.
    pub(crate) fn forget(&self, generation: u64, id: SessionId) {
        self.inner.models.forget(generation, &id);
        self.inner.usage.forget(generation, &id);
        self.inner.routes.lock().unwrap_or_else(PoisonError::into_inner).remove(&(generation, id));
    }

    /// Lance l'agent `launch` et attend sa poignée de main, au plus `ready_within` ;
    /// `shutdown` l'interrompt et arrêtera la connexion.
    async fn launch(&self, generation: u64, launch: Launch) -> Result<Live, AgentError> {
        let Launch { command, args, ready_within, path, process_dir } = launch;
        // Never the app's own folder (the repository in `just dev`): some agents read config there.
        // Emptied at each launch: what an earlier agent wrote there never configures this one.
        let (dir, storage) = (process_dir.clone(), self.inner.storage.clone());
        match tokio::task::spawn_blocking(move || storage.delete_dir(&dir).and_then(|()| storage.create_dir_all(&dir)))
            .await
        {
            Ok(Ok(())) => {}
            Ok(Err(source)) => return Err(ProcessDirSnafu { path: process_dir }.into_error(source).into()),
            Err(source) => return Err(ProcessDirTaskSnafu.into_error(source).into()),
        }
        let path = match path {
            // The login shell's `PATH` may still be resolving (a few seconds at most).
            Some(path) => match tokio::task::spawn_blocking(move || path.get().map(OsStr::to_owned)).await {
                Ok(path) => path,
                Err(e) => {
                    tracing::warn!(error = %e, "PATH de l'agent non lu : celui du processus");
                    None
                }
            },
            None => None,
        };
        // A new launch: the previous agent's stderr says nothing of this one, even if it fails to spawn.
        let launch_tail = self.inner.stderr.begin();
        let mut command_line = tokio::process::Command::new(&command);
        // With `PATH` set, the program is looked up in it too, not in the process's.
        if let Some(path) = &path {
            command_line.env("PATH", path);
        }
        let mut child = command_line
            .args(&args)
            .current_dir(&process_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|source| match source.kind() {
                std::io::ErrorKind::NotFound => NotFoundSnafu { command: command.clone() }.into_error(source),
                _ => SpawnSnafu { command: command.clone() }.into_error(source),
            })?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(StoppedSnafu { message: "no stdio".to_owned() }.build().into());
        };
        // Every byte still reaches the app's stderr (tokio's: no runtime worker blocks on it);
        // the tail keeps the last lines of this launch.
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(forward(stderr, tokio::io::stderr(), self.inner.stderr.clone(), launch_tail));
        }
        tracing::info!(command = %command, generation, "agent lancé");
        let transport = crate::wire::transport(stdin.compat_write(), stdout.compat(), generation);
        let (ready_tx, ready_rx) = oneshot::channel();
        let serving = Serving {
            routes: self.inner.routes.clone(),
            models: self.inner.models.clone(),
            usage: self.inner.usage.clone(),
            stop: self.inner.shutdown.clone(),
            closed: CancellationToken::new(),
            generation,
        };
        // Until the handshake answers, a dropped launch (a judgement past its deadline) or a failed
        // one drops the task, and the subprocess with it (`kill_on_drop`): never an orphan agent.
        let mut serving = AbortOnDrop(Some(tokio::spawn(serving.run(transport, child, ready_tx)).abort_handle()));
        match tokio::time::timeout(ready_within, ready_rx).await {
            Ok(Ok(Ok(live))) => {
                serving.0 = None;
                Ok(live)
            }
            Ok(Ok(Err(e))) => Err(e),
            Ok(Err(_)) => Err(StoppedSnafu { message: "connection ended before handshake".to_owned() }.build().into()),
            Err(_) => {
                tracing::warn!(command = %command, generation, "agent pas prêt à temps");
                Err(StoppedSnafu { message: "not ready in time".to_owned() }.build().into())
            }
        }
    }
}

/// Aborts a launch's serving task when dropped, unless taken out.
struct AbortOnDrop(Option<tokio::task::AbortHandle>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        if let Some(task) = self.0.take() {
            task.abort();
        }
    }
}

/// Files a notification in the open turn of its session.
///
/// `n` comes from connection `generation`. The agent sends a turn's
/// updates before returning its response, on the same connection; outside a turn, or replayed
/// after `session/load`, it is ignored. A routed session's new config options are told to
/// `models`, and its cost to `usage`, in or out of a turn, unless replayed.
fn on_notification(routes: &Routes, models: &ModelBoard, usage: &UsageBoard, generation: u64, n: SessionNotification) {
    tracing::trace!(?n, "acp");
    let route = routes.lock().unwrap_or_else(PoisonError::into_inner).get(&(generation, n.session_id.clone())).cloned();
    // A judge session is never replayed: what it tells always counts.
    let replaying = route.as_ref().map(|r| match r {
        Route::Tab(tab) => tab.replaying.load(Ordering::Acquire),
        Route::Fulfilment(_) => false,
    });
    match &n.update {
        SessionUpdate::ConfigOptionUpdate(update) => {
            if tells(replaying, &n.session_id, "options") {
                models.told(generation, &n.session_id, model_options(&update.config_options));
            }
            return;
        }
        SessionUpdate::UsageUpdate(update) => {
            if tells(replaying, &n.session_id, "cost") {
                usage.told(generation, &n.session_id, update.cost.as_ref());
            }
            return;
        }
        _ => {}
    }
    match route {
        Some(Route::Fulfilment(judge)) => judge.deliver(&n.update),
        Some(Route::Tab(_)) if replaying == Some(true) && is_replay(&n.update) => {
            tracing::debug!(session = ?n.session_id, "rejeu après session/load : ignoré");
        }
        Some(Route::Tab(TabRoute { events, hub, .. })) => {
            if let Some(turn) = hub.turn() {
                if let Some(event) = from_update(turn, n.update) {
                    let _ = events.send(event);
                }
            } else {
                tracing::debug!(session = ?n.session_id, "mise à jour hors tour : ignorée");
            }
        }
        None => tracing::debug!(session = ?n.session_id, "notification d'une session inconnue"),
    }
}

/// Ce que la tâche de la connexion garde.
struct Serving {
    routes: Routes,
    models: Arc<ModelBoard>,
    usage: Arc<UsageBoard>,
    /// Arrête la connexion : fin de l'app.
    stop: CancellationToken,
    closed: CancellationToken,
    generation: u64,
}

impl Serving {
    /// Sert la connexion jusqu'à l'arrêt de l'agent ou de la pile ; rend la
    /// connexion prête (ou l'échec de la poignée de main) par `ready`.
    async fn run(
        self,
        transport: impl agent_client_protocol::ConnectTo<Client> + 'static,
        mut child: Child,
        ready: oneshot::Sender<Result<Live, AgentError>>,
    ) {
        let Self { routes, models, usage, stop, closed, generation } = self;
        let result = Client
            .builder()
            .name(CLIENT_NAME)
            .on_receive_notification(
                {
                    let (routes, models, usage) = (routes.clone(), models.clone(), usage.clone());
                    async move |n: SessionNotification, _cx: ConnectionTo<Agent>| {
                        on_notification(&routes, &models, &usage, generation, n);
                        Ok(())
                    }
                },
                agent_client_protocol::on_receive_notification!(),
            )
            .on_receive_request(
                {
                    let routes = routes.clone();
                    async move |req: RequestPermissionRequest, responder, cx: ConnectionTo<Agent>| {
                        let route = routes
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .get(&(generation, req.session_id.clone()))
                            .cloned();
                        // Attendre l'utilisateur hors de la boucle de réception.
                        cx.spawn(async move {
                            let outcome = match route {
                                Some(Route::Tab(tab)) => permission(&tab.hub, &req).await,
                                // A judge has no tool: never asked of the user, and its judgement fails.
                                Some(Route::Fulfilment(judge)) => {
                                    judge.tool_call();
                                    RequestPermissionOutcome::Cancelled
                                }
                                None => {
                                    tracing::debug!(session = ?req.session_id, "permission d'une session inconnue");
                                    RequestPermissionOutcome::Cancelled
                                }
                            };
                            responder.respond(RequestPermissionResponse::new(outcome))
                        })
                    }
                },
                agent_client_protocol::on_receive_request!(),
            )
            .connect_with(transport, {
                let closed = closed.clone();
                async move |cx: ConnectionTo<Agent>| {
                    let shaken = tokio::select! {
                        r = handshake(&cx) => r,
                        // Fin de l'app pendant la poignée de main :
                        // le sous-processus part avec la tâche.
                        () = stop.cancelled() => {
                            let _ = ready.send(Err(StoppedSnafu { message: "stopped".to_owned() }.build().into()));
                            return Ok(());
                        }
                    };
                    let caps = match shaken {
                        Ok(Some(caps)) => caps,
                        Ok(None) => {
                            let _ = ready.send(Err(NoHttpSnafu.build().into()));
                            return Ok(());
                        }
                        Err(e) => {
                            let _ = ready.send(Err(StoppedSnafu { message: e.to_string() }.build().into()));
                            return Ok(());
                        }
                    };
                    let _ = ready.send(Ok(Live { cx: cx.clone(), generation, closed: closed.clone(), caps }));
                    tokio::select! {
                        () = cx.incoming_closed() => {}
                        _ = child.wait() => {}
                        // Fin de l'app. Tué tout de suite, avant `closed` :
                        // `Link::shutdown` n'attend que lui.
                        () = stop.cancelled() => {
                            if let Err(e) = child.start_kill() {
                                tracing::debug!(generation, error = %e, "agent déjà arrêté");
                            }
                        }
                    }
                    // Avant la fin du pilote : les requêtes encore en cours
                    // échoueront avec `closed` déjà annulé (arrêt, pas refus).
                    closed.cancel();
                    Ok(())
                }
            })
            .await;
        match result {
            Ok(()) => tracing::info!(generation, "agent arrêté"),
            Err(e) => tracing::warn!(generation, error = %e, "agent arrêté"),
        }
        closed.cancel();
        routes.lock().unwrap_or_else(PoisonError::into_inner).retain(|(g, _), _| *g != generation);
        models.forget_generation(generation);
        usage.forget_generation(generation);
    }
}

/// Poignée de main ; `None` si l'agent ne sait pas joindre les outils MCP en HTTP.
async fn handshake(cx: &ConnectionTo<Agent>) -> agent_client_protocol::Result<Option<SessionCaps>> {
    let caps = ClientCapabilities::new()
        .fs(FileSystemCapabilities::new().read_text_file(false).write_text_file(false))
        .terminal(false);
    let init =
        cx.send_request(InitializeRequest::new(ProtocolVersion::V1).client_capabilities(caps)).block_task().await?;
    let caps = &init.agent_capabilities;
    Ok(caps.mcp_capabilities.http.then(|| SessionCaps {
        load: caps.load_session,
        resume: caps.session_capabilities.resume.is_some(),
        image: caps.prompt_capabilities.image,
    }))
}

/// La réponse de l'utilisateur, demandée dans les surfaces de l'onglet.
async fn permission(hub: &SurfaceHub, req: &RequestPermissionRequest) -> RequestPermissionOutcome {
    let title = req.tool_call.fields.title.clone().unwrap_or_default();
    let choices: Vec<_> = req.options.iter().map(choice).collect();
    match hub.permission(&title, &choices).await.and_then(|i| req.options.get(i)) {
        Some(o) => RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(o.option_id.clone())),
        None => RequestPermissionOutcome::Cancelled,
    }
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod link_tests;
