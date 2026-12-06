use std::path::Path;

use speculoos::prelude::*;

use super::*;

#[test]
fn files_total_size_matches_pins() {
    assert_that!(files().iter().map(|f| f.size).sum::<u64>()).is_equal_to(total_size());
    assert_that!(total_size()).is_equal_to(408_128_126);
}

#[test]
fn files_are_pinned_by_hash() {
    assert_that!(files().iter().all(|f| f.sha256.is_some_and(|h| h.len() == 64))).is_true();
}

#[test]
fn path_is_one_folder_under_models_dir() {
    assert_that!(path(Path::new("/m"))).is_equal_to(Path::new("/m/router--qwen3-0.6b").to_path_buf());
}
