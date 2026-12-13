use speculoos::prelude::*;

use crate::PackLibrary;
use crate::pack::BASE_PACK;
use crate::test_support::{builtin, fresh_dir};
use crate::test_support_packs::{base_fork_of as current_child_of, previous_shipped_base as previous_shipped};

fn library(dir: &std::path::Path) -> PackLibrary {
    let storage = crate::Storage::local().unwrap_or_else(|e| panic!("stockage : {e}"));
    PackLibrary::new(Some(dir.join("widgets")), None, crate::ThemeLibrary::builtin_only(), storage)
}

#[test]
fn builtin_ahead_following_the_builtin_is_none() {
    let dir = fresh_dir("builtin-ahead-");
    assert_that!(library(dir.path()).builtin_ahead(BASE_PACK)).is_none();
}

#[test]
fn builtin_ahead_editing_the_builtin_is_none() {
    let dir = fresh_dir("builtin-ahead-");
    let lib = library(dir.path());
    current_child_of(&lib, &builtin(BASE_PACK).version);
    assert_that!(lib.builtin_ahead(BASE_PACK)).is_none();
}

#[test]
fn builtin_ahead_fork_of_an_older_shipped_version_names_the_builtin() {
    let dir = fresh_dir("builtin-ahead-");
    let lib = library(dir.path());
    current_child_of(&lib, &previous_shipped());
    assert_that!(lib.builtin_ahead(BASE_PACK)).is_equal_to(Some(builtin(BASE_PACK).version.clone()));
}

#[test]
fn follow_builtin_makes_the_builtin_current_and_keeps_the_fork() {
    let dir = fresh_dir("builtin-ahead-");
    let lib = library(dir.path());
    let fork = current_child_of(&lib, &previous_shipped());
    lib.follow_builtin(BASE_PACK).unwrap_or_else(|e| panic!("suivre : {e}"));
    assert_that!(lib.current(BASE_PACK)).is_equal_to(Some(builtin(BASE_PACK).version.clone()));
    assert_that!(lib.version(BASE_PACK, &fork).is_some()).is_true();
    assert_that!(lib.builtin_ahead(BASE_PACK)).is_none();
}

#[test]
fn keep_mine_hides_this_builtin_only() {
    let dir = fresh_dir("builtin-ahead-");
    let lib = library(dir.path());
    let fork = current_child_of(&lib, &previous_shipped());
    lib.keep_mine(BASE_PACK).unwrap_or_else(|e| panic!("garder : {e}"));
    assert_that!(lib.builtin_ahead(BASE_PACK)).is_none();
    assert_that!(lib.current(BASE_PACK)).is_equal_to(Some(fork));
    // Kept against another built-in: the release after it offers again.
    let kept = dir.path().join("widgets").join(BASE_PACK.to_string()).join("kept-builtin");
    std::fs::write(&kept, previous_shipped().as_str()).unwrap_or_else(|e| panic!("écriture : {e}"));
    assert_that!(lib.builtin_ahead(BASE_PACK)).is_equal_to(Some(builtin(BASE_PACK).version.clone()));
}

#[test]
fn builtin_ahead_and_follow_builtin_of_a_user_pack_are_none_and_refused() {
    let dir = fresh_dir("builtin-ahead-");
    let lib = library(dir.path());
    let id = uuid::Uuid::new_v4();
    assert_that!(lib.builtin_ahead(id)).is_none();
    assert_that!(lib.follow_builtin(id).unwrap_err().kind()).is_equal_to(crate::SessionErrorKind::UnknownPack);
}

#[test]
fn builtin_ahead_with_an_oversized_kept_file_still_offers() {
    let dir = fresh_dir("builtin-ahead-");
    let lib = library(dir.path());
    current_child_of(&lib, &previous_shipped());
    let kept = dir.path().join("widgets").join(BASE_PACK.to_string()).join("kept-builtin");
    let big = format!("{}{}", builtin(BASE_PACK).version.as_str(), " ".repeat(1024));
    std::fs::write(&kept, big).unwrap_or_else(|e| panic!("écriture : {e}"));
    assert_that!(lib.builtin_ahead(BASE_PACK)).is_equal_to(Some(builtin(BASE_PACK).version.clone()));
}

#[test]
fn builtin_ahead_with_an_unreadable_kept_file_still_offers() {
    let dir = fresh_dir("builtin-ahead-");
    let lib = library(dir.path());
    current_child_of(&lib, &previous_shipped());
    let kept = dir.path().join("widgets").join(BASE_PACK.to_string()).join("kept-builtin");
    std::fs::write(&kept, "not a version").unwrap_or_else(|e| panic!("écriture : {e}"));
    assert_that!(lib.builtin_ahead(BASE_PACK)).is_equal_to(Some(builtin(BASE_PACK).version.clone()));
}
