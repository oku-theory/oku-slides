//! One step's turn: the prompt, the answers to the agent's asks, the end or the timeout.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use color_eyre::eyre::{Result, eyre};
use oku_slides_agent::AgentCommand;
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_platform::storage::Storage;
use oku_slides_replay::{Answerer, Ask, Decision, ReplayError, Scenario, Step, StopReason};
use oku_slides_session::Workspace;
use oku_slides_session::agent::AgentUi;
use oku_slides_session::agent::attachments::Upload;

use crate::host::Host;
use crate::replay::errors::localize_replay;
use crate::replay::events::{Signal, TabEvents};

/// How long a cancelled turn gets to end before the step gives up on it.
const CANCEL_GRACE: Duration = Duration::from_secs(5);

/// The step error of a turn cut by the step's timeout.
pub(crate) const TIMEOUT: &str = "timeout";

/// The replayed tab, and what the run has seen of it so far.
pub(crate) struct Tab<'a> {
    pub host: &'a Host,
    pub id: String,
    pub events: TabEvents,
    /// The highest turn number seen.
    pub last_turn: u32,
    /// The surfaces already answered: a `surfaces` list repeats them.
    pub answered: BTreeSet<String>,
}

/// How a step's turn went.
pub(crate) struct TurnOutcome {
    pub answers: Vec<Decision>,
    pub stop: StopReason,
    /// Why the turn failed; `None`: it ended.
    pub error: Option<String>,
}

impl Tab<'_> {
    /// Runs `f` on the tab's session, without holding the lock across any wait.
    pub(crate) fn session<R>(
        &self,
        l: &Localizer,
        f: impl FnOnce(&mut oku_slides_session::Session) -> oku_slides_session::Result<R>,
    ) -> Result<R> {
        let (result, _) = Workspace::with_session(&self.host.workspace, &self.id, f);
        result.and_then(|r| r).map_err(|e| eyre!(e.localize(l)))
    }

    fn send(&self, cmd: AgentCommand) -> Result<(), String> {
        self.host.stack.handle(cmd)
    }

    fn seen(&mut self, signal: &Signal) {
        if let Signal::Opened(turn) | Signal::Ended { turn, .. } | Signal::Failed { turn, .. } = signal {
            self.last_turn = self.last_turn.max(*turn);
        }
    }

    /// Takes the events already in, keeping the highest turn number.
    pub(crate) fn settle(&mut self) {
        for event in self.events.drain() {
            for signal in &event.signals() {
                self.seen(signal);
            }
        }
    }

    /// Attaches the step's files and its substitutes; returns the ids and the substitutions made.
    pub(crate) fn attach(&self, storage: &Storage, step: &Step, l: &Localizer) -> Result<(Vec<String>, Vec<String>)> {
        let substitutions: Vec<String> =
            step.substitute.iter().map(|s| format!("{} -> {}", s.target, file_name(&s.file))).collect();
        let files = step.attachments.iter().chain(step.substitute.iter().map(|s| &s.file));
        let mut ids: Vec<String> = Vec::new();
        for path in files {
            let bytes = storage.read(path).map_err(|e| eyre!(localize_replay(&ReplayError::read(path, e), l)))?;
            let upload = Upload::new(bytes, &file_name(path));
            let attached = self.session(l, |s| s.attach(upload, &ids))?;
            ids.push(attached.id().to_owned());
        }
        Ok((ids, substitutions))
    }

    /// Sends the step's prompt and answers the agent until its turn ends, fails or times out.
    pub(crate) fn turn(
        &mut self,
        scenario: &Scenario,
        step: &Step,
        attachments: Vec<String>,
        timeout: Duration,
        l: &Localizer,
    ) -> TurnOutcome {
        self.settle();
        let before = self.last_turn;
        let mut answerer = Answerer::new(step.answers.clone(), scenario.defaults);
        let mut answers = Vec::new();
        let tab = self.id.clone();
        let prompt = AgentCommand::Prompt {
            tab: tab.clone(),
            text: step.prompt.clone(),
            ui: AgentUi::default(),
            answer: None,
            attachments,
        };
        if let Err(error) = self.send(prompt) {
            return TurnOutcome { answers, stop: StopReason::Other("error".to_owned()), error: Some(error) };
        }
        let deadline = Instant::now() + timeout;
        while let Some(event) = self.events.next_until(&self.host.runtime, deadline) {
            for signal in event.signals() {
                self.seen(&signal);
                match signal {
                    Signal::Ended { turn, stop } if turn > before => {
                        return TurnOutcome { answers, stop: StopReason::from_acp(&stop), error: None };
                    }
                    Signal::Failed { turn, message } if turn > before => {
                        return TurnOutcome {
                            answers,
                            stop: StopReason::Other("error".to_owned()),
                            error: Some(message),
                        };
                    }
                    Signal::Surfaces(list) => {
                        for surface in list {
                            let Some(ask) = Ask::from_surface(&surface) else { continue };
                            if !self.answered.insert(ask.surface.clone()) {
                                continue;
                            }
                            let decision = match answerer.decide(&ask) {
                                Ok(decision) => decision,
                                Err(e) => {
                                    let error = localize_replay(&e, l);
                                    self.cancel(before);
                                    return TurnOutcome { answers, stop: StopReason::Cancelled, error: Some(error) };
                                }
                            };
                            let action = AgentCommand::SurfaceAction {
                                tab: tab.clone(),
                                surface: decision.surface.clone(),
                                name: decision.action.clone(),
                                context: decision.context.clone(),
                            };
                            answers.push(decision);
                            if let Err(error) = self.send(action) {
                                self.cancel(before);
                                return TurnOutcome { answers, stop: StopReason::Cancelled, error: Some(error) };
                            }
                        }
                    }
                    Signal::Opened(_) | Signal::Ended { .. } | Signal::Failed { .. } => {}
                }
            }
        }
        if Instant::now() < deadline {
            // The stack dropped its sink: no event will come.
            return TurnOutcome {
                answers,
                stop: StopReason::Other("error".to_owned()),
                error: Some(l.tr("cli-replay-stack-closed")),
            };
        }
        self.cancel(before);
        TurnOutcome { answers, stop: StopReason::Timeout, error: Some(TIMEOUT.to_owned()) }
    }

    /// Cancels the running turn and waits a little for it to end.
    fn cancel(&mut self, before: u32) {
        if let Err(error) = self.send(AgentCommand::Cancel { tab: self.id.clone() }) {
            tracing::warn!(error, "replay: cancel refused");
            return;
        }
        let deadline = Instant::now() + CANCEL_GRACE;
        while let Some(event) = self.events.next_until(&self.host.runtime, deadline) {
            let signals = event.signals();
            for signal in &signals {
                self.seen(signal);
            }
            if signals
                .iter()
                .any(|s| matches!(s, Signal::Ended { turn, .. } | Signal::Failed { turn, .. } if *turn > before))
            {
                return;
            }
        }
        tracing::warn!("replay: the cancelled turn did not end in time");
    }
}

/// The file name of `path`, for messages and uploads.
pub(crate) fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}
