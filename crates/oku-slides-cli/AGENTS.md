# crates/oku-slides-cli — agent rules

## Invariants

- Never send Access-Control headers from a local server, and accept POST only as application/json. (ADR-0003)
- Do not add accepted Host names for wildcard bind addresses such as 0.0.0.0 or ::. (ADR-0003)
- Refuse with 403 any serve request whose Host is not loopback or the bound host; allow a missing Origin. (spec:2026-09-26-onglets-fenetres-design)
- Cap serve API request bodies at MAX_BODY, and the apply routes (/api, /api/workspace) at MAX_APPLY_BYTES, with a 413, refusing at once if Content-Length is too large. (t-181, t-190, t-1690)
- Serve a static file only if its URL path has only normal components: no .., root or drive prefix. (t-192)
- Give each SSE client a bounded channel and drop a client whose queue is full. (t-191)
- Write the import --report atomically through Storage, so an interrupted run never replaces the previous one. (t-817)
- Run replay child processes only through replay/process run_child: argv never through a shell, stdout capped, stderr drained, the process group killed and the child reaped on every end. (t-1913)
- Copy replay reference files only after lstat, refusing a symlink or any non-regular file. (t-1913)
- Run the default claude judge and optimizer with --restricted --strict-mcp-config --permission-mode dontAsk and an explicit --tools list, never a bypass mode; keep every path their prompts name inside their working folders; scope optimizer writes to the variant folder and verify the WriteGuard after every call, whatever it answered. (t-1913, t-1916)
- Clear a run's old verdicts before judging it and set meta.judge_model only with the last save, so no verdict is credited to a judge that did not give it. (t-1913)

## Pitfalls

- Never treat the origin rules as authentication; off loopback only the launch token in guard::check stops a forged Host. (ADR-0003, t-193)

## Testing

- In CLI import tests, build pptx zips in memory; never launch the app, nor LibreOffice outside the ignored just test-soffice tests. (plan:2026-10-10-import-pptx-lot2, t-896, t-960)
- Run CLI tests through the oku_slides() helper so the data directory points at a temporary dir. (plan:2026-10-10-import-pptx-lot2)
- Start serve in tests only through common::serve (--port 0, stdout drained), never on a port found free then released: another process takes it, or a closed stdout stops serve. (t-1821)
- Give every `replay run` in tests --no-judge or a fixtures/replay judge script; never call the real claude judge. (t-1913)
- In reference tests, pass --fonts assets/fonts so Oku and the witness render with the app fonts. (t-692)

## Settled decisions

- Do not count a loopback bind or a CORS origin allowlist as protection against other browser pages. (ADR-0003)
- Follow ADR-0003 for any change to the origin checks in guard.rs. (plan:2026-10-08-tri-backlog-nuit)
- Warn at startup when serve binds a non-loopback address, but do not refuse the local network. (plan:2026-10-08-tri-backlog-nuit)
- Off loopback, require the per-launch token in guard::check, by Bearer header or HttpOnly SameSite=Strict cookie. (ADR-0003, t-193)
- Write command results through Out, log with tracing, report errors with color-eyre; never use println! (t-12)
