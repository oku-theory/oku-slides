//! A judge session's traffic: its answer's text and any tool call, for the one judgement
//! watching it (`Link::watch_fulfilment`).

use agent_client_protocol::schema::v1::{ContentBlock, SessionUpdate};
use tokio::sync::mpsc;

/// What a judge session sends that its judgement reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FulfilmentUpdate {
    /// A piece of the answer.
    Text(String),
    /// A tool call, a tool call's update or a permission request: the judgement fails.
    ToolCall,
}

/// Where a judge session's updates go.
#[derive(Debug, Clone)]
pub(crate) struct FulfilmentRoute {
    tx: mpsc::UnboundedSender<FulfilmentUpdate>,
}

impl FulfilmentRoute {
    /// A route and the receiver its judgement reads.
    pub(crate) fn new() -> (Self, mpsc::UnboundedReceiver<FulfilmentUpdate>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (Self { tx }, rx)
    }

    /// Hands on what `update` tells the judgement; other updates (plan, thoughts…) say nothing.
    pub(crate) fn deliver(&self, update: &SessionUpdate) {
        match update {
            SessionUpdate::AgentMessageChunk(chunk) => {
                if let ContentBlock::Text(t) = &chunk.content {
                    self.send(FulfilmentUpdate::Text(t.text.clone()));
                } else {
                    // Not text: no part of a JSON answer, which then fails to parse if it needed it.
                    tracing::debug!("fulfilment judge: a non-text answer block ignored");
                }
            }
            SessionUpdate::ToolCall(_) | SessionUpdate::ToolCallUpdate(_) => self.tool_call(),
            _ => {}
        }
    }

    /// The session asked to use a tool.
    pub(crate) fn tool_call(&self) {
        self.send(FulfilmentUpdate::ToolCall);
    }

    fn send(&self, update: FulfilmentUpdate) {
        // The judgement is over: what still arrives is dropped with its route.
        if self.tx.send(update).is_err() {
            tracing::debug!("fulfilment judge: update after its judgement ended");
        }
    }
}

#[cfg(test)]
#[path = "fulfilment_route_tests.rs"]
mod fulfilment_route_tests;
