//! The packs panel's answer to a library behind its built-in (t-2162).
//!
//! A card whose pack the library holds at an older shipped version, or a fork of one
//! (`PinnedPackView::builtin_newer`), offers both: `follow_builtin` makes the built-in
//! the library's current version (its own versions stay; the deck then shows its pin as
//! drifted and offers "Use mine"), `keep_mine` keeps the user's version until the next
//! release. Both change the library, for every deck, under the same lease check as
//! `pack_make_current`.

use oku_slides_core::{Namespace, PackKind};
use snafu::{OptionExt, ensure};

use crate::agent::bounds::label;
use crate::error::{BuiltinNotAheadSnafu, NotPinnedSnafu};
use crate::library::draft_lock;
use crate::{Result, Session};

/// What to do about a library behind its built-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    /// The library's current version becomes the built-in.
    Follow,
    /// The library keeps its version until the next built-in.
    Keep,
}

impl Session {
    /// The library's current version of pinned pack `ns` becomes its built-in.
    ///
    /// # Errors
    ///
    /// Fails outside deck mode, for an unpinned pack (`NotPinned`), a library not behind
    /// (`BuiltinNotAhead`), one another tab edits (`PackOpenInTab`), or a failed write.
    pub fn pack_follow_builtin(&mut self, kind: PackKind, ns: &Namespace) -> Result<()> {
        self.answer_builtin(kind, ns, Answer::Follow)
    }

    /// The library keeps its version of pinned pack `ns` until the next built-in.
    ///
    /// # Errors
    ///
    /// Fails like [`Session::pack_follow_builtin`].
    pub fn pack_keep_mine(&mut self, kind: PackKind, ns: &Namespace) -> Result<()> {
        self.answer_builtin(kind, ns, Answer::Keep)
    }

    fn answer_builtin(&mut self, kind: PackKind, ns: &Namespace, answer: Answer) -> Result<()> {
        self.ensure_deck_mode()?;
        let pin = self.deck().pins(kind).get(ns).cloned().context(NotPinnedSnafu { namespace: ns.as_str() })?;
        ensure!(self.builtin_behind(&pin), BuiltinNotAheadSnafu { pack: ns.as_str() });
        let name = label(&self.pack_name(ns, &pin));
        let id = pin.id;
        // The lease check, a second look and the write under one `DRAFTS` scope: no editor
        // leases it and no other tab answers in between.
        let lock = draft_lock();
        let written = self.refuse_held(id, &name).and_then(|()| {
            ensure!(self.builtin_behind(&pin), BuiltinNotAheadSnafu { pack: ns.as_str() });
            match answer {
                Answer::Follow => self.library.follow_builtin(id),
                Answer::Keep => self.library.keep_mine(id),
            }
        });
        drop(lock);
        written?;
        self.pack_cache.clear();
        self.seed_cache.clear();
        self.refresh_pack_updates();
        Ok(())
    }
}

#[cfg(test)]
#[path = "deck_packs_builtin_tests.rs"]
mod deck_packs_builtin_tests;
