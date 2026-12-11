# Render error cause and load-starved render timeouts (t-2122)

## Diagnosis

`replay train` (t-2095) failed a run at its start with only "rendering failed". The run directory
was empty: the failure was `Host::start`'s open render of the step-25 checkpoint, before the
`--update-packs` adoption. `Host::start` turned the `SessionError` into eyre unlocalized, and
`bench.rs` kept only its top line, so the cause was lost.

Reproduced with the fake agent and `--no-judge` (main's debug build, fresh temp data dirs):

- idle machine, 13 runs, 12 in parallel: all pass; the open render's longest request is between
  0.5 s and 1 s (it fails at `timeout_ms = 500`, passes at 1000); it needs 400 to 600 MiB.
- 60 CPU burners on 10 cores (load ~230): 6 runs out of 6 fail with "rendering took more than
  10 s". The train ran at load 43 to 68 from other sessions' builds and tests.

Cause: the per-request bound is wall-clock time. A request that needs about one CPU-second is
killed when the machine starves the worker of CPU. The bound exists to stop a looping pack
(spec 2026-09-29-compilation-bornee); it measures the machine's load instead.

## Steps

1. **t-2127, the cause in the message.** `RenderError::localize` gives `render-worker-lost`,
   `render-frame` and `render-remote` their `$reason` (20 locales); `Host::start` localizes the
   session error. Tests: render `error_tests`, worker `link_tests`, cli `host_tests` (fr).
2. **t-2128, one fix.** A request is over its timeout once it has run `timeout_ms` of wall time
   **and** used `timeout_ms` of the worker's CPU time (user plus system, all threads). A looping
   pack uses CPU at the wall-clock rate and is still stopped at the same timeout on an idle
   machine; a starved render is no longer killed. The limit keeps its value; no retry.
   - `cpu.rs`: a process's CPU time (`proc_pid_rusage` on macOS, sysinfo elsewhere).
   - `Link::reply`: CPU read at the request start; `request_over(wall, cpu, timeout)` decides.
     `InProcess` (no child) keeps wall time only.
   - Watchdog: the same rule at twice the timeout, on its own CPU time, or it would kill the
     starved worker at 20 s.
   - Regression `tests/regressions/issue_2122_starved_render.rs` (Unix): a synthetic deck renders
     while the test stops the worker (`SIGSTOP`) past its timeout, then resumes it; the render
     succeeds.

   - Review: a request blocked without using CPU would never end; past `STALL_FACTOR` (6) times
     the limit in wall time it is over whatever its CPU time (host 60 s, watchdog 120 s).
