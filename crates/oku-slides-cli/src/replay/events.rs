//! The events of the replayed tab, taken from the agent stack's sink.

use std::time::Instant;

use oku_slides_agent::Stack;
use serde_json::{Value, json};
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// An event of the replayed tab: the `event` of the stack's `{"tab", "event"}` JSON.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TabEvent {
    /// From the `mcp` channel (surfaces, changes).
    Mcp(Value),
    /// From the `agent` channel (state, availability).
    Agent(Value),
}

/// What the driver reads of an event.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Signal {
    /// Turn `n` is running.
    Opened(u32),
    /// A turn ended, with its ACP stop reason.
    Ended { turn: u32, stop: String },
    /// A turn failed, with its message.
    Failed { turn: u32, message: String },
    /// Surfaces opened or listed again.
    Surfaces(Vec<Value>),
}

/// The stop reason the turn surface gives a failed turn (`stop` of its data model).
const FAILED: &str = "error";

/// The number of a turn surface's id (`turn-N`).
fn turn_number(id: &str) -> Option<u32> {
    id.strip_prefix("turn-")?.parse().ok()
}

/// The turn signal of a turn surface's data model (`running`, `stop`, `outcome`).
fn turn_signal(turn: u32, running: bool, stop: Option<&str>, outcome: Option<&str>) -> Signal {
    match (running, stop) {
        (true, _) => Signal::Opened(turn),
        (false, Some(FAILED)) => Signal::Failed { turn, message: outcome.unwrap_or_default().to_owned() },
        (false, stop) => Signal::Ended { turn, stop: stop.unwrap_or_default().to_owned() },
    }
}

/// The turn signal of a whole surface, when it is a turn's.
fn surface_turn(surface: &Value) -> Option<Signal> {
    let turn = turn_number(surface.get("id")?.as_str()?)?;
    let model = surface
        .get("messages")?
        .as_array()?
        .iter()
        .rev()
        .find_map(|m| m.get("updateDataModel").filter(|u| u.get("path").is_none())?.get("value"))?;
    let text = |key: &str| model.get(key).and_then(Value::as_str);
    Some(turn_signal(turn, model.get("running")?.as_bool()?, text("stop"), text("outcome")))
}

/// The turn signal of a patch of a turn surface: the keys it writes.
fn patch_turn(patch: &Value) -> Option<Signal> {
    let turn = turn_number(patch.get("id")?.as_str()?)?;
    let written: Vec<(&str, &Value)> = patch
        .get("messages")?
        .as_array()?
        .iter()
        .filter_map(|m| {
            let update = m.get("updateDataModel")?;
            Some((update.get("path")?.as_str()?, update.get("value")?))
        })
        .collect();
    let key = |path: &str| written.iter().rev().find(|(p, _)| *p == path).map(|(_, v)| *v);
    let running = key("/running").and_then(Value::as_bool).unwrap_or(true);
    Some(turn_signal(turn, running, key("/stop").and_then(Value::as_str), key("/outcome").and_then(Value::as_str)))
}

impl TabEvent {
    /// What the driver reads of it: the turns' surfaces tell their start and end.
    ///
    /// The stack's sink carries no turn event of its own (only state and availability go out on
    /// `agent`): a turn is read from its `turn-N` surface, as the interface shows it.
    pub(crate) fn signals(&self) -> Vec<Signal> {
        let Self::Mcp(e) = self else { return Vec::new() };
        match e.get("kind").and_then(Value::as_str) {
            Some("surface") => e.get("surface").map_or_else(Vec::new, |s| {
                surface_turn(s).map_or_else(|| vec![Signal::Surfaces(vec![s.clone()])], |t| vec![t])
            }),
            Some("surfaces") => {
                let list = e.get("list").and_then(Value::as_array).cloned().unwrap_or_default();
                let mut out: Vec<Signal> = list.iter().filter_map(surface_turn).collect();
                out.push(Signal::Surfaces(list));
                out
            }
            Some("surface_patch") => patch_turn(e).into_iter().collect(),
            _ => Vec::new(),
        }
    }

    /// Its line in the step's `transcript.jsonl`.
    pub(crate) fn transcript_line(&self) -> Value {
        match self {
            Self::Mcp(e) => json!({ "channel": "mcp", "event": e }),
            Self::Agent(e) => json!({ "channel": "agent", "event": e }),
        }
    }
}

/// The sink given to `Stack::forward`: keeps `tab`'s events, drops (and logs) the rest.
///
/// Never blocks: the channel is unbounded.
pub(crate) fn route(tab: String, tx: UnboundedSender<TabEvent>) -> impl Fn(&'static str, String) + Send + Sync {
    move |channel, line| {
        let parsed: Option<(String, Value)> = serde_json::from_str::<Value>(&line).ok().and_then(|mut v| {
            let event = v.get_mut("event")?.take();
            Some((v.get("tab")?.as_str()?.to_owned(), event))
        });
        let Some((from, event)) = parsed else {
            tracing::warn!(channel, "agent stack event not understood: dropped");
            return;
        };
        if from != tab {
            tracing::debug!(channel, tab = from, "event of another tab: dropped");
            return;
        }
        let event = match channel {
            "mcp" => TabEvent::Mcp(event),
            "agent" => TabEvent::Agent(event),
            other => {
                tracing::warn!(channel = other, "event on an unknown channel: dropped");
                return;
            }
        };
        // Closed only once the run is over: nothing left to read it.
        let _ = tx.send(event);
    }
}

/// The replayed tab's events, and the step's transcript.
pub(crate) struct TabEvents {
    rx: UnboundedReceiver<TabEvent>,
    transcript: Vec<Value>,
}

impl TabEvents {
    /// Takes the stack's events (`Stack::forward`, once per stack) for `tab`.
    pub(crate) fn attach(stack: &Stack, tab: String) -> Self {
        let (tx, rx) = unbounded_channel();
        stack.forward(route(tab, tx));
        Self { rx, transcript: Vec::new() }
    }

    fn keep(&mut self, event: TabEvent) -> TabEvent {
        self.transcript.push(event.transcript_line());
        event
    }

    /// The events already received, without waiting.
    pub(crate) fn drain(&mut self) -> Vec<TabEvent> {
        let mut out = Vec::new();
        while let Ok(event) = self.rx.try_recv() {
            out.push(self.keep(event));
        }
        out
    }

    /// The next event, or `None` once `deadline` passes (or the stack is gone).
    ///
    /// Blocks on `rt`: call it from synchronous code, with no lock held.
    pub(crate) fn next_until(&mut self, rt: &Runtime, deadline: Instant) -> Option<TabEvent> {
        let deadline = tokio::time::Instant::from_std(deadline);
        let event = rt.block_on(async { tokio::time::timeout_at(deadline, self.rx.recv()).await.ok().flatten() })?;
        Some(self.keep(event))
    }

    /// The transcript since the last call.
    pub(crate) fn take_transcript(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.transcript)
    }
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod events_tests;
