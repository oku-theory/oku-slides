//! `adopt_pack_updates`: every older pin moves to the library's current version.

use oku_slides_core::PackKind;
use oku_slides_i18n::{Localize, Localizer};
use speculoos::prelude::*;

use crate::deck_packs::deck_packs_tests::{
    namespace_of_pack, opened_older_than_library, opened_on_newer, session_with_outdated_theme,
};
use crate::pack_updates_adopt::{AdoptedPin, UpdatedPin};
use crate::test_support::{fresh_dir, opened_on};
use crate::{Request, SessionErrorKind};

#[test]
fn adopt_pack_updates_older_pack_pin_moves_to_the_current_version() {
    let (_a, _b, mut s, theirs, mine) = opened_older_than_library();
    let ns = namespace_of_pack(&theirs);
    let adopted = s.adopt_pack_updates().unwrap();
    let expected = AdoptedPin {
        pin: UpdatedPin::Pack(PackKind::Widgets),
        namespace: ns.clone(),
        from: theirs.version(),
        to: mine.version(),
    };
    assert_that!(adopted).is_equal_to(vec![expected]);
    assert_that!(s.deck().pins(PackKind::Widgets).get(&ns).map(|p| p.version.clone()))
        .is_equal_to(Some(mine.version()));
    assert_that!(s.pack_updates()).is_equal_to(0);
}

#[test]
fn adopt_pack_updates_newer_pin_is_not_an_update_and_stays() {
    let (_a, _b, mut s, theirs, _mine) = opened_on_newer();
    let before = s.deck().clone();
    assert_that!(s.adopt_pack_updates().unwrap()).is_empty();
    assert_that!(s.deck().clone()).is_equal_to(before);
    let ns = namespace_of_pack(&theirs);
    assert_that!(s.deck().pins(PackKind::Widgets).get(&ns).map(|p| p.version.clone()))
        .is_equal_to(Some(theirs.version()));
}

#[test]
fn adopt_pack_updates_outdated_theme_moves_to_the_current_version() {
    let (_data, mut s) = session_with_outdated_theme();
    let from = s.deck_theme_pin().map(|p| p.version.clone()).unwrap();
    let adopted = s.adopt_pack_updates().unwrap();
    let to = s.deck_theme_pin().map(|p| p.version.clone()).unwrap();
    assert_that!(adopted).has_length(1);
    assert_that!((adopted[0].pin, adopted[0].namespace.as_str())).is_equal_to((UpdatedPin::Theme, "marque"));
    assert_that!((adopted[0].from.clone(), adopted[0].to.clone())).is_equal_to((from, to));
    assert_that!(s.deck_packs().unwrap().theme.outdated).is_false();
    assert_that!(s.pack_updates()).is_equal_to(0);
}

#[test]
fn adopt_pack_updates_current_deck_changes_nothing() {
    let data = fresh_dir("oku-slides-adopt-current-");
    let mut s = opened_on(data.path());
    let before = s.deck().clone();
    assert_that!(s.adopt_pack_updates().unwrap()).is_empty();
    assert_that!(s.deck().clone()).is_equal_to(before);
}

#[test]
fn adopt_pack_updates_in_history_is_refused_with_a_localized_error() {
    let (_a, _b, mut s, _theirs, _mine) = opened_older_than_library();
    s.handle(Request::HistoryOpen).unwrap();
    let err = s.adopt_pack_updates().unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::InHistory);
    let (fr, en) = (err.localize(&Localizer::new(Some("fr"))), err.localize(&Localizer::new(Some("en"))));
    assert_that!(fr).is_not_equal_to(en);
}
