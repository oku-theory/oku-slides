use std::fs;
use std::path::Path;
use std::process::Command;

use speculoos::prelude::*;

use super::*;
use crate::replay::errors::ReplayCliErrorKind;

fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

fn git_init(dir: &Path) {
    let status = Command::new("git").arg("-C").arg(dir).args(["init", "-q"]).status();
    assert_that!(status.map(|s| s.success())).is_ok_containing(true);
}

#[test]
fn outdir_tracked_folder_is_refused() {
    let dir = tempdir();
    git_init(dir.path());
    let got = check_out_dir(&dir.path().join("runs")).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayCliErrorKind::OutDirTracked);
}

#[test]
fn outdir_ignored_folder_is_accepted() {
    let dir = tempdir();
    git_init(dir.path());
    fs::write(dir.path().join(".gitignore"), "runs/\n").unwrap_or_else(|e| panic!("write: {e}"));
    assert_that!(check_out_dir(&dir.path().join("runs"))).is_ok();
    fs::create_dir_all(dir.path().join("runs/a")).unwrap_or_else(|e| panic!("mkdir: {e}"));
    assert_that!(check_out_dir(&dir.path().join("runs/a"))).is_ok();
}

#[test]
fn outdir_outside_a_work_tree_is_accepted() {
    let dir = tempdir();
    assert_that!(check_out_dir(&dir.path().join("runs"))).is_ok();
}

#[test]
fn outdir_broken_repository_is_an_error_not_accepted() {
    let dir = tempdir();
    fs::write(dir.path().join(".git"), "not a gitdir line\n").unwrap_or_else(|e| panic!("write: {e}"));
    let got = check_out_dir(&dir.path().join("runs")).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayCliErrorKind::OutDirCheck);
}
