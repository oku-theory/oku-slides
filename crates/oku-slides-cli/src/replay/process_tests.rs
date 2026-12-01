use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use speculoos::prelude::*;

use super::*;
use crate::replay::errors::ReplayCliErrorKind;

fn rt() -> Runtime {
    runtime().unwrap_or_else(|e| panic!("runtime: {e}"))
}

fn sh(script: &str, stdin: &str, within: Duration) -> Result<String, ReplayCliError> {
    let argv = vec!["/bin/sh".to_owned(), "-c".to_owned(), script.to_owned()];
    run_child(&argv, stdin, Path::new("/"), within, &rt())
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/replay").join(name)
}

fn kind(result: Result<String, ReplayCliError>) -> ReplayCliErrorKind {
    match result {
        Ok(out) => panic!("succeeded with {out:?}"),
        Err(e) => e.kind(),
    }
}

#[test]
fn process_echo_gives_stdin_back() {
    assert_that!(sh("cat", "the prompt", Duration::from_secs(10))).is_ok().is_equal_to("the prompt".to_owned());
}

#[test]
fn process_hang_ends_at_timeout() {
    let start = Instant::now();
    let argv = vec![fixture("hang.sh").display().to_string()];
    let result = run_child(&argv, "", Path::new("/"), Duration::from_millis(300), &rt());
    assert_that!(kind(result)).is_equal_to(ReplayCliErrorKind::ChildTimeout);
    assert_that!(start.elapsed()).is_less_than(Duration::from_secs(5));
}

#[test]
fn process_timeout_kills_the_whole_group() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let pid_file = dir.path().join("pid");
    let script = format!("sleep 30 & echo $! > '{}'; wait", pid_file.display());
    assert_that!(kind(sh(&script, "", Duration::from_millis(300)))).is_equal_to(ReplayCliErrorKind::ChildTimeout);
    let pid = std::fs::read_to_string(&pid_file).unwrap_or_else(|e| panic!("pid: {e}")).trim().to_owned();
    assert_that!(exists(&pid)).is_false();
}

/// Whether `pid` still exists, as a running process or a zombie not yet reaped.
fn exists(pid: &str) -> bool {
    std::process::Command::new("/bin/kill")
        .args(["-0", pid])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap_or_else(|e| panic!("kill: {e}"))
        .success()
}

#[test]
fn process_timeout_reaps_the_child() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let pid_file = dir.path().join("pid");
    let script = format!("echo $$ > '{}'; sleep 30", pid_file.display());
    assert_that!(kind(sh(&script, "", Duration::from_millis(300)))).is_equal_to(ReplayCliErrorKind::ChildTimeout);
    let pid = std::fs::read_to_string(&pid_file).unwrap_or_else(|e| panic!("pid: {e}")).trim().to_owned();
    // A killed child not waited for stays a zombie, which `kill -0` still finds.
    assert_that!(exists(&pid)).is_false();
}

#[test]
fn process_output_over_cap_reaps_the_child() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let pid_file = dir.path().join("pid");
    let script = format!("echo $$ > '{}'; head -c {} /dev/zero; sleep 30", pid_file.display(), MAX_STDOUT + 1);
    assert_that!(kind(sh(&script, "", Duration::from_secs(20)))).is_equal_to(ReplayCliErrorKind::ChildOutputTooLarge);
    let pid = std::fs::read_to_string(&pid_file).unwrap_or_else(|e| panic!("pid: {e}")).trim().to_owned();
    assert_that!(exists(&pid)).is_false();
}

#[test]
fn process_nonzero_exit_keeps_stderr() {
    let err = sh("echo boom >&2; exit 3", "", Duration::from_secs(10)).err().unwrap_or_else(|| panic!("exit 3 passed"));
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::ChildFailed);
    assert_that!(err.to_string()).contains("boom");
}

#[test]
fn process_output_over_cap_is_refused() {
    let script = format!("head -c {} /dev/zero", MAX_STDOUT + 1);
    assert_that!(kind(sh(&script, "", Duration::from_secs(20)))).is_equal_to(ReplayCliErrorKind::ChildOutputTooLarge);
}

#[test]
fn process_output_at_cap_is_kept() {
    let script = format!("head -c {MAX_STDOUT} /dev/zero");
    let out = sh(&script, "", Duration::from_secs(20)).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(out.len() as u64).is_equal_to(MAX_STDOUT);
}

#[test]
fn process_large_stderr_does_not_block() {
    let out = sh("head -c 1048576 /dev/zero >&2; echo done", "", Duration::from_secs(20));
    assert_that!(out).is_ok().is_equal_to("done\n".to_owned());
}

#[test]
fn process_large_stdin_unread_does_not_block() {
    let prompt = "x".repeat(4 * 1024 * 1024);
    assert_that!(sh("echo early", &prompt, Duration::from_secs(20))).is_ok().is_equal_to("early\n".to_owned());
}

#[test]
fn process_missing_program_is_a_spawn_error() {
    let argv = vec!["/nonexistent/judge".to_owned()];
    let result = run_child(&argv, "", Path::new("/"), Duration::from_secs(1), &rt());
    assert_that!(kind(result)).is_equal_to(ReplayCliErrorKind::ChildSpawn);
}
