//! t-2162: the library's current `base` was a local fork of an older shipped version (an
//! in-place save, a guide edit). `choose` kept it forever: new decks and the agent saw the
//! old widgets and nothing offered the built-in. The packs panel now says a newer built-in
//! ships; "use the built-in" makes the library follow it, "keep mine" hides the offer until
//! the next built-in release.

use std::path::Path;

use oku_slides_core::{Namespace, PackFiles, PackKind};
use oku_slides_session::{BASE_PACK, PackLibrary, PackManifest, PacksEvent, Storage, builtin_versions, read_pack_dir};
use speculoos::prelude::*;

use crate::common::{data_dir, ok, session_in};

/// A `base` shipped several versions before the current one, from the repo fixtures.
fn old_shipped_base() -> PackFiles {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/packs/base-100fe5ab");
    let storage = ok(Storage::local());
    ok(read_pack_dir(&storage, &dir, 1 << 20)).unwrap_or_else(|| panic!("fixture base-100fe5ab"))
}

/// A local child of `old` with nothing changed but its dates, as an in-place save writes it.
fn local_fork(old: &PackFiles) -> PackFiles {
    let mut m = ok(PackManifest::from_files(old));
    m.parent = Some(old.version());
    m.created = "2026-12-01T00:00:00Z".into();
    ok(m.to_files(PackKind::Widgets, old.widgets().clone()))
}

pub(crate) fn library(data: &Path) -> PackLibrary {
    PackLibrary::new(Some(data.join("widgets")), None, crate::common::no_user_themes(), ok(Storage::local()))
}

/// A library whose current `base` is a local fork of an old shipped version; the fork's version.
pub(crate) fn forked_library(data: &Path) -> oku_slides_core::PackVersion {
    let fork = local_fork(&old_shipped_base());
    let lib = library(data);
    ok(lib.add_version(BASE_PACK, &fork));
    ok(lib.set_current(BASE_PACK, &fork.version()));
    fork.version()
}

fn base() -> Namespace {
    Namespace::parse("base").unwrap_or_else(|| panic!("base"))
}

pub(crate) fn builtin_base() -> oku_slides_core::PackVersion {
    builtin_versions()
        .iter()
        .find(|b| b.manifest.id == BASE_PACK)
        .map_or_else(|| panic!("built-in base"), |b| b.version.clone())
}

fn base_card_newer(s: &oku_slides_session::Session) -> bool {
    let card = ok(s.deck_packs()).widgets.into_iter().find(|p| p.id == BASE_PACK);
    card.map_or_else(|| panic!("base card"), |p| p.builtin_newer)
}

#[test]
fn library_fork_of_an_older_builtin_is_offered_the_builtin() {
    let data = data_dir();
    let fork = forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    assert_that!(s.deck().widgets.get(&base()).map(|p| p.version.clone())).is_equal_to(Some(fork));
    assert_that!(base_card_newer(&s)).is_true();
    assert_that!(s.snapshot().pack_updates).is_equal_to(1);
}

#[test]
fn follow_builtin_makes_the_library_and_new_decks_take_the_builtin() {
    let data = data_dir();
    forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    ok(s.packs_action(PacksEvent::FollowBuiltin { kind: PackKind::Widgets, namespace: base() }));
    assert_that!(library(data.as_ref()).current(BASE_PACK)).is_equal_to(Some(builtin_base()));
    assert_that!(base_card_newer(&s)).is_false();
    // The open deck still pins the fork, parallel to the built-in: no badge.
    assert_that!(s.snapshot().pack_updates).is_equal_to(0);
    ok(s.new_deck());
    assert_that!(s.deck().widgets.get(&base()).map(|p| p.version.clone())).is_equal_to(Some(builtin_base()));
}

#[test]
fn keep_mine_hides_the_offer_and_keeps_the_fork() {
    let data = data_dir();
    let fork = forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    ok(s.packs_action(PacksEvent::KeepMine { kind: PackKind::Widgets, namespace: base() }));
    assert_that!(library(data.as_ref()).current(BASE_PACK)).is_equal_to(Some(fork));
    assert_that!(base_card_newer(&s)).is_false();
    assert_that!(s.snapshot().pack_updates).is_equal_to(0);
}

#[test]
fn a_library_on_the_older_shipped_version_itself_is_offered_the_builtin() {
    let data = data_dir();
    let old = old_shipped_base();
    let lib = library(data.as_ref());
    ok(lib.add_version(BASE_PACK, &old));
    ok(lib.set_current(BASE_PACK, &old.version()));
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    assert_that!(base_card_newer(&s)).is_true();
    assert_that!(s.snapshot().pack_updates).is_equal_to(1);
}

#[test]
fn a_library_following_the_builtin_or_editing_it_is_not_offered() {
    let data = data_dir();
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    assert_that!(base_card_newer(&s)).is_false();
    assert_that!(s.snapshot().pack_updates).is_equal_to(0);
    let lib = library(data.as_ref());
    let current = builtin_versions().iter().find(|b| b.manifest.id == BASE_PACK).map(|b| b.files.clone());
    let edited = local_fork(&current.unwrap_or_else(|| panic!("built-in base")));
    ok(lib.add_version(BASE_PACK, &edited));
    ok(lib.set_current(BASE_PACK, &edited.version()));
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    assert_that!(base_card_newer(&s)).is_false();
    assert_that!(s.snapshot().pack_updates).is_equal_to(0);
}
