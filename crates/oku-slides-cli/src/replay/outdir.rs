//! The output folder of a run: never one git would track.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use oku_slides_platform::storage::{self, StorageErrorKind};

use crate::replay::errors::{OutDirCheckSnafu, OutDirTrackedSnafu, ReplayCliError};

/// What git prints for a folder outside any work tree, in the C locale.
const NOT_A_REPOSITORY: &str = "not a git repository";

fn check_failed(out: &Path, message: &dyn std::fmt::Display) -> ReplayCliError {
    OutDirCheckSnafu { path: out.display().to_string(), message: message.to_string() }.build().into()
}

/// The closest existing folder at or above `path`, canonical, and the rest of `path` below it.
///
/// `None` when no folder up to the root exists; an unreadable one is an error.
fn existing_ancestor(out: &Path, path: &Path) -> Result<Option<(PathBuf, PathBuf)>, ReplayCliError> {
    let mut rest = Vec::new();
    let mut at = path;
    loop {
        match storage::canonical(at) {
            Ok(found) => return Ok(Some((found, rest.iter().rev().collect()))),
            Err(e) if e.kind() == StorageErrorKind::NotFound => {}
            Err(e) => return Err(check_failed(out, &e)),
        }
        let (Some(name), Some(parent)) = (at.file_name(), at.parent()) else { return Ok(None) };
        rest.push(name.to_owned());
        at = parent;
    }
}

/// The variables that would point git at another repository than the folder it runs in.
const GIT_REDIRECTS: [&str; 3] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"];

/// `git -C dir`, its messages in English, deaf to the variables that would redirect it (a
/// command run from a git hook inherits them).
pub(crate) fn git_command(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    for name in GIT_REDIRECTS {
        cmd.env_remove(name);
    }
    cmd.env("LC_ALL", "C").arg("-C").arg(dir).stdin(Stdio::null());
    cmd
}

/// Runs git in `dir`; a git that cannot start is an error.
fn git(out: &Path, dir: &Path, args: &[&str], path: Option<&Path>) -> Result<Output, ReplayCliError> {
    let mut cmd = git_command(dir);
    cmd.args(args);
    if let Some(path) = path {
        cmd.arg("--").arg(path);
    }
    cmd.output().map_err(|e| check_failed(out, &e))
}

/// Whether `dir` is in a git work tree; only git's "not a git repository" means it is not.
fn in_work_tree(out: &Path, dir: &Path) -> Result<bool, ReplayCliError> {
    let output = git(out, dir, &["rev-parse", "--is-inside-work-tree"], None)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if output.status.success() {
        // `false` inside a `.git` folder: git tracks nothing there.
        return Ok(String::from_utf8_lossy(&output.stdout).trim() == "true");
    }
    if stderr.contains(NOT_A_REPOSITORY) { Ok(false) } else { Err(check_failed(out, &stderr.trim())) }
}

/// The top folder of the git work tree `dir` is in; `None` outside any.
///
/// # Errors
/// `OutDirCheck` when git cannot start or fails for another reason than "not a git repository".
pub(crate) fn work_tree(dir: &Path) -> Result<Option<PathBuf>, ReplayCliError> {
    if !in_work_tree(dir, dir)? {
        return Ok(None);
    }
    let output = git(dir, dir, &["rev-parse", "--show-toplevel"], None)?;
    if !output.status.success() {
        return Err(check_failed(dir, &String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(Some(PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())))
}

/// Refuses an output folder inside a git work tree that git does not ignore.
///
/// Runs write large binary files: in the repository they belong in an ignored folder. A folder
/// outside any work tree is accepted. Fails closed: a git that cannot start or answer is an error.
///
/// # Errors
/// `OutDirTracked` for a folder git would track, `OutDirCheck` when that cannot be told.
pub(crate) fn check_out_dir(out: &Path) -> Result<(), ReplayCliError> {
    let absolute = std::path::absolute(out).map_err(|e| check_failed(out, &e))?;
    let Some((anchor, below)) = existing_ancestor(out, &absolute)? else { return Ok(()) };
    if !in_work_tree(out, &anchor)? {
        return Ok(());
    }
    // A file inside: a `runs/` pattern matches a folder git cannot see yet.
    let probe = anchor.join(below).join("run.json");
    let output = git(out, &anchor, &["check-ignore", "-q"], Some(&probe))?;
    match output.status.code() {
        Some(0) => Ok(()),
        Some(1) => Err(OutDirTrackedSnafu { path: out.display().to_string() }.build().into()),
        _ => Err(check_failed(out, &String::from_utf8_lossy(&output.stderr).trim())),
    }
}

#[cfg(test)]
#[path = "outdir_tests.rs"]
mod outdir_tests;
