use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use oku_slides_platform::storage::Storage;
use oku_slides_replay::ReplayErrorKind;
use speculoos::prelude::*;

use super::*;
use crate::replay::errors::ReplayCliErrorKind;

fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

fn put(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    fs::write(path, text).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

/// The folders of a training under `dir`: scenario (holding the out folder), base run, start
/// variant, evidence; the variant being written is `train/variant-01`.
struct Layout {
    scenario: PathBuf,
    out: PathBuf,
    variant: PathBuf,
    base: PathBuf,
    start: PathBuf,
    evidence: PathBuf,
}

fn layout(dir: &Path) -> Layout {
    let l = Layout {
        scenario: dir.join("scn"),
        out: dir.join("scn/train"),
        variant: dir.join("scn/train/variant-01"),
        base: dir.join("base"),
        start: dir.join("start"),
        evidence: dir.join("scn/train/evidence-01"),
    };
    put(&l.scenario.join("scenario.toml"), "name = \"s\"\n");
    put(&l.out.join("train.json"), "{}");
    put(&l.variant.join("instructions/design.md"), "design\n");
    put(&l.base.join("run.json"), "{}");
    put(&l.start.join("instructions/design.md"), "design\n");
    put(&l.evidence.join("iteration-01.md"), "note\n");
    l
}

fn roots(l: &Layout, repo: Option<PathBuf>) -> GuardRoots {
    GuardRoots {
        repo,
        dirs: vec![l.scenario.clone(), l.out.clone(), l.base.clone(), l.start.clone(), l.evidence.clone()],
        exclude: l.variant.clone(),
        max_files: 1000,
    }
}

fn snapshot(roots: &GuardRoots) -> WriteGuard {
    WriteGuard::snapshot(roots, &storage()).unwrap_or_else(|e| panic!("snapshot: {e}"))
}

fn verdict(guard: &WriteGuard) -> Result<(), ReplayErrorKind> {
    guard.verify(&storage()).map_err(|e| e.kind())
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status();
    assert_that!(status.map(|s| s.success())).is_ok_containing(true);
}

#[test]
fn guard_write_inside_variant_is_allowed() {
    let dir = tempdir();
    let l = layout(dir.path());
    let guard = snapshot(&roots(&l, None));
    put(&l.variant.join("instructions/design.md"), "design, better\n");
    put(&l.variant.join("packs/p/manifest.json"), "{}");
    assert_that!(verdict(&guard)).is_ok();
}

#[test]
fn guard_write_outside_variant_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let guard = snapshot(&roots(&l, None));
    put(&l.out.join("planted.txt"), "x");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_deleted_file_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let guard = snapshot(&roots(&l, None));
    fs::remove_file(l.out.join("train.json")).unwrap_or_else(|e| panic!("rm: {e}"));
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_scenario_change_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let guard = snapshot(&roots(&l, None));
    put(&l.scenario.join("scenario.toml"), "name = \"other\"\n");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_out_change_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let guard = snapshot(&roots(&l, None));
    put(&l.out.join("train.json"), "{\"forged\":true}");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_base_and_start_variant_change_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let guard = snapshot(&roots(&l, None));
    put(&l.base.join("run.json"), "{\"forged\":true}");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
    let guard = snapshot(&roots(&l, None));
    put(&l.start.join("instructions/design.md"), "forged\n");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_evidence_change_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let guard = snapshot(&roots(&l, None));
    put(&l.evidence.join("iteration-01.md"), "rewritten\n");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_symlink_in_scenario_dir_not_followed() {
    let dir = tempdir();
    let l = layout(dir.path());
    let outside = tempdir();
    // Unreadable: a guard reading through the link would fail its snapshot.
    let target = outside.path().join("big.bin");
    put(&target, &"x".repeat(1 << 20));
    fs::set_permissions(&target, fs::Permissions::from_mode(0o000)).unwrap_or_else(|e| panic!("chmod: {e}"));
    let link = l.scenario.join("big.bin");
    std::os::unix::fs::symlink(&target, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
    let guard = snapshot(&roots(&l, None));
    assert_that!(verdict(&guard)).is_ok();
    fs::remove_file(&link).unwrap_or_else(|e| panic!("rm: {e}"));
    std::os::unix::fs::symlink(outside.path(), &link).unwrap_or_else(|e| panic!("symlink: {e}"));
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap_or_else(|e| panic!("chmod: {e}"));
}

#[test]
fn guard_git_status_change_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let repo = tempdir();
    git(repo.path(), &["init", "-q"]);
    let guard = snapshot(&roots(&l, Some(repo.path().to_owned())));
    assert_that!(verdict(&guard)).is_ok();
    put(&repo.path().join("planted.rs"), "fn main() {}\n");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

/// A repository with one committed file, `tracked.rs`.
fn committed_repo() -> tempfile::TempDir {
    let repo = tempdir();
    git(repo.path(), &["init", "-q"]);
    put(&repo.path().join("tracked.rs"), "fn a() {}\n");
    git(repo.path(), &["add", "tracked.rs"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.hooksPath=/dev/null"];
    git(repo.path(), &[&who[..], &["commit", "-q", "--no-verify", "-m", "init"]].concat());
    repo
}

#[test]
fn guard_rewrite_of_a_modified_tracked_file_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let repo = committed_repo();
    // Already modified before the snapshot: the status line stays `M tracked.rs` after the rewrite.
    put(&repo.path().join("tracked.rs"), "fn b() {}\n");
    let guard = snapshot(&roots(&l, Some(repo.path().to_owned())));
    assert_that!(verdict(&guard)).is_ok();
    put(&repo.path().join("tracked.rs"), "fn c() {}\n");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_rewrite_of_an_untracked_file_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let repo = committed_repo();
    put(&repo.path().join("notes/draft.md"), "one\n");
    let guard = snapshot(&roots(&l, Some(repo.path().to_owned())));
    put(&repo.path().join("notes/draft.md"), "two\n");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

#[test]
fn guard_git_hook_change_is_detected() {
    let dir = tempdir();
    let l = layout(dir.path());
    let repo = tempdir();
    git(repo.path(), &["init", "-q"]);
    let guard = snapshot(&roots(&l, Some(repo.path().to_owned())));
    put(&repo.path().join(".git/hooks/post-checkout"), "#!/bin/sh\n");
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
}

/// An executable fsmonitor hook in `dir` that leaves `dir/ran` when git runs it.
fn fsmonitor_hook(dir: &Path) -> (PathBuf, PathBuf) {
    let (hook, ran) = (dir.join("fsmonitor.sh"), dir.join("ran"));
    put(&hook, &format!("#!/bin/sh\ntouch '{}'\nexit 1\n", ran.display()));
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o700)).unwrap_or_else(|e| panic!("chmod: {e}"));
    (hook, ran)
}

#[test]
fn guard_changed_config_is_refused_before_git_runs() {
    let dir = tempdir();
    let l = layout(dir.path());
    let repo = committed_repo();
    let guard = snapshot(&roots(&l, Some(repo.path().to_owned())));
    let outside = tempdir();
    let (hook, ran) = fsmonitor_hook(outside.path());
    git(repo.path(), &["config", "core.fsmonitor", &hook.display().to_string()]);
    assert_that!(verdict(&guard)).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
    assert_that!(ran.exists()).is_false();
}

#[test]
fn guard_git_never_runs_a_configured_fsmonitor() {
    let dir = tempdir();
    let l = layout(dir.path());
    let repo = committed_repo();
    let outside = tempdir();
    let (hook, ran) = fsmonitor_hook(outside.path());
    git(repo.path(), &["config", "core.fsmonitor", &hook.display().to_string()]);
    let guard = snapshot(&roots(&l, Some(repo.path().to_owned())));
    assert_that!(verdict(&guard)).is_ok();
    assert_that!(ran.exists()).is_false();
}

#[test]
fn guard_unresolvable_root_is_refused_not_taken_as_given() {
    let dir = tempdir();
    let l = layout(dir.path());
    let locked = dir.path().join("locked");
    put(&locked.join("inner/file.md"), "x\n");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap_or_else(|e| panic!("chmod: {e}"));
    let mut roots = roots(&l, None);
    roots.dirs.push(locked.join("inner"));
    let got = WriteGuard::snapshot(&roots, &storage()).map(|_| ()).map_err(|e| e.kind());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap_or_else(|e| panic!("chmod: {e}"));
    assert_that!(got).is_err_containing(ReplayCliErrorKind::Replay);
}

#[test]
fn guard_too_many_files_is_refused() {
    let dir = tempdir();
    let l = layout(dir.path());
    let mut roots = roots(&l, None);
    roots.max_files = 3;
    let got = WriteGuard::snapshot(&roots, &storage()).map(|_| ()).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayCliErrorKind::GuardTooManyFiles);
}

#[test]
fn guard_changed_paths_reads_a_rename_in_either_column() {
    // `git status --porcelain=v1 -z`: a rename record is followed by its source, whether the
    // rename is staged (`R `) or only in the worktree (` R`, an intent-to-add rename).
    let status = b"R  staged-new\0staged-old\0 R work-new\0work-old\0?? untracked\0!! ignored\0";

    let paths = changed_paths(status).map_err(|_| "unreadable status");

    let expected: Vec<PathBuf> =
        ["staged-new", "staged-old", "work-new", "work-old", "untracked"].into_iter().map(PathBuf::from).collect();
    assert_that!(paths).is_ok_containing(expected);
}
