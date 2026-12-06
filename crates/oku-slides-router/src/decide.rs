//! The route of a turn: which agent runs it, and why.

use serde::{Deserialize, Serialize};

use crate::facts::HardRule;

/// The agent a turn goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The fast agent, for small edits.
    Simple,
    /// The full agent.
    Complex,
}

/// Why the router could not decide with the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fallback {
    /// The model is not loaded yet.
    NotReady,
    /// The model did not answer within the time budget.
    TooSlow,
    /// The model failed.
    Failed,
}

/// What settled a route.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteReason {
    /// The model's verdict, with its probability that the turn is simple.
    Decided {
        /// Softmax over the logits of "simple" and "complex".
        p_simple: f32,
    },
    /// A hard rule, the model not run.
    Rule(HardRule),
    /// The model could not answer, so the turn goes to the complex agent.
    Fallback(Fallback),
}

/// A turn's route.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Route {
    /// The agent.
    pub role: Role,
    /// Why.
    pub reason: RouteReason,
}

/// Routes a turn from the logits of its answer words: simple only when the softmax probability of
/// "simple" is strictly above `threshold`.
#[must_use]
pub fn decide(simple_logit: f32, complex_logit: f32, threshold: f32) -> Route {
    let p_simple = 1.0 / (1.0 + (complex_logit - simple_logit).exp());
    let role = if p_simple > threshold { Role::Simple } else { Role::Complex };
    Route { role, reason: RouteReason::Decided { p_simple } }
}

#[cfg(test)]
#[path = "decide_tests.rs"]
mod decide_tests;
