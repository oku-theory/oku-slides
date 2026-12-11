use std::time::{Duration, Instant};

use speculoos::prelude::*;

use super::*;

const LIMIT: Duration = Duration::from_millis(1_000);

#[rstest::rstest]
#[case::starved_of_cpu(1_500, Some(100), false)]
#[case::parallel_threads_early(400, Some(1_600), false)]
#[case::looping(1_000, Some(1_000), true)]
#[case::looping_under_load(3_000, Some(1_200), true)]
#[case::no_cpu_reading_over(1_000, None, true)]
#[case::no_cpu_reading_under(999, None, false)]
#[case::blocked_before_the_stall_cap(5_999, Some(0), false)]
#[case::blocked_at_the_stall_cap(6_000, Some(0), true)]
fn over_limit_needs_both_wall_and_cpu_time(#[case] wall_ms: u64, #[case] cpu_ms: Option<u64>, #[case] over: bool) {
    let cpu = cpu_ms.map(Duration::from_millis);
    assert_that!(over_limit(Duration::from_millis(wall_ms), cpu, LIMIT)).is_equal_to(over);
}

#[test]
fn cpu_time_of_this_process_grows_while_it_spins() {
    let mut sys = System::new();
    let me = std::process::id();
    let before = cpu_time(&mut sys, me).unwrap();
    // Bounded by wall time: a loaded machine may give this thread little CPU.
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut now = before;
    while now.saturating_sub(before) < Duration::from_millis(50) && Instant::now() < deadline {
        std::hint::black_box((0..10_000u64).sum::<u64>());
        now = cpu_time(&mut sys, me).unwrap();
    }
    assert_that!(now.saturating_sub(before)).is_greater_than_or_equal_to(Duration::from_millis(50));
}

/// The same CPU time as the kernel's `getrusage`, in the same unit.
#[cfg(unix)]
#[test]
fn cpu_time_of_this_process_matches_getrusage() {
    #[expect(unsafe_code, reason = "getrusage: system call with no safe wrapper")]
    fn rusage() -> Duration {
        let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
        // SAFETY: `usage` is a `rusage` the kernel fills; the pointer is valid during the call,
        // and the zeroed integers were valid before it.
        let usage = unsafe {
            assert_eq!(libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()), 0);
            usage.assume_init()
        };
        let tv = |t: libc::timeval| Duration::new(t.tv_sec.unsigned_abs(), u32::try_from(t.tv_usec).unwrap() * 1_000);
        tv(usage.ru_utime) + tv(usage.ru_stime)
    }
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(200) {
        std::hint::black_box((0..10_000u64).sum::<u64>());
    }
    let mut sys = System::new();
    let low = rusage();
    let cpu = cpu_time(&mut sys, std::process::id()).unwrap();
    let high = rusage();
    let slack = Duration::from_millis(20);
    assert_that!(cpu).is_greater_than_or_equal_to(low.saturating_sub(slack));
    assert_that!(cpu).is_less_than_or_equal_to(high + slack);
}

#[test]
fn cpu_time_of_a_reaped_process_is_none() {
    let mut child = std::process::Command::new(if cfg!(windows) { "cmd" } else { "true" })
        .args(if cfg!(windows) { &["/C", "exit"][..] } else { &[][..] })
        .spawn()
        .unwrap();
    let pid = child.id();
    child.wait().unwrap();
    assert_that!(cpu_time(&mut System::new(), pid)).is_none();
}
