//! A child process given a prompt on stdin and a timeout: stdout capped, stderr drained, and its
//! whole process group killed when it ends, times out or writes too much.

use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use snafu::ResultExt;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::runtime::Runtime;

use crate::replay::errors::{
    BadJudgeCommandSnafu, ChildFailedSnafu, ChildIoSnafu, ChildOutputTooLargeSnafu, ChildSpawnSnafu, ChildTimeoutSnafu,
    ReplayCliError,
};

/// Largest stdout read; one byte more is refused (`ChildOutputTooLarge`).
pub(crate) const MAX_STDOUT: u64 = 4 * 1024 * 1024;
/// The flags confining a default `claude -p` child (spec D7, D8). `--restricted`: no user,
/// project or local settings file (whose unscoped allow rules would approve any path), file
/// tools confined to the working folders; `--strict-mcp-config`: no MCP server; the mode
/// pinned to `dontAsk`: whatever the allow list does not approve is denied, never asked.
pub(crate) const CLAUDE_CONFINED: [&str; 4] = ["--restricted", "--strict-mcp-config", "--permission-mode", "dontAsk"];

/// Stderr kept for the error message; the rest is read and dropped.
const MAX_STDERR: usize = 64 * 1024;
/// How long a failed child's stderr is waited for after the child ended.
const STDERR_GRACE: Duration = Duration::from_secs(1);
/// How long a killed child is waited for, so it leaves no zombie behind.
const REAP_GRACE: Duration = Duration::from_secs(1);

/// The runtime child processes run on when no host runtime exists.
pub(crate) fn runtime() -> std::io::Result<Runtime> {
    tokio::runtime::Builder::new_current_thread().enable_io().enable_time().build()
}

/// Runs `argv` in `cwd` with `stdin` as its input; its stdout as text (invalid UTF-8 replaced).
///
/// Never through a shell. Stdin is written and stderr drained by their own tasks, so a child
/// that does not read its input or writes much on stderr never blocks.
///
/// # Errors
/// `ChildSpawn`, `ChildIo` (its output or exit cannot be read), `ChildTimeout` (the group is
/// killed), `ChildOutputTooLarge`, `ChildFailed`
/// (with the first 64 KiB of stderr), or `BadJudgeCommand` for an empty `argv`.
pub(crate) fn run_child(
    argv: &[String],
    stdin: &str,
    cwd: &Path,
    timeout: Duration,
    rt: &Runtime,
) -> Result<String, ReplayCliError> {
    let Some((program, words)) = argv.split_first() else {
        return Err(BadJudgeCommandSnafu { text: String::new(), message: "empty command" }.build().into());
    };
    rt.block_on(async {
        let mut command = Command::new(program);
        command
            .args(words)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(unix)]
        command.process_group(0);
        let mut child = command.spawn().context(ChildSpawnSnafu { program: program.clone() })?;
        let pid = child.id();
        let input = child.stdin.take().map(|mut pipe| {
            let bytes = stdin.as_bytes().to_vec();
            tokio::spawn(async move {
                // A child may end without reading all of it: its answer, not this write, says how it went.
                if let Err(e) = pipe.write_all(&bytes).await {
                    tracing::debug!(error = %e, "child process did not read all of its input");
                }
            })
        });
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let drain = child.stderr.take().map(|pipe| tokio::spawn(drain_stderr(pipe, Arc::clone(&stderr))));
        let mut stdout = child.stdout.take();
        let work = async {
            let mut out = Vec::new();
            if let Some(pipe) = stdout.as_mut() {
                pipe.take(MAX_STDOUT + 1).read_to_end(&mut out).await.context(ChildIoSnafu { program })?;
            }
            if u64::try_from(out.len()).unwrap_or(u64::MAX) > MAX_STDOUT {
                return Err(ReplayCliError::from(ChildOutputTooLargeSnafu { limit: MAX_STDOUT }.build()));
            }
            let status = child.wait().await.context(ChildIoSnafu { program })?;
            Ok::<_, ReplayCliError>((out, status))
        };
        let result = tokio::time::timeout(timeout, work).await;
        // Whatever happened, nothing the child started outlives it, and it is reaped.
        kill_group(pid);
        match tokio::time::timeout(REAP_GRACE, child.wait()).await {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => tracing::warn!(pid, error = %e, "replay: a child process could not be reaped"),
            Err(_) => tracing::warn!(pid, "replay: a killed child process did not end in time"),
        }
        if let Some(task) = input {
            task.abort();
        }
        let done = match result {
            Err(_) => Err(ChildTimeoutSnafu { seconds: timeout.as_secs() }.build().into()),
            Ok(done) => done,
        };
        let failed = matches!(&done, Ok((_, status)) if !status.success());
        if let Some(mut task) = drain {
            // The group is dead: its stderr ends at once, unless a process left the group.
            if !failed || tokio::time::timeout(STDERR_GRACE, &mut task).await.is_err() {
                task.abort();
            }
        }
        let (out, status) = done?;
        if !status.success() {
            let kept = stderr.lock().unwrap_or_else(PoisonError::into_inner);
            let stderr = String::from_utf8_lossy(&kept).trim().to_owned();
            return Err(ChildFailedSnafu { status: status.to_string(), stderr }.build().into());
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    })
}

/// Reads `pipe` to its end, keeping its first [`MAX_STDERR`] bytes in `kept`.
async fn drain_stderr(mut pipe: impl AsyncRead + Unpin, kept: Arc<Mutex<Vec<u8>>>) {
    let mut buf = [0_u8; 8192];
    loop {
        match pipe.read(&mut buf).await {
            Ok(0) => return,
            Ok(n) => {
                let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
                let room = MAX_STDERR.saturating_sub(kept.len()).min(n);
                kept.extend_from_slice(&buf[..room]);
            }
            Err(e) => {
                tracing::debug!(error = %e, "child stderr unreadable");
                return;
            }
        }
    }
}

/// Kills (`SIGKILL`) the process group `pgid`; a group already gone is fine.
#[cfg(unix)]
#[expect(unsafe_code, reason = "killpg: std cannot kill a process group")]
fn kill_group(pgid: Option<u32>) {
    // 0 would aim at our own group and 1 at init's: never a child started here.
    let Some(pgid) = pgid.and_then(|p| libc::pid_t::try_from(p).ok()) else { return };
    if pgid <= 1 {
        return;
    }
    // SAFETY: `killpg` touches no Rust memory; an empty group answers ESRCH, which is the goal.
    unsafe {
        libc::killpg(pgid, libc::SIGKILL);
    }
}

/// Elsewhere, the child alone is killed when dropped (`kill_on_drop`).
#[cfg(not(unix))]
fn kill_group(_pgid: Option<u32>) {}

#[cfg(test)]
#[path = "process_tests.rs"]
mod process_tests;
