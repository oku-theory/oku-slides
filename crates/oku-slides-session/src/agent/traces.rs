//! Traces of a turn: the elements and knowledge files the agent's tools changed, resolved for
//! its receipt.
//!
//! The agent's tools write through `handle_by_agent` and `apply_by_agent`, which record what
//! their applied ops touched (`turn_touches`) and stamp the knowledge files they author with
//! their provenance (`knowledge_write`); the user's writes, clicks on agent forms included, go
//! through `handle` and `apply` and are never traced nor stamped.

use std::ops::{Deref, DerefMut};

use oku_slides_core::{LocalizedText, Op};

use super::bounds::clip;
use super::turn_touches::{KnowledgeTouch, NAME_CHARS, Touch, file_name, first_text, touches_of};
use crate::{Request, Result, Session};

/// The action name of a receipt's trace button.
pub const TRACE_EVENT: &str = "trace";
/// The action name of a receipt's knowledge file button, its context `{ "file": <id> }`.
pub const KNOWLEDGE_TRACE_EVENT: &str = "knowledge-trace";
/// Traces a receipt shows as chips; the others are counted in one caption.
pub const TRACES_SHOWN: usize = 6;

/// The object a trace names, localized where it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceName {
    /// The element's first text, plain, at most 40 characters.
    Text(String),
    /// No text: the element's kind, named through its schema label.
    Kind {
        /// Qualified widget of the element (`base/chart`).
        kind: String,
        /// Its schema's label, if it declares one.
        label: Option<LocalizedText>,
    },
}

/// What the agent's tools did to a knowledge file in a turn, its touches merged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeChange {
    /// Written new.
    Created,
    /// Its text changed.
    Edited,
    /// Its path changed.
    Moved,
    /// Written by `knowledge_import`, new or replaced.
    Imported,
    /// Gone from the deck.
    Deleted,
}

/// One knowledge file the agent changed in a turn, ready for a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeTrace {
    /// File id.
    pub file: String,
    /// Its title, else its path, at most 40 characters.
    pub name: String,
    /// What happened to it.
    pub change: KnowledgeChange,
}

/// What the agent changed in a turn: an element, or a knowledge file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trace {
    /// An element of the deck.
    Element(ElementTrace),
    /// A file of the deck's knowledge.
    Knowledge(KnowledgeTrace),
}

/// One element the agent changed in a turn, ready for a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementTrace {
    /// Slide that holds the element now.
    pub slide: String,
    /// Element id.
    pub element: String,
    /// What the chip calls it.
    pub name: TraceName,
    /// Ops that touched it.
    pub changes: u32,
    /// Gone from the deck when the trace was built.
    pub removed: bool,
    /// Its chart or table data changed: the click opens the data pane.
    pub data: bool,
}

/// The session during an agent call: ops applied meanwhile are recorded; dropped, it restores
/// the previous state, on every return path.
struct AgentWrites<'a> {
    session: &'a mut Session,
    before: bool,
}

impl<'a> AgentWrites<'a> {
    fn new(session: &'a mut Session) -> Self {
        let before = session.turn_touches.set_recording(true);
        Self { session, before }
    }
}

impl Deref for AgentWrites<'_> {
    type Target = Session;
    fn deref(&self) -> &Session {
        self.session
    }
}

impl DerefMut for AgentWrites<'_> {
    fn deref_mut(&mut self) -> &mut Session {
        self.session
    }
}

impl Drop for AgentWrites<'_> {
    fn drop(&mut self) {
        self.session.turn_touches.set_recording(self.before);
    }
}

impl Session {
    /// `handle` for an agent tool: deck ops applied by it are recorded for the open turn's receipt,
    /// and the knowledge files it writes or edits stamped with their provenance.
    ///
    /// # Errors
    ///
    /// Those of [`Session::handle`]; a refused request records nothing.
    pub fn handle_by_agent(&mut self, req: Request) -> Result<String> {
        AgentWrites::new(self).handle(req)
    }

    /// `apply` for an agent tool (hub-applied agent ops), recorded and stamped like `handle_by_agent`;
    /// an overflowing data asks a fold ([`Session::apply_folding`]), which a caller going through
    /// `TabSession::with_folding` runs before retrying once.
    ///
    /// # Errors
    ///
    /// Those of [`Session::apply_folding`]; refused ops record nothing.
    pub fn apply_by_agent(&mut self, label: &str, ops: Vec<Op>, merge: Option<&str>) -> Result<()> {
        AgentWrites::new(self).apply_folding(label, ops, merge)
    }

    /// Traces of `turn`, resolved against the deck now: its elements in first-touch order, then
    /// its knowledge files, in first-touch order across batches and by file id within one batch
    /// (deletions last); empty for an unknown turn.
    #[must_use]
    pub fn traces(&self, turn: u32) -> Vec<Trace> {
        let elements = self.turn_touches.touches(turn).iter().map(|t| Trace::Element(self.trace(t)));
        let files = self.turn_touches.knowledge(turn).iter().map(|t| Trace::Knowledge(self.knowledge_trace(t)));
        elements.chain(files).collect()
    }

    /// Traces of the open turn; none outside a turn.
    pub(crate) fn open_traces(&self) -> Vec<Trace> {
        self.turn_touches.open().map(|turn| self.traces(turn)).unwrap_or_default()
    }

    /// The touches of a batch about to be applied to the deck.
    pub(crate) fn touches_of_batch(&self, ops: &[Op]) -> Vec<Touch> {
        touches_of(self.doc.sources.deck(), &self.registry, ops)
    }

    /// `t` as the deck holds it now: named by its title, else its path; a deleted file, or one
    /// gone since (an undo), is named as the agent's ops left it.
    fn knowledge_trace(&self, t: &KnowledgeTouch) -> KnowledgeTrace {
        let now = self.doc.sources.deck().knowledge.get(&t.file).filter(|_| t.change != KnowledgeChange::Deleted);
        let (name, change) = match now {
            Some(f) => (file_name(f), t.change),
            None => (t.name.clone(), KnowledgeChange::Deleted),
        };
        KnowledgeTrace { file: t.file.clone(), name: clip(&name, NAME_CHARS), change }
    }

    /// `t` as the deck shows it now: gone (its slide or a parent removed too), or named.
    fn trace(&self, t: &Touch) -> ElementTrace {
        let deck = self.doc.sources.deck();
        let found = deck.slide(&t.slide).and_then(|s| s.locate(&t.element)).filter(|_| !t.removed);
        let (kind, text) = match found {
            Some(l) => {
                let text = self.registry.get(&l.element.kind).and_then(|w| first_text(w, &l.element.params));
                (l.element.kind.as_str(), text)
            }
            // Gone: named as it was when the agent touched it.
            None => (t.kind.as_str(), t.text.clone()),
        };
        let name = text.map_or_else(
            || TraceName::Kind { kind: kind.to_owned(), label: self.registry.get(kind).and_then(|w| w.label.clone()) },
            TraceName::Text,
        );
        ElementTrace {
            slide: t.slide.clone(),
            element: t.element.clone(),
            name,
            changes: t.changes,
            removed: found.is_none(),
            data: t.data,
        }
    }
}

#[cfg(test)]
#[path = "traces_tests.rs"]
mod traces_tests;
