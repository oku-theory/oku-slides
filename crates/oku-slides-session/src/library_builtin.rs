//! A library entry left behind its built-in (t-2162).
//!
//! The current version of a built-in entry can be an older shipped version or a local
//! fork of one (an in-place save, a guide edit): `choose` keeps it, so the built-in a
//! release ships never reaches new decks. [`Library::builtin_ahead`] names that built-in
//! unless the current version descends from it (the user edited this release) or the
//! user kept theirs for it: `kept-builtin` holds the built-in version they declined, so
//! the next release offers again.

use snafu::{OptionExt, ResultExt};
use uuid::Uuid;

use oku_slides_core::PackVersion;
use oku_slides_platform::errors::one_line;
use oku_slides_platform::storage::StorageErrorKind;

use super::Library;
use crate::Result;
use crate::error::{NoLibraryDirSnafu, UnknownPackSnafu, WriteSnafu};
use crate::library_kind::LibraryKind;
use crate::pack::Relation;

/// The built-in version the user declined, in the entry's folder.
const KEPT_FILE: &str = "kept-builtin";
/// More than a `sha256:` version needs; a longer file is not one.
const KEPT_MAX: u64 = 256;

impl<K: LibraryKind> Library<K> {
    /// The built-in version of entry `id` its current version is behind; `None` when not.
    ///
    /// Behind: the current version is not the built-in nor one of its descendants, and the
    /// user did not keep theirs against this built-in version.
    #[must_use]
    pub fn builtin_ahead(&self, id: Uuid) -> Option<PackVersion> {
        let builtin = &Self::builtin(id)?.version;
        let current = self.current(id)?;
        let behind = !matches!(self.relation(id, &current, builtin), Relation::Same | Relation::Descendant);
        (behind && self.kept(id).as_ref() != Some(builtin)).then(|| builtin.clone())
    }

    /// The current version of built-in entry `id` becomes the built-in; its own versions stay.
    ///
    /// # Errors
    ///
    /// Fails for an entry without a built-in (`UnknownPack`) or a failed write of `current`.
    pub fn follow_builtin(&self, id: Uuid) -> Result<()> {
        let builtin = &Self::builtin(id).context(UnknownPackSnafu { id })?.version;
        self.set_current(id, builtin)
    }

    /// Keeps the current version of entry `id` against its built-in until the next release.
    ///
    /// Writes the declined built-in version to `kept-builtin`; the current version is unchanged.
    ///
    /// # Errors
    ///
    /// Fails for an entry without a built-in (`UnknownPack`), without a library folder, or a
    /// failed write.
    pub fn keep_mine(&self, id: Uuid) -> Result<()> {
        let builtin = &Self::builtin(id).context(UnknownPackSnafu { id })?.version;
        let path = self.pack_dir(id).context(NoLibraryDirSnafu { kind: K::DIR })?.join(KEPT_FILE);
        self.storage.write_atomic(&path, builtin.as_str().as_bytes()).context(WriteSnafu { path: &path })?;
        let mut index = self.fresh();
        self.bump(&mut index);
        Ok(())
    }

    /// The built-in version the user kept theirs against; an unreadable file reads as none.
    ///
    /// Read on every panel refresh: a bad file is logged at debug level, and the offer, shown
    /// again, is what the user sees.
    fn kept(&self, id: Uuid) -> Option<PackVersion> {
        let path = self.pack_dir(id)?.join(KEPT_FILE);
        let bytes = match self.storage.read_limited(&path, KEPT_MAX) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == StorageErrorKind::NotFound => return None,
            Err(e) => {
                tracing::debug!(path = %path.display(), error = %one_line(&e), "kept-builtin unreadable");
                return None;
            }
        };
        let version = std::str::from_utf8(&bytes).ok().and_then(|t| PackVersion::parse(t.trim()));
        if version.is_none() {
            tracing::debug!(path = %path.display(), "kept-builtin is not a version");
        }
        version
    }
}

#[cfg(test)]
#[path = "library_builtin_tests.rs"]
mod library_builtin_tests;
