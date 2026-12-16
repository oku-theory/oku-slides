# oku-slides-cli

The `oku-slides` binary: check, render, save, reopen, strip and import decks without the
app, plus benchmarks and `serve`, the dev server that runs the UI and API in a browser
without Tauri. Results go to stdout, logs to stderr, help in the user's language.

## Modules

- `main.rs`: `Cli` and `Cmd` (clap), with help text from Fluent `cli-cmd-…` and
  `cli-arg-…` keys (`command`); `run` dispatches each `Cmd`. Shared helpers load a deck
  from JSON or `.oku-slides.pdf` (`open_input`, shared by `check` and `render`: a JSON deck gets its pinned packs, and one missing from the library fails `render` and is an issue for `check`; `load_bundle` serves a PDF; data bases go to the data folder's `BaseStore`, leased for the run; inline lists lifted in memory as the app does, `session::lift_stored`), embed its pack and theme, and write the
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
- `replay/`: `oku-slides replay run` (t-1912; several `--agent`, each `a` or a routed pair `simple+complex`, into one stamped folder, then `matrix.json` and `report.html`, t-1915; t-2004), `judge` (t-1913), `compare` (t-1914), `train` (t-1916); run and train adopt the start deck's pack and theme updates before the first step (`driver::adopt_pack_updates`, t-2053), unless `--keep-pins` freezes the pins (t-2065); `--fulfilment-judge preset[:model]` (t-2183) sets the run's judge through `run_settings`, off without it, recorded by `step::fulfilment_step`.
  `driver` checks range, `--base` checkpoint (its steps not failed) and output folder (`outdir`: refused inside git unless ignored), starts a `Host` on a temp-dir platform (`settings`: preset, locale, `--variant` validated and hashed into `run.json`);
  a routed run waits for the router's model before step 1 (`await_router`, `Router::ready`: it downloads and loads it, and the run fails with `RouterUnavailable` up front if it cannot); `settings` sets both targets (`set_targets`); `turn` sends a step's prompt and answers asks (`events`), `step` writes slides, checkpoint, answers, `run.json` and records the step's route, agent and model from its usage record (warning `router-fallback` on a fallback). `judge_cmd` copies the references into `reference/` (`std::fs` lstat, a link refused)
  and judges steps and final deck (a step's changed slides, plus contents and dividers from its `deck.json` as context, max 8), clearing old verdicts first; `process` runs judge and optimizer (stdin prompt, stdout capped, stderr drained, group killed by `killpg`, the crate's one `unsafe`, reaped).
  `train_cmd` checks both ranges first (their base checkpoints go into the `TrainSetup`); `--resume` (t-2123) loads `train.json` and every `runs/NNN/<stamp>/<agent>/run.json`, and `CliBench::resumed` numbers on; then it runs the library's `train` on `bench::CliBench` (replays through `drive`; the optimizer in the variant folder, evidence copied to `evidence-NN`), each call wrapped by `guard::WriteGuard` (lstat fingerprint of scenario, out, base, start, evidence, hooks and config compared before git runs, then repo state; detects only, spec D7). `report_cmd`: `report.html`, `compare.html`. `errors`: `ReplayCliError` (`cli-replay-error-…`).
- `bench.rs`: render, export and save latencies. `usage_cmd.rs`: `oku-slides usage`, decks' ledgers (read without rendering, a turn counted once) summed by core `aggregate`, as a table or `--json`.

Startup: `exit_if_worker` → `color_eyre::install` → `telemetry::init` → `Platform::load` → `command` → `run`.

## Dev server (`serve.rs`, `host.rs`, `guard.rs`, `sse.rs`)

`host.rs` `Host::start` builds what `serve` and `replay` share (runtime, `Workspace`, `Stt`, `Stack`; each caller attaches its `Stack::forward` sink and ends with `Host::shutdown`, on every path); `serve` drops `Shared` and the bases lease before it. `Shared` holds a `Workspace` (`new_in`: its tabs, agents' `work/` included, in a random folder of
`<data>/serve` per process, removed at exit, never read back), the agent `Stack` (app port `UnavailableApp`: no update, no quit) and `Stt`;
`serve_connections` runs with `Limits` from `[serve]`. `handle` calls `guard::check` first (ADR-0003;
off loopback also the launch `Token` of the printed URL, by Bearer header or cookie), then routes
`POST /api`, `/api/workspace`, `/api/stt`, `/api/agent` (page reports: `ReportFrom::of` on the window the page names in `x-oku-window`), `/api/close-decision` (the agent's close decision, taken by that window), `GET /api/events` (SSE: `Clients`,
`SseBody`; query results landing in a tab send it an mcp `changed`, `results_landed`; a `/api` request that changed a tab's info or deck, or an `/api/workspace` one that closed tabs, pings `workspace`, so every other page of the tab rereads its view), and static files from `--ui` (default `ui/dist`). Ctrl-C stops it in `GRACE`. A body past `MAX_BODY` (64 MiB), or `MAX_APPLY_BYTES` (8 MiB, session) on the apply routes `/api` and `/api/workspace`, is a 413.

Extension points: a command is a `Cmd` variant, its help keys in `command` and `cli.ftl`, an arm in `run`; an API route is an entry in `API` and a branch in `Shared::api`.

## Dependencies

`oku-slides-core`, `oku-slides-render`, `oku-slides-render-worker`, `oku-slides-pdf`, `oku-slides-session`, `oku-slides-import`,
`oku-slides-agent`, `oku-slides-replay` (`oku-slides-reference` in tests), `oku-slides-stt`, `oku-slides-platform` (feature `listen`), `oku-slides-i18n`. Feature `e2e-fakes` (`just e2e` only) turns on `oku-slides-stt/e2e-fakes`.
