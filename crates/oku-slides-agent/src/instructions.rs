//! Agent instructions, in English only: the agent reads them, not the user.
//!
//! `INSTRUCTIONS` (the shared core), the tab kind's paragraph (`for_kind`),
//! `WIDGETS` (not in a theme tab) and `DESIGN` (in a deck tab, `design_for`) go
//! with a session's first turn; `IMPORT` goes with the one fine-tuning turn of
//! an import (`AgentCommand::Tune`). `FULFILMENT` is the fulfilment judge's system prompt,
//! read once at the stack's start. `ROUTER` is the turn router's prompt and `RECAP`
//! frames the recap of the turns a routed target missed. Each is embedded, and replaced
//! by the file of the same name in the override folder when there is one (`InstructionSource`).
//!
//! What the user reads comes in the interface language and deck content in the
//! deck language, both given by each turn's context (`interface language` and
//! `deck language` of `<oku-slides-context>`). The files have no final newline:
//! their text goes out as is; `router.md` alone ends with one, before the turn's line. A text names a tool in backticks only when the
//! tab kind it goes to lists that tool (`instructions_tests`).

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use oku_slides_platform::config::MAX_INSTRUCTION_OVERRIDE_BYTES;
use oku_slides_platform::storage::{Storage, StorageErrorKind};
use oku_slides_session::DocumentKind;

/// Role of the agent, the tools of every tab kind, the language rule.
pub(crate) const INSTRUCTIONS: &str = include_str!("instructions/agent.md");

/// What a help tab does: files, history, presenting, themes and packs; a deck tab adds its knowledge base.
const DECK: &str = include_str!("instructions/deck.md");

/// A deck tab's knowledge base, after the deck paragraph (a help tab has none).
const KNOWLEDGE: &str = include_str!("instructions/knowledge.md");

/// What a pack tab does: edit the pack's items.
const PACK: &str = include_str!("instructions/pack.md");

/// What a theme tab does: edit the theme's tokens, parents and name.
const THEME: &str = include_str!("instructions/theme.md");

/// Write a Typst widget and put it in the deck.
pub(crate) const WIDGETS: &str = include_str!("instructions/widgets.md");

/// Slide design: story, one message per slide, form from content, theme tokens, render check.
const DESIGN: &str = include_str!("instructions/design.md");

/// Fine-tune an imported deck: the bounded loop, sent with the fine-tuning turn only.
pub(crate) const IMPORT: &str = include_str!("instructions/import.md");

/// The fulfilment judge's system prompt: what a deck turn's request misses.
pub(crate) const FULFILMENT: &str = include_str!("instructions/fulfilment.md");

/// The turn router's prompt, before the turn's facts; the router crate's bake-off reads it too.
pub(crate) const ROUTER: &str = include_str!("instructions/router.md");

/// What frames the recap of the turns another target handled.
pub(crate) const RECAP: &str = include_str!("instructions/recap.md");

/// Every embedded text, under the override file name `[paths] instructions` reads it from.
#[must_use]
pub fn embedded_files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("agent.md", INSTRUCTIONS),
        ("deck.md", DECK),
        ("knowledge.md", KNOWLEDGE),
        ("pack.md", PACK),
        ("theme.md", THEME),
        ("widgets.md", WIDGETS),
        ("design.md", DESIGN),
        ("import.md", IMPORT),
        ("fulfilment.md", FULFILMENT),
        ("router.md", ROUTER),
        ("recap.md", RECAP),
    ]
}

/// Where a tab's instructions come from: the embedded texts, each replaced by the file of
/// the same name (`agent.md`, `deck.md` …) in an override folder (`[paths] instructions`).
#[derive(Debug, Clone)]
pub(crate) enum InstructionSource {
    /// The embedded texts only (an agent started outside the stack: tests).
    Embedded,
    /// The files of `dir`, read through `storage` at each use, so an edit applies to the next session.
    Files { storage: Storage, dir: PathBuf },
}

impl InstructionSource {
    /// The texts, read now: each file of the folder replaces its embedded text.
    ///
    /// A missing file keeps the embedded text; an unreadable one (too large, not UTF-8,
    /// refused) or an empty one keeps it too, with a warning naming the file. Synchronous: call it off the
    /// async thread.
    pub(crate) fn load(&self) -> Instructions {
        let text = |name, embedded| self.text(name, embedded);
        Instructions {
            core: text("agent.md", INSTRUCTIONS),
            deck: text("deck.md", DECK),
            knowledge: text("knowledge.md", KNOWLEDGE),
            pack: text("pack.md", PACK),
            theme: text("theme.md", THEME),
            widgets: text("widgets.md", WIDGETS),
            design: text("design.md", DESIGN),
            import: text("import.md", IMPORT),
            fulfilment: text("fulfilment.md", FULFILMENT),
        }
    }

    /// The turn router's prompt (`router.md`), read now as [`Self::load`] reads its texts.
    pub(crate) fn router(&self) -> Cow<'static, str> {
        self.text("router.md", ROUTER)
    }

    /// The recap's framing (`recap.md`), read now as [`Self::load`] reads its texts.
    pub(crate) fn recap(&self) -> Cow<'static, str> {
        self.text("recap.md", RECAP)
    }

    /// The file `name` of the override folder, else `embedded`.
    fn text(&self, name: &str, embedded: &'static str) -> Cow<'static, str> {
        match self {
            Self::Embedded => Cow::Borrowed(embedded),
            Self::Files { storage, dir } => {
                read_override(storage, &dir.join(name)).map_or(Cow::Borrowed(embedded), Cow::Owned)
            }
        }
    }
}

/// The override at `path`, `None` to keep the embedded text.
fn read_override(storage: &Storage, path: &Path) -> Option<String> {
    let bytes = match storage.read_limited(path, MAX_INSTRUCTION_OVERRIDE_BYTES) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == StorageErrorKind::NotFound => return None,
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "agent instructions: override unreadable, embedded text kept");
            return None;
        }
    };
    match String::from_utf8(bytes) {
        // An empty file would send an empty text block, which agents refuse: it is a mistake, not a wish.
        Ok(text) if text.trim().is_empty() => {
            tracing::warn!(path = %path.display(), "agent instructions: override empty, embedded text kept");
            None
        }
        Ok(text) => {
            tracing::info!(path = %path.display(), "agent instructions: override used");
            Some(text)
        }
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "agent instructions: override not UTF-8, embedded text kept");
            None
        }
    }
}

/// The instruction texts of one session, embedded or overridden.
#[derive(Debug, Clone)]
pub(crate) struct Instructions {
    core: Cow<'static, str>,
    deck: Cow<'static, str>,
    knowledge: Cow<'static, str>,
    pack: Cow<'static, str>,
    theme: Cow<'static, str>,
    widgets: Cow<'static, str>,
    design: Cow<'static, str>,
    import: Cow<'static, str>,
    fulfilment: Cow<'static, str>,
}

impl Instructions {
    /// Role of the agent, the tools of every tab kind, the language rule (`agent.md`).
    pub(crate) fn core(&self) -> &str {
        &self.core
    }

    /// Write a Typst widget and put it in the deck (`widgets.md`).
    pub(crate) fn widgets(&self) -> &str {
        &self.widgets
    }

    /// The bounded loop of an import's fine-tuning turn (`import.md`).
    pub(crate) fn import(&self) -> &str {
        &self.import
    }

    /// The fulfilment judge's system prompt (`fulfilment.md`).
    pub(crate) fn fulfilment(&self) -> &str {
        &self.fulfilment
    }

    /// The design paragraph for a tab of `kind`: only a deck tab writes slides.
    pub(crate) fn design_for(&self, kind: DocumentKind) -> Option<&str> {
        match kind {
            DocumentKind::Deck => Some(&self.design),
            DocumentKind::Help
            | DocumentKind::Pack
            | DocumentKind::Theme
            | DocumentKind::Knowledge
            | DocumentKind::DataCanvas => None,
        }
    }

    /// The paragraph for a tab of `kind`; a help tab reads the deck's but the knowledge base.
    ///
    /// `None` for a view of a deck tab, which starts no agent (`Workspace::document_kind` refuses it).
    pub(crate) fn for_kind(&self, kind: DocumentKind) -> Option<String> {
        match kind {
            DocumentKind::Deck => Some(format!("{}\n\n{}", self.deck, self.knowledge)),
            DocumentKind::Help => Some(self.deck.clone().into_owned()),
            DocumentKind::Pack => Some(self.pack.clone().into_owned()),
            DocumentKind::Theme => Some(self.theme.clone().into_owned()),
            DocumentKind::Knowledge | DocumentKind::DataCanvas => None,
        }
    }
}

#[cfg(test)]
#[path = "instructions_tests.rs"]
mod instructions_tests;
