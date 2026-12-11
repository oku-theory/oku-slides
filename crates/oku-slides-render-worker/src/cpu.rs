//! CPU time of a process, and the time bound of a request that counts it (t-2122).
//!
//! The session's scenario tests bound their deadlock detector the same way (t-2134).
//!
//! A request's timeout bounds the work it does, not the machine's load: a request is over it
//! once it has run that long **and** used that much CPU time. A looping pack uses CPU at the
//! wall-clock rate and is stopped at the same moment on an idle machine; a render starved of
//! CPU by other processes is not killed for their load. A request blocked without using CPU
//! is still over at [`STALL_FACTOR`] times the limit in wall time.

use std::time::Duration;

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// CPU time `pid` has used, user plus system, all threads; `None` if it does not exist.
pub(crate) fn cpu_time(sys: &mut System, pid: u32) -> Option<Duration> {
    let pid = Pid::from_u32(pid);
    sys.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing().with_cpu());
    sys.process(pid).map(|p| Duration::from_millis(p.accumulated_cpu_time()))
}

/// Wall time, in limits, past which a request is over whatever CPU time it used.
pub const STALL_FACTOR: u32 = 6;

/// A request that ran `wall` and used `cpu` is over `limit`.
///
/// Without a CPU reading (an in-process worker, which nothing kills), wall time alone counts.
#[must_use]
pub fn over_limit(wall: Duration, cpu: Option<Duration>, limit: Duration) -> bool {
    wall >= limit && (cpu.is_none_or(|cpu| cpu >= limit) || wall >= limit.saturating_mul(STALL_FACTOR))
}

#[cfg(test)]
#[path = "cpu_tests.rs"]
mod cpu_tests;
