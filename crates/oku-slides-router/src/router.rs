//! The router runtime: one thread owns the model, a channel feeds it, a time budget bounds each
//! classification. The model is downloaded and loaded in the background on first use; until it is
//! ready, and whenever it cannot answer in time, a turn goes to the complex agent.
//!
//! Logs carry the route and the reason, never the turn's text.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use oku_slides_platform::config::ModelsSettings;
use oku_slides_platform::models;
use oku_slides_platform::storage::Storage;
use snafu::{OptionExt, Report, ResultExt, ensure};
use tokio::sync::{oneshot, watch};

use crate::arch::{Loaded, chat_prompt};
use crate::decide::{Fallback, Role, Route, RouteReason, decide};
use crate::error::{DownloadSnafu, OutsideLogitsSnafu, RouterError, SameTokenSnafu, SpawnSnafu, UnavailableSnafu};
use crate::facts::{TurnFacts, hard_rule, prompt};
use crate::files;

/// The time a classification gets in the app.
pub const APP_BUDGET: Duration = Duration::from_secs(1);

/// Words the model answers with, as the answer starts.
const SIMPLE_WORD: &str = " simple";
const COMPLEX_WORD: &str = " complex";
/// An invented turn the model reads once after loading, so the first real turn skips the
/// first-prefill cost; its answer is thrown away.
const WARMUP_TURN: &str = "Turn (slides: 3, attachments: 0): make the title a bit bigger";
/// The answer prefix `chat_prompt` ends on.
const ANSWER_PREFIX: &str = "Route:";

/// A loaded model: the logits of the answer words for a chat prompt.
pub trait Backend: Send + 'static {
    /// The logits of "simple" and "complex" as the first answer token, in that order.
    ///
    /// # Errors
    /// The prompt cannot be encoded or the forward pass fails.
    fn logits(&mut self, prompt: &str) -> Result<(f32, f32), RouterError>;
}

/// Where the model stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    /// Nothing started.
    Idle,
    /// Downloading or loading.
    Loading,
    /// The backend answers.
    Ready,
    /// Downloading or loading failed, with the reason.
    Failed(String),
}

type Provision = Box<dyn FnOnce() -> Result<Box<dyn Backend>, RouterError> + Send>;

struct Job {
    prompt: String,
    reply: oneshot::Sender<Result<(f32, f32), RouterError>>,
}

struct Inner {
    state: watch::Sender<State>,
    jobs: mpsc::Sender<Job>,
    /// What `warm` consumes: how to get the backend, and the queue the thread serves.
    start: Mutex<Option<(Provision, mpsc::Receiver<Job>)>>,
}

/// The turn router. Cheap to clone; clones share the model.
#[derive(Clone)]
pub struct Router {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for Router {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Router").field("state", &*self.inner.state.borrow()).finish_non_exhaustive()
    }
}

/// The device the model runs on: Metal on macOS when it opens, else the CPU.
fn device() -> candle_core::Device {
    #[cfg(target_os = "macos")]
    match candle_core::Device::new_metal(0) {
        Ok(device) => return device,
        Err(e) => tracing::warn!(error = %e, "router: no Metal device, running on the CPU"),
    }
    candle_core::Device::Cpu
}

/// The real backend: Qwen3 and the ids of the two answer words.
struct Model {
    loaded: Loaded,
    simple: u32,
    complex: u32,
}

impl Model {
    fn load(dir: &Path) -> Result<Self, RouterError> {
        let loaded = Loaded::load(&dir.join(files::GGUF), &dir.join(files::TOKENIZER), &device())?;
        let simple = loaded.first_token(SIMPLE_WORD)?;
        let complex = loaded.first_token(COMPLEX_WORD)?;
        ensure!(simple != complex, SameTokenSnafu { id: simple });
        Ok(Self { loaded, simple, complex })
    }
}

impl Backend for Model {
    fn logits(&mut self, prompt: &str) -> Result<(f32, f32), RouterError> {
        let logits = self.loaded.next_token_logits(prompt)?;
        let at = |id: u32| -> Result<f32, RouterError> {
            Ok(logits.get(id as usize).copied().context(OutsideLogitsSnafu { id })?)
        };
        Ok((at(self.simple)?, at(self.complex)?))
    }
}

/// Downloads the files if they are not all there, then loads the model.
fn provision(models_dir: &Path, settings: &ModelsSettings, storage: &Storage) -> Result<Box<dyn Backend>, RouterError> {
    let dir = files::path(models_dir);
    if !models::is_complete(storage, &dir) {
        tracing::info!("router: downloading the model");
        models::download(&files::files(), &dir, files::total_size(), settings, storage, |_, _| true)
            .context(DownloadSnafu)?;
    }
    let model = Model::load(&dir)?;
    Ok(Box::new(model))
}

/// The backend of `provision`, warmed up by one throw-away prefill. A panic while loading (candle,
/// Metal) is a failure like any other, so the state never stays `Loading`.
fn set_up(provision: Provision) -> Result<Box<dyn Backend>, RouterError> {
    let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<_, RouterError> {
        let mut backend = provision()?;
        backend.logits(&chat_prompt(WARMUP_TURN, ANSWER_PREFIX))?;
        Ok(backend)
    }));
    attempt.unwrap_or_else(|_| Err(UnavailableSnafu { message: "the model setup panicked" }.build().into()))
}

/// Answers the jobs until every router clone is gone. A job whose caller gave up is skipped.
fn serve(jobs: &mpsc::Receiver<Job>, backend: &mut dyn Backend) {
    for job in jobs {
        if job.reply.is_closed() {
            continue;
        }
        // A caller past its budget has dropped the receiver: the late answer is discarded.
        let _ = job.reply.send(backend.logits(&job.prompt));
    }
}

impl Router {
    /// A router over the real model under `models_dir`. Nothing runs until the first use
    /// ([`classify`](Self::classify), [`warm`](Self::warm) or [`ready`](Self::ready)).
    #[must_use]
    pub fn start(models_dir: PathBuf, settings: ModelsSettings, storage: Storage) -> Self {
        Self::with_provisioner(move || provision(&models_dir, &settings, &storage))
    }

    /// A router over an already loaded backend, ready at once.
    #[must_use]
    pub fn with_backend(backend: impl Backend) -> Self {
        let router = Self::with_provisioner(|| Err(UnavailableSnafu { message: "already loaded" }.build().into()));
        let taken = router.inner.start.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some((_, jobs)) = taken {
            router.inner.state.send_replace(State::Ready);
            router.spawn(move || {
                let mut backend = backend;
                serve(&jobs, &mut backend);
            });
        }
        router
    }

    /// A router whose model comes from `provision`, run once on the router thread.
    pub(crate) fn with_provisioner(
        provision: impl FnOnce() -> Result<Box<dyn Backend>, RouterError> + Send + 'static,
    ) -> Self {
        let (jobs, queue) = mpsc::channel();
        let (state, _) = watch::channel(State::Idle);
        let start = Mutex::new(Some((Box::new(provision) as Provision, queue)));
        Self { inner: Arc::new(Inner { state, jobs, start }) }
    }

    /// Runs `body` on the router thread; a thread that cannot start fails the router.
    fn spawn(&self, body: impl FnOnce() + Send + 'static) {
        if let Err(e) = std::thread::Builder::new().name("oku-router".to_owned()).spawn(body).context(SpawnSnafu) {
            tracing::warn!(error = %Report::from_error(&e), "router: cannot start");
            self.inner.state.send_replace(State::Failed(Report::from_error(&e).to_string()));
        }
    }

    /// Starts the download (when the files are missing) and the load, in the background. Only the
    /// first call does anything.
    pub fn warm(&self) {
        let taken = self.inner.start.lock().unwrap_or_else(PoisonError::into_inner).take();
        let Some((provision, jobs)) = taken else { return };
        self.inner.state.send_replace(State::Loading);
        // Only the state goes to the thread: holding `inner` would keep the job sender, so the
        // thread and its model would outlive the last router clone.
        let state = self.inner.state.clone();
        self.spawn(move || match set_up(provision) {
            Ok(mut backend) => {
                tracing::info!("router: model ready");
                state.send_replace(State::Ready);
                serve(&jobs, backend.as_mut());
            }
            Err(e) => {
                tracing::warn!(error = %Report::from_error(&e), "router: model unavailable, turns go complex");
                state.send_replace(State::Failed(Report::from_error(&e).to_string()));
            }
        });
    }

    /// Resolves once the model is loaded, downloading it first if needed; used by replay.
    ///
    /// # Errors
    /// The download or the load failed.
    pub async fn ready(&self) -> Result<(), RouterError> {
        self.warm();
        let mut state = self.inner.state.subscribe();
        let settled = state.wait_for(|s| matches!(s, State::Ready | State::Failed(_))).await;
        match settled.as_deref() {
            Ok(State::Failed(message)) => Err(UnavailableSnafu { message: message.clone() }.build().into()),
            Ok(_) => Ok(()),
            // The sender lives as long as the router: unreachable, reported as a failure.
            Err(_) => Err(UnavailableSnafu { message: "router stopped" }.build().into()),
        }
    }

    /// Routes a turn. A hard rule settles it without the model; otherwise the model answers within
    /// `budget`, simple only when its probability of "simple" is above `threshold`. A model that is
    /// not ready, too slow or failing sends the turn to the complex agent; this never waits for a
    /// download or a load.
    pub async fn classify(&self, facts: TurnFacts, template: String, threshold: f32, budget: Duration) -> Route {
        self.warm();
        let route = self.route(&facts, &template, threshold, budget).await;
        tracing::debug!(role = ?route.role, reason = ?route.reason, "router: routed");
        route
    }

    async fn route(&self, facts: &TurnFacts, template: &str, threshold: f32, budget: Duration) -> Route {
        let complex = |fallback| Route { role: Role::Complex, reason: RouteReason::Fallback(fallback) };
        if let Some(rule) = hard_rule(facts) {
            return Route { role: Role::Complex, reason: RouteReason::Rule(rule) };
        }
        let state = self.inner.state.borrow().clone();
        match state {
            State::Idle | State::Loading => return complex(Fallback::NotReady),
            State::Failed(_) => return complex(Fallback::Failed),
            State::Ready => {}
        }
        let (reply, answer) = oneshot::channel();
        let job = Job { prompt: chat_prompt(&prompt(template, facts), ANSWER_PREFIX), reply };
        if self.inner.jobs.send(job).is_err() {
            return complex(Fallback::Failed);
        }
        match tokio::time::timeout(budget, answer).await {
            Err(_) => complex(Fallback::TooSlow),
            Ok(Err(_)) => complex(Fallback::Failed),
            Ok(Ok(Err(e))) => {
                tracing::warn!(error = %Report::from_error(&e), "router: the model failed, turn goes complex");
                complex(Fallback::Failed)
            }
            Ok(Ok(Ok((simple, other)))) if simple.is_finite() && other.is_finite() => decide(simple, other, threshold),
            Ok(Ok(Ok(_))) => {
                tracing::warn!("router: the model gave a non-finite logit, turn goes complex");
                complex(Fallback::Failed)
            }
        }
    }
}

#[cfg(test)]
#[path = "router_tests.rs"]
mod router_tests;
