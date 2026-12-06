# Turn router: a local model picks the simple or the complex agent per turn (t-1997)

## Why

Tuning the instructions for Haiku alone (t-1963, two `replay train` runs on coba-backtest) did not
close the gap with Sonnet: Haiku keeps up on a small deck (step 1: 3.56 vs 3.58) and falls behind as
the deck grows (steps 11–20: 2.9 vs 3.8). Its failures look like capability limits, not instruction
gaps. It costs 15–50× less per turn, though, and a real session is mostly short targeted edits after
a construction phase (coba: 87 of 131 messages under 200 characters, mostly from step 27 on).

So each turn should go to the agent that suffices: a cheap *simple* agent for targeted edits, a
strong *complex* agent for construction, restructuring and long dictation. A small local LLM,
run in process with [candle](https://github.com/huggingface/candle), decides per turn.

The two sides are each an agent preset plus an optional model, so they can be two models of one
agent (Claude Haiku / Claude Sonnet) or two different agents (simple = DeepSeek through omp,
complex = Claude) — the user asked for the latter to be possible.

## Goals

- Settings name a simple and a complex target, each `preset[:model]`; every turn of a deck tab goes
  to one of them, chosen by the local router. This is the only way to choose the agent (decided by
  the user: "plus que le mode automatique, pas de surcharge manuelle"): setting both targets to the
  same value forces that agent and model, and then no router runs.
- Switching between two different agents keeps the thread: the agent taking a turn first reads a
  recap of the turns the other one handled since its own last turn (decided by the user).
- The router runs locally, offline, in process (candle 0.11.1, the latest release), within a
  fraction of a second, and never blocks a turn for long.
- Quality never drops silently: whenever the router cannot decide (not downloaded yet, loading,
  failed, too slow), the turn goes to the complex target.
- `replay` can run a routed agent, so routing is scored against simple-only and complex-only on a
  backtest, with the target that ran recorded per step.

## Non-goals

- No agent or model choice in the box any more (decided): the targets are set in `config.toml`
  only. The box's agent picker and model picker are removed; simple/complex pickers and download
  progress may come later, once the measurement shows routing pays off.
- No escalation (re-running a turn on the complex model after a weak simple turn).
- No training or fine-tuning of the router model; it is prompted (few-shot), not trained.
- A target's model is asked as the preset `model` is today: only if that agent's session offers it;
  otherwise the target runs on its agent's own model.
- The recap is kept in memory per tab; it does not survive an app restart.

## Anti-goals

- A router that makes turns noticeably slower to start (over ~1 s on Apple silicon).
- A router failure that fails, stalls or degrades a turn instead of falling back to complex.
- Restarting an agent per turn, or switching a session's model between turns (it reads the whole
  prefix cold, t-2066): each target keeps a session of its own for the tab, on one agent process
  when both share a preset, two otherwise, started on their first routed turn.
- Sending the user's message anywhere but the local model.

## Constraints

- Workspace rules: Snafu errors localized through Fluent (20 locales, tested on key + a non-English
  locale), TDD with sibling `*_tests.rs` and speculoos, no `unwrap`/`expect` in production, tokio
  with blocking work off the runtime, OpenDAL storage, `config` crate settings with embedded defaults.
- Agent crate invariants (`crates/oku-slides-agent/AGENTS.md`): ask the chosen model before a
  prompt only if the session offers it and uses another, never restart the agent for it; only the
  agent cannot choose its own model (routing is host-side, not an MCP tool; this invariant is reworded since the box no longer chooses); every instruction
  text loads through `InstructionSource` and is listed in `config.default.toml` and `docs/usage.md`.
- Model files are downloaded and verified with the existing pinned download
  (`oku-slides-platform::models`: `PinnedFile`, sha256, resumable `.part`, `.complete` marker),
  as the dictation model is. Nothing is fetched until routing is configured.
- macOS on Apple silicon is the target (Metal); other platforms run the router on CPU.

## Approaches considered

| | Approach | Trade-off |
|---|---|---|
| A | Host-side rule (length, a slide named, attachments) | Free and deterministic; misreads short structural requests. |
| B | Tiny linear classifier, or a sentence encoder + linear head on `ort` | Cheap; needs labelled turns we barely have (one French scenario). |
| **C** | **Small local LLM prompted to classify, on candle** | **Chosen by the user.** Understands intent in every locale with no training data; costs a ~0.4–0.7 GB download and RAM while loaded. |

The user picked C with candle (not llama.cpp, not `ort`).

## Design

### Settings (`oku-slides-platform`, `config_agent.rs`)

`agent.selected` and the presets' `model` give way to two targets, each `preset` or
`preset:model` (split at the first `:`; the model part may itself contain `/` or `:`):

```toml
[agent]
simple = "omp:deepseek/deepseek-chat"
complex = "claude:claude-sonnet-5-5"
```

- **Both equal:** that target runs every turn; no router is downloaded or loaded. The default is
  `simple = complex = "claude"`, so routing stays opt-in.
- **Different:** every deck-tab turn is routed. There is no manual override (decided).
- `OKU_SLIDES_AGENT__SIMPLE` / `OKU_SLIDES_AGENT__COMPLEX` override them like any setting
  (replacing `OKU_SLIDES_AGENT__SELECTED`).
- Refused at load like other preset errors (localized): a target naming an unknown preset
  (`agent-settings-target-unknown-preset`, naming which side), an empty preset or model part
  (`agent-settings-target-malformed`).
- The presets keep `name`, `command`, `args`; `model` is removed (the target carries it). Removed
  keys left in a user's `config.toml` (`selected`, a preset's `model`) are ignored with a warning
  log, not refused, so an existing config still loads.
- `config.default.toml` documents both keys (in French like the rest of the file).

### Router crate (`crates/oku-slides-router`, new)

Keeps candle's dependencies out of the agent crate.

- **Model:** Qwen3-0.6B, GGUF (Q4_K_M if an official or well-known pinned build exists, else the
  official Q8_0), plus its `tokenizer.json`; both listed as `PinnedFile`s with sha256 and size,
  stored under the data dir's models folder next to the dictation model.
- **Dependencies:** `candle-core`, `candle-nn`, `candle-transformers` 0.11.1 (feature `metal` on
  macOS), `tokenizers` (already in the lockfile). Workspace-level versions.
- **API:** `Router::classify(&self, turn: &TurnFacts) -> Route` where `Route` is `Simple` or
  `Complex` plus why (`Decided { p_simple }`, `Fallback(reason)`). `TurnFacts`: the message text,
  attachment count, slide count, whether it is the tab's first turn, the turn origin (typed,
  voice, tune).
- **Hard rules first (no model run):** the tab's first turn, a Tune turn, any attachment, a
  message over a length cap (builder's call, ~1,500 chars) → `Complex`.
- **Classification:** one prefill pass, no generation. The prompt (Qwen chat template with an empty
  think block) holds a short instruction, labelled examples, and the turn facts; the router compares
  the next-token logits of the "simple" and "complex" answer tokens and routes to simple only when
  `p_simple` exceeds a threshold (default 0.5, constant in code for now).
- **The router prompt is an instruction file** `instructions/router.md` loaded through
  `InstructionSource`, so a `replay` variant can override and tune it without a rebuild.
- **Lifecycle:** a dedicated thread owns the model (blocking work off tokio). Loaded lazily on the
  first routed turn, kept loaded while the app runs. Until the files are downloaded and loaded,
  every routed turn is `Complex` (`Fallback(NotReady)`), and the first routed turn starts the
  download in the background.
- **Time budget:** a classification that has not answered within a cap (~1 s) is `Complex`
  (`Fallback(TooSlow)`); errors are `Fallback(Failed)` and logged, never shown as a turn failure.

### Agent (`oku-slides-agent`)

- A deck tab keeps one agent link per target preset (one when both targets share a preset). The complex link is the tab's primary one; the simple link connects on
  its first routed turn. Each session gets the instruction blocks on its own first turn, as today.
- Per turn: `Router::classify` on the turn's facts picks the target, before any connection; the turn then runs on that
  target's link, which asks the target's model through `ensure_model` (asked only if offered and
  different, refusal logged and the turn goes on).
- **Recap (decided by the user):** the tab keeps an in-memory log of its turns (the user's text,
  the agent's final reply, which target ran). A turn going to target X starts with a recap block
  listing the turns the other target handled since X's last turn: at most 20 turns, each reply cut
  to ~600 characters. No block when X ran the previous turn. The block's framing text is an
  instruction file, `instructions/recap.md`, loaded through `InstructionSource`.
- The route and its reason are logged per turn (`tracing`, no message text) and recorded with the
  turn's usage (the usage record already names the agent and model that ran).
- `Stack` owns one `Router`, shared by tabs, started from settings when the targets differ.
- The box's agent picker and model picker go, with everything only they used (choice writes,
  voice events, Fluent keys, MCP lexicon entries, tests).
- Only deck tabs are routed; every other kind of tab always uses the complex target.

### Replay (`oku-slides-replay`, `oku-slides-cli`)

- `--agent` takes a target (`claude:claude-haiku-5-5`, both sides) or a pair
  `simple+complex` (`claude:claude-haiku-5-5+claude:claude-sonnet-5-5`); several `--agent` in one
  run, so `compare` sets routed, simple-only and complex-only side by side.
- The "model not used" check accepts the model of whichever target ran; each `step.json` records
  the target (agent and model) and the route reason, and `report`/`compare` show them.
- The run label is distinct for a pair, e.g. `<simple>+<complex>` sanitized.

### Measurement (acceptance)

On coba-backtest, steps 26..45 (edit phase) and 1..25 (construction), compare routed vs Haiku-only
vs Sonnet-only: mean judge score, per-step regressions, total cost, and the share of turns routed
simple. Routing pays off if it stays within the judge's noise margin of Sonnet-only at a clearly
lower cost. Note: switching model or agent loses prompt cache, and the recap adds tokens, so the
measured cost, not the per-turn price, is what counts. Measured first on Claude Haiku/Sonnet;
a DeepSeek simple target is a later run of the same command.

First data point (2026-12-05, steps 26..45, no routing): Haiku 3.36 vs Sonnet 3.38 mean step score
at $2.77 vs $4.94 — the edit phase already suits the simple side.

Routed, steps 26..45, agent cost without the judge (2026-12-06): with one ACP session switching
model, haiku+sonnet cost $3.27 vs $2.55 for Sonnet alone (t-1997), each model switch reading the
prefix cold. With one session per target (t-2067) it cost $2.27, final score 2.88 and mean step
score 3.52, 10 of 19 turns simple, 97.1 % of input read from the prompt cache (t-2069). Against
Sonnet alone judged with the same rubric ($3.24, final 2.92, mean step 3.51) that is 30 % cheaper
within the judge's noise. Two Sonnet-only runs of the same steps cost $2.55 and $3.24, so cost
varies by about a quarter from run to run.

## Calls made after the builder check (author's calls, open to correction)

- **Replay waits for the router.** Before step 1, a routed replay downloads, loads and warms the
  model and waits for it; it fails up front if it cannot. Each `step.json` records the route and
  its reason; `compare` counts fallback steps, so a run where the router fell back is visible, not
  mistaken for complex-only.
- **What starts the download and load:** any routed turn (targets differ), even one a hard rule decides.
- **"First turn"** means the tab's first turn in this app run (its turn log is empty). It goes to
  complex. A target session's own first turn is not forced complex: it gets the instruction blocks
  anyway. (Amended when targets became agents: the earlier "session's first turn" rule would have
  sent every first simple turn to complex.)
- **Where the route is kept:** a new optional `route` field on `UsageRecord`
  (`oku-slides-core/src/usage.rs`): the routed role (`simple`/`complex`) and the reason. It is
  absent when the targets are equal, so older decks read unchanged. Replay reads it back from the
  ledger as it reads usage today.
- **Router prompt ownership:** the agent crate loads `router.md` through `InstructionSource` and
  passes the text with each classification, so a replay variant overrides it like the other files.
  The router crate does not depend on the agent crate. The threshold is a setting,
  `agent.router_threshold` (amended after the final review), passed with each classification.
- **`TurnFacts` source:** the slide count comes from the tab's session. Only deck tabs are routed;
  every other kind of tab always uses the complex model.
- **Order and latency (amended after task 5, "classify before connect"):** the router classifies the
  turn first, within its budget (`APP_BUDGET`, 1 s; a command that arrives meanwhile drops the turn), and only
  then connects the chosen target's link, opens or resumes the tab's session on it and asks the target's
  model (`ensure_model`). Classification does not run alongside connect and session open: with two presets
  the target, hence the link to connect, is not known before the route. So a cold target's connect and
  session open come after classification and add to the turn's latency, but only on the first turn that
  goes to that target. With the model warm, classification took 192 ms median and 267 ms at the 95th percentile in the task 1 bake-off (Metal, release build, 26 turns, `crates/oku-slides-router/ARCHITECTURE.md`). The anti-goal "no more
  than ~1 s" bounds the classification; a cold target's connect is on top of it.
- **A router failure is kept (as built):** a download or load failure, or a panic while loading, leaves
  the router `Failed` until the app restarts; every later turn routes complex, recorded as a
  `fallback:failed`. A single turn's timeout or failed forward pass falls back for that turn only.
- **`router.md` matters only when routed** (`simple` differs from `complex`): with one target nothing
  reads it. Tuning it: `docs/agents/prompt-tuning.md`; the threshold was fitted with its shipped text.

## Left to the builder

- **Model, chosen by the bake-off (t-1997, task 1):** Qwen3-0.6B, Q4_K_M, loaded by candle 0.11.1's
  `quantized_qwen3` (no fallback to Qwen2.5 needed). Pins, for the `PinnedFile`s of task 3:

  | File | Repo | Revision | Size (bytes) | sha256 |
  |---|---|---|---|---|
  | `Qwen3-0.6B-Q4_K_M.gguf` | `unsloth/Qwen3-0.6B-GGUF` | `50968a4468ef4233ed78cd7c3de230dd1d61a56b` | 396705472 | `ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a` |
  | `tokenizer.json` | `Qwen/Qwen3-0.6B` | `c1899de289a04d12100db370d81485cdf75e47ca` | 11422654 | `aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4` |

  The official `Qwen/Qwen3-0.6B-GGUF` ships Q8_0 only, so the Q4_K_M comes from unsloth. On 26 labelled
  client turns (20 complex, 6 simple), at p_simple > 0.5, Qwen3 and Gemma 3 1B both routed every turn to
  complex (accuracy 0.77, complex recall 1.00); LFM2 700M did too and needs 7.7 s p95. Qwen3 wins the
  tie on size (397 MB, 1.2 GB RSS against 806 MB and 2.4 GB), p95 (267 ms against 240-307 ms, noisy)
  and ranking of the simple turns (post hoc, a threshold of 0.23 gives accuracy 0.85 at recall 1.00;
  Gemma 3 gives 0.73). The threshold and the few-shot examples of `router.md` need tuning before
  routing pays off.
- The few-shot examples and wording of `router.md`, the length cap, the time budget.
- Whether the router's thread unloads the model after a long idle (not required).
- Module layout inside the new crate, error variants, Fluent keys and texts.
