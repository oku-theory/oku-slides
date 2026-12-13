use oku_slides_core::PackKind;
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use speculoos::prelude::*;

use crate::pack_lease::PackLease;
use crate::test_support::{adopt_deck_only_pack, fresh_dir, ns, session, session_on};
use crate::test_support_packs::{base_fork_of, ok, pack_tab_of, previous_shipped_base, scope_of};
use crate::{BASE_PACK, Session, SessionErrorKind};

/// A session whose library's current `base` forks the one shipped before the built-in.
fn behind(data: &std::path::Path) -> Session {
    let mut s = session_on(data);
    base_fork_of(&s.library, &previous_shipped_base());
    ok(s.new_deck(), "deck");
    s
}

fn answer(s: &mut Session, follow: bool) -> crate::Result<()> {
    if follow {
        s.pack_follow_builtin(PackKind::Widgets, &ns("base"))
    } else {
        s.pack_keep_mine(PackKind::Widgets, &ns("base"))
    }
}

#[test]
fn pack_follow_builtin_library_following_it_is_refused_in_french() {
    let mut s = session();
    let err = s.pack_follow_builtin(PackKind::Widgets, &ns("base")).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::BuiltinNotAhead);
    assert_that!(err.localize(&Localizer::new(Some("fr"))))
        .is_equal_to("Votre bibliothèque n'est pas en retard sur le pack intégré base".to_owned());
}

#[test]
fn pack_keep_mine_unpinned_pack_is_refused() {
    let mut s = session();
    let err = s.pack_keep_mine(PackKind::Widgets, &ns("absent")).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::UnknownNamespace);
}

#[test]
fn pack_keep_mine_deck_only_pack_is_refused() {
    let mut s = session();
    let pin = adopt_deck_only_pack(&mut s);
    let ns = s.deck().widgets.iter().find(|(_, p)| **p == pin).map(|(n, _)| n.clone()).unwrap();
    let err = s.pack_keep_mine(PackKind::Widgets, &ns).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::BuiltinNotAhead);
}

#[rstest]
#[case::follow(true)]
#[case::keep(false)]
fn answer_builtin_while_a_tab_edits_the_pack_is_refused(#[case] follow: bool) {
    let data = fresh_dir("oku-slides-builtin-lease-");
    let mut s = behind(data.path());
    let current = s.library.current(BASE_PACK);
    let _held = ok(PackLease::acquire(&scope_of(&s), BASE_PACK, "base", "Tab B"), "lease");
    assert_that!(answer(&mut s, follow).unwrap_err().kind()).is_equal_to(SessionErrorKind::PackOpenInTab);
    assert_that!(s.library.current(BASE_PACK)).is_equal_to(current);
    assert_that!(s.deck_packs().unwrap().widgets.iter().any(|p| p.builtin_newer)).is_true();
}

#[rstest]
#[case::follow(true)]
#[case::keep(false)]
fn answer_builtin_outside_deck_mode_is_refused(#[case] follow: bool) {
    let data = fresh_dir("oku-slides-builtin-tab-");
    let mut s = pack_tab_of(data.path(), crate::pack::ESSENTIEL_PACK);
    assert_that!(answer(&mut s, follow).unwrap_err().kind()).is_equal_to(SessionErrorKind::EditingPack);
}

#[test]
fn pack_follow_builtin_leaves_the_fork_pin_parallel_without_a_badge() {
    let data = fresh_dir("oku-slides-builtin-follow-");
    let mut s = behind(data.path());
    assert_that!(s.pack_updates()).is_equal_to(1);
    ok(s.pack_follow_builtin(PackKind::Widgets, &ns("base")), "suivre");
    let base = s.deck_packs().unwrap().widgets.into_iter().find(|p| p.id == BASE_PACK).unwrap();
    assert_that!(base.builtin_newer).is_false();
    // The fork and the built-in both descend from an older shipped `base`: "use mine" is
    // offered on the card, like any parallel version, without the rail's badge.
    assert_that!(base.drift).is_equal_to(Some(crate::Drift::Parallel));
    assert_that!(s.pack_updates()).is_equal_to(0);
}
