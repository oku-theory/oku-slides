//! Une génération rendue par le travailleur : SVG, PNG et PDF à la demande.
//!
//! Règles (voir aussi `client`) : un export d'une autre époque répond
//! `Stale` sans appel ; un échec borné accuse le pack (hors essai) ; le
//! `Drop` met `Release` en file.

use std::sync::Arc;

use oku_slides_render::{BaseCells, Diagnostic, Finding, Layout, RenderError, UndrawnChart};

use crate::client::{Deferred, RenderWorker, Shared, blame, unexpected};
use crate::protocol::{CompiledHeader, Request, Response, SlotId};

/// Libère une génération au `Drop` de sa poignée.
///
/// À part de [`RemoteCompiled`] : un type sans `Drop` se construit par mise à
/// jour de structure (`..autre`).
struct Release {
    shared: Arc<Shared>,
    slot: SlotId,
    generation: u64,
    epoch: u64,
}

impl Drop for Release {
    fn drop(&mut self) {
        let (slot, generation, epoch) = (self.slot, self.generation, self.epoch);
        self.shared.defer(Deferred::Release { slot, generation, epoch });
    }
}

/// Une génération rendue par le travailleur ; les pages s'exportent à la demande.
pub struct RemoteCompiled {
    /// Warnings from the Typst compilation of this generation.
    pub warnings: Vec<Diagnostic>,
    /// Un échec borné y accuse le pack ; `false` pour un emplacement d'essai.
    accuse: bool,
    worker: RenderWorker,
    slot: SlotId,
    pub(crate) generation: u64,
    /// Époque du travailleur qui a rendu cette génération.
    epoch: u64,
    hashes: Vec<u128>,
    /// What each page draws ([`RemoteCompiled::page_look`]).
    looks: Vec<u128>,
    layout: Layout,
    /// The base cells the list views of this generation read.
    base_cells: Vec<BaseCells>,
    /// The deck's charts it could not draw.
    undrawn_charts: Vec<UndrawnChart>,
    /// The slide lint of this generation; `None` when its render did not ask for it.
    lint: Option<Vec<Finding>>,
    /// `None` pour une copie de test, qui ne libère rien.
    _release: Option<Release>,
}

impl std::fmt::Debug for RemoteCompiled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteCompiled")
            .field("slot", &self.slot)
            .field("generation", &self.generation)
            .field("pages", &self.hashes.len())
            .field("warnings", &self.warnings)
            .finish_non_exhaustive()
    }
}

/// `pages` `u128` hashes read from their 32-digit hexadecimal form; `what` names them in the
/// error, which leaves out the worker's text.
fn hex_hashes(hex: &[String], pages: usize, what: &str) -> Result<Vec<u128>, RenderError> {
    if hex.len() != pages {
        return Err(RenderError::frame(format!("{what}: {} for {pages} pages", hex.len())));
    }
    hex.iter()
        .enumerate()
        .map(|(i, h)| {
            let digits = h.len() == 32 && h.bytes().all(|b| b.is_ascii_hexdigit());
            let parsed = if digits { u128::from_str_radix(h, 16).ok() } else { None };
            parsed.ok_or_else(|| RenderError::frame(format!("{what} {i}: not 32 hexadecimal digits")))
        })
        .collect()
}

impl RemoteCompiled {
    /// La génération que décrit `header`, rendue dans l'emplacement `slot` à l'époque `epoch`.
    ///
    /// Un en-tête invalide est une erreur ; la génération est alors libérée.
    pub(crate) fn from_header(
        worker: RenderWorker,
        slot: SlotId,
        epoch: u64,
        accuse: bool,
        header: CompiledHeader,
    ) -> Result<Self, RenderError> {
        let CompiledHeader {
            generation,
            page_count,
            page_hashes,
            page_looks,
            mut layout,
            tokens,
            warnings,
            base_cells,
            undrawn_charts,
            lint,
            ..
        } = header;
        // Créée d'abord : si l'en-tête est invalide, son `Drop` libère la génération.
        let release = Release { shared: worker.1.clone(), slot, generation, epoch };
        let hashes = hex_hashes(&page_hashes, page_count, "page hash")?;
        let looks = hex_hashes(&page_looks, page_count, "page look")?;
        layout.tokens = tokens;
        Ok(Self {
            warnings,
            accuse,
            worker,
            slot,
            generation,
            epoch,
            hashes,
            looks,
            layout,
            base_cells,
            undrawn_charts,
            lint,
            _release: Some(release),
        })
    }

    /// Number of pages of the rendered document.
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.hashes.len()
    }

    /// Empreinte d'une page : sert de clé de cache pour son SVG.
    #[must_use]
    pub fn page_hash(&self, index: usize) -> Option<u128> {
        self.hashes.get(index).copied()
    }

    /// Hash of what a page draws: equal for pages that look the same (`Compiled::page_look`).
    #[must_use]
    pub fn page_look(&self, index: usize) -> Option<u128> {
        self.looks.get(index).copied()
    }

    /// Pages, boîtes, zones et jetons du document.
    #[must_use]
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The base cells the list views of this generation read, by base.
    #[must_use]
    pub fn base_cells(&self) -> &[BaseCells] {
        &self.base_cells
    }

    /// The deck's charts this generation could not draw.
    #[must_use]
    pub fn undrawn_charts(&self) -> &[UndrawnChart] {
        &self.undrawn_charts
    }

    /// The slide lint of this generation, in deck order; `None` unless its render asked for it
    /// (`with_lint` of [`RenderSlot::render`](crate::RenderSlot::render)): linting costs, so
    /// only the renders whose findings are read do it (t-2012).
    #[must_use]
    pub fn lint(&self) -> Option<&[Finding]> {
        self.lint.as_deref()
    }

    /// SVG of a page (0-based).
    ///
    /// # Errors
    ///
    /// Fails (`Stale`) if the generation comes from a previous worker, if the export
    /// fails, or if the worker does not start, dies or exceeds its bounds.
    /// An SVG that is not UTF-8 is a `Frame` error.
    pub fn svg(&self, index: usize) -> Result<String, RenderError> {
        let bytes = self.bytes(&Request::Svg { slot: self.slot, generation: self.generation, page: index })?;
        String::from_utf8(bytes).map_err(|e| RenderError::frame(e.to_string()))
    }

    /// PNG of page `index` (0 = first), at `pixel_per_pt` pixels per point.
    ///
    /// # Errors
    ///
    /// Fails (`Stale`) if the generation comes from a previous worker, if the export
    /// fails, or if the worker does not start, dies or exceeds its bounds.
    pub fn png(&self, index: usize, pixel_per_pt: f32) -> Result<Vec<u8>, RenderError> {
        self.bytes(&Request::Png { slot: self.slot, generation: self.generation, page: index, pixel_per_pt })
    }

    /// PDF of the whole document.
    ///
    /// # Errors
    ///
    /// Fails (`Stale`) if the generation comes from a previous worker, if the export
    /// fails, or if the worker does not start, dies or exceeds its bounds.
    pub fn pdf(&self) -> Result<Vec<u8>, RenderError> {
        self.bytes(&Request::Pdf { slot: self.slot, generation: self.generation })
    }

    /// Un export de cette génération ; un échec borné accuse le pack (hors essai).
    ///
    /// Une génération d'un travailleur précédent répond `Stale` sans appel.
    fn bytes(&self, req: &Request) -> Result<Vec<u8>, RenderError> {
        let mut link = self.worker.link();
        if link.restarts != self.epoch {
            return Err(RenderError::stale());
        }
        let packs: Vec<_> = if self.accuse {
            link.state.slots.get(&self.slot).map(|s| s.packs.clone()).unwrap_or_default()
        } else {
            Vec::new()
        };
        self.worker.prepare_for(&mut link, &packs)?;
        // `prepare` a pu relancer le travailleur.
        if link.restarts != self.epoch {
            return Err(RenderError::stale());
        }
        match link.call(req, &[]) {
            Ok((Response::Bytes, payload)) => Ok(payload),
            Ok((Response::Error { error }, _)) => Err(error.into_render()),
            Ok((other, _)) => Err(unexpected(&other)),
            Err(e) => {
                blame(&mut link, &packs, &e);
                Err(e)
            }
        }
    }

    /// Copie de la poignée, sans `Release` au `Drop`.
    #[cfg(test)]
    pub(crate) fn clone_handle_for_test(&self) -> Self {
        Self {
            warnings: self.warnings.clone(),
            accuse: self.accuse,
            worker: self.worker.clone(),
            slot: self.slot,
            generation: self.generation,
            epoch: self.epoch,
            hashes: self.hashes.clone(),
            looks: self.looks.clone(),
            layout: self.layout.clone(),
            base_cells: self.base_cells.clone(),
            undrawn_charts: self.undrawn_charts.clone(),
            lint: self.lint.clone(),
            _release: None,
        }
    }
}
