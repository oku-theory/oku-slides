//! The deck's knowledge as an OKF bundle ready to write: every text byte for byte, a generated
//! root index when the deck has none, and the raster images the texts cite, at their cited paths.
//!
//! Every path is parsed again, and one that does not parse fails: a repaired bundle never holds
//! one, so it is a bug, never something to skip. Asset bytes are only sniffed, never parsed: an
//! asset is written only under an extension of the raster type its bytes sniff to, so no consumer
//! reads an imported asset as HTML, script or SVG.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Included, Unbounded};

use snafu::OptionExt;

use super::assets::image_citations;
use super::{KnowledgeFile, KnowledgePath};
use crate::error::{BadNameSnafu, SourcesError};
use crate::media::{raster_extensions, sniff};

/// The OKF specification version, written once for [`OKF_VERSION`] and [`ROOT_INDEX`].
macro_rules! okf_version {
    () => {
        "0.3"
    };
}

/// The OKF specification version the export follows.
pub const OKF_VERSION: &str = okf_version!();

/// The root index the export adds when no file sits at `/index.md`: [`OKF_VERSION`] alone.
pub const ROOT_INDEX: &str = concat!("---\nokf_version: \"", okf_version!(), "\"\n---\n");

/// Why a cited image is not in the bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOut {
    /// The deck holds no asset with its id.
    Missing,
    /// Its bytes are not a raster (png, jpeg, gif, webp) its cited extension names.
    NotImage,
}

impl LeftOut {
    /// The Fluent select value of the reason in `issue-knowledge-link-broken`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            LeftOut::Missing => "asset-missing",
            LeftOut::NotImage => "not-image",
        }
    }
}

/// The files of an export, by bundle path, and the cited images left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OkfBundle {
    /// The bytes to write at each path.
    pub files: BTreeMap<KnowledgePath, Vec<u8>>,
    /// Each cited image not written, with the reason.
    pub left_out: BTreeMap<KnowledgePath, LeftOut>,
}

/// The OKF bundle of `knowledge`, the deck's files by id, citing images among `assets`, the
/// deck's assets by id. An empty knowledge gives an empty bundle, without a root index.
///
/// # Errors
/// [`SourcesErrorKind::BadName`](crate::error::SourcesErrorKind::BadName) when a text path is not
/// a writable knowledge path or is held by two files, a cited asset path does not parse, or a path
/// of the bundle lies under another (`/a.md/b.md` under `/a.md`): it could not be written.
pub fn okf_bundle(
    knowledge: &BTreeMap<String, KnowledgeFile>,
    assets: &BTreeMap<String, Vec<u8>>,
) -> Result<OkfBundle, SourcesError> {
    let mut files = BTreeMap::new();
    // Cited bundle path to asset id: one id may be cited under several extensions.
    let mut cited = BTreeMap::new();
    for file in knowledge.values() {
        let path = KnowledgePath::parse_writable(&file.path).ok().context(BadNameSnafu { name: file.path.as_str() })?;
        if files.insert(path, file.text.as_bytes().to_vec()).is_some() {
            return Err(BadNameSnafu { name: file.path.as_str() }.build().into());
        }
        cited.extend(image_citations(&file.path, &file.text).map(|(id, path)| (path, id)));
    }
    if !files.is_empty() {
        files.entry(KnowledgePath::root_index()).or_insert_with(|| ROOT_INDEX.as_bytes().to_vec());
    }
    let mut left_out = BTreeMap::new();
    for (at, id) in cited {
        let path = KnowledgePath::parse(&at).ok().context(BadNameSnafu { name: at.as_str() })?;
        // A text at that path (an image cited as `<hex>.md`) is the file the link names: kept.
        if files.contains_key(&path) {
            continue;
        }
        let ext = at.rsplit_once('.').map_or("", |(_, ext)| ext);
        match assets.get(&id) {
            Some(bytes) if raster_extensions(sniff(bytes)).contains(&ext) => {
                files.insert(path, bytes.clone());
            }
            Some(_) => {
                left_out.insert(path, LeftOut::NotImage);
            }
            None => {
                left_out.insert(path, LeftOut::Missing);
            }
        }
    }
    let paths: BTreeSet<&str> = files.keys().chain(left_out.keys()).map(KnowledgePath::as_str).collect();
    if let Some(name) = folder_clash(&paths) {
        return Err(BadNameSnafu { name }.build().into());
    }
    Ok(OkfBundle { files, left_out })
}

/// The first path of `paths` another one lies under (`/a.md` for `/a.md/b.md`), if any.
fn folder_clash<'a>(paths: &BTreeSet<&'a str>) -> Option<&'a str> {
    paths.iter().copied().find(|path| {
        let folder = format!("{path}/");
        // The paths under `folder` sort together, from the first one at or after it.
        paths
            .range::<str, _>((Included(folder.as_str()), Unbounded))
            .next()
            .is_some_and(|next| next.starts_with(&folder))
    })
}

#[cfg(test)]
#[path = "export_tests.rs"]
mod export_tests;
