//! Fixtures shared by the knowledge tests: an asset id's hex, sniffable bytes and deck maps.

use std::collections::BTreeMap;

use super::KnowledgeFile;

pub(crate) const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
pub(crate) const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01";
pub(crate) const JPEG: &[u8] = b"\xFF\xD8\xFF\xE0\0\x10JFIF\0";
pub(crate) const GIF: &[u8] = b"GIF89a\x01\0\x01\0";
pub(crate) const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>";

/// A knowledge map from `(id, path, text)`.
pub(crate) fn knowledge(files: &[(&str, &str, &str)]) -> BTreeMap<String, KnowledgeFile> {
    files
        .iter()
        .map(|&(id, path, text)| (id.to_owned(), KnowledgeFile { path: path.to_owned(), text: text.to_owned() }))
        .collect()
}

/// The deck assets: `sha256:HEX` holding `bytes`.
pub(crate) fn assets(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(format!("sha256:{HEX}"), bytes.to_vec())])
}
