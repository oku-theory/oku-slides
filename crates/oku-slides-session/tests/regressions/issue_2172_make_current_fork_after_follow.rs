//! t-2172: after "Take the built-in", could making the deck's fork current again bring the
//! offer straight back? No: a fork of a built-in shares its id, and `pack_make_current`
//! refuses every built-in pack, so the panel never offers it and the session refuses it.
//! The only way back to a fork is a new edit from a deck pinning it, which the offer then
//! rightly flags again. This test keeps it so.

use oku_slides_core::{Namespace, PackKind};
use oku_slides_session::{BASE_PACK, PackUpdate, PacksEvent, SessionErrorKind, packs_event_for};
use speculoos::prelude::*;

use crate::common::{data_dir, ok, session_in};
use crate::issue_2162_library_fork_behind_builtin::{builtin_base, forked_library, library};

fn base() -> Namespace {
    Namespace::parse("base").unwrap_or_else(|| panic!("base"))
}

#[test]
fn make_current_of_the_fork_after_following_the_builtin_is_refused_and_the_offer_stays_answered() {
    let data = data_dir();
    let fork = forked_library(data.as_ref());
    let mut s = session_in(data.as_ref());
    ok(s.new_deck());
    ok(s.packs_action(PacksEvent::FollowBuiltin { kind: PackKind::Widgets, namespace: base() }));
    // The deck still pins the fork; the panel offers no way to make it current.
    assert_that!(s.deck().widgets.get(&base()).map(|p| p.version.clone())).is_equal_to(Some(fork));
    assert_that!(packs_event_for(&ok(s.deck_packs()), "base", PackUpdate::MakeCurrent)).is_none();
    let err = s.packs_action(PacksEvent::MakeCurrent { kind: PackKind::Widgets, namespace: base() }).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::PackNotMakeCurrent);
    assert_that!(library(data.as_ref()).current(BASE_PACK)).is_equal_to(Some(builtin_base()));
    let view = ok(s.deck_packs());
    assert_that!(view.widgets.iter().any(|p| p.builtin_newer)).is_false();
    assert_that!(s.snapshot().pack_updates).is_equal_to(0);
    // Locked, so nothing records "kept": the next release offers its built-in again.
    assert_that!(data.as_ref().join("widgets").join(BASE_PACK.to_string()).join("kept-builtin").exists()).is_false();
}
