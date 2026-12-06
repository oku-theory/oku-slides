//! t-2085: a deck pinning a built-in pack two or more shipped versions behind was not offered
//! the update. The library holds only the current built-in (whose `parent` is the version
//! shipped just before), so the parent chain stopped there and the pin read as parallel:
//! no badge, no panel drift, nothing for `replay --update-packs` to adopt.

use std::path::{Path, PathBuf};

use oku_slides_core::{Namespace, PackFiles};
use oku_slides_session::{BASE_PACK, Drift, PackLibrary, Request, Storage, builtin_versions, read_pack_dir};
use speculoos::prelude::*;

use crate::common::{data_dir, ok, session_in};

/// A `base` shipped nine versions before the current one, a synthetic pack from the repo fixtures.
fn old_shipped_base() -> PackFiles {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/packs/base-100fe5ab");
    let storage = ok(Storage::local());
    ok(read_pack_dir(&storage, &dir, 1 << 20)).unwrap_or_else(|| panic!("fixture base-100fe5ab"))
}

/// A file saved by someone whose library has `old` as its current `base`: a new deck pins it.
fn deck_pinning(them: &Path, old: &PackFiles) -> PathBuf {
    // Started first: a session refuses to start on a current `base` that no longer compiles.
    let mut s = session_in(them);
    let lib = PackLibrary::new(Some(them.join("widgets")), None, crate::common::no_user_themes(), ok(Storage::local()));
    ok(lib.add_version(BASE_PACK, old));
    ok(lib.set_current(BASE_PACK, &old.version()));
    ok(s.new_deck());
    let base = Namespace::parse("base").unwrap_or_else(|| panic!("base"));
    assert_that!(s.deck().widgets.get(&base).map(|p| p.version.clone())).is_equal_to(Some(old.version()));
    let path = them.join("ancien.oku-slides.pdf");
    ok(s.handle(Request::Save { path: Some(path.clone()), overwrite: false }));
    path
}

#[test]
fn deck_pinning_a_base_several_releases_old_is_offered_and_adopts_the_current_one() {
    let (me, them) = (data_dir(), data_dir());
    let old = old_shipped_base();
    let path = deck_pinning(&them, &old);
    let mut s = session_in(&me);
    ok(s.open(&path));
    assert_that!(s.snapshot().pack_updates).is_equal_to(1);
    let base = ok(s.deck_packs()).widgets.into_iter().find(|p| p.id == BASE_PACK).map(|p| p.drift);
    assert_that!(base).is_equal_to(Some(Some(Drift::Older)));
    let adopted = ok(s.adopt_pack_updates());
    assert_that!(adopted.iter().map(|a| a.from.clone()).collect::<Vec<_>>()).is_equal_to(vec![old.version()]);
    let current = builtin_versions().iter().find(|b| b.manifest.id == BASE_PACK).map(|b| b.version.clone());
    let base_ns = Namespace::parse("base").unwrap_or_else(|| panic!("base"));
    assert_that!(s.deck().widgets.get(&base_ns).map(|p| p.version.clone())).is_equal_to(current);
}
