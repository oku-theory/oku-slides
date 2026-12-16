//! The model of ACP sessions: what the agent offers and what each live session uses.
//!
//! An agent tells its models in a session config option of category `model` (in the
//! `session/new`, `session/load` and `session/resume` replies, `session/set_config_option`
//! and `config_option_update`); the app asks for the model of the turn's lane with
//! `session/set_config_option`.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use agent_client_protocol::schema::v1::{
    SessionConfigId, SessionConfigKind, SessionConfigOption, SessionConfigOptionCategory, SessionConfigSelectOption,
    SessionConfigSelectOptions, SessionId, SetSessionConfigOptionRequest,
};
use agent_client_protocol::{Agent, ConnectionTo};

use crate::link::Link;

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

/// Asks session `id` of `link` (`(id, generation)`, the connection's) for model `wanted`, if the agent offers
/// it and the session runs another; `None` keeps the session's own model.
///
/// Each target has its own session, so this asks once per session and never switches back. A
/// refusal is logged, `label` naming the target, and the turn goes on with the session's model;
/// the box shows it. The request waits `within` at most.
pub(crate) async fn ensure_model(
    cx: &ConnectionTo<Agent>,
    link: &Link,
    (id, generation): (&SessionId, u64),
    wanted: Option<String>,
    within: Duration,
    label: &str,
) {
    let Some(wanted) = wanted else { return };
    let board = link.models();
    let not_offered = || tracing::warn!(tab = %label, model = %wanted, "modèle de l'agent non proposé");
    let config_id = match board.session(generation, id) {
        Some(o) if o.current == wanted => return,
        Some(o) if o.offers(&wanted) => o.config_id,
        Some(_) => return not_offered(),
        // Its reply told no options: the offer of the agent's other sessions stands in.
        None => match board.offered() {
            Offered::Models(o) if o.offers(&wanted) => o.config_id,
            Offered::Models(_) => return not_offered(),
            Offered::NoChoice | Offered::Unknown => return,
        },
    };
    let asked = SetSessionConfigOptionRequest::new(id.clone(), config_id, wanted.as_str());
    match tokio::time::timeout(within, cx.send_request(asked).block_task()).await {
        Ok(Ok(r)) => board.told(generation, id, model_options(&r.config_options)),
        Ok(Err(e)) => tracing::warn!(tab = %label, model = %wanted, error = %e, "modèle de l'agent refusé"),
        Err(_) => tracing::warn!(tab = %label, model = %wanted, "modèle de l'agent sans réponse"),
    }
}
