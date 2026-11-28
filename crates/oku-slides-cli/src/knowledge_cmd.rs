//! `open --out`: writes the deck's knowledge base as an OKF bundle in `<dir>/knowledge/`.

use std::path::{Path, PathBuf};

use color_eyre::eyre::{Result, eyre};
use oku_slides_core::{KnowledgePath, OkfBundle, SourceBundle, broken_links};
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_session::Storage;

use crate::log_issues;
use crate::out::Out;

/// Writes the knowledge of `bundle` under `dir/knowledge/`, each file over any earlier one and
/// none deleted, and warns of the links that name no file of the export.
///
/// A deck without knowledge writes nothing, not even the folder.
pub(crate) fn export_knowledge(storage: &Storage, out: &mut Out<'_>, bundle: &SourceBundle, dir: &Path) -> Result<()> {
    let l = out.localizer();
    let exported = bundle.okf_bundle().map_err(|e| eyre!(e.localize(l)))?;
    if exported.files.is_empty() {
        return Ok(());
    }
    for (path, bytes) in &exported.files {
        storage.write(&target(dir, path), bytes.as_slice())?;
    }
    log_issues(l, &broken_links(&bundle.deck().knowledge, &exported));
    let (files, images) = counts(&exported);
    out.line(
        "cli-knowledge-extracted",
        &[
            ("files", files.into()),
            ("images", images.into()),
            ("dir", dir.join("knowledge").display().to_string().into()),
        ],
    )?;
    Ok(())
}

/// Logs the links of `bundle`'s knowledge that name no file of its export (`check`).
///
/// They are warnings only: OKF consumers accept broken links, so validity does not change.
pub(crate) fn knowledge_warnings(l: &Localizer, bundle: &SourceBundle) -> Result<()> {
    let exported = bundle.okf_bundle().map_err(|e| eyre!(e.localize(l)))?;
    log_issues(l, &broken_links(&bundle.deck().knowledge, &exported));
    Ok(())
}

/// Where `path` goes: under `dir/knowledge/`, whatever the path says, since it is relative there.
fn target(dir: &Path, path: &KnowledgePath) -> PathBuf {
    dir.join("knowledge").join(path.as_str().trim_start_matches('/'))
}

/// The texts (the generated index included) and the images of the export.
fn counts(bundle: &OkfBundle) -> (usize, usize) {
    // A text always ends in `.md`; an exported asset always ends in a raster extension
    // (`okf_bundle` writes one only under an extension of its sniffed type), never in `.md`.
    let images =
        bundle.files.keys().filter(|path| Path::new(path.as_str()).extension().is_none_or(|ext| ext != "md")).count();
    (bundle.files.len() - images, images)
}

#[cfg(test)]
#[path = "knowledge_cmd_tests.rs"]
mod knowledge_cmd_tests;
