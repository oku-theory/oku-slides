//! La connexion ACP partagée par tous les onglets : un seul sous-processus,
//! lancé à la première demande et relancé après un arrêt ou un changement
//! d'agent ([`Link::switch`]) ; notifications et
//! demandes de permission routées vers l'onglet de leur `SessionId`.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex, PoisonError};
use std::time::{Duration, Instant};

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::schema::v1::{
    ClientCapabilities, CloseSessionRequest, FileSystemCapabilities, InitializeRequest, NewSessionRequest,
    RequestPermissionOutcome, RequestPermissionRequest, RequestPermissionResponse, SelectedPermissionOutcome,
    SessionId, SessionNotification, SessionUpdate,
};
use agent_client_protocol::{Agent, Client, ConnectionTo};
use oku_slides_mcp::SurfaceHub;
use oku_slides_platform::storage::Storage;
use sha2::{Digest, Sha256};
use snafu::IntoError;
use tokio::process::Child;
use tokio::sync::{Mutex, broadcast, oneshot, watch};
use tokio_util::compat::{TokioAsyncReadCompatExt, TokioAsyncWriteCompatExt};
use tokio_util::sync::CancellationToken;

use crate::error::{
    AgentError, NoHttpSnafu, NotFoundSnafu, ProcessDirSnafu, ProcessDirTaskSnafu, SpawnSnafu, StoppedSnafu, Unusable,
};
use crate::events::from_update;
use crate::permission::choice;
use crate::session_model::{ModelBoard, Offered, model_options};
use crate::stderr_tail::{StderrTail, forward};
use crate::usage_board::{UsageBoard, tells};
use crate::{AgentEvent, Launch};

/// Beyond this, the session opened only to list models goes unanswered: the box waits for a prompt.
const LISTING_WITHIN: Duration = Duration::from_secs(30);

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
    /// Époque du lancement (voir [`Link::switch`]) : d'une autre, la connexion est périmée.
    pub epoch: u64,
    /// Arrête cette connexion (agent changé) ; enfant de l'arrêt de l'app.
    pub stop: CancellationToken,
}

/// Ce que l'agent sait faire d'une session existante.
#[derive(Debug, Clone, Copy, Default)]
#[expect(clippy::struct_excessive_bools, reason = "independent ACP capability flags, not a state machine")]
pub(crate) struct SessionCaps {
    /// `session/load` (rejoue l'historique).
    pub load: bool,
    /// `session/resume` (sans rejeu).
    pub resume: bool,
    /// `ContentBlock::Image` dans un prompt.
    pub image: bool,
    /// `session/close` (frees a session the host no longer uses).
    pub close: bool,
}

/// Empreinte d'un lancement d'agent : ses arguments ne sont jamais écrits en clair.
#[must_use]
pub fn agent_fingerprint(command: &str, args: &[String]) -> String {
    let mut h = Sha256::new();
    h.update(command.as_bytes());
    for a in args {
        h.update([0u8]);
        h.update(a.as_bytes());
    }
    hex::encode(h.finalize())
}

/// Où livrer ce qui arrive pour une session : le fil et les surfaces de son onglet.
#[derive(Debug, Clone)]
pub(crate) struct Route {
    pub events: broadcast::Sender<AgentEvent>,
    pub hub: Arc<SurfaceHub>,
    /// Session reprise par `session/load` dont le premier `session/prompt` n'est pas parti :
    /// ce qui rejoue l'historique est ignoré (voir [`is_replay`]).
    pub replaying: Arc<AtomicBool>,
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

/// Un échec de lancement retenu : son époque, sa date, sa raison.
#[derive(Debug)]
struct Failure {
    epoch: u64,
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

/// The current launch, its epoch and the model asked of its sessions.
#[derive(Debug, Clone)]
struct Current {
    launch: Launch,
    epoch: u64,
    /// The agent preset id (an `[agent.presets]` key); `None`: a link built for tests.
    preset: Option<String>,
    /// The model value asked of each session (`session/set_config_option`); `None`: the agent's.
    model: Option<String>,
}

#[derive(Debug)]
struct Inner {
    /// Le lancement courant, son époque et son modèle ; `switch` change les trois ensemble.
    launch: StdMutex<Current>,
    /// Le jeton `stop` de la connexion vivante ou en cours de lancement : `switch` l'annule.
    current_stop: StdMutex<Option<CancellationToken>>,
    /// Le dernier échec de lancement qui rend l'agent inutilisable.
    ///
    /// Effacé par un lancement réussi et par `switch`, périmé après [`FAILURE_TTL`].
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

    fn build(preset: Option<String>, launch: Launch, model: Option<String>, storage: Storage) -> Self {
        let models = Arc::new(ModelBoard::default());
        models.launched(0, preset.as_deref(), &agent_fingerprint(&launch.command, &launch.args));
        Self {
            inner: Arc::new(Inner {
                launch: StdMutex::new(Current { launch, epoch: 0, preset, model }),
                current_stop: StdMutex::default(),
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

    /// L'empreinte de l'agent lancé : une session ne se reprend qu'avec le même.
    #[must_use]
    pub fn agent_id(&self) -> String {
        let (launch, _) = self.launch_now();
        agent_fingerprint(&launch.command, &launch.args)
    }

    /// Le lancement courant et son époque, copiés sous le verrou.
    fn launch_now(&self) -> (Launch, u64) {
        let current = self.inner.launch.lock().unwrap_or_else(PoisonError::into_inner);
        (current.launch.clone(), current.epoch)
    }

    /// The model asked of each session of the current agent; `None`: the agent's own.
    pub(crate) fn wanted_model(&self) -> Option<String> {
        self.inner.launch.lock().unwrap_or_else(PoisonError::into_inner).model.clone()
    }

    /// Asks `model` of the current agent's sessions, from their next prompt; `None`: the agent's.
    pub(crate) fn set_wanted_model(&self, model: Option<String>) {
        self.inner.launch.lock().unwrap_or_else(PoisonError::into_inner).model = model;
    }

    /// What the current agent's sessions told about models.
    pub(crate) fn offered_models(&self) -> Offered {
        self.inner.models.offered(self.launch_now().1)
    }

    /// Launches the current agent if needed and opens a session only to read its models.
    ///
    /// Once per launch epoch, and only while that epoch told none: the box lists them before any
    /// prompt. The session runs in the process folder, without tools, and is never prompted.
    pub(crate) async fn list_models(&self) {
        let (launch, epoch) = self.launch_now();
        if !self.inner.models.claim_listing(epoch) {
            return;
        }
        let models = &self.inner.models;
        let live = match self.connect().await {
            Ok(live) if live.epoch == epoch => live,
            // Switched meanwhile: this launch's folder is not the new agent's; it lists on its own.
            Ok(_) => return models.release_listing(epoch),
            Err(e) => {
                // The box shows the failure as for a prompt (`failure`); reopening it retries.
                models.release_listing(epoch);
                return tracing::info!(error = %snafu::Report::from_error(&e), "modèles : agent non lancé");
            }
        };
        let request = NewSessionRequest::new(launch.process_dir);
        let r = match tokio::time::timeout(LISTING_WITHIN, live.cx.send_request(request).block_task()).await {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => {
                models.release_listing(epoch);
                return tracing::info!(error = %e, "modèles : session refusée");
            }
            Err(_) => {
                models.release_listing(epoch);
                return tracing::info!("modèles : session sans réponse");
            }
        };
        // A reply without options tells nothing: optional in ACP, it does not mean no choice.
        if let Some(options) = r.config_options {
            models.told(live.generation, live.epoch, &r.session_id, model_options(&options));
        }
        models.forget(live.generation, &r.session_id);
        if live.caps.close {
            let close = live.cx.send_request(CloseSessionRequest::new(r.session_id)).block_task();
            match tokio::time::timeout(LISTING_WITHIN, close).await {
                Ok(Ok(_)) => {}
                Ok(Err(e)) => tracing::info!(error = %e, "modèles : session non fermée"),
                Err(_) => tracing::info!("modèles : fermeture sans réponse"),
            }
        }
    }

    /// The models told by the sessions, shared with the tab actors.
    pub(crate) fn models(&self) -> &ModelBoard {
        &self.inner.models
    }

    /// The preset id of the current agent; `None`: a link built for tests.
    pub(crate) fn preset(&self) -> Option<String> {
        self.inner.launch.lock().unwrap_or_else(PoisonError::into_inner).preset.clone()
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

    /// Advances each time [`Link::offered_models`] may show something else.
    pub(crate) fn models_revision(&self) -> watch::Receiver<u64> {
        self.inner.models.subscribe()
    }

    /// L'époque du lancement : elle avance à chaque [`Link::switch`].
    #[cfg(test)]
    pub(crate) fn launch_epoch(&self) -> u64 {
        self.launch_now().1
    }

    /// Switches agent: the next [`Link::connect`] launches `launch` of preset `preset`, using `model`.
    ///
    /// The live connection stops at once (its turns fail as on any stop); a launch in progress is
    /// interrupted, and `connect` relaunches right away with `launch`. Nothing launches after
    /// `shutdown`.
    pub fn switch(&self, preset: &str, launch: Launch, model: Option<String>) {
        {
            let mut current = self.inner.launch.lock().unwrap_or_else(PoisonError::into_inner);
            let agent = agent_fingerprint(&launch.command, &launch.args);
            current.launch = launch;
            current.epoch += 1;
            current.preset = Some(preset.to_owned());
            current.model = model;
            // Under the launch lock: the board never sees an epoch without its agent.
            self.inner.models.launched(current.epoch, Some(preset), &agent);
        }
        // L'échec de l'agent précédent ne dit rien du nouveau.
        *self.inner.failure.lock().unwrap_or_else(PoisonError::into_inner) = None;
        if let Some(stop) = self.inner.current_stop.lock().unwrap_or_else(PoisonError::into_inner).take() {
            stop.cancel();
        }
        tracing::info!("agent changé");
    }

    /// Pourquoi le dernier lancement de l'agent courant a échoué, s'il le rend inutilisable.
    ///
    /// Programme non lançable ou agent sans MCP en HTTP, depuis moins de [`FAILURE_TTL`] ;
    /// jamais un arrêt, ni un programme introuvable (revérifié en direct par la pile).
    pub(crate) fn failure(&self) -> Option<Unusable> {
        let epoch = self.launch_now().1;
        let failure = self.inner.failure.lock().unwrap_or_else(PoisonError::into_inner);
        failure.as_ref().filter(|f| f.epoch == epoch && f.at.elapsed() < FAILURE_TTL).map(|f| f.unusable.clone())
    }

    /// Retient l'issue d'un lancement de l'époque `epoch` : son échec, ou rien après un succès.
    fn remember(&self, epoch: u64, failure: Option<Unusable>) {
        self.remember_at(epoch, failure, Instant::now());
    }

    /// Comme `remember`, l'échec daté de `at` ; un programme introuvable n'est pas retenu.
    pub(crate) fn remember_at(&self, epoch: u64, failure: Option<Unusable>, at: Instant) {
        let failure =
            failure.filter(|u| !matches!(u, Unusable::NotFound { .. })).map(|unusable| Failure { epoch, at, unusable });
        *self.inner.failure.lock().unwrap_or_else(PoisonError::into_inner) = failure;
    }

    /// The live launch of the current agent, if any; `None` also during a launch (lock taken)
    /// and right after a switch, before the old connection ends.
    pub(crate) fn current_generation(&self) -> Option<u64> {
        let epoch = self.launch_now().1;
        let state = self.inner.state.try_lock().ok()?;
        state.live.as_ref().filter(|l| !l.closed.is_cancelled() && l.epoch == epoch).map(|l| l.generation)
    }

    /// La connexion courante, ou une nouvelle (sous-processus lancé et
    /// poignée de main faite) si la précédente est finie ou d'un autre agent.
    pub(crate) async fn connect(&self) -> Result<Live, AgentError> {
        let mut state = self.inner.state.lock().await;
        loop {
            // Arrêtée pour de bon (`shutdown`) : plus aucun lancement.
            if self.inner.shutdown.is_cancelled() {
                return Err(StoppedSnafu { message: "shut down".to_owned() }.build().into());
            }
            let (launch, epoch) = self.launch_now();
            if let Some(live) = &state.live {
                if !live.closed.is_cancelled() && live.epoch == epoch {
                    return Ok(live.clone());
                }
                // D'une autre époque : l'agent a été changé, celui-ci s'arrête.
                live.stop.cancel();
            }
            state.live = None;
            state.generation += 1;
            // Posé avant la poignée de main : `switch` interrompt aussi un lancement en cours.
            let stop = self.inner.shutdown.child_token();
            *self.inner.current_stop.lock().unwrap_or_else(PoisonError::into_inner) = Some(stop.clone());
            // Un `switch` entre `launch_now` et la ligne ci-dessus a arrêté le jeton précédent, pas
            // celui-ci : l'époque relue le voit (`switch` la change avant de prendre le jeton).
            if self.launch_now().1 != epoch {
                stop.cancel();
                continue;
            }
            match self.launch(state.generation, launch, epoch, stop).await {
                // Changé pendant la poignée de main : on repasse par le haut de la boucle.
                Ok(live) => {
                    self.remember(epoch, None);
                    state.live = Some(live);
                }
                // Lancement interrompu ou raté après une bascule : on tente le nouvel agent.
                Err(e) if self.launch_now().1 != epoch => {
                    tracing::debug!(error = %e, "lancement abandonné : agent changé");
                }
                Err(e) => {
                    if let Some(unusable) = e.unusable() {
                        self.remember(epoch, Some(unusable));
                    }
                    return Err(e);
                }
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
        {
            route.replaying.store(false, Ordering::Release);
        }
    }

    /// Oublie la session `id` du lancement `generation` : ce qui arrive encore
    /// pour elle est ignoré ; la même session d'un autre lancement reste routée.
    pub(crate) fn forget(&self, generation: u64, id: SessionId) {
        self.inner.models.forget(generation, &id);
        self.inner.usage.forget(generation, &id);
        self.inner.routes.lock().unwrap_or_else(PoisonError::into_inner).remove(&(generation, id));
    }

    /// Lance l'agent `launch` (de l'époque `epoch`) et attend sa poignée de main, au plus
    /// `ready_within` ; `stop` l'interrompt et arrêtera la connexion.
    async fn launch(
        &self,
        generation: u64,
        launch: Launch,
        epoch: u64,
        stop: CancellationToken,
    ) -> Result<Live, AgentError> {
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
            stop,
            closed: CancellationToken::new(),
            generation,
            epoch,
        };
        let serving = tokio::spawn(serving.run(transport, child, ready_tx));
        match tokio::time::timeout(ready_within, ready_rx).await {
            Ok(Ok(ready)) => ready,
            Ok(Err(_)) => Err(StoppedSnafu { message: "connection ended before handshake".to_owned() }.build().into()),
            Err(_) => {
                // Lâcher la tâche lâche le sous-processus (`kill_on_drop`) et libère `connect`.
                serving.abort();
                tracing::warn!(command = %command, generation, "agent pas prêt à temps");
                Err(StoppedSnafu { message: "not ready in time".to_owned() }.build().into())
            }
        }
    }
}

/// Files a notification in the open turn of its session.
///
/// `n` comes from connection `generation` of launch epoch `epoch`. The agent sends a turn's
/// updates before returning its response, on the same connection; outside a turn, or replayed
/// after `session/load`, it is ignored. A routed session's new config options are told to
/// `models`, and its cost to `usage`, in or out of a turn, unless replayed.
fn on_notification(
    routes: &Routes,
    models: &ModelBoard,
    usage: &UsageBoard,
    generation: u64,
    epoch: u64,
    n: SessionNotification,
) {
    tracing::trace!(?n, "acp");
    let route = routes
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&(generation, n.session_id.clone()))
        .map(|r| (r.events.clone(), r.hub.clone(), r.replaying.load(Ordering::Acquire)));
    let replaying = route.as_ref().map(|r| r.2);
    match &n.update {
        SessionUpdate::ConfigOptionUpdate(update) => {
            if tells(replaying, &n.session_id, "options") {
                models.told(generation, epoch, &n.session_id, model_options(&update.config_options));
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
        Some((_, _, true)) if is_replay(&n.update) => {
            tracing::debug!(session = ?n.session_id, "rejeu après session/load : ignoré");
        }
        Some((events, hub, _)) => {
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
    /// Arrête la connexion : fin de l'app ou agent changé.
    stop: CancellationToken,
    closed: CancellationToken,
    generation: u64,
    epoch: u64,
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
        let Self { routes, models, usage, stop, closed, generation, epoch } = self;
        let result = Client
            .builder()
            .name(CLIENT_NAME)
            .on_receive_notification(
                {
                    let (routes, models, usage) = (routes.clone(), models.clone(), usage.clone());
                    async move |n: SessionNotification, _cx: ConnectionTo<Agent>| {
                        on_notification(&routes, &models, &usage, generation, epoch, n);
                        Ok(())
                    }
                },
                agent_client_protocol::on_receive_notification!(),
            )
            .on_receive_request(
                {
                    let routes = routes.clone();
                    async move |req: RequestPermissionRequest, responder, cx: ConnectionTo<Agent>| {
                        let hub = routes
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .get(&(generation, req.session_id.clone()))
                            .map(|r| r.hub.clone());
                        // Attendre l'utilisateur hors de la boucle de réception.
                        cx.spawn(async move {
                            let outcome = if let Some(hub) = hub {
                                permission(&hub, &req).await
                            } else {
                                tracing::debug!(session = ?req.session_id, "permission d'une session inconnue");
                                RequestPermissionOutcome::Cancelled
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
                        // Fin de l'app ou agent changé pendant la poignée de main :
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
                    let _ = ready.send(Ok(Live {
                        cx: cx.clone(),
                        generation,
                        closed: closed.clone(),
                        caps,
                        epoch,
                        stop: stop.clone(),
                    }));
                    tokio::select! {
                        () = cx.incoming_closed() => {}
                        _ = child.wait() => {}
                        // Fin de l'app ou agent changé. Tué tout de suite, avant `closed` :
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
        close: caps.session_capabilities.close.is_some(),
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
