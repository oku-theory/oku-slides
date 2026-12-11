//! The deadlock detector of scenario tests, bounded by CPU time as well as wall time (t-2134).
//!
//! A scenario that renders in several tabs takes seconds; on a loaded machine, many more in
//! wall time. Like a render timeout (t-2122), the bound counts the work done: a scenario
//! deadlocks once it has run its limit **and** used that much CPU time (this process and its
//! render workers), or once it has run [`STALL_FACTOR`] times its limit whatever it used.
//!
//! The CPU time is the whole test process's: nextest runs each test in its own process.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use oku_slides_render_worker::{STALL_FACTOR, over_limit};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// The work a scenario may do before it counts as looping: 6.6 s of CPU time at most
/// measured under a load average of 100 (t-2134).
const LIMIT: Duration = Duration::from_secs(10);

/// The same for a scenario that restarts a workspace, which renders every woken tab again:
/// 8.7 s of CPU time at most measured under the same load.
const RESTART_LIMIT: Duration = Duration::from_secs(20);

/// How often the detector checks a running scenario: walking the process table costs
/// tens of milliseconds of this process's CPU time, which it counts.
const POLL: Duration = Duration::from_secs(1);

/// Runs `f` on another thread; panics if it deadlocks or loops (see the module).
pub(crate) fn within<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    within_limit(LIMIT, f)
}

/// [`within`] for a scenario that restarts a workspace.
pub(crate) fn within_restarts<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    within_limit(RESTART_LIMIT, f)
}

fn within_limit<R: Send + 'static>(limit: Duration, f: impl FnOnce() -> R + Send + 'static) -> R {
    let mut sys = System::new();
    let before = family_cpu_time(&mut sys);
    let started = Instant::now();
    let (done, finished) = mpsc::channel();
    let scenario = std::thread::spawn(move || {
        let _ = done.send(f());
    });
    loop {
        match finished.recv_timeout(POLL) {
            Ok(answer) => return answer,
            Err(RecvTimeoutError::Disconnected) => match scenario.join() {
                Err(payload) => std::panic::resume_unwind(payload), // The scenario's own message.
                Ok(()) => panic!("the scenario ended without an answer"),
            },
            Err(RecvTimeoutError::Timeout) => {}
        }
        let wall = started.elapsed();
        if wall < limit {
            continue; // Below the limit nothing is over: spare the process table walk.
        }
        // A worker that exited took its CPU time along: under-counting only waits longer.
        let cpu = family_cpu_time(&mut sys).saturating_sub(before);
        assert!(
            !over_limit(wall, Some(cpu), limit),
            "deadlock: no answer after {wall:?} ({cpu:?} of CPU time; limit {limit:?}, {STALL_FACTOR}x in wall time)"
        );
    }
}

/// CPU time used by this process and its live descendants (render workers).
fn family_cpu_time(sys: &mut System) -> Duration {
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_cpu());
    let me = Pid::from_u32(std::process::id());
    let in_family = |mut pid: Pid| loop {
        if pid == me {
            return true;
        }
        match sys.process(pid).and_then(sysinfo::Process::parent) {
            Some(parent) if parent != pid => pid = parent,
            _ => return false,
        }
    };
    let used =
        sys.processes().values().filter(|p| in_family(p.pid())).map(sysinfo::Process::accumulated_cpu_time).sum();
    Duration::from_millis(used)
}

#[cfg(test)]
#[path = "test_support_within_tests.rs"]
mod test_support_within_tests;
