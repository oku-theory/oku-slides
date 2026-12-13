//! t-2170: as for packs (t-2162), the library's current built-in theme could be a local fork
//! of an older shipped version; `choose` kept it, so new decks never took the newer built-in
//! and nothing offered it. The theme section of the packs panel now offers "Take the
//! built-in" and "Keep mine", and the rail counts it.

use std::path::Path;

use oku_slides_core::PackVersion;
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_session::{DEFAULT_THEME, PAPIER_NAMESPACE, PacksEvent, Storage, ThemeLibrary, deck_packs_panel};
use speculoos::prelude::*;

use crate::common::{data_dir, ns, ok, session_in};

fn themes(data: &Path) -> ThemeLibrary {
    ThemeLibrary::new(Some(data.join("themes")), ok(Storage::local()))
}

/// The shipped Papier versions, oldest first, from the repo's shipped history.
fn shipped_papier() -> Vec<PackVersion> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../typst/oku-slides/themes/versions.txt");
    let text = ok(std::fs::read_to_string(path));
    let hexes = text.lines().filter_map(|l| l.strip_prefix("papier "));
    hexes.map(|h| PackVersion::from_hex(h.trim()).unwrap_or_else(|| panic!("papier version"))).collect()
}

fn oldest_papier() -> PackVersion {
    shipped_papier().first().cloned().unwrap_or_else(|| panic!("papier history"))
}

/// The built-in Papier's version: the last shipped, read apart from the library.
fn builtin_papier() -> PackVersion {
    shipped_papier().last().cloned().unwrap_or_else(|| panic!("papier history"))
}

/// A library whose current Papier is a local fork of its oldest shipped version; the fork's version.
fn forked_library(data: &Path) -> PackVersion {
    let lib = themes(data);
    let mut m = lib.by_namespace(&ns(PAPIER_NAMESPACE)).map_or_else(|| panic!("papier"), |s| s.manifest);
    m.parent = Some(oldest_papier());
    m.created = "2026-12-01T00:00:00Z".into();
    let fork = ok(m.to_files());
    ok(lib.add_version(DEFAULT_THEME, &fork));
    ok(lib.set_current(DEFAULT_THEME, &fork.version()));
    fork.version()
}

fn theme_newer(s: &oku_slides_session::Session) -> bool {
    ok(s.deck_packs()).theme.builtin_newer
}

#[test]
fn theme_library_fork_of_an_older_builtin_is_offered_the_builtin() {
    let data = data_dir();
    forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    assert_that!(theme_newer(&s)).is_true();
    assert_that!(s.snapshot().pack_updates).is_equal_to(1);
    let panel = ok(serde_json::to_string(&deck_packs_panel(&ok(s.deck_packs()), &Localizer::new(Some("fr")))));
    for id in ["theme-builtin-newer", "theme-follow-builtin", "theme-keep-mine"] {
        assert_that!(panel.contains(&format!("\"{id}\""))).is_true();
    }
    // "Use mine" waits for the answer, as on pack cards.
    assert_that!(panel.contains("\"theme-update\"")).is_false();
}

#[test]
fn theme_answers_while_a_tab_edits_the_theme_are_refused() {
    let data = data_dir();
    let fork = forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    let mut tab = session_in(data.as_ref());
    ok(tab.open_theme_here(DEFAULT_THEME));
    for event in [PacksEvent::ThemeFollowBuiltin, PacksEvent::ThemeKeepMine] {
        let err = s.packs_action(event).unwrap_err();
        assert_that!(err.kind()).is_equal_to(oku_slides_session::SessionErrorKind::ThemeOpenInTab);
    }
    assert_that!(themes(data.as_ref()).current(DEFAULT_THEME)).is_equal_to(Some(fork));
    assert_that!(theme_newer(&s)).is_true();
}

#[test]
fn theme_follow_builtin_makes_the_library_and_new_decks_take_the_builtin() {
    let data = data_dir();
    forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    ok(s.packs_action(PacksEvent::ThemeFollowBuiltin));
    let builtin = builtin_papier();
    assert_that!(themes(data.as_ref()).current(DEFAULT_THEME)).is_equal_to(Some(builtin.clone()));
    assert_that!(theme_newer(&s)).is_false();
    assert_that!(s.snapshot().pack_updates).is_equal_to(0);
    ok(s.new_deck());
    let pinned = s.deck().themes.get(&ns(PAPIER_NAMESPACE)).map(|p| p.version.clone());
    assert_that!(pinned).is_equal_to(Some(builtin));
}

#[test]
fn theme_keep_mine_hides_the_offer_and_keeps_the_fork() {
    let data = data_dir();
    let fork = forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    ok(s.packs_action(PacksEvent::ThemeKeepMine));
    assert_that!(themes(data.as_ref()).current(DEFAULT_THEME)).is_equal_to(Some(fork));
    assert_that!(theme_newer(&s)).is_false();
    assert_that!(s.snapshot().pack_updates).is_equal_to(0);
}

#[test]
fn theme_follow_builtin_of_a_library_following_it_is_refused() {
    let data = data_dir();
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    assert_that!(theme_newer(&s)).is_false();
    let err = s.packs_action(PacksEvent::ThemeFollowBuiltin).unwrap_err();
    assert_that!(err.kind()).is_equal_to(oku_slides_session::SessionErrorKind::BuiltinNotAhead);
    let (fr, en) = (err.localize(&Localizer::new(Some("fr"))), err.localize(&Localizer::new(Some("en"))));
    assert_that!(fr.contains("bibliothèque")).is_true();
    assert_that!(fr).is_not_equal_to(en);
}
