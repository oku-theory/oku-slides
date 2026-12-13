//! Every pack and theme update a deck can take, adopted at once.
//!
//! What the packs panel offers one by one: each pin older than the library's
//! current version (`Drift::Older`, counted by `pack_updates`) goes through
//! `pack_use_mine`, an outdated theme through `update_deck_theme`. No other
//! update path: a replay opened on an old checkpoint (`replay`, unless
//! `--keep-pins`) takes the library's versions this way. A library behind its
//! built-in (t-2162), also counted, is not adopted: following the built-in or
//! keeping a fork changes the library, a choice only the user makes.

use oku_slides_core::{Namespace, PackKind, PackVersion};

use snafu::OptionExt as _;

use crate::deck_packs::Drift;
use crate::error::NotPinnedSnafu;
use crate::{Result, Session};

/// What a pin adopted by [`Session::adopt_pack_updates`] names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdatedPin {
    /// A pack of this kind.
    Pack(PackKind),
    /// The deck's theme.
    Theme,
}

/// One pin moved to the library's current version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdoptedPin {
    /// A pack (and its kind) or the theme.
    pub pin: UpdatedPin,
    /// The namespace the deck pins it under.
    pub namespace: Namespace,
    /// The version pinned before.
    pub from: PackVersion,
    /// The version pinned now.
    pub to: PackVersion,
}

impl Session {
    /// Moves every pin older than the library to its current version: packs, then the theme.
    ///
    /// One undo step per pin, as the panel's buttons make; a deck already
    /// current changes nothing and returns an empty list. A newer or parallel
    /// pin is not an update and stays.
    ///
    /// # Errors
    ///
    /// Fails outside deck mode, or with the first refusal of `pack_use_mine` or
    /// `update_deck_theme`; the pins moved before it stay moved.
    pub fn adopt_pack_updates(&mut self) -> Result<Vec<AdoptedPin>> {
        self.ensure_deck_mode()?;
        let view = self.deck_packs()?;
        let mut adopted = Vec::new();
        let older = view.layouts.iter().chain(&view.widgets).filter(|p| p.drift == Some(Drift::Older));
        for pack in older {
            let from = self.pinned_version(pack.kind, &pack.namespace)?;
            self.pack_use_mine(pack.kind, &pack.namespace)?;
            let to = self.pinned_version(pack.kind, &pack.namespace)?;
            adopted.push(AdoptedPin { pin: UpdatedPin::Pack(pack.kind), namespace: pack.namespace.clone(), from, to });
        }
        if view.theme.outdated {
            let from = self.pinned_theme_version(&view.theme.active)?;
            self.update_deck_theme()?;
            let to = self.pinned_theme_version(&view.theme.active)?;
            adopted.push(AdoptedPin { pin: UpdatedPin::Theme, namespace: view.theme.active, from, to });
        }
        Ok(adopted)
    }

    /// The version the deck pins pack `ns` of `kind` at; a missing pin is a bug, never skipped.
    fn pinned_version(&self, kind: PackKind, ns: &Namespace) -> Result<PackVersion> {
        let pin = self.deck().pins(kind).get(ns).context(NotPinnedSnafu { namespace: ns.to_string() })?;
        Ok(pin.version.clone())
    }

    /// The version the deck pins its theme `ns` at; a missing pin is a bug, never skipped.
    fn pinned_theme_version(&self, ns: &Namespace) -> Result<PackVersion> {
        let pin = self.deck_theme_pin().context(NotPinnedSnafu { namespace: ns.to_string() })?;
        Ok(pin.version.clone())
    }
}

#[cfg(test)]
#[path = "pack_updates_adopt_tests.rs"]
mod pack_updates_adopt_tests;
