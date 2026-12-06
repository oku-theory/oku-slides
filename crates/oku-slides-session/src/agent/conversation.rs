//! La conversation de l'agent gardée par la session : une par onglet.
//!
//! Écrite dans `agent/conversation.json` du dossier de reprise. La session est
//! le seul écrivain ; dans l'agent, le gardien de l'onglet le seul appelant.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Surface;
use crate::Session;

/// Une conversation : son fil et sa session ACP.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedConversation {
    /// The key the session is kept under (`Lane::agent`: the agent's fingerprint, qualified for
    /// a simple target sharing the complex agent); opaque here.
    #[serde(default)]
    pub agent: Option<String>,
    /// Identifiant de la session ACP.
    #[serde(default)]
    pub session: Option<String>,
    /// Les surfaces figées du fil, sans actions.
    #[serde(default)]
    pub thread: Vec<Surface>,
    /// The conversation's working folder, `work/<uuid>`; minted by `Session::agent_work_dir`.
    #[serde(default)]
    pub work: Option<Uuid>,
    /// The session another agent took over, kept for its own agent: back on that agent, the
    /// turn resumes it, even after a restart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aside: Option<AsideSession>,
}

/// An agent's ACP session while another agent holds the conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AsideSession {
    /// The key it is kept under (`Lane::agent`); opaque here.
    pub agent: String,
    /// Its ACP session id.
    pub session: String,
}

impl Session {
    /// La conversation de l'onglet, si elle existe.
    pub fn conversation(&self) -> Option<&SavedConversation> {
        self.conversation.as_ref()
    }

    /// Le fil (déjà sans surface vivante ni action) ; écrit pour la reprise.
    pub fn keep_thread(&mut self, thread: Vec<Surface>) {
        self.conversation.get_or_insert_with(SavedConversation::default).thread = thread;
        self.persist_conversation();
    }

    /// The ACP session and its lane key (`Lane::agent`), written for the resume.
    ///
    /// Another key's session, held until now, is kept aside for that key; `agent`'s own leaves
    /// the aside. One aside slot: two keys fit (a routed tab's two targets), a third key drops
    /// the older aside session.
    pub fn keep_agent_session(&mut self, session: String, agent: String) {
        let c = self.conversation.get_or_insert_with(SavedConversation::default);
        if let (Some(was), Some(held)) = (c.agent.take(), c.session.take())
            && was != agent
        {
            c.aside = Some(AsideSession { agent: was, session: held });
        }
        if c.aside.as_ref().is_some_and(|a| a.agent == agent) {
            c.aside = None;
        }
        c.session = Some(session);
        c.agent = Some(agent);
        self.persist_conversation();
    }

    /// The session to resume for lane key `agent`: its own aside one when another key holds the
    /// conversation, else the current one; with its key.
    pub fn agent_session_for(&self, agent: &str) -> Option<(String, Option<String>)> {
        let c = self.conversation.as_ref()?;
        let current = c.session.clone().map(|session| (session, c.agent.clone()));
        match &c.aside {
            Some(aside) if aside.agent == agent && c.agent.as_deref() != Some(agent) => {
                Some((aside.session.clone(), Some(aside.agent.clone())))
            }
            _ => current,
        }
    }

    /// A new conversation: the old one forgotten, its file deleted; returns its session.
    ///
    /// The caller takes the old working folder first ([`Session::conversation_work_dir`]) and
    /// removes it ([`super::AgentWorkDir::remove`]) out of the lock.
    pub fn forget_conversation(&mut self) -> Option<String> {
        let gone = self.conversation.take()?;
        self.persist_agent(None);
        gone.session
    }

    pub(crate) fn persist_conversation(&mut self) {
        let saved = self.conversation.clone();
        self.persist_agent(saved);
    }
}

#[cfg(test)]
#[path = "conversation_tests.rs"]
mod conversation_tests;
