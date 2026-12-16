//! A tab's turn log, in memory only, and the recap block a target reads of the turns it missed.
//!
//! Routed turns alternate between two targets, each on a session of its own. The log keeps, per
//! turn, the target that ran it (its lane key, `Lane::agent`), the user's text and the agent's
//! final reply, each cut to [`MAX_CHARS`]. A turn going to a target starts with the turns the
//! other target handled since that target's own last turn: the last [`MAX_TURNS`] of them, under
//! the framing of `recap.md`.

use std::collections::VecDeque;

use tokio::sync::broadcast::{self, error::TryRecvError};

use crate::AgentEvent;
use crate::fulfilment::FULFILMENT_EVENT_PREFIX;

/// The most turns a recap lists.
const MAX_TURNS: usize = 20;
/// The most characters kept of a turn's reply.
const MAX_CHARS: usize = 600;

/// One ended turn.
#[derive(Debug, Clone)]
struct Logged {
    /// The lane key of the target that ran it.
    target: String,
    user: String,
    reply: String,
}

/// A tab's turns in this app run, newest last.
///
/// Holds at most one turn more than a recap lists: whether a target ran among the last
/// [`MAX_TURNS`] turns is all an older turn could tell.
#[derive(Debug, Clone, Default)]
pub(crate) struct TurnLog {
    turns: VecDeque<Logged>,
}

impl TurnLog {
    /// Whether no turn ended since the tab's agent started or its conversation was renewed.
    pub(crate) fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }

    /// Forgets every turn: a new conversation.
    pub(crate) fn clear(&mut self) {
        self.turns.clear();
    }

    /// Logs an ended turn that `target` ran: the `user`'s text and the agent's `reply`.
    pub(crate) fn push(&mut self, target: &str, user: &str, reply: &str) {
        if self.turns.len() > MAX_TURNS {
            self.turns.pop_front();
        }
        self.turns.push_back(Logged { target: target.to_owned(), user: user.trim().to_owned(), reply: cut(reply) });
    }

    /// The recap block for a turn `target` is about to run, after `framing`; `None` when
    /// `target` ran the last turn or no turn was logged.
    pub(crate) fn recap_for(&self, target: &str, framing: &str) -> Option<String> {
        let missed = self.turns.iter().rev().take_while(|t| t.target != target).take(MAX_TURNS).count();
        if missed == 0 {
            return None;
        }
        let start = self.turns.len() - missed;
        let turns: Vec<String> =
            self.turns.range(start..).map(|t| format!("User: {}\nAgent: {}", t.user, t.reply)).collect();
        Some(format!("{framing}\n\n{}", turns.join("\n\n")))
    }
}

/// `text` trimmed, cut to [`MAX_CHARS`] characters, an ellipsis marking a cut.
fn cut(text: &str) -> String {
    let text = text.trim();
    match text.char_indices().nth(MAX_CHARS) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

/// A turn's final reply, gathered from its text chunks: the text after its last tool call, or
/// the last text before it when the turn ends on a tool call.
#[derive(Debug, Default)]
pub(crate) struct ReplyText {
    current: String,
    last: String,
}

impl ReplyText {
    /// More of the agent's text.
    pub(crate) fn chunk(&mut self, text: &str) {
        self.current.push_str(text);
    }

    /// A tool call: the text so far is no longer the reply's end.
    pub(crate) fn tool_call(&mut self) {
        if !self.current.trim().is_empty() {
            self.last = std::mem::take(&mut self.current);
        }
        self.current.clear();
    }

    /// The reply, trimmed.
    pub(crate) fn finish(self) -> String {
        let text = if self.current.trim().is_empty() { self.last } else { self.current };
        text.trim().to_owned()
    }
}

/// The final reply of turn `turn`, from the tab's `events` received since it began.
///
/// Events dropped by a lagging receiver are the oldest: the reply's end is kept.
pub(crate) fn reply_of(events: &mut broadcast::Receiver<AgentEvent>, turn: u32) -> String {
    let mut reply = ReplyText::default();
    loop {
        match events.try_recv() {
            Ok(AgentEvent::Chunk { turn: t, text }) if t == turn => reply.chunk(&text),
            // The judge's check is the app's, not the agent's: it splits no reply.
            Ok(AgentEvent::ToolCall { turn: t, id, .. }) if t == turn && !id.starts_with(FULFILMENT_EVENT_PREFIX) => {
                reply.tool_call();
            }
            Ok(_) | Err(TryRecvError::Lagged(_)) => {}
            Err(TryRecvError::Empty | TryRecvError::Closed) => break,
        }
    }
    reply.finish()
}

#[cfg(test)]
#[path = "recap_tests.rs"]
mod recap_tests;
