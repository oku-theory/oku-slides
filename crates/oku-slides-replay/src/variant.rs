//! A variant folder: the instruction and pack files a training run proposes, checked and hashed.
//!
//! A variant comes from an optimizer agent, so it is untrusted: [`validate_variant`] walks it with
//! `std::fs::symlink_metadata` and `std::fs::read_dir` (Storage drops links from listings and
//! has no lstat, so a link would be hidden instead of refused), takes regular files only, and
//! reads each one once through Storage. The bytes it kept are what [`copy_variant`] writes and
//! [`variant_hash`] hashes: the folder is never read again.

use std::collections::BTreeMap;
use std::path::Path;

use oku_slides_platform::config::MAX_INSTRUCTION_OVERRIDE_BYTES;
use oku_slides_platform::storage::{self, Storage};
use sha2::{Digest, Sha256};

use crate::error::ReplayError;
use crate::run::write_bytes;

/// Most files a variant may hold.
pub(crate) const MAX_FILES: usize = 512;
/// Most bytes a variant's files may hold together.
pub(crate) const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// The files of a checked variant: relative paths (`/`-separated) and their bytes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariantFiles {
    files: BTreeMap<String, Vec<u8>>,
}

impl VariantFiles {
    /// The relative paths, sorted.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// The bytes of the file at `path`, when the variant has it.
    #[must_use]
    pub fn bytes(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }
}

/// The walk's running totals and what it kept.
struct Walk<'a> {
    storage: &'a Storage,
    files: BTreeMap<String, Vec<u8>>,
    bytes: u64,
}

/// What an entry of a folder is, seen with `lstat`.
enum Entry {
    Dir,
    File(u64),
}

/// Checks the variant in `dir` and keeps its files' bytes.
///
/// Allowed: `instructions/*.md` (at least one, none empty) and `packs/<name>/**`, regular files
/// and folders only.
///
/// # Errors
/// `VariantLayout` for a link, any other file or folder, a name that is not UTF-8, more than
/// 512 files or more than 8 MiB in all; `Read` when a file cannot be read.
pub fn validate_variant(dir: &Path, storage: &Storage) -> Result<VariantFiles, ReplayError> {
    let mut walk = Walk { storage, files: BTreeMap::new(), bytes: 0 };
    let mut has_instructions = false;
    for (name, path, entry) in entries(dir)? {
        match (name.as_str(), entry) {
            ("instructions", Entry::Dir) => {
                has_instructions = true;
                instructions(&mut walk, &path)?;
            }
            ("packs", Entry::Dir) => {
                for (pack, pack_path, entry) in entries(&path)? {
                    let Entry::Dir = entry else {
                        return Err(ReplayError::variant_layout(&pack_path, "packs/ holds pack folders only"));
                    };
                    tree(&mut walk, &pack_path, &format!("packs/{pack}"))?;
                }
            }
            _ => return Err(ReplayError::variant_layout(&path, "only instructions/ and packs/ are allowed")),
        }
    }
    if !has_instructions || !walk.files.keys().any(|k| k.starts_with("instructions/")) {
        return Err(ReplayError::variant_layout(&dir.join("instructions"), "at least one instruction file is needed"));
    }
    Ok(VariantFiles { files: walk.files })
}

/// The `.md` files of `instructions/`, none empty.
fn instructions(walk: &mut Walk<'_>, dir: &Path) -> Result<(), ReplayError> {
    for (name, path, entry) in entries(dir)? {
        let Entry::File(len) = entry else {
            return Err(ReplayError::variant_layout(&path, "instructions/ holds files only"));
        };
        if Path::new(&name).extension().is_none_or(|e| e != "md") {
            return Err(ReplayError::variant_layout(&path, "instruction files end in .md"));
        }
        let bytes = read(walk, &path, len)?;
        instruction_text(&path, &bytes)?;
        walk.files.insert(format!("instructions/{name}"), bytes);
    }
    Ok(())
}

/// An instruction file's bytes as read, neither empty nor above the agent's cap.
fn instruction_text(path: &Path, bytes: &[u8]) -> Result<(), ReplayError> {
    if bytes.is_empty() {
        return Err(ReplayError::variant_layout(path, "an instruction file is empty"));
    }
    // The agent would skip a larger file for its embedded text: the variant would be scored on text it never used.
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_INSTRUCTION_OVERRIDE_BYTES {
        let message = format!("an instruction file holds at most {MAX_INSTRUCTION_OVERRIDE_BYTES} bytes");
        return Err(ReplayError::variant_layout(path, message));
    }
    Ok(())
}

/// Every file under `dir`, kept as `rel/…`.
fn tree(walk: &mut Walk<'_>, dir: &Path, rel: &str) -> Result<(), ReplayError> {
    for (name, path, entry) in entries(dir)? {
        let child = format!("{rel}/{name}");
        match entry {
            Entry::Dir => tree(walk, &path, &child)?,
            Entry::File(len) => {
                let bytes = read(walk, &path, len)?;
                walk.files.insert(child, bytes);
            }
        }
    }
    Ok(())
}

/// The file at `path`, read within the walk's file and byte caps, its bytes counted.
fn read(walk: &mut Walk<'_>, path: &Path, len: u64) -> Result<Vec<u8>, ReplayError> {
    if walk.files.len() >= MAX_FILES {
        return Err(ReplayError::variant_layout(path, format!("a variant holds at most {MAX_FILES} files")));
    }
    let room = MAX_BYTES.saturating_sub(walk.bytes);
    if len > room {
        return Err(ReplayError::variant_layout(path, format!("a variant holds at most {MAX_BYTES} bytes")));
    }
    // The cap holds even when the file grew since its lstat.
    let bytes = walk.storage.read_limited(path, room).map_err(|e| ReplayError::read(path, e))?;
    walk.bytes += u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    Ok(bytes)
}

/// The entries of `dir`, each seen with `lstat`: a folder or a regular file, nothing else.
fn entries(dir: &Path) -> Result<Vec<(String, std::path::PathBuf, Entry)>, ReplayError> {
    let meta = std::fs::symlink_metadata(dir).map_err(|e| ReplayError::read(dir, e))?;
    if !meta.file_type().is_dir() {
        return Err(ReplayError::variant_layout(dir, "not a folder"));
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| ReplayError::read(dir, e))? {
        let entry = entry.map_err(|e| ReplayError::read(dir, e))?;
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            return Err(ReplayError::variant_layout(&path, "the name is not UTF-8"));
        };
        if name == "." || name == ".." || name.contains(['/', '\\']) {
            return Err(ReplayError::variant_layout(&path, "the name is not a plain file name"));
        }
        let meta = std::fs::symlink_metadata(&path).map_err(|e| ReplayError::read(&path, e))?;
        let kind = meta.file_type();
        let entry = if kind.is_dir() {
            Entry::Dir
        } else if kind.is_file() {
            Entry::File(meta.len())
        } else {
            return Err(ReplayError::variant_layout(&path, "only regular files and folders are allowed"));
        };
        out.push((name, path, entry));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// Writes `files` into the new folder `into` (its parent must exist).
///
/// # Errors
/// `Write` when `into` exists or a file cannot be written.
pub fn copy_variant(files: &VariantFiles, into: &Path, storage: &Storage) -> Result<(), ReplayError> {
    storage::create_dir(into).map_err(|e| ReplayError::write(into, e))?;
    for (rel, bytes) in &files.files {
        write_bytes(storage, &into.join(rel), bytes.clone())?;
    }
    Ok(())
}

/// SHA-256 over the sorted paths and contents, hex; each length-prefixed so no two variants collide
/// by moving bytes between a name and a content.
#[must_use]
pub fn variant_hash(files: &VariantFiles) -> String {
    let mut hasher = Sha256::new();
    for (rel, bytes) in &files.files {
        for part in [rel.as_bytes(), bytes.as_slice()] {
            hasher.update(u64::try_from(part.len()).unwrap_or(u64::MAX).to_le_bytes());
            hasher.update(part);
        }
    }
    hex::encode(hasher.finalize())
}

#[cfg(test)]
#[path = "variant_tests.rs"]
mod variant_tests;
