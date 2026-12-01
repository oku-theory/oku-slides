//! The write guard of `replay train`: what the optimizer changed outside its variant folder.
//!
//! Claude's scoped write rules are the confinement; this guard only detects. It fingerprints
//! its roots before the optimizer starts and again once its process group has exited.
//! Detected: any change to an entry under the roots but the variant folder; in the repository,
//! a new commit or checkout (`HEAD`), any change of status (a file modified, added, deleted or
//! made untracked, an ignored path appearing), a rewrite of any file status already lists as
//! modified or untracked (hashed), and changes to its hooks folders (`core.hooksPath` and the
//! repository's own) and config. Not detected, accepted risks (spec D7): reads anywhere; writes
//! outside the roots and the repository; a rewrite inside an already ignored path; changes git
//! does not show in status (`.git` internals other than hooks and config, such as refs of
//! other branches or the stash).
//!
//! Verifying walks the roots, hooks and config first and runs git only when they are unchanged,
//! so a config the optimizer rewrote (`core.fsmonitor`, say) never runs; every guard git call also
//! passes `-c core.fsmonitor=false`.
//!
//! The walk uses `std::fs::symlink_metadata` and `std::fs::read_dir`, never Storage: Storage
//! drops links from listings and has no lstat. A link is never followed: it is fingerprinted by
//! its target's path. Files are hashed by streaming them through Storage in 64 KiB chunks.
//! Bound: at most `max_files` entries over all roots (`GuardTooManyFiles`), so memory stays
//! small whatever the files hold; time grows with the bytes under the roots.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use oku_slides_platform::storage::{self, Storage, StorageErrorKind};
use oku_slides_replay::ReplayError;
use sha2::{Digest, Sha256};
use snafu::IntoError;

use crate::replay::errors::{ChildFailedSnafu, ChildSpawnSnafu, GuardTooManyFilesSnafu, ReplayCliError};
use crate::replay::outdir::git_command;

/// Size of a hashing read.
const CHUNK: usize = 64 * 1024;

/// What the guard watches.
#[derive(Debug, Clone)]
pub(crate) struct GuardRoots {
    /// The git work tree whose state must not change, if any.
    pub repo: Option<PathBuf>,
    /// Folders whose every entry must not change: scenario, training out, base run, start
    /// variant, evidence.
    pub dirs: Vec<PathBuf>,
    /// The variant folder the optimizer may write: neither fingerprinted nor walked.
    pub exclude: PathBuf,
    /// Most entries fingerprinted over all roots.
    pub max_files: usize,
}

/// The fingerprint of one entry, seen with `lstat`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Print {
    Dir,
    /// SHA-256 of the content, hex.
    File(String),
    /// The link's target path.
    Link(PathBuf),
    /// Neither a folder, a regular file nor a link: its kind, debug-printed.
    Other(String),
}

/// Why a fingerprint could not be taken.
enum Fail {
    /// More than `max_files` entries under this root.
    TooMany(PathBuf),
    /// This path could not be read.
    Read(PathBuf, String),
    /// Git could not tell the repository's state.
    Git(ReplayCliError),
}

/// Everything fingerprinted at one time.
#[derive(Debug, PartialEq, Eq)]
struct State {
    /// The roots, hooks folders and config, walked before git runs.
    roots: BTreeMap<PathBuf, Print>,
    /// Those and the files git's status lists.
    entries: BTreeMap<PathBuf, Print>,
    /// Git's answers about the repository: `HEAD` and the status.
    git: Vec<(String, Vec<u8>)>,
}

/// A fingerprint of the guarded roots, to compare after the optimizer ran.
#[derive(Debug)]
pub(crate) struct WriteGuard {
    roots: GuardRoots,
    /// Extra roots found at the snapshot: the repository's hooks folder and config file.
    git_paths: Vec<PathBuf>,
    state: State,
}

impl WriteGuard {
    /// Fingerprints `roots` now.
    ///
    /// # Errors
    /// `GuardTooManyFiles`; `Replay` (`Read`) for an entry that cannot be read; `ChildSpawn` or
    /// `ChildFailed` when git cannot tell the repository's state.
    pub(crate) fn snapshot(roots: &GuardRoots, storage: &Storage) -> Result<Self, ReplayCliError> {
        let mut roots = roots.clone();
        let max = roots.max_files;
        let fail = |f: Fail| fail_error(f, max);
        roots.dirs = roots.dirs.iter().map(|d| canonical(d)).collect::<Result<_, _>>().map_err(fail)?;
        roots.exclude = canonical(&roots.exclude).map_err(fail)?;
        let git_paths = match &roots.repo {
            Some(repo) => git_paths(repo).map_err(fail)?,
            None => Vec::new(),
        };
        let walk = walk_roots(&roots, &git_paths, storage).map_err(fail)?;
        let state = with_repo(walk, roots.repo.as_deref()).map_err(fail)?;
        Ok(Self { roots, git_paths, state })
    }

    /// Fingerprints the roots again: anything changed, or unreadable now, is refused.
    ///
    /// The roots, hooks and config are compared before git runs: a changed config is refused
    /// without git ever reading it.
    ///
    /// # Errors
    /// `OptimizerWroteOutside` naming the first changed path.
    pub(crate) fn verify(&self, storage: &Storage) -> Result<(), ReplayError> {
        // What can no longer be read, or holds more entries, was changed.
        // Git failing where it worked before means the repository changed.
        let changed_at = |fail: Fail, repo: Option<&Path>| match (fail, repo) {
            (Fail::TooMany(path) | Fail::Read(path, _), _) => ReplayError::optimizer_wrote_outside(&path),
            (Fail::Git(_), Some(repo)) => ReplayError::optimizer_wrote_outside(repo),
            (Fail::Git(e), None) => e.into_replay(),
        };
        let walk = walk_roots(&self.roots, &self.git_paths, storage).map_err(|f| changed_at(f, None))?;
        first_change(&self.state.roots, &walk.entries)?;
        let Some(repo) = self.roots.repo.as_deref() else { return Ok(()) };
        let now = with_repo(walk, Some(repo)).map_err(|f| changed_at(f, Some(repo)))?;
        if now.git != self.state.git {
            return Err(ReplayError::optimizer_wrote_outside(repo));
        }
        first_change(&self.state.entries, &now.entries)
    }
}

/// `OptimizerWroteOutside` naming the first entry of `before` changed or gone in `now`, or the
/// first one added.
fn first_change(before: &BTreeMap<PathBuf, Print>, now: &BTreeMap<PathBuf, Print>) -> Result<(), ReplayError> {
    let changed = before.iter().find(|(path, print)| now.get(*path) != Some(*print));
    let added = now.keys().find(|path| !before.contains_key(*path));
    match changed.map(|(path, _)| path).or(added) {
        Some(path) => Err(ReplayError::optimizer_wrote_outside(path)),
        None => Ok(()),
    }
}

/// The error a snapshot that could not be taken gives.
fn fail_error(fail: Fail, limit: usize) -> ReplayCliError {
    match fail {
        Fail::TooMany(root) => GuardTooManyFilesSnafu { root: root.display().to_string(), limit }.build().into(),
        Fail::Read(path, message) => ReplayError::read(&path, message).into(),
        Fail::Git(e) => e,
    }
}

/// `path` canonical when it exists; as given when it does not (a root that appears later is a
/// change).
///
/// # Errors
/// `Fail::Read` when it exists but cannot be resolved.
fn canonical(path: &Path) -> Result<PathBuf, Fail> {
    match storage::canonical(path) {
        Ok(path) => Ok(path),
        Err(e) if e.kind() == StorageErrorKind::NotFound => Ok(path.to_owned()),
        Err(e) => Err(Fail::Read(path.to_owned(), e.to_string())),
    }
}

/// The fingerprint of every root and git path; git is not run.
fn walk_roots<'a>(roots: &'a GuardRoots, git_paths: &[PathBuf], storage: &'a Storage) -> Result<Walk<'a>, Fail> {
    let mut walk = Walk { storage, exclude: &roots.exclude, max: roots.max_files, entries: BTreeMap::new() };
    for root in roots.dirs.iter().chain(git_paths) {
        walk.entry(root, root)?;
    }
    Ok(walk)
}

/// The walk of the roots, completed with the repository's state and the files its status lists.
fn with_repo(mut walk: Walk<'_>, repo: Option<&Path>) -> Result<State, Fail> {
    let roots = walk.entries.clone();
    let git = match repo {
        Some(repo) => {
            let state = repo_state(repo)?;
            // Status names a changed file, not its content: a second rewrite would keep the line.
            for (_, status) in state.iter().filter(|(name, _)| name == "status") {
                for rel in changed_paths(status)? {
                    walk.entry(repo, &repo.join(rel))?;
                }
            }
            state
        }
        None => Vec::new(),
    };
    Ok(State { roots, entries: walk.entries, git })
}

/// A walk under the roots.
struct Walk<'a> {
    storage: &'a Storage,
    exclude: &'a Path,
    max: usize,
    entries: BTreeMap<PathBuf, Print>,
}

impl Walk<'_> {
    /// Fingerprints `path`, under `root`, and what it holds when it is a folder.
    fn entry(&mut self, root: &Path, path: &Path) -> Result<(), Fail> {
        if path == self.exclude || self.entries.contains_key(path) {
            return Ok(());
        }
        let meta = match std::fs::symlink_metadata(path) {
            Ok(meta) => meta,
            // Not there: absent from the fingerprint, so its appearing is a change.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(Fail::Read(path.to_owned(), e.to_string())),
        };
        let kind = meta.file_type();
        let print = if kind.is_symlink() {
            Print::Link(std::fs::read_link(path).map_err(|e| Fail::Read(path.to_owned(), e.to_string()))?)
        } else if kind.is_dir() {
            Print::Dir
        } else if kind.is_file() {
            Print::File(self.hash(path)?)
        } else {
            Print::Other(format!("{kind:?}"))
        };
        if self.entries.len() >= self.max {
            return Err(Fail::TooMany(root.to_owned()));
        }
        let is_dir = print == Print::Dir;
        self.entries.insert(path.to_owned(), print);
        if is_dir {
            let read = |e: std::io::Error| Fail::Read(path.to_owned(), e.to_string());
            let mut children = Vec::new();
            for child in std::fs::read_dir(path).map_err(read)? {
                children.push(child.map_err(read)?.path());
            }
            children.sort();
            for child in children {
                self.entry(root, &child)?;
            }
        }
        Ok(())
    }

    /// SHA-256 of the file at `path`, streamed.
    fn hash(&self, path: &Path) -> Result<String, Fail> {
        let read = |e: storage::StorageError| Fail::Read(path.to_owned(), e.to_string());
        let mut reader = self.storage.reader(path).map_err(read)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0_u8; CHUNK];
        loop {
            match reader.read_chunk(&mut buf).map_err(read)? {
                0 => return Ok(hex::encode(hasher.finalize())),
                n => hasher.update(&buf[..n]),
            }
        }
    }
}

/// Runs git in `repo`; its stdout, or `Fail::Git` when it cannot start or fails.
fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>, Fail> {
    // Git runs no fsmonitor hook, whatever a config says.
    let output = git_command(repo)
        .args(["-c", "core.fsmonitor=false"])
        .args(args)
        .output()
        .map_err(|source| Fail::Git(ChildSpawnSnafu { program: "git" }.into_error(source).into()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(Fail::Git(ChildFailedSnafu { status: output.status.to_string(), stderr }.build().into()));
    }
    Ok(output.stdout)
}

/// The repository's hooks folders and config file, absolute: the hooks git runs (`core.hooksPath`
/// may point elsewhere) and the repository's own, which a changed config would turn back on.
fn git_paths(repo: &Path) -> Result<Vec<PathBuf>, Fail> {
    let path =
        |args: &[&str]| -> Result<PathBuf, Fail> { Ok(repo.join(String::from_utf8_lossy(&git(repo, args)?).trim())) };
    let common = path(&["rev-parse", "--git-common-dir"])?;
    Ok(vec![path(&["rev-parse", "--git-path", "hooks"])?, common.join("hooks"), common.join("config")])
}

/// `HEAD` (empty in a repository with no commit yet) and the status, ignored and untracked
/// files listed one by one, but folders matching an ignore pattern as one entry.
fn repo_state(repo: &Path) -> Result<Vec<(String, Vec<u8>)>, Fail> {
    let head = git(repo, &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"]).or_else(|e| match e {
        // `--verify --quiet` fails silently for an unborn HEAD.
        Fail::Git(_) if git(repo, &["rev-parse", "--git-dir"]).is_ok() && is_unborn(repo) => Ok(Vec::new()),
        other => Err(other),
    })?;
    let status = git(
        repo,
        &["--no-optional-locks", "status", "--porcelain=v1", "-z", "--untracked-files=all", "--ignored=matching"],
    )?;
    Ok(vec![("HEAD".to_owned(), head), ("status".to_owned(), status)])
}

/// The paths `status --porcelain=v1 -z` lists as modified, added or untracked, relative to the
/// work tree; ignored ones (`!!`) are left out, and a rename or copy's source (`R` or `C` in
/// either column) follows its record.
fn changed_paths(status: &[u8]) -> Result<Vec<PathBuf>, Fail> {
    let mut paths = Vec::new();
    let mut records = status.split(|b| *b == 0).filter(|r| !r.is_empty());
    while let Some(record) = records.next() {
        let (Some(code), Some(path)) = (record.get(..2), record.get(3..)) else {
            return Err(Fail::Read(PathBuf::from("."), format!("git status record {record:?}")));
        };
        if code == b"!!" {
            continue;
        }
        paths.push(status_path(path)?);
        if code.iter().any(|c| matches!(c, b'R' | b'C'))
            && let Some(source) = records.next()
        {
            paths.push(status_path(source)?);
        }
    }
    Ok(paths)
}

/// A path git printed, as raw bytes.
#[cfg(unix)]
#[expect(clippy::unnecessary_wraps, reason = "fallible off unix, where git paths must be UTF-8")]
fn status_path(bytes: &[u8]) -> Result<PathBuf, Fail> {
    use std::os::unix::ffi::OsStrExt;
    Ok(PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
}

/// A path git printed, as UTF-8.
#[cfg(not(unix))]
fn status_path(bytes: &[u8]) -> Result<PathBuf, Fail> {
    std::str::from_utf8(bytes)
        .map(PathBuf::from)
        .map_err(|e| Fail::Read(PathBuf::from(String::from_utf8_lossy(bytes).into_owned()), e.to_string()))
}

/// Whether `HEAD` names a branch with no commit yet.
fn is_unborn(repo: &Path) -> bool {
    let Ok(branch) = git(repo, &["symbolic-ref", "--quiet", "HEAD"]) else { return false };
    let branch = String::from_utf8_lossy(&branch).trim().to_owned();
    git(repo, &["show-ref", "--verify", "--quiet", &branch]).is_err()
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod guard_tests;
