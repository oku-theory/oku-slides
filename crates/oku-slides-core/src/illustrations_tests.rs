use speculoos::prelude::*;

use super::{ILLUSTRATIONS, illustration};

#[test]
fn names_are_unique_and_none_is_not_one() {
    let mut names: Vec<_> = ILLUSTRATIONS.iter().map(|i| i.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_that!(names.len()).is_equal_to(ILLUSTRATIONS.len());
    assert_that!(illustration("none")).is_none();
}

#[test]
fn every_illustration_has_tags_and_a_description() {
    for i in ILLUSTRATIONS {
        assert_that!(i.tags.is_empty()).named(i.name).is_false();
        assert_that!(i.description.is_empty()).named(i.name).is_false();
    }
}

#[test]
fn lookup_finds_a_bundled_illustration() {
    assert_that!(illustration("shield").map(|i| i.name)).is_equal_to(Some("shield"));
}
