# oku-slides-platform

Oku Slides foundation: logging, settings, file storage and language, shared by the app,
the CLI, the session, the agent and dictation.

## Modules

- `lib.rs`: `Platform` bundles `Settings`, `Storage`, the launch `Localizer`, the
  `LiveLocalizer` (language switched hot, shared by clones) and a `RenderLaunch`
  (`InProcess` or `Process`). `Platform::load` builds it once at startup; it clones cheaply.
  `RENDER_WORKER_ENV` marks a render worker process, which never launches another one.
  `program_path` (`ProgramPath`, `login_path.rs`: the app's `with_login_path` reads the login shell's `PATH` on a thread).
- `telemetry`: `init` installs the `tracing` subscriber, first; `NETWORK_DEBUG_ENV` adds HTTP/TLS logs, `ACP_DEBUG_ENV` ACP messages (`ACP_TARGET`); `log_ring.rs`: a `WARN`-floored ring under the same filter (`recent_problems`, 50 lines, each event's `tab` kept apart, `captured`: secrets then home redacted, cut to 500 chars); `log_secrets.rs`: `register_secret` (8+ chars, process-wide), `redact_secrets`; `async_openai=off` follows any `RUST_LOG`. `errors`: `one_line`.
- `config`: `Settings`, its sections (`PathSettings`, `RenderSettings` with the data and query workers' bounds, `SttSettings`, `UsageSettings`, …), `APP_ID`; `PromptImageLimits::admit` decides which images an agent is shown (`ImageRefusal`); `stt.fake_utterances` and `stt.fake_speech` exist only with feature `e2e-fakes`; those and `stt.fake_mic` (set in code by tests) are refused at load otherwise.
  `config` (file `config_agent.rs`): `AgentSettings`, named `AgentPreset`s (each a `command`),
  the two targets (`simple`, `complex`, each `preset` or `preset:model`, a `Target`) valid by construction (`new`, `set_targets`, `insert_preset`, and on load); `routed()` when they differ; `router_threshold`, default 0.168, strictly between 0 and 1. The removed `selected` and a preset's `model` are ignored with a warning.
  `fulfilment_judge` (off by default): an optional `Target` whose preset declares a `confine` (`Confinement`, `claude` has `claude_code`), set by `new`, `set_fulfilment_judge`, `insert_preset`.
- `updates`: updater decisions without Tauri: `InstallMode`, `UpdateStatus` (with "Later"), `Progress`
  (1 % steps, 512 MiB cap), `download_source` (trusted `UpdateSource`), `UpdateStage`, `InstallFailure`,
  `check_due` on an hourly `CHECK_TICK`, `UpdateMarks` (failed version, notice, "Later" on disk).
- `config_write`: `write_value` sets one `config.toml` key, keeping comments. `program`: `find_program`.
- `storage`: `Storage`, a synchronous OpenDAL file API on its own small Tokio runtime
  (`read_limited`, `write_atomic`, `delete_dir`, `writer`, `appender`, `reader`, `read_fonts`, …); call it outside
  async contexts only. `StorageError::kind` gives a `StorageErrorKind`. Free functions on `std::fs`, which
  OpenDAL lacks: `canonical` (realpath), `create_dir` (one folder, refused if already there).
- `models`: `PinnedFile`, `is_complete`, (feature `download`) `download`: hashed `.part`s renamed once verified,
  `.complete` last, a pinned `.part` resumed by `Range` (`resume.rs` decides, `download/transport.rs` fetches);
  retries capped per file; waits cancellable; nothing past `PinnedFile.size`; `DownloadError::kind`. `http` (feature `download`): `system_tls` for every ureq agent.
- `bases`: `BaseStore`, content-addressed Parquet bases in `<data>/bases/<hex>.parquet`: `adopt` (no symlink, hashed copy), `put_stream`, `open`,
  `lease`/`release` (refcount plus a lease file per process, stale after 30 min; `spawn_refresh` rewrites it every 5 min in app and serve), `gc` under `bases/.lock` (10 min grace), `max_store_mib` quota.
- `listen` (feature `listen`): `serve_connections`, bounded by `Limits`, replaces `axum::serve`.

Startup: `telemetry::init` → `Platform::load` (settings → storage → `Localizer` from `i18n.locale`, else the system language) → app state.

## Config sources and on-disk layout

Three layers, the last wins: embedded `src/config.default.toml`, then `config.toml` in
the data dir, then `OKU_SLIDES_<SECTION>__<KEY>` env vars (`OKU_SLIDES_STT__VAD__PAUSE`).
`OKU_SLIDES_PATHS__DATA` also moves where `config.toml` is read. `PathSettings` puts the data dir at `~/Library/Application Support/me.dartiguenave.oku-slides` on macOS (XDG or
`APPDATA` elsewhere), with `models/`, `bases/`, `widgets/`, `layouts/`, `themes/`, `instructions/` (agent prompt overrides, `paths.instructions`, each at most `MAX_INSTRUCTION_OVERRIDE_BYTES`), `config.toml`; decks in `~/Documents/Oku Slides`.

## Extension points

- A setting: a field in a `Settings` section and its default in `config.default.toml`.
- An agent preset: `[agent.presets.<id>]` in `config.default.toml`, with a `command`.

## Dependencies

`oku-slides-i18n` (the `Localizer`); `oku-slides-data` (`BaseId`); `sha2`, `hex`, `getrandom`, `libc`; `ureq` (feature `download`).
