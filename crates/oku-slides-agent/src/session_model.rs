//! The model of ACP sessions: what the agent offers and what each live session uses.
//!
//! An agent tells its models in a session config option of category `model` (in the
//! `session/new`, `session/load` and `session/resume` replies, `session/set_config_option`
//! and `config_option_update`); the app asks for its chosen one with `session/set_config_option`.
//! What each preset's agent offered last is remembered, so the box lists it before a session tells it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Mutex, PoisonError};

use agent_client_protocol::schema::v1::{
    SessionConfigId, SessionConfigKind, SessionConfigOption, SessionConfigOptionCategory, SessionConfigSelectOption,
    SessionConfigSelectOptions, SessionId,
};
use oku_slides_session::{AgentModelView, AgentModelsView};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

/// A session's model option: its id, the value in use and the offered values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModelOptions {
    /// The option id, sent back with `session/set_config_option`.
    pub config_id: SessionConfigId,
    /// The model the session uses.
    pub current: String,
    /// The offered models, in the agent's order (groups flattened).
    pub values: Vec<ModelValue>,
}

/// A model the agent offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ModelValue {
    /// Its value id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its description, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// The models a preset's agent offered at its last launch that told them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RememberedModels {
    /// The fingerprint of the agent that offered them (`agent_fingerprint`).
    pub agent: String,
    /// The offered models, in the agent's order.
    pub models: Vec<ModelValue>,
}

/// The remembered models, by preset id.
pub(crate) type Remembered = BTreeMap<String, RememberedModels>;

impl ModelOptions {
    /// The model `id` is offered.
    pub(crate) fn offers(&self, id: &str) -> bool {
        self.values.iter().any(|v| v.id == id)
    }
}

/// The model option among `options`: the first select of category `model`.
///
/// Without any category, a select whose id is `model` counts too.
pub(crate) fn model_options(options: &[SessionConfigOption]) -> Option<ModelOptions> {
    let is_model = |o: &&SessionConfigOption| match &o.category {
        Some(category) => *category == SessionConfigOptionCategory::Model,
        None => o.id.0.as_ref() == "model",
    };
    options.iter().filter(is_model).find_map(|o| {
        let SessionConfigKind::Select(select) = &o.kind else { return None };
        let value = |v: &SessionConfigSelectOption| ModelValue {
            id: v.value.0.to_string(),
            name: v.name.clone(),
            description: v.description.clone(),
        };
        let values = match &select.options {
            SessionConfigSelectOptions::Ungrouped(values) => values.iter().map(value).collect(),
            SessionConfigSelectOptions::Grouped(groups) => {
                groups.iter().flat_map(|g| g.options.iter().map(value)).collect()
            }
            // A future shape of the protocol: no model choice offered.
            _ => return None,
        };
        Some(ModelOptions { config_id: o.id.clone(), current: select.current_value.0.to_string(), values })
    })
}

/// What a launch of the agent told about models.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Offered {
    /// No session of this launch epoch has answered yet.
    Unknown,
    /// A session answered without a model option: no choice.
    NoChoice,
    /// The last session that told its models.
    Models(ModelOptions),
    /// No session of this launch epoch has answered yet: what the same agent offered before.
    Remembered(Vec<ModelValue>),
}

impl Offered {
    /// The model `id` is listed.
    pub(crate) fn offers(&self, id: &str) -> bool {
        match self {
            Self::Models(o) => o.offers(id),
            Self::Remembered(values) => values.iter().any(|v| v.id == id),
            Self::Unknown | Self::NoChoice => false,
        }
    }

    /// What the box shows, with the model the app asks for; `None` without a choice.
    pub(crate) fn view(&self, chosen: Option<String>) -> Option<AgentModelsView> {
        let views = |values: &[ModelValue]| {
            values
                .iter()
                .map(|v| AgentModelView { id: v.id.clone(), name: v.name.clone(), hint: v.description.clone() })
                .collect()
        };
        match self {
            Self::Unknown => Some(AgentModelsView::Unknown { chosen }),
            Self::NoChoice => None,
            Self::Models(o) => {
                Some(AgentModelsView::Offered { models: views(&o.values), current: o.current.clone(), chosen })
            }
            Self::Remembered(values) => Some(AgentModelsView::Remembered { models: views(values), chosen }),
        }
    }
}

/// The agent of a launch epoch.
#[derive(Debug, Clone)]
struct Launched {
    epoch: u64,
    /// Its preset id; `None`: a link built for tests, whose models are not remembered.
    preset: Option<String>,
    /// Its fingerprint (`agent_fingerprint`).
    agent: String,
}

/// The model options of live sessions, by launch and session, and the last one told.
#[derive(Debug, Default)]
struct Models {
    sessions: HashMap<(u64, SessionId), ModelOptions>,
    /// The launch epoch of `last`.
    epoch: u64,
    last: Option<Offered>,
    /// The agent of the current launch epoch.
    launched: Option<Launched>,
    /// What each preset's agent offered last.
    remembered: Remembered,
    /// `remembered` changed since [`ModelBoard::unsaved`] last returned it.
    unsaved: bool,
    /// Presets a session told about since the start: what the disk held of them is stale.
    decided: BTreeSet<String>,
    /// The last launch epoch whose models were asked without a prompt ([`ModelBoard::claim_listing`]).
    listed: Option<u64>,
}

impl Models {
    /// Remembers `offered`, told at launch epoch `epoch`, for that epoch's preset; whether it changed.
    fn remember(&mut self, epoch: u64, offered: &Offered) -> bool {
        let Some(Launched { epoch: launched, preset: Some(preset), agent }) = &self.launched else { return false };
        if *launched != epoch {
            return false;
        }
        if matches!(offered, Offered::Models(_) | Offered::NoChoice) {
            self.decided.insert(preset.clone());
        }
        let changed = match offered {
            Offered::Models(o) => {
                let told = RememberedModels { agent: agent.clone(), models: o.values.clone() };
                self.remembered.insert(preset.clone(), told.clone()).as_ref() != Some(&told)
            }
            Offered::NoChoice => self.remembered.remove(preset).is_some(),
            Offered::Unknown | Offered::Remembered(_) => false,
        };
        self.unsaved |= changed;
        changed
    }

    /// What the agent of launch epoch `epoch` offered before, if it is the same agent.
    fn remembered(&self, epoch: u64) -> Option<Vec<ModelValue>> {
        let Launched { epoch: launched, preset: Some(preset), agent } = self.launched.as_ref()? else { return None };
        let found = self.remembered.get(preset).filter(|r| *launched == epoch && r.agent == *agent)?;
        Some(found.models.clone())
    }
}

/// Shared by the connection and the tab actors; its revision advances when `offered` changes.
#[derive(Debug)]
pub(crate) struct ModelBoard {
    state: Mutex<Models>,
    revision: watch::Sender<u64>,
}

impl Default for ModelBoard {
    fn default() -> Self {
        Self { state: Mutex::default(), revision: watch::Sender::new(0) }
    }
}

impl ModelBoard {
    /// Session `id` of launch `generation` (epoch `epoch`) told `options`.
    ///
    /// A late answer from an older epoch (agent switched since) updates only its session.
    pub(crate) fn told(&self, generation: u64, epoch: u64, id: &SessionId, options: Option<ModelOptions>) {
        let changed = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let key = (generation, id.clone());
            let offered = if let Some(o) = options {
                state.sessions.insert(key, o.clone());
                Offered::Models(o)
            } else {
                state.sessions.remove(&key);
                Offered::NoChoice
            };
            if epoch < state.epoch {
                return;
            }
            let remembered = state.remember(epoch, &offered);
            let changed = remembered || state.epoch != epoch || state.last.as_ref() != Some(&offered);
            state.epoch = epoch;
            state.last = Some(offered);
            changed
        };
        if changed {
            self.bump();
        }
    }

    fn bump(&self) {
        self.revision.send_modify(|r| *r = r.wrapping_add(1));
    }

    /// The model option of session `id` of launch `generation`, if known.
    pub(crate) fn session(&self, generation: u64, id: &SessionId) -> Option<ModelOptions> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.sessions.get(&(generation, id.clone())).cloned()
    }

    /// What launch epoch `epoch` told about models.
    pub(crate) fn offered(&self, epoch: u64) -> Offered {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        match &state.last {
            Some(offered) if state.epoch == epoch => offered.clone(),
            Some(_) | None => state.remembered(epoch).map_or(Offered::Unknown, Offered::Remembered),
        }
    }

    /// Launch epoch `epoch` runs agent `agent` (its fingerprint) of preset `preset`.
    pub(crate) fn launched(&self, epoch: u64, preset: Option<&str>, agent: &str) {
        let launched = Launched { epoch, preset: preset.map(str::to_owned), agent: agent.to_owned() };
        self.state.lock().unwrap_or_else(PoisonError::into_inner).launched = Some(launched);
        self.bump();
    }

    /// Adds the models read back from the disk; a preset told since the start keeps what it told.
    ///
    /// The revision advances only if a list changed: the box shows nothing new otherwise.
    pub(crate) fn recall(&self, read: Remembered) {
        let mut changed = false;
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            for (preset, models) in read {
                if !state.decided.contains(&preset) {
                    changed |= state.remembered.get(&preset) != Some(&models);
                    state.remembered.insert(preset, models);
                }
            }
        }
        if changed {
            self.bump();
        }
    }

    /// The remembered models, if they changed since this last returned them.
    pub(crate) fn unsaved(&self) -> Option<Remembered> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut state.unsaved).then(|| state.remembered.clone())
    }

    /// The models [`ModelBoard::unsaved`] returned were not written: the next change retries.
    pub(crate) fn not_saved(&self) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).unsaved = true;
    }

    /// Whether launch epoch `epoch` should open a session only to tell its models: once per epoch,
    /// and only while that epoch told nothing.
    pub(crate) fn claim_listing(&self, epoch: u64) -> bool {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let told = state.epoch == epoch && state.last.is_some();
        if told || state.listed.is_some_and(|l| l >= epoch) {
            return false;
        }
        state.listed = Some(epoch);
        true
    }

    /// Lets launch epoch `epoch` list its models again, after a listing that told nothing.
    pub(crate) fn release_listing(&self, epoch: u64) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.listed == Some(epoch) {
            state.listed = None;
        }
    }

    /// Forgets session `id` of launch `generation`.
    pub(crate) fn forget(&self, generation: u64, id: &SessionId) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).sessions.remove(&(generation, id.clone()));
    }

    /// Forgets every session of launch `generation` (its connection ended).
    pub(crate) fn forget_generation(&self, generation: u64) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).sessions.retain(|(g, _), _| *g != generation);
    }

    /// Advances each time what the box shows of models changes.
    pub(crate) fn subscribe(&self) -> watch::Receiver<u64> {
        self.revision.subscribe()
    }
}

#[cfg(test)]
#[path = "session_model_tests.rs"]
mod session_model_tests;
