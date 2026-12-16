# crates/oku-slides-platform — agent rules

## Invariants

- Change AgentSettings presets and selection only through new, set_targets, set_fulfilment_judge and insert_preset; both targets stay valid. (t-1202, t-1997)
- Fail config loading when agent.simple or agent.complex names no preset; never silently fall back to the first agent; ignore the removed agent.selected and preset model with a warning. (spec:2026-10-10-agent-panneau-configuration-design)
- Never follow symlinks in Storage::delete_dir, and read untrusted files with read_limited and a size cap. (t-163)
- Refuse a fulfilment_judge whose preset declares no confine, on load and on every edit; the host can switch tools off only for a declared adapter. (t-2183, spec:2026-12-15-fulfilment-judge-design)
- Give each agent preset a command, and fail config loading otherwise. (t-1020, t-1791)
- Build every outgoing ureq agent with http::system_tls; bundled roots reject corporate TLS-inspection CAs. (t-1211)
- Download model files only through models::download, which checks pinned SHA-256 and writes .complete last. (t-1791)
- Resume only a pinned file's .part, re-hashing its prefix, and accept a 206 only when its Content-Range starts at the .part length. (t-1052)
- Build a shipped binary's Platform only with Platform::load; with_settings renders InProcess, unbounded and unsandboxed. (spec:2026-10-17-render-worker-sandbox-design, plan:2026-09-29-compilation-bornee)
- Find and launch external programs (agent, soffice) on Platform.program_path, never the process's PATH; only the app takes the login shell's. (t-956)

## Pitfalls

- Use a unique temp file per Storage::write_atomic call, since two tabs may write in parallel. (plan:2026-09-26-onglets-fenetres)
- Run BaseStore I/O from Drop through off_runtime: a store dropped on an async task must not block on the storage runtime. (t-1690)

## Settled decisions

- Pin shipped ACP agent presets to exact package versions in config.default.toml, except omp, which runs its installed binary since it needs `omp login` first. (plan:2026-10-10-agent-panneau-configuration, t-1741)
- Declare agents as a named table agent.presets.ID, not an array, so config.toml merges by key. (spec:2026-10-10-agent-panneau-configuration-design)
- Add settings to the config layer with an embedded default, overridable by config.toml and env vars, not hardcoded. (t-11)
- Never put a UI locale in the default settings; the system language applies unless the user forces one. (t-45)
