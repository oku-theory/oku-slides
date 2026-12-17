# oku-slides-replay

Replay of a prompt scenario against an agent, and judging of the generated decks. This crate holds
what needs neither the agent stack nor child processes; the CLI (`oku-slides replay`) does the rest.
Spec: `docs/superpowers/specs/2026-11-30-replay-eval-design.md`.

## Modules

- `scenario`: `Scenario::load(storage, path)` reads a `scenario.toml` (1 MiB cap, unknown keys refused,
  step ids strictly increasing, at least one step). Every path (attachments, reference, substitute files,
  `reference_dir`) is relative, canonicalized and must stay inside the scenario folder. `Step`,
  `AnswerRule`, `Substitute`, `Defaults` (`Toggle`, `ChoiceDefault`). `Scenario::steps_in` filters by range.
- `range`: `StepRange::parse` (`"23..60"`, `"23"`, `"23.."`; an open end is `u32::MAX`, never materialized).
- `scores`: `Scores`, `Weights` (`headline`, `validate`), `Verdict`, `SlideComment`, `Judged` (`cost_usd`).
- `judge`: `judge_prompt` (the embedded `rubric.md`, the step as data, the `PageShot`s numbered from 1, then unchanged context by page),
  `parse_verdict` (a claude `result` envelope or plain text; one JSON object or exactly one fenced `json` block;
  scores finite in 1..=5, slides in range, comments and summary bounded), `judge` (`samples` calls through a
  `JudgeRunner`, each retried once on a refused verdict; mean scores, headline, spread, summed cost; a timeout
  or failure is `Unjudged`), `rubric_sha256`. The CLI's `JudgeRunner` runs the judge process.
- `ask`: `Ask::from_surface` reads a question surface (id `ask-`, `confirm-`, `permission-`; `None` when it
  asks nothing). `Answerer::decide` answers it from the step's `AnswerRule`s: a kind keyword (`confirm`,
  `choice`, `text`, `permission`) answers every ask of that kind, a text match (folded substring) once;
  no rule falls to `Defaults`, flagged. The `Decision` is the UI action (`choose`, `answer`, `confirm`,
  `permission`). The surface shapes are pinned by the CLI's `replay/wire_tests.rs` against the real builders.
- `run`: the run folder's model. `AgentSpec` (`simple` and `complex` `Target`s: `a`, both sides the same, or `a+b`, routed, each side `preset[:model]`; `dir_name` is `a+b` sanitized for a pair), `RunRecord` (`run.json`:
  `RunMeta` with the judge's model, rubric hash, `--variant` hash and the default pack adoption, off with `--keep-pins` (`packs_updated`, the `AdoptedVersion`s), a `StepRecord` per step with its `SlideShot`s, cost, the turn's `route` (the usage record's `UsageRoute`), `agent` and `model` that ran it (`fell_back`: the router could not decide and the turn went to complex; `RunRecord::fallbacks` counts them),
  `StopReason`, checkpoint, `Judged`, `lint` (findings per rule after the step; `lint_blocking`, recorded from the lint's own severity, absent in older runs: unknown, shown `-`), `cache` (`CacheTokens`: input, cache read and write; `read_share`; `RunRecord::cache` sums the replayed steps, `None` if one is unknown); `load` refuses bad costs and scores and shots leaving the folder), `cost()` (judge passes and the fulfilment judge included: `RunMeta::fulfilment_judge`, `StepRecord::fulfilment` = `FulfilmentStep` with one outcome per judge record and its summed cost, `None` if one is unknown; `load` refuses a bad cost),
  `flagged()`; `step_dir`, `checkpoint_for`, `start_checkpoint` (the step a resumed run opens);
  `write_bytes`/`write_json` (atomic, errors as `ReplayError`). A turn the agent itself cancels or
  refuses is a `StopReason` (`cancelled`, `refused`), not a step error: the run goes on.
- `html`: `escape` (every text and attribute sink), `page` (CSP `default-src 'none'`, inline `report.css`, no script),
  `rel_url` (percent-encoded relative names only; a bad name renders "picture unavailable"). `report`: `render_report`
  (steps, answers, judge tables, deck beside its reference; `References` from the CLI). `compare`/`compare_report`:
  `compare` (`Comparison` serializes to the CLI's `matrix.json`) refuses fewer than two runs or runs differing in scenario, start step, checkpoint, judge, rubric or `packs_updated`;
  `RunSummary::fallbacks` and `CompareRow::fallbacks` count each run's fallback steps, so a routed run whose router fell back is not read as complex-only; `Comparison::rows`, `render_comparison` (deltas against the first run, the last step's lint total and the cache read share too; `FulfilmentRow`, only for a run whose judge ran: cost, share of the agent and judge known cost (scoring judge left out), found/nothing/failed/other, other being a newer app's outcome). Labels go through Fluent (`replay-report-*`), `<html lang>` follows the locale.
- `variant`: `validate_variant` (lstat walk of an untrusted folder: regular files only, capped in count and bytes, each instruction at the agent's cap, read once; `VariantFiles`), `copy_variant`, `variant_hash`.
- `train`: `train(bench, cfg, start, out, resume)` over a `Bench` (the CLI's replays and optimizer): baseline, then per iteration a proposal into `variant-NN`, train then holdout replays, kept only above the noise margin (`noise`: `z` standard errors from the pooled judge and baseline replay variance, at least `min_margin`) with no agent regressing; stops at `iterations`, `max_cost_usd`, `patience`, or `OptimizerWroteOutside`. `TrainLog` (`train.json`, saved after every replay and proposal), `optimizer_prompt` (synthetic `optimizer.md`, then both folders' file lists). `train_report`: `render_train_report` (curve, iterations, best variant's diff).
- `train_resume`: `TrainSetup` (what replays are made with; a resume needs the same), `TrainState` (the loop's scores), `Resume` → `restore` (kept iterations as logged; a failed baseline redone from reusable runs: finished, judged, same setup; an interrupted iteration's folders renamed `*-interrupted-K`), `Resumption`. A refusal is a `NotResumable` (`SetupField` when the setup differs; `OlderFormat` when `TrainLog::load` reads a `format` below this version's), whose `id()` the Fluent message selects on.
- `error`: `ReplayError` (opaque), `ReplayErrorKind` (`ALL`), `args()` for the Fluent message.

## Rules of the crate

- Files go through `Storage`. The exceptions: `std::fs::canonicalize` in `scenario.rs` (Storage cannot resolve
  symlinks; it never reads through it) and the lstat walk of `variant.rs` (Storage hides links).
- Scores are checked finite and in 1..=5 (verdicts parsed, `run.json` loaded) and weights non-negative with a
  positive sum; compare floats with `total_cmp`.
- The rubric's and optimizer's examples are synthetic: never put a client deck's content or names in `rubric.md` or `optimizer.md`.
