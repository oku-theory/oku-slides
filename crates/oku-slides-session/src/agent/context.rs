//! What the agent knows at each turn: the `<oku-slides-context>` block
//! (kind, interface and deck languages, theme, slide, selection, actions done
//! without it), and the undo turns (one turn = one ⌘Z entry).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use oku_slides_core::{Deck, Namespace, PackPin};
use oku_slides_data::DataId;
use oku_slides_data::limits::MAX_DATA;
use snafu::{OptionExt, ensure};

use super::Trace;
use super::bounds::{TEXT_MAX, clip, label, quoted};
use crate::error::CanvasSelectionInvalidSnafu;
use crate::widgets_edit::parse_name;
use crate::{Mode, Result, Session};

/// Length of the instruction's start in the undo label.
const LABEL_CHARS: usize = 40;

/// The longest id or name an [`AgentUi`] field may hold, in UTF-8 bytes.
pub const UI_TEXT_MAX: usize = 256;

/// What the interface shows when the instruction is given.
///
/// Page-supplied: unknown fields are refused, and [`AgentUi::within_limits`] bounds the texts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentUi {
    /// Id of the displayed slide.
    #[serde(default)]
    pub slide: Option<String>,
    /// Id of the selected element on this slide.
    #[serde(default)]
    pub element: Option<String>,
    /// Name of the selected field, as given by [`crate::FieldView`].
    #[serde(default)]
    pub field: Option<String>,
    /// The selected field is being edited in place.
    #[serde(default)]
    pub editing: bool,
    /// The active widget sub-tab (pack mode).
    #[serde(default)]
    pub widget: Option<String>,
    /// The language the interface shows: it changes live, the session keeps the one it started with.
    #[serde(default)]
    pub locale: Option<String>,
}

impl AgentUi {
    /// True if every id and name fits [`UI_TEXT_MAX`] bytes and the locale a language tag's length.
    #[must_use]
    pub fn within_limits(&self) -> bool {
        let fits = |t: &Option<String>, max: usize| t.as_ref().is_none_or(|t| t.len() <= max);
        [&self.slide, &self.element, &self.field, &self.widget].into_iter().all(|t| fits(t, UI_TEXT_MAX))
            && fits(&self.locale, LANG_TAG_MAX)
    }
}

/// How a turn began, kept with the turn: the read-aloud reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TurnOrigin {
    /// Typed or dictated into the draft, then sent.
    #[default]
    Typed,
    /// A hands-free utterance.
    Voice,
    /// A hands-free utterance that began with the wake phrase.
    Wake,
}

/// The instruction's start, cut at 40 characters ("…" included), without invisible characters.
pub(crate) fn turn_label(prompt: &str) -> String {
    clip(prompt.trim(), LABEL_CHARS)
}

/// The longest BCP 47 language tag quoted.
const LANG_TAG_MAX: usize = 35;

/// The deck's declared language for the context: quoted, `unset`, or
/// `invalid` when it is not a language tag (a received deck may carry any
/// text).
pub(crate) fn declared_language(lang: Option<&str>) -> String {
    match lang {
        None => "unset".to_owned(),
        Some(l)
            if (1..=LANG_TAG_MAX).contains(&l.len()) && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') =>
        {
            format!("{l:?}")
        }
        Some(_) => "invalid".to_owned(),
    }
}

/// The pinned packs for the context: `<namespace>=<id>`, comma separated; `none` without packs.
pub(crate) fn widget_packs(pins: &BTreeMap<Namespace, PackPin>) -> String {
    if pins.is_empty() {
        return "none".to_owned();
    }
    let packs: Vec<String> = pins.iter().map(|(ns, pin)| format!("{ns}={}", pin.id)).collect();
    packs.join(", ")
}

/// The most trial values quoted in the context.
const TRIALS_SHOWN: usize = 10;
/// Length of a trial value quoted in the context.
const TRIAL_CHARS: usize = 80;

/// The most selected data the canvas selection line names.
const CANVAS_SHOWN: usize = 10;
/// Length of a selected data's name in the context.
const CANVAS_NAME_CHARS: usize = 64;

/// A data canvas selection's ids, refused whole (`CanvasSelectionInvalid`) for more than
/// [`MAX_DATA`] ids, an empty, overlong (as [`AgentUi::within_limits`]) or invalid id, or one twice.
fn selection_ids(data: Vec<String>) -> Result<Vec<DataId>> {
    ensure!(data.len() <= MAX_DATA, CanvasSelectionInvalidSnafu);
    let mut seen = BTreeSet::new();
    let mut ids = Vec::with_capacity(data.len());
    for id in data {
        ensure!((1..=UI_TEXT_MAX).contains(&id.len()), CanvasSelectionInvalidSnafu);
        let id = DataId::try_from(id).ok().context(CanvasSelectionInvalidSnafu)?;
        ensure!(seen.insert(id.clone()), CanvasSelectionInvalidSnafu);
        ids.push(id);
    }
    Ok(ids)
}

/// " (extends A, B)" after the name of a theme that extends others; nothing otherwise.
fn extends_note(names: &[String]) -> String {
    match names {
        [] => String::new(),
        names => format!(" (extends {})", names.join(", ")),
    }
}

impl Session {
    /// The name of theme `ns` that `deck` pins; its namespace when it cannot be read.
    fn pinned_theme_name(&self, deck: &oku_slides_core::Deck, ns: &Namespace) -> String {
        let manifest = deck.themes.get(ns).and_then(|pin| self.theme_manifest(pin));
        manifest.map_or_else(|| ns.as_str().to_owned(), |m| m.name)
    }

    /// The `kind` line, then the edited pack's or theme's name and a pack tab's preview theme.
    fn write_kind_lines(&self, out: &mut String) {
        let _ = writeln!(out, "kind: {}", self.document_kind().as_str());
        match &self.mode {
            Mode::Pack { edit, .. } => {
                let _ = writeln!(out, "pack: {}", label(&edit.name));
                let preview = self.doc.sources.deck().theme.as_ref().map_or("none", Namespace::as_str);
                let _ = writeln!(out, "preview theme: {preview}");
            }
            Mode::Theme { edit, .. } => {
                let _ = writeln!(out, "theme: {}", label(&edit.draft.name));
            }
            Mode::Deck | Mode::Help { .. } | Mode::History { .. } => {}
        }
    }

    /// Opens the undo group of the agent's turn `turn` (its number in the thread).
    ///
    /// On the deck set aside too (a pack tab's preview, history's stash), as
    /// `end_turn` closes it: a save during the turn and one after it are two
    /// preview steps, never one merged step (t-1237). The deck-mode widget
    /// session ends here and at the turn's end: a session never straddles a turn's step.
    pub fn begin_turn(&mut self, turn: u32, prompt: &str) {
        self.end_widget_session();
        let label = self.localizer.tr_with("agent-undo-turn", &[("text", turn_label(prompt).into())]);
        self.doc.sources.begin_group(&label);
        if let Mode::Pack { preview: stash, .. } | Mode::History { stash, .. } = &mut self.mode {
            stash.sources.begin_group(&label);
        }
        self.turn_steps_begin(turn);
        self.turn_touches.begin(turn);
        // Only a deck tab's turn is reviewed (`turn_review`): its request and the deck's text now.
        self.turn_baseline = matches!(self.mode, Mode::Deck)
            .then(|| super::turn_review::TurnBaseline::new(prompt, self.deck(), &self.registry));
    }

    /// Closes the turn's group, on the deck set aside too (pack mode, history); returns its traces.
    ///
    /// A deck-pack tab's outbox becomes due (`mark_due`); an owner deck asks
    /// for its links' parked sends (`pull_links`). No turn open: no traces. The agent label of
    /// the knowledge stamps is cleared (`set_agent_label`).
    pub fn end_turn(&mut self) -> Vec<Trace> {
        self.end_widget_session();
        self.doc.sources.end_group();
        if let Mode::Pack { preview: stash, .. } | Mode::History { stash, .. } = &mut self.mode {
            stash.sources.end_group();
        }
        self.turn_steps_end();
        self.turn_baseline = None;
        self.agent_label = None;
        // A deck-pack tab's saves of the turn go to its owner; an owner pulls its parked ones.
        self.mark_due();
        self.pull_links();
        self.turn_touches.end().map(|turn| self.traces(turn)).unwrap_or_default()
    }

    /// Keeps data canvas `canvas`'s selection `data` for the agent's context, unless `seq` is not
    /// above the last one of `canvas`; no ids clears it (its order kept).
    ///
    /// # Errors
    ///
    /// `CanvasSelectionInvalid` (see [`selection_ids`]): the previous selection stays.
    pub(crate) fn canvas_select(&mut self, canvas: String, seq: u64, data: Vec<String>) -> Result<()> {
        let ids = selection_ids(data)?;
        if let Some((last, last_seq, _)) = &self.canvas_selection
            && *last == canvas
            && seq <= *last_seq
        {
            return Ok(());
        }
        self.canvas_selection = Some((canvas, seq, ids));
        Ok(())
    }

    /// Forgets the selection of data canvas `canvas`, which closed; another canvas's stays.
    pub(crate) fn clear_canvas_selection(&mut self, canvas: &str) {
        if self.canvas_selection.as_ref().is_some_and(|(c, _, _)| c == canvas) {
            self.canvas_selection = None;
        }
    }

    /// The `data canvas selection` line: each selected data the deck still holds, by quoted
    /// name and id, at most [`CANVAS_SHOWN`] then `… (+N)`; nothing when none is left.
    fn write_canvas_selection(&self, out: &mut String, deck: &Deck) {
        let Some((_, _, ids)) = &self.canvas_selection else { return };
        let named: Vec<String> = ids
            .iter()
            .filter_map(|id| {
                deck.data.get(id).map(|d| format!("{} (id={})", quoted(&d.name, CANVAS_NAME_CHARS), id.as_str()))
            })
            .collect();
        if named.is_empty() {
            return;
        }
        let mut shown = named[..named.len().min(CANVAS_SHOWN)].join(", ");
        if named.len() > CANVAS_SHOWN {
            let _ = write!(shown, ", … (+{})", named.len() - CANVAS_SHOWN);
        }
        let _ = writeln!(out, "data canvas selection: {shown}");
    }

    /// An action done without the agent, which it learns at the next turn.
    pub fn note(&mut self, text: impl Into<String>) {
        self.agent_notes.push(text.into());
    }

    /// The context block sent with the instruction; empties the notes.
    pub fn agent_context(&mut self, ui: &AgentUi) -> String {
        let deck = self.doc.sources.deck();
        let mut out = String::from("<oku-slides-context>\n");
        let mode = match &self.mode {
            Mode::Deck | Mode::Help { .. } => "deck".to_owned(),
            Mode::Pack { edit, .. } => format!("pack(id={})", edit.pack),
            Mode::History { history, .. } => {
                let view = history.view();
                format!("history(read_only, version={}/{})", view.index + 1, view.count)
            }
            Mode::Theme { edit, .. } => format!("theme_tab(id={})", edit.draft.base.id),
        };
        let _ = writeln!(out, "mode: {mode}");
        self.write_kind_lines(&mut out);
        // A theme tab's specimen deck has no theme: the draft stands for it.
        let theme = match &self.mode {
            Mode::Theme { edit, .. } => {
                let names: Vec<String> = self.draft_parents(&edit.draft).into_iter().map(|p| p.name).collect();
                format!("theme (draft): {}{}", edit.draft.name, extends_note(&names))
            }
            Mode::Deck | Mode::Help { .. } | Mode::History { .. } | Mode::Pack { .. } => {
                let manifest = deck.theme.as_ref().and_then(|ns| self.theme_manifest(deck.themes.get(ns)?));
                match manifest {
                    Some(m) => {
                        let names: Vec<String> = m.extends.iter().map(|ns| self.pinned_theme_name(deck, ns)).collect();
                        format!("theme: {}{}", m.name, extends_note(&names))
                    }
                    None => "theme: none".to_owned(),
                }
            }
        };
        // The language the interface shows; without it (or unknown), the session's.
        let locale = ui.locale.as_deref().and_then(oku_slides_i18n::shipped).unwrap_or(self.localizer.locale());
        let _ = writeln!(
            out,
            "interface language: {} ({locale}) · deck language: {} · {theme} · widget_packs: {}",
            // `locale` is shipped: its name exists (`locales!`), the code is only a fallback.
            oku_slides_i18n::english_name(locale).unwrap_or(locale),
            declared_language(deck.params.lang.as_deref()),
            widget_packs(self.deck_pins())
        );
        let current = ui.slide.as_deref().and_then(|id| deck.slides.iter().enumerate().find(|(_, s)| s.id == id));
        // The current slide numbers, so "slide N" resolves against the deck as it is now: on a
        // long deck, those around the slide the user is on (the first ones when it is not in the deck).
        if matches!(self.mode, Mode::Deck | Mode::Help { .. } | Mode::History { .. }) {
            let focus: Vec<usize> = current.iter().map(|(i, _)| *i).collect();
            let _ = writeln!(out, "slides: {}", crate::lint::numbering(deck, &focus).join(" · "));
        }
        if let Some((i, slide)) = current {
            let _ = writeln!(
                out,
                "slide: {} ({}/{}) kind={} title={}",
                slide.id,
                i + 1,
                deck.slides.len(),
                slide.kind,
                quoted(slide.params.text("title").unwrap_or(""), TEXT_MAX)
            );
        }
        if ui.element.is_some() || ui.field.is_some() {
            let _ = writeln!(
                out,
                "selection: element={} field={} editing={}",
                ui.element.as_deref().unwrap_or("-"),
                ui.field.as_deref().unwrap_or("-"),
                ui.editing
            );
        }
        // An invalid name is not quoted: it comes as is from the interface.
        if let Some(w) = ui.widget.as_deref().and_then(|w| parse_name(w).ok()) {
            // Its trial values, those of `set_widget_trial`.
            match self.example_values(None, &w).ok().filter(|m| !m.is_empty()) {
                Some(m) => {
                    let mut shown: Vec<String> = m
                        .iter()
                        .take(TRIALS_SHOWN)
                        .map(|(k, v)| {
                            format!(
                                "{} = {}",
                                Value::from(k.as_str()),
                                clip(&v.to_string().replace('<', "\\u003c"), TRIAL_CHARS)
                            )
                        })
                        .collect();
                    if m.len() > TRIALS_SHOWN {
                        shown.push("…".into());
                    }
                    let _ = writeln!(out, "widget: {} · trial: {}", w.as_str(), shown.join(", "));
                }
                None => {
                    let _ = writeln!(out, "widget: {}", w.as_str());
                }
            }
        }
        self.write_canvas_selection(&mut out, deck);
        // The finished turn whose changes are on top of the undo stack: what `undo_turn` takes.
        if let Some(turn) = self.undo_turn() {
            let _ = writeln!(out, "undoable_turn: {turn}");
        }
        if !self.agent_notes.is_empty() {
            out.push_str("since_last_turn:\n");
            for note in self.agent_notes.drain(..) {
                let _ = writeln!(out, "  - {note}");
            }
        }
        out.push_str("</oku-slides-context>");
        out
    }
}

#[cfg(test)]
#[path = "context_tests.rs"]
mod context_tests;
