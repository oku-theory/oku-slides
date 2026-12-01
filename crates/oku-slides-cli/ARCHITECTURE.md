# oku-slides-cli

The `oku-slides` binary: check, render, save, reopen, strip and import decks without the
app, plus benchmarks and `serve`, the dev server that runs the UI and API in a browser
without Tauri. Results go to stdout, logs to stderr, help in the user's language.

## Modules

- `main.rs`: `Cli` and `Cmd` (clap), with help text from Fluent `cli-cmd-…` and
  `cli-arg-…` keys (`command`); `run` dispatches each `Cmd`. Shared helpers load a deck
  from JSON or `.oku-slides.pdf` (`load_bundle`; data bases go to the data folder's `BaseStore`, leased for the run; inline lists lifted in memory as the app does, `session::lift_stored`), embed its pack and theme, and write the
  document (`write_document`, `write_rendered`; a tag base left out warns `cli-tag-bases-unsaved`). `check` takes either (sniffed by `%PDF`; both lift, then warn of lists kept inline); `log_issues` prefixes each issue with its stable Fluent code.
- `out.rs`: `Out`, localized command output on stdout; a closed pipe ends the command.
- `library.rs`: `deck_pack_versions`, a deck's widget then layout pack versions, beside it (`open --out`
  writes `widgets/<hex>/` or `layouts/<hex>/`) or in the library, checked against their id.
- `knowledge_cmd.rs`: `export_knowledge` (`open --out`) writes the OKF bundle to `knowledge/`; `knowledge_warnings` (`check`) warns of broken links.
- `pack_render.rs`: `results` (check, render, save) seeds query results from the file's cache, computes the others in the query worker (a failed one logged as an issue; save caches them);
  `render` renders a deck in memory, or in the render worker when its pack (`session::ProbedWidgets`) has valid widgets, or it has bases or query results.
- `import.rs`: `oku-slides import`, `ImportMode` `retrofit` or `hifi` (into the session's by `From`) gives
  the `ImportTarget` (retrofit: the layout packs of repeated `--pack`, none = `essentiel`); `session::import` applies and renders it, notes overflows (text fields past their
  page, in retrofit boxes past the bottom margin) and, in hi-fi unless `--reference none`, scores it
  at once (the witness chosen by `session::import`, the app's `ReferenceJob::run`, then `score_deck`;
  `auto` = `[import] witness`, `office2pdf|soffice` override it, `none`; t-905); saved like `save`,
  report optional.
- `bench.rs`: render, export and save latencies. `usage_cmd.rs`: `oku-slides usage`, decks' ledgers
  (read without rendering, a turn counted once) summed by core `aggregate`, as a table or `--json`.

## Startup

`main`: `exit_if_worker` → `color_eyre::install` → `telemetry::init` → `Platform::load`
→ localized `command` parse → `run`.

## Dev server (`serve.rs`, `guard.rs`, `sse.rs`)

`Shared` holds a `Workspace` (`new_in`: its tabs, agents' `work/` included, in a random folder of
`<data>/serve` per process, removed at exit, never read back), the agent `Stack` (app port `UnavailableApp`: no update, no quit) and `Stt`;
`serve_connections` runs with `Limits` from `[serve]`. `handle` calls `guard::check` first (ADR-0003;
off loopback also the launch `Token` of the printed URL, by Bearer header or cookie), then routes
`POST /api`, `/api/workspace`, `/api/stt`, `/api/agent` (page reports: `ReportFrom::of` on the window the page names in `x-oku-window`), `/api/close-decision` (the agent's close decision, taken by that window), `GET /api/events` (SSE: `Clients`,
`SseBody`), and static files from `--ui` (default `ui/dist`). Ctrl-C stops it in `GRACE`. A body past `MAX_BODY` (64 MiB), or `MAX_APPLY_BYTES` (8 MiB, session) on the apply routes `/api` and `/api/workspace`, is a 413.

## Extension points

- A command: a `Cmd` variant, its help keys in `command` and `cli.ftl`, an arm in `run`.
- An API route: an entry in `API` and a branch in `Shared::api`.

## Dependencies

`oku-slides-core`, `oku-slides-render`, `oku-slides-render-worker`, `oku-slides-pdf`, `oku-slides-session`, `oku-slides-import`,
`oku-slides-agent` (`oku-slides-reference` in tests), `oku-slides-stt`, `oku-slides-platform` (feature `listen`), `oku-slides-i18n`. Feature `e2e-fakes` (`just e2e` only) turns on `oku-slides-stt/e2e-fakes`.
