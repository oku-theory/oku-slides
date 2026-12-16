//! Le fichier du deck : chargement (`load`, `load_document`), ouverture
//! (`open`), deck neuf (`new_deck`) et écriture (`write_to`, `write_file`).
//!
//! Pour un deck qui n'a pas encore de fichier : son nom, tiré du titre, et
//! une place libre dans le dossier des decks (`Budget.oku-slides.pdf`,
//! sinon `Budget 2.oku-slides.pdf`…).

use std::path::{Path, PathBuf};

use oku_slides_core::SourceBundle;
use oku_slides_render_worker::RemoteCompiled;
use snafu::{ResultExt, ensure};

use crate::deck_closure::combined_pins;
use crate::deck_widgets::DeckWidgets;
use crate::error::{InPackTabSnafu, PdfSnafu, SourcesSnafu, WriteSnafu};
use crate::files::{EXTENSION, IssuesAt, log_issues, read_document};
use crate::{Document, Result, Session, blank_deck, deck_pack, deck_theme};

/// Au-delà, le nom est coupé : les systèmes de fichiers limitent à 255 octets.
const MAX_STEM_CHARS: usize = 120;

/// Un nom de fichier sûr tiré de `title` ; `fallback` s'il n'en reste rien.
pub(crate) fn safe_stem(title: &str, fallback: &str) -> String {
    let cleaned: String = title
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '-' } else { c })
        .take(MAX_STEM_CHARS)
        .collect();
    // Pas de fichier caché ni de nom fait de points.
    let stem = cleaned.trim().trim_start_matches('.').trim();
    if stem.is_empty() { fallback.to_owned() } else { stem.to_owned() }
}

/// Le premier `dir/stem[ n].oku-slides.pdf` libre selon `taken`.
pub(crate) fn free_path(dir: &Path, stem: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let first = dir.join(format!("{stem}{EXTENSION}"));
    if !taken(&first) {
        return first;
    }
    (2..u64::MAX).map(|n| dir.join(format!("{stem} {n}{EXTENSION}"))).find(|p| !taken(p)).unwrap_or(first)
}

impl Session {
    /// Replaces the document with a blank deck, marked as such.
    ///
    /// # Errors
    ///
    /// Fails in a pack tab (`InPackTab`), if the session is not editable, if
    /// the blank deck's sources cannot be created, or if its rendering fails.
    pub fn new_deck(&mut self) -> Result<()> {
        ensure!(!self.is_pack_tab(), InPackTabSnafu);
        let sources = SourceBundle::new(blank_deck(&self.localizer), self.registry.clone()).context(SourcesSnafu)?;
        self.load(sources, None)?;
        self.doc.blank = true;
        self.persist(true);
        Ok(())
    }

    /// Loads an (already read) document into the session.
    ///
    /// # Errors
    ///
    /// Fails if the session is not editable (history, help), or if the document does not load or
    /// render.
    pub fn load(&mut self, sources: SourceBundle, path: Option<PathBuf>) -> Result<()> {
        self.ensure_editable()?;
        self.load_document(Document::new(sources, path, &self.doc_defaults))
    }

    /// Charge un document ; ses graphiques sont mis sous forme canonique,
    /// pour que la grille puisse éditer leurs données. Il se lit et se rend
    /// avec les widgets des packs qu'il épingle ; sans pack, il adopte le pack
    /// par défaut et ses besoins (voir `deck_pack`).
    pub(crate) fn load_document(&mut self, mut doc: Document) -> Result<()> {
        self.end_widget_session();
        // Before any write: the replica already dropped the inline data the view still holds.
        let lifted = self.lift_inline_sources(&mut doc.sources)?;
        // An older replica, upgraded: unsaved until the user saves it in the new format.
        doc.dirty |= lifted.upgraded;
        deck_pack::adopt_default_packs(&self.library, &mut doc.sources)?;
        deck_theme::adopt_default_theme(&self.themes, &mut doc.sources)?;
        // Une reprise ou un fichier peut porter une fermeture cassée par une fusion.
        if let Err(e) = deck_theme::repair_theme_closure(&self.themes, &mut doc.sources) {
            tracing::warn!(error = %e.one_line(), "épinglages des thèmes non réparés");
        }
        let (widgets, notice) = self.resolve_widgets(&combined_pins(doc.sources.deck()), &doc.sources.packs)?;
        let upgraded = lifted.upgraded.then(|| self.localizer.tr("notice-deck-upgraded"));
        let notice = [notice, self.dropped_notice(&lifted.dropped, IssuesAt::Open), upgraded]
            .into_iter()
            .flatten()
            .reduce(|a, b| format!("{a}\n\n{b}"));
        self.install_document(doc, widgets, notice)?;
        // The first pass's changes, once: `install_document` logs those of its own pass.
        log_issues(&lifted.warnings, &self.localizer, IssuesAt::Open);
        self.refresh_pack_updates();
        self.rerender()
    }

    /// Installs `doc` with its resolved widgets as the document; adopts nothing.
    ///
    /// The inline data of its widgets' charts and tables are lifted into deck data first, those
    /// that do not lift stripped and noticed, an older replica upgraded, dirty and noticed; `notice` (the widgets' one) is set on it. Neither renders nor reads the library.
    ///
    /// # Errors
    ///
    /// `Sources` when `migrate` refuses; the errors `install_widgets` and `fonts_renderer` return.
    ///
    /// # Blocking
    ///
    /// Installs fonts into the renderer.
    pub(crate) fn install_document(
        &mut self,
        mut doc: Document,
        widgets: DeckWidgets,
        notice: Option<String>,
    ) -> Result<()> {
        doc.sources.set_registry(widgets.registry.clone());
        // The views of the deck's own widgets, now known.
        let lifted = self.lift_inline_sources(&mut doc.sources)?;
        doc.dirty |= lifted.upgraded;
        // Le rendu des nouvelles polices (avec les nouveaux widgets) et les
        // widgets sont prêts avant de remplacer le document : si l'un
        // échoue, l'ancien document, son registre et son rendu restent.
        let fonts = (doc.sources.fonts != self.doc.sources.fonts)
            .then(|| self.fonts_renderer(&doc.sources.fonts, &widgets.set, &widgets.registry))
            .transpose()?;
        self.install_widgets(widgets)?;
        // L'avis des thèmes écartés posé sur le deck vierge, pas encore vu, suit le document (reprise d'onglet).
        let carried = self.carried_themes_notice();
        self.doc = doc;
        self.data_revision.clear();
        // Another deck: the base cells its lists read come with its renders.
        self.list_cache.clear();
        self.seed_cached_results();
        self.sync_bases();
        if let Some(text) = carried {
            self.set_notice(text);
        }
        // Un autre document : l'état d'un import ne vaut plus (`load_import` le pose après) ;
        // un document refusé plus haut laisse l'onglet et son import tels quels.
        self.import = None;
        // Un autre replica : ses rangs d'étapes ne sont plus ceux des tours notés.
        self.turn_steps = crate::agent::turn_undo::TurnSteps::default();
        // Another document: the turns' touches no longer name its elements.
        self.turn_touches.clear();
        self.turn_text = crate::agent::turn_review::TurnText::default();
        if let Some(fonts) = fonts {
            self.install_fonts(fonts);
        }
        if let Some(notice) = notice {
            self.set_notice(notice);
        }
        log_issues(&lifted.warnings, &self.localizer, IssuesAt::Open);
        if let Some(text) = self.dropped_notice(&lifted.dropped, IssuesAt::Open) {
            self.set_notice(text);
        }
        if lifted.upgraded {
            self.set_notice(self.localizer.tr("notice-deck-upgraded"));
        }
        self.ui.slide = None;
        self.ui = std::mem::take(&mut self.ui).sanitized(false);
        self.theme_list = self.themes.themes();
        Ok(())
    }

    /// Opens a `.oku-slides.pdf` (or a JSON deck, for development).
    ///
    /// # Errors
    ///
    /// Fails if the file cannot be read or is not a recognized document, or if it does not load (see
    /// [`Self::load`]).
    pub fn open(&mut self, path: &Path) -> Result<()> {
        let opened = read_document(&self.storage, path, self.source_limits, &self.registry, Some(&self.bases.files()))?;
        let (pdf, modified_elsewhere) = (opened.pdf, opened.modified_elsewhere);
        let notice = opened.notice(&self.localizer);
        // Un deck JSON n'est pas un document Oku Slides : on ne l'écrasera pas.
        self.load(opened.sources, pdf.then(|| path.to_owned()))?;
        // Received versions stay in the deck until the user validates them (`received_to_review`).
        self.refresh_pack_updates();
        tracing::info!(path = %path.display(), pdf, modified_elsewhere, "{}", self.localizer.tr("log-document-opened"));
        // Après l'avis d'un pack cassé, s'il y en a un.
        if let Some(notice) = notice {
            self.set_notice(notice);
        }
        self.doc.saved_hash = pdf.then_some(opened.hash);
        self.persist(true);
        Ok(())
    }

    /// The tab's dirty revision: grows at each edit, `None` while it holds no unsaved work.
    ///
    /// An agent's close decision holds it; a later edit makes that decision stale.
    #[must_use]
    pub fn dirty_revision(&self) -> Option<u64> {
        self.unsaved().then_some(self.edit_seq)
    }

    /// Marks the document dirty: one more edit.
    pub(crate) fn mark_dirty(&mut self) {
        self.doc.dirty = true;
        self.note_edit();
    }

    /// Counts one more edit, dirty or not yet: the dirty revision grows.
    pub(crate) fn note_edit(&mut self) {
        self.edit_seq = self.edit_seq.saturating_add(1);
    }

    /// Écrit en `.oku-slides.pdf` (`path` déjà normalisé, voir `save_path`) :
    /// PDF + blob des sources, écriture atomique.
    pub(crate) fn write_to(&mut self, path: PathBuf) -> Result<()> {
        let hash = self.write_file(&path, WriteCause::Save)?;
        self.doc.path = Some(path);
        self.doc.dirty = false;
        self.doc.usage_unsaved = false;
        self.doc.saved_hash = Some(hash);
        Ok(())
    }

    /// Écrit le document (PDF et sources) dans `path` ; son empreinte.
    pub(crate) fn write_file(&mut self, path: &Path, cause: WriteCause) -> Result<String> {
        let pdf = self.with_compiled(RemoteCompiled::pdf)?;
        self.write_pdf(path, &pdf, cause)
    }

    /// Writes `pdf` with the document's sources embedded to `path`; its hash.
    ///
    /// `pdf` is a fresh render, or the file's own bytes when only the
    /// sources changed. `[usage] store_in_deck` off writes no ledger.
    /// The cached query results are the current ready ones. A tag base the file leaves out
    /// shows `session-tag-bases-unsaved`, naming the tags pinning one: on each write the user
    /// asked for, and on a write in the background only when the set left out differs from the
    /// document's file's last write (none yet after opening, so the first one reports).
    pub(crate) fn write_pdf(&mut self, path: &Path, pdf: &[u8], cause: WriteCause) -> Result<String> {
        self.fill_cached_results();
        let (zip, left_out) = self
            .doc
            .sources
            .to_zip_pinned(self.doc_defaults.store_usage, Some(&self.bases.files()))
            .context(SourcesSnafu)?;
        let out = oku_slides_pdf::embed_sources(pdf, &zip).context(PdfSnafu)?;
        let bytes = out.len();
        let hash = oku_slides_core::asset_id(&out);
        self.storage.write_atomic(path, out).context(WriteSnafu { path })?;
        tracing::info!(path = %path.display(), bytes, "{}", self.localizer.tr("log-document-saved"));
        if cause != WriteCause::Background || left_out != self.doc.tag_bases_left_out {
            let tags = self.deck().tags_pinning(&left_out);
            if !tags.is_empty() {
                let text = self.localizer.tr_with("session-tag-bases-unsaved", &[("tags", tags.join(", ").into())]);
                self.set_notice(text);
            }
        }
        if cause != WriteCause::Copy {
            self.doc.tag_bases_left_out = left_out;
        }
        Ok(hash)
    }
}

/// Why a document file is written.
///
/// A write in the background repeats no notice the document's file already had.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WriteCause {
    /// The user saves the document's file.
    Save,
    /// The user writes a copy elsewhere: the document's file is unchanged.
    Copy,
    /// The document's file is rewritten in the background, such as the agent usage flush.
    Background,
}

#[cfg(test)]
#[path = "deck_file_tests.rs"]
mod deck_file_tests;
