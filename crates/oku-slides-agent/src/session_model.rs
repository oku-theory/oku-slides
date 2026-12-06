//! The model of ACP sessions: what the agent offers and what each live session uses.
//!
//! An agent tells its models in a session config option of category `model` (in the
//! `session/new`, `session/load` and `session/resume` replies, `session/set_config_option`
//! and `config_option_update`); the app asks for the model of the turn's lane with
//! `session/set_config_option`.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use agent_client_protocol::schema::v1::{
    SessionConfigId, SessionConfigKind, SessionConfigOption, SessionConfigOptionCategory, SessionConfigSelectOption,
    SessionConfigSelectOptions, SessionId,
};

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModelValue {
    /// Its value id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its description, if any.
    pub description: Option<String>,
}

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
    /// No session has answered yet.
    Unknown,
    /// A session answered without a model option: no choice.
    NoChoice,
    /// The last session that told its models.
    Models(ModelOptions),
}

/// The model options of live sessions, by launch and session, and the last one told.
#[derive(Debug, Default)]
struct Models {
    sessions: HashMap<(u64, SessionId), ModelOptions>,
    last: Option<Offered>,
}

/// Shared by the connection and the tab actors.
#[derive(Debug, Default)]
pub(crate) struct ModelBoard {
    state: Mutex<Models>,
}

impl ModelBoard {
    /// Session `id` of launch `generation` told `options`.
    pub(crate) fn told(&self, generation: u64, id: &SessionId, options: Option<ModelOptions>) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (generation, id.clone());
        let offered = if let Some(o) = options {
            state.sessions.insert(key, o.clone());
            Offered::Models(o)
        } else {
            state.sessions.remove(&key);
            Offered::NoChoice
        };
        state.last = Some(offered);
    }

    /// The model option of session `id` of launch `generation`, if known.
    pub(crate) fn session(&self, generation: u64, id: &SessionId) -> Option<ModelOptions> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.sessions.get(&(generation, id.clone())).cloned()
    }

    /// What the sessions told about models.
    pub(crate) fn offered(&self) -> Offered {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.last.clone().unwrap_or(Offered::Unknown)
    }

    /// Forgets session `id` of launch `generation`.
    pub(crate) fn forget(&self, generation: u64, id: &SessionId) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).sessions.remove(&(generation, id.clone()));
    }

    /// Forgets every session of launch `generation` (its connection ended).
    pub(crate) fn forget_generation(&self, generation: u64) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).sessions.retain(|(g, _), _| *g != generation);
    }
}

#[cfg(test)]
#[path = "session_model_tests.rs"]
mod session_model_tests;
