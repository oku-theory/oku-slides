//! Historique du deck : lire, parcourir et restaurer une version.
//!
//! Comme pendant l'édition d'un pack, le deck attend de côté (`stash`) ;
//! un document d'aperçu montre la version, en lecture seule. Images, polices
//! et packs passent d'un document à l'autre sans copie : chaque étape qui
//! peut échouer se fait avant de les déplacer, rien ne les perd. La version
//! montrée se rend avec les widgets de son propre pack (les sources gardent
//! toute version référencée) ; le deck les retrouve en sortant.

use std::collections::BTreeMap;
use std::sync::Arc;

use snafu::ResultExt;
use time::macros::format_description;
use time::{OffsetDateTime, UtcOffset};

use oku_slides_core::{
    HistoryPreview, Issue, Namespace, PackFiles, PackPin, PackVersion, SlideChanges, SourceBundle, Version,
    slide_changes,
};
use oku_slides_i18n::Localize;
use oku_slides_render_worker::RemoteCompiled;

use crate::deck_closure::combined_pins;
use crate::deck_widgets::DeckWidgets;
use crate::error::{EditingPackSnafu, HistoryNotOpenSnafu, InHistorySnafu, ReadOnlySnafu, SourcesSnafu, VersionSnafu};
use crate::views::HistoryView;
use crate::{Document, Mode, Result, Session};

/// L'historique ouvert : les versions, et celle qui est montrée.
pub(crate) struct HistoryMode {
    preview: HistoryPreview,
    index: usize,
    version: Version,
    /// Slides de la version montrée comparées au deck mis de côté.
    changes: SlideChanges,
}

impl HistoryMode {
    pub(crate) fn view(&self) -> HistoryView<'_> {
        HistoryView { index: self.index, count: self.preview.len(), version: &self.version, changes: &self.changes }
    }
}

/// Versions de packs ou de thèmes, par empreinte.
type Versions = BTreeMap<PackVersion, PackFiles>;

/// Images, polices, packs et thèmes d'un document.
type Blobs = (Arc<BTreeMap<String, Vec<u8>>>, BTreeMap<String, Vec<u8>>, Versions, Versions);

fn take_blobs(from: &mut Document) -> Blobs {
    let s = &mut from.sources;
    let (assets, fonts) = (std::mem::take(&mut s.assets), std::mem::take(&mut s.fonts));
    (assets, fonts, std::mem::take(&mut s.packs), std::mem::take(&mut s.themes))
}

fn put_blobs(to: &mut Document, (assets, fonts, packs, themes): Blobs) {
    to.sources.assets = assets;
    to.sources.fonts = fonts;
    to.sources.packs = packs;
    to.sources.themes = themes;
}

/// La version `index` de `preview` ; une version vide si la liste l'est.
fn version_at(preview: &HistoryPreview, index: usize) -> Version {
    preview.versions().get(index).cloned().unwrap_or(Version {
        author: None,
        timestamp: 0,
        label: None,
        session_start: false,
        merge: false,
        tags: Vec::new(),
    })
}

/// La date d'une version, à l'heure de `offset`, à la minute
/// (« AAAA-MM-JJ HH:MM ») ; hors des dates représentables : l'époque Unix.
pub(crate) fn restore_date(timestamp: i64, offset: UtcOffset) -> String {
    let at = OffsetDateTime::from_unix_timestamp(timestamp)
        .ok()
        .and_then(|t| t.checked_to_offset(offset))
        .unwrap_or(OffsetDateTime::UNIX_EPOCH);
    at.format(format_description!("[year]-[month]-[day] [hour]:[minute]")).unwrap_or_default()
}

impl Session {
    /// Libellé du commit de restauration : la date de la version, à l'heure locale.
    pub(crate) fn restore_label(&self, timestamp: i64) -> String {
        let offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);
        self.localizer.tr_with("history-restore-label", &[("date", restore_date(timestamp, offset).into())])
    }

    /// Le document d'aperçu de la version `index`, et son rendu, avec les
    /// widgets du pack de cette version. Il prend les images et polices de
    /// `self.doc` une fois tout le reste réussi : en cas d'échec, `self.doc`
    /// les garde, et les widgets d'avant reviennent.
    fn version_document(&mut self, preview: &HistoryPreview, index: usize) -> Result<(Document, RemoteCompiled)> {
        let (mut deck, issues) = preview.deck_at(index).context(VersionSnafu)?;
        if !issues.is_empty() {
            tracing::debug!(index, issues = issues.len(), "version lue en partie");
        }
        let (previous, widgets_notice) = self.install_version_widgets(&combined_pins(&deck))?;
        // An older version shows its inline data lifted, in memory only: the live deck, its
        // dirty flag and notices are untouched (t-1880).
        let lifted = crate::charts::lift_stored_deck(&mut deck, &self.chart_labels, &self.registry);
        if !lifted.dropped.is_empty() {
            tracing::debug!(index, dropped = lifted.dropped.len(), "inline data of the version not lifted");
        }
        for warning in &lifted.warnings {
            tracing::debug!(index, issue = %warning.localize(&self.localizer), "version list lifted with a change");
        }
        let (compiled, mut sources) = match self.render_version(deck) {
            Ok(shown) => shown,
            Err(e) => {
                if let Some(previous) = previous
                    && let Err(back) = self.install_widgets(previous)
                {
                    tracing::error!(error = %back.one_line(), "widgets d'avant l'aperçu non réinstallés");
                }
                return Err(e);
            }
        };
        // Un pack écarté pendant ce rendu : la base, pour ces sources aussi.
        sources.set_registry(self.registry.clone());
        let mut doc = Document::new(sources, self.doc.path.clone(), &self.doc_defaults);
        doc.dirty = self.doc.dirty;
        if let Some(notice) = widgets_notice {
            self.set_notice(notice);
        }
        // L'avis en attente (celui d'un repli pendant ce rendu compris) suit le document montré.
        doc.notice = self.doc.notice.take();
        put_blobs(&mut doc, take_blobs(&mut self.doc));
        Ok((doc, compiled))
    }

    /// Les sources d'aperçu de `deck`, sur le registre installé, et leur rendu.
    fn render_version(&mut self, deck: oku_slides_core::Deck) -> Result<(RemoteCompiled, SourceBundle)> {
        let sources = SourceBundle::new(deck, self.registry.clone()).context(SourcesSnafu)?;
        let compiled = self.render_deck(&sources.deck().clone())?;
        Ok((compiled, sources))
    }

    /// Installe les widgets des packs `pins`, lus dans les sources du
    /// document montré ; rend ceux d'avant s'ils changent, et l'avis à montrer
    /// une fois l'aperçu réussi. Un pack écarté (fautif) ou aux widgets cassés
    /// se dit, comme sur le deck ; une version de pack absente des sources
    /// n'est que journalisée : le passé du deck n'a rien à corriger, et le
    /// deck dira le sien en sortant.
    fn install_version_widgets(
        &mut self,
        pins: &BTreeMap<Namespace, PackPin>,
    ) -> Result<(Option<DeckWidgets>, Option<String>)> {
        if *pins == self.widgets_pins {
            return Ok((None, None));
        }
        let (widgets, notice) = self.resolve_widgets(pins, &self.doc.sources.packs)?;
        let missing = pins.values().any(|pin| !self.doc.sources.packs.contains_key(&pin.version));
        let notice = match notice {
            Some(notice) if missing => {
                tracing::info!(notice, "pack de la version montrée absent des sources : écarté");
                None
            }
            notice => notice,
        };
        Ok((Some(self.install_widgets(widgets)?), notice))
    }

    /// Sort du mode historique : le deck mis de côté et l'historique ; la
    /// session reste en mode deck jusqu'à ce que l'appelant la replace.
    fn take_history(&mut self) -> Result<(Box<Document>, HistoryMode)> {
        match std::mem::replace(&mut self.mode, Mode::Deck) {
            Mode::History { stash, history } => Ok((stash, history)),
            other => {
                self.mode = other;
                HistoryNotOpenSnafu.fail()?
            }
        }
    }

    /// Rend le deck mis de côté, avec les images et polices de l'aperçu,
    /// l'avis que l'aperçu n'a pas encore montré, et les widgets de son pack.
    fn back_to_deck(&mut self, mut stash: Box<Document>) -> Result<()> {
        put_blobs(&mut stash, take_blobs(&mut self.doc));
        let notice = self.doc.notice.take();
        self.doc = *stash;
        if let Some(notice) = notice {
            self.set_notice(notice);
        }
        self.pull_links();
        // La version montrée avait peut-être un autre pack ; un pack écarté
        // pendant l'historique : le deck mis de côté suit.
        self.sync_widgets()
    }

    /// Refuses what would change the deck in history, help or a theme tab.
    ///
    /// The errors are `InHistory`, `ReadOnly` and `WrongDocument`. `handle`
    /// already filters requests; the agent calls methods directly
    /// (`TabSession::with`): each guards itself before any change.
    pub(crate) fn ensure_editable(&self) -> Result<()> {
        snafu::ensure!(!matches!(self.mode, Mode::History { .. }), InHistorySnafu);
        self.ensure_not_help()?;
        // A theme tab's specimen deck is not edited: only its draft is.
        let theme = crate::DocumentKind::Theme;
        snafu::ensure!(self.document_kind() != theme, crate::error::WrongDocumentSnafu { kind: theme });
        Ok(())
    }

    /// Is the session in deck mode? If not, why (help, pack, history).
    ///
    /// Deck mode is the only one to open history, move, copy or merge.
    ///
    /// # Errors
    ///
    /// Fails when read-only (`ReadOnly`), in pack mode (`EditingPack`), in history (`InHistory`)
    /// or in a theme tab (`WrongDocument`).
    pub fn ensure_deck_mode(&self) -> Result<()> {
        self.ensure_not_help()?;
        match self.mode {
            Mode::Deck => Ok(()),
            Mode::Help { .. } => ReadOnlySnafu.fail()?,
            Mode::Pack { .. } => EditingPackSnafu.fail()?,
            Mode::History { .. } => InHistorySnafu.fail()?,
            Mode::Theme { .. } => crate::document_kind::refused_in_theme_tab(),
        }
    }

    /// Opens history on the latest version; the deck is set aside.
    ///
    /// # Errors
    ///
    /// Fails outside deck mode, or if the latest version cannot be read or rendered.
    pub fn history_open(&mut self) -> Result<()> {
        self.ensure_deck_mode()?;
        let preview = self.doc.sources.history();
        let index = preview.len().saturating_sub(1);
        let (doc, compiled) = self.version_document(&preview, index)?;
        let changes = slide_changes(doc.sources.deck(), self.doc.sources.deck());
        let version = version_at(&preview, index);
        let stash = Box::new(std::mem::replace(&mut self.doc, doc));
        self.mode = Mode::History { stash, history: HistoryMode { preview, index, version, changes } };
        self.install(compiled);
        Ok(())
    }

    /// Shows version `index` (capped at the latest).
    ///
    /// # Errors
    ///
    /// Fails if history is not open (`HistoryNotOpen`), or if the targeted version cannot be read or
    /// rendered.
    pub fn history_seek(&mut self, index: usize) -> Result<()> {
        let (stash, mut history) = self.take_history()?;
        let index = index.min(history.preview.len().saturating_sub(1));
        let shown = self.version_document(&history.preview, index);
        if let Ok((doc, _)) = &shown {
            history.changes = slide_changes(doc.sources.deck(), stash.sources.deck());
            history.version = version_at(&history.preview, index);
            history.index = index;
        }
        self.mode = Mode::History { stash, history };
        let (doc, compiled) = shown?;
        self.doc = doc;
        self.install(compiled);
        Ok(())
    }

    /// Restores the shown version with a new undoable commit, and closes history.
    ///
    /// # Errors
    ///
    /// Fails if history is not open, if the restore is rejected (history stays open), or if
    /// rendering fails.
    pub fn history_restore(&mut self) -> Result<()> {
        self.refuse_linked_pins(&crate::deck_closure::combined_pins(self.doc.sources.deck()))?;
        let (mut stash, history) = self.take_history()?;
        // On failure, the deck set aside is intact (its view reads its replica back, nothing
        // pending): history stays open.
        let issues = match self.restore_version(&mut stash.sources, &history) {
            Ok(issues) => issues,
            Err(e) => {
                self.mode = Mode::History { stash, history };
                return Err(e);
            }
        };
        // Comme à la fusion : la version est restaurée telle que l'aperçu l'a lue.
        // Parties illisibles journalisées comme avant ; les constats de
        // validation ne sont pas des pertes.
        crate::files::log_issues(&issues, &self.localizer, crate::files::IssuesAt::Restore);
        stash.dirty = true;
        self.note_edit();
        // La version restaurée peut avoir un autre ensemble de modèles : `back_to_deck` le suit.
        let back = self.back_to_deck(stash);
        // The user's restore is no change of an open agent turn: its review starts from here.
        self.rebase_turn_text();
        back?;
        self.refresh_pack_updates_if_pins_changed();
        self.rerender()
    }

    /// Restores the shown version into `sources` as the preview showed it, its inline data
    /// lifted with the version's widgets (t-1880); an empty history changes nothing.
    fn restore_version(&self, sources: &mut SourceBundle, history: &HistoryMode) -> Result<Vec<Issue>> {
        if history.preview.is_empty() {
            return Ok(Vec::new());
        }
        let label = self.restore_label(history.version.timestamp);
        let (mut deck, mut issues) = history.preview.deck_at(history.index).context(VersionSnafu)?;
        // What the lift dropped or changed is logged with the version's own issues, as at open.
        let lifted = crate::charts::lift_stored_deck(&mut deck, &self.chart_labels, &self.registry);
        issues.extend(lifted.dropped);
        issues.extend(lifted.warnings);
        Ok(sources.restore((deck, issues), &label).context(SourcesSnafu)?)
    }

    /// Closes history: the deck comes back as it was.
    ///
    /// # Errors
    ///
    /// Fails if history is not open, or if the recovered deck does not render.
    pub fn history_close(&mut self) -> Result<()> {
        let (stash, _) = self.take_history()?;
        self.back_to_deck(stash)?;
        self.rerender()
    }

    /// The deck's versions, in order.
    ///
    /// # Errors
    ///
    /// Fails (`HistoryNotOpen`) if history is not open.
    pub fn history_versions(&self) -> Result<&[Version]> {
        match &self.mode {
            Mode::History { history, .. } => Ok(history.preview.versions()),
            _ => HistoryNotOpenSnafu.fail()?,
        }
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod history_tests;
