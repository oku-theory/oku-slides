use std::sync::mpsc;
use std::time::{Duration, Instant};

use speculoos::prelude::*;

use super::*;

const LIMIT: Duration = Duration::from_millis(200);

/// A scenario starved of CPU by the machine's load runs past the limit in wall time only.
#[test]
fn within_limit_lets_a_scenario_that_waits_past_the_limit_finish() {
    // Past the limit at the polls of 1 s and 2 s (one past the limit is enough), short of
    // the stall cap: only the CPU time spares it.
    let limit = Duration::from_millis(500);
    let answer = within_limit(limit, move || {
        std::thread::sleep(limit * 4);
        42
    });
    assert_that!(answer).is_equal_to(42);
}

#[test]
#[should_panic(expected = "deadlock")]
fn within_limit_stops_a_blocked_scenario() {
    let (_never, blocked) = mpsc::channel::<()>();
    within_limit(LIMIT, move || blocked.recv().is_ok());
}

#[test]
#[should_panic(expected = "deadlock")]
fn within_limit_stops_a_spinning_scenario() {
    within_limit(LIMIT, || {
        let started = Instant::now();
        // Bounded so the thread ends once the test is over.
        while started.elapsed() < Duration::from_secs(60) {
            std::hint::black_box((0..10_000u64).sum::<u64>());
        }
    });
}

#[test]
#[should_panic(expected = "boom")]
fn within_limit_reports_a_scenario_that_panicked() {
    within_limit(LIMIT, || panic!("boom"));
}

/// Render workers are child processes: their CPU time counts.
#[cfg(unix)]
#[test]
fn family_cpu_time_counts_a_spinning_child() {
    let mut sys = System::new();
    let before = family_cpu_time(&mut sys);
    let mut child = std::process::Command::new("yes").stdout(std::process::Stdio::null()).spawn().unwrap();
    // Bounded by wall time: a loaded machine may give the child little CPU.
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut grown = Duration::ZERO;
    while grown < Duration::from_millis(100) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        grown = family_cpu_time(&mut sys).saturating_sub(before);
    }
    child.kill().unwrap();
    child.wait().unwrap();
    assert_that!(grown).is_greater_than_or_equal_to(Duration::from_millis(100));
}
