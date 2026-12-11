use std::time::{Duration, Instant};

use speculoos::prelude::*;

use super::*;

fn limits() -> Limits {
    Limits::from_host(Some(1_000), Some(1_000))
}

/// Un relevé au repos, sans mesure, à `at`.
fn sample(at: Instant) -> Sample {
    Sample { at, busy_for: None, cpu_for: None, rss: None, parent_gone: false }
}

/// Un relevé pendant une requête courte, sans mesure, à `at`.
fn busy(at: Instant) -> Sample {
    Sample { busy_for: Some(Duration::from_millis(10)), ..sample(at) }
}

#[test]
fn guard_memory_over_the_limit_at_rest_never_stops() {
    // L'allocateur garde les pages d'une grosse requête : au repos, la RSS
    // reste haute sans que rien ne tourne (t-340).
    let t0 = Instant::now();
    let mut guard = Guard::new(limits());
    for dt in [Duration::ZERO, MEMORY_GRACE, MEMORY_GRACE * 3] {
        assert_that!(guard.check(&Sample { rss: Some(1_001), ..sample(t0 + dt) })).is_none();
    }
}

#[test]
fn guard_memory_grace_restarts_after_a_rest() {
    let t0 = Instant::now();
    let mut guard = Guard::new(limits());
    assert_that!(guard.check(&Sample { rss: Some(1_001), ..busy(t0) })).is_none();
    assert_that!(guard.check(&Sample { rss: Some(1_001), ..sample(t0 + MEMORY_GRACE / 2) })).is_none();
    // Nouvelle requête : le dépassement compte à partir d'elle.
    assert_that!(guard.check(&Sample { rss: Some(1_001), ..busy(t0 + MEMORY_GRACE) })).is_none();
}

#[cfg(unix)]
#[rstest::rstest]
#[case(500, 500, false)]
#[case(500, 1, true)]
#[case(500, 700, true)]
#[case(1, 1, false)]
fn parent_changed_compares_with_the_parent_at_launch(#[case] at_launch: u32, #[case] now: u32, #[case] changed: bool) {
    // Un hôte PID 1 (conteneur) n'est pas un parent disparu (t-340).
    assert_that!(parent_changed(at_launch, now)).is_equal_to(changed);
}

#[test]
fn limits_from_host_double_the_timeout() {
    assert_that!(limits().request).is_equal_to(Some(Duration::from_millis(2_000)));
    assert_that!(limits().memory).is_equal_to(Some(1_000));
}

#[test]
fn guard_idle_within_bounds_is_none() {
    let s = Sample { rss: Some(10), ..sample(Instant::now()) };
    assert_that!(Guard::new(limits()).check(&s)).is_none();
}

#[test]
fn guard_request_over_twice_the_timeout_stops() {
    let t0 = Instant::now();
    let under = Sample { busy_for: Some(Duration::from_millis(1_999)), ..sample(t0) };
    let over = Sample { busy_for: Some(Duration::from_millis(2_001)), ..sample(t0) };
    let mut guard = Guard::new(limits());
    assert_that!(guard.check(&under)).is_none();
    assert_that!(guard.check(&over).unwrap_or_default().as_str()).contains("request");
}

#[test]
fn guard_memory_over_the_limit_stops_after_the_grace_only() {
    let t0 = Instant::now();
    let over = |dt: Duration| Sample { rss: Some(1_001), ..busy(t0 + dt) };
    let mut guard = Guard::new(limits());
    // L'hôte vivant a d'abord le temps de tuer le travailleur lui-même.
    assert_that!(guard.check(&over(Duration::ZERO))).is_none();
    assert_that!(guard.check(&over(MEMORY_GRACE / 2))).is_none();
    assert_that!(guard.check(&over(MEMORY_GRACE)).unwrap_or_default().as_str()).contains("memory");
}

#[test]
fn guard_memory_back_under_the_limit_restarts_the_grace() {
    let t0 = Instant::now();
    let mut guard = Guard::new(limits());
    assert_that!(guard.check(&Sample { rss: Some(1_001), ..busy(t0) })).is_none();
    assert_that!(guard.check(&Sample { rss: Some(10), ..busy(t0 + MEMORY_GRACE / 2) })).is_none();
    assert_that!(guard.check(&Sample { rss: Some(1_001), ..busy(t0 + MEMORY_GRACE) })).is_none();
}

#[test]
fn guard_parent_gone_stops_even_at_rest() {
    let s = Sample { parent_gone: true, ..sample(Instant::now()) };
    assert_that!(Guard::new(limits()).check(&s).unwrap_or_default().as_str()).contains("parent");
}

#[test]
fn guard_without_limits_only_watches_the_parent() {
    let t0 = Instant::now();
    let mut guard = Guard::new(Limits::default());
    for dt in [Duration::ZERO, Duration::from_secs(3_600)] {
        let s = Sample { busy_for: Some(Duration::from_secs(3_600)), rss: Some(u64::MAX), ..sample(t0 + dt) };
        assert_that!(guard.check(&s)).is_none();
    }
}

#[test]
fn busy_tracks_the_request_in_progress() {
    let busy = Busy::default();
    let t0 = Instant::now();
    let ms = Duration::from_millis;
    assert_that!(busy.busy_for(t0, Some(ms(40)))).is_none();
    busy.start(t0, Some(ms(40)));
    assert_that!(busy.busy_for(t0 + ms(500), Some(ms(140)))).is_equal_to(Some((ms(500), Some(ms(100)))));
    assert_that!(busy.busy_for(t0 + ms(500), None)).is_equal_to(Some((ms(500), None)));
    busy.end();
    assert_that!(busy.busy_for(t0 + Duration::from_secs(10), Some(ms(200)))).is_none();
}

#[test]
fn guard_request_starved_of_cpu_is_not_stopped() {
    // Past twice the timeout in wall time, but the machine gave it little CPU (t-2122).
    let t0 = Instant::now();
    let starved = Sample {
        busy_for: Some(Duration::from_millis(5_000)),
        cpu_for: Some(Duration::from_millis(300)),
        ..sample(t0)
    };
    let looping = Sample { cpu_for: Some(Duration::from_millis(2_001)), ..starved };
    let mut guard = Guard::new(limits());
    assert_that!(guard.check(&starved)).is_none();
    assert_that!(guard.check(&looping).unwrap_or_default().as_str()).contains("CPU time 2001 ms");
}

#[test]
fn watch_returns_the_reason_once_a_sample_is_over() {
    // Horloge injectée : chaque relevé avance d'une seconde, la requête reste en cours.
    let busy = Busy::default();
    let t0 = Instant::now();
    busy.start(t0, None);
    let mut tick = 0u64;
    let reason = watch(limits(), Duration::ZERO, || {
        tick += 1;
        let at = t0 + Duration::from_secs(tick);
        Sample { busy_for: busy.busy_for(at, None).map(|(wall, _)| wall), ..sample(at) }
    });
    // Twice the 1 s timeout reached at the second sample: `over_limit` counts the limit itself.
    assert_that!(tick).is_equal_to(2);
    assert_that!(reason.as_str()).contains("request");
}

#[cfg(not(unix))]
mod identity {
    use std::process::{Command, Stdio};

    use speculoos::prelude::*;

    use super::super::ProcessIdentity;

    /// A child that runs until killed.
    fn long_child() -> std::process::Child {
        Command::new("ping").args(["-n", "120", "127.0.0.1"]).stdout(Stdio::null()).spawn().expect("ping starts")
    }

    #[test]
    fn process_identity_of_a_running_child_is_alive() {
        let mut child = long_child();
        let alive = ProcessIdentity::read(child.id()).map(ProcessIdentity::alive);
        let _ = child.kill();
        let _ = child.wait();
        assert_that!(alive).is_equal_to(Some(true));
    }

    #[test]
    fn process_identity_of_a_killed_child_is_not_alive() {
        let mut child = long_child();
        let identity = ProcessIdentity::read(child.id()).expect("the child runs");
        child.kill().expect("the child is killed");
        child.wait().expect("the child is reaped");
        // `child` is dropped with its handle: only then may Windows free the pid.
        drop(child);
        assert_that!(identity.alive()).is_false();
    }

    #[test]
    fn process_identity_of_a_reused_pid_is_not_alive() {
        // The pid answers, but with another start time: another process holds it.
        let me = ProcessIdentity::read(std::process::id()).expect("this process runs");
        let earlier = ProcessIdentity { start_time: me.start_time + 1, ..me };
        assert_that!(earlier.alive()).is_false();
    }

    #[test]
    fn process_identity_parent_of_this_process_is_alive() {
        let parent = ProcessIdentity::parent_of(std::process::id());
        assert_that!(parent.map(ProcessIdentity::alive)).is_equal_to(Some(true));
    }
}
