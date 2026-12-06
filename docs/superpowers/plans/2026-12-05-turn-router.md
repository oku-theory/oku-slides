# Turn Router Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** route each deck-tab turn to a simple or a complex target (each `preset[:model]`, possibly two different agents), decided by a small local LLM run with candle; the two targets replace the box's agent and model pickers (equal targets force one agent).

**Architecture:** a new crate `oku-slides-router` owns the local model (download, load on a dedicated
thread, one prefill pass, logits of "simple" vs "complex"). The agent crate builds the turn facts,
starts the classification when a prompt arrives, runs the turn on the chosen target's link (one link
per target preset), asks the target's model through `ensure_model`, and prefixes a recap of the turns
the other target handled. Settings `agent.simple` / `agent.complex` replace `agent.selected` and the
presets' `model`; the box's pickers are removed; `replay --agent simple+complex` records the route per step.

**Tech Stack:** Rust, candle-core / candle-nn / candle-transformers 0.11.1 (feature `metal` on macOS), tokenizers, tokio, Snafu, Fluent.

**Spec:** `docs/superpowers/specs/2026-12-05-turn-router-design.md` (read it first; this plan argues from it).

**Oku task:** t-1997 (every commit cites it). Worktree: `.claude/worktrees/turn-router-a1997b`, branch `turn-router-a1997b`.

## Global Constraints

- candle crates pinned to `=0.11.1` in the workspace `[workspace.dependencies]`, `.workspace = true` in crates; `metal` feature only under `cfg(target_os = "macos")`.
- Routing is on exactly when `agent.simple != agent.complex`; no manual override exists; equal targets never start, download or load the router.
- Any router state other than a decision (not downloaded, loading, failed, over budget) routes **complex**; never fails or stalls a turn.
- Hard rules route complex without running the model: the tab's first turn (empty turn log), a Tune turn, any attachment, a message over 1,500 characters, a non-deck tab.
- Recap: at most 20 turns, each agent reply cut to 600 characters, framing text from `instructions/recap.md`; in memory per tab; none when the target ran the previous turn or both targets share one preset.
- Time budget for a classification: 1 s in the app; replay waits for readiness before step 1.
- The user's message never leaves the process; logs carry the route and reason, never the text.
- Every user-facing string through Fluent in all 20 locales of `crates/oku-slides-i18n/locales/`; errors Snafu, tested on key + one non-English locale.
- Tests in sibling `*_tests.rs` with speculoos; no `unwrap`/`expect` in production; blocking work off tokio.
- `router.md` and `recap.md` load through `InstructionSource`; listed in `config.default.toml` (the `instructions` comment) and `docs/usage.md`.
- Client data under `data/coba-backtest/` (labels, messages) is git-ignored and never committed, quoted in code, tests or docs.
- After any change, delete what it leaves dead (memory rule): the bake-off's losing architectures do not ship.

## Review Focus

1. **An existing `config.toml` with `selected = "codex"` or a preset `model`:** still loads (warning log), runs the default targets; nothing refuses to start. Test in Task 2.
2. **Router not downloaded on a fresh machine:** first routed turn starts the download in the background and goes complex; the turn does not wait for the download. Test in Task 4.
3. **The simple target's agent fails to start** (e.g. `omp` not installed): the turn reports the agent error as that agent's failure would today, and the next turn routes again (no silent switch to complex). Test in Task 5.
4. **A prompt cancelled and replaced mid-classification:** the late classification result is dropped, never applied to the next turn. Test in Task 5.
5. **A target naming an unknown preset or malformed:** load refused with a localized message naming the side; app falls back as for other preset errors. Test in Task 2.

---

### Task 1: Router model bake-off

Pick the model on evidence: Qwen3-0.6B, LFM2-700M, Gemma 3 1B (all quantized GGUF, all loaded by candle 0.11.1: `quantized_qwen3`, `quantized_lfm2`, `quantized_gemma3`).

**Files:**
- Create: `crates/oku-slides-router/Cargo.toml`, `src/lib.rs`, `src/arch.rs` (one enum over the three loaders), `examples/bakeoff.rs`
- Modify: `Cargo.toml` (workspace deps: `candle-core`, `candle-nn`, `candle-transformers` `=0.11.1`; `tokenizers` at the version already in `Cargo.lock`)
- Create (git-ignored): `data/coba-backtest/router-labels.jsonl`, `data/coba-backtest/router-bakeoff.md`

**Interfaces:**
- Produces: `arch::Arch { Qwen3, Lfm2, Gemma3 }`, `arch::Loaded::load(arch, gguf: &Path, tokenizer: &Path, device: &Device) -> Result<Loaded>`, `Loaded::next_token_logits(&mut self, prompt: &str) -> Result<Vec<f32>>` (one prefill, last position; resets the KV cache per call).

- [ ] **Step 1: Build the labels.** From coba-backtest runs where Haiku and Sonnet both played the same step (`runs/<stamp>/claude-claude-haiku-5-5/step-NNN/judge.json` and the Sonnet sibling: the 26..45 run, and both `train-t1963*/runs/*` baselines for 1..20), label a step `simple` when Haiku's mean judge score (mean over samples of the six criteria) ≥ Sonnet's − 0.25, else `complex`. One JSONL line per step: `{"step", "message", "slides", "attachments", "label"}` with the message from `scenario.toml`. Report the count per label.
- [ ] **Step 2: Write the bake-off example.** `cargo run -p oku-slides-router --example bakeoff --release --features metal -- <labels.jsonl> <arch> <gguf> <tokenizer>`: for each line, build the prompt with a draft `router.md` (instruction + 6 labelled examples written by hand, *not* from the client data; the text of the turn last), take the logits of the first token of " simple" and " complex", decide at 0.5. Print accuracy, recall on `complex` (the costly error is routing a complex turn to simple), p50/p95 latency after warm-up, load time, RSS.
- [ ] **Step 3: Download the three candidates** (official or well-known GGUF repos, Q4_K_M where available) into `data/router-models/` (git-ignored), recording repo, revision, file, size, sha256.
- [ ] **Step 4: Run the bake-off** for the three on Metal; write results to `router-bakeoff.md`.
- [ ] **Step 5: Choose.** Highest complex-recall at ≥ 0.9, then accuracy, then p95 latency under 300 ms; ties go to wider locale coverage (Qwen3, Gemma 3 > LFM2). Write the choice and its pin (repo, revision, file names, sizes, sha256) into the spec's "Left to the builder" section, then **stop and report the table to the user before Task 3.**
- [ ] **Step 6: Strip the losers.** `Arch` keeps only the winner (or is removed in favour of the one loader); the example stays as a dev tool (`examples/bakeoff.rs`) for retuning `router.md`.
- [ ] **Step 7: Commit** (crate skeleton + example + workspace deps + spec update; no client data): `feat(router): add the router crate and its model bake-off (t-1997)`.

### Task 2: Simple and complex targets in settings

**Files:**
- Modify: `crates/oku-slides-platform/src/config_agent.rs`, `config.default.toml`, `tests/regressions/issue_1202_agent_selected_invariant.rs` (rewrite for the new keys or delete if it no longer applies), locales (keys `agent-settings-target-unknown-preset`, `agent-settings-target-malformed`; drop `agent-settings-unknown-selected` if left unused), every reader of `selected` / `AgentPreset.model` in the workspace (adapt so it compiles: the active preset becomes the complex target's preset for now; Task 5 routes, Task 6 removes the pickers)
- Test: config_agent sibling tests

**Interfaces:**
- Produces: `pub struct Target { pub preset: String, pub model: Option<String> }`, `Target::parse(&str)`; `AgentSettings::simple() -> &Target`, `::complex() -> &Target`, `::routed() -> bool` (targets differ); `::router_threshold() -> f32` (`[agent] router_threshold = 0.168`, refused outside (0, 1) with `agent-settings-router-threshold-out-of-range`); `AgentPreset` without `model`.

- [ ] **Step 1: Failing tests:** `target_parse_preset_only`, `target_parse_model_keeps_slashes_and_colons` (`"omp:deepseek/deepseek-chat:v3"`), `target_parse_empty_model_is_malformed`, `default_targets_are_claude_and_equal`, `different_targets_are_routed`, `unknown_preset_target_is_refused` (key `agent-settings-target-unknown-preset`, names the side, checked in `fr`), `legacy_selected_and_preset_model_still_load`, `env_simple_overrides_the_simple_target`.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement**; document both keys in `config.default.toml` (French).
- [ ] **Step 4: Run** → PASS; `just check` green.
- [ ] **Step 5: Stage** `feat(platform)!: name a simple and a complex agent target instead of a selected agent (t-1997)`.

### Task 3: Router decisions without a model

**Files:**
- Create: `crates/oku-slides-router/src/facts.rs`, `src/decide.rs`, `src/files.rs`, sibling `*_tests.rs`

**Interfaces:**
- Produces:
  - `pub struct TurnFacts { pub text: String, pub attachments: usize, pub slides: Option<usize>, pub first: bool, pub tune: bool, pub deck: bool }` (`first` = the tab's first turn in this app run)
  - `pub enum Role { Simple, Complex }`
  - `pub enum RouteReason { Decided { p_simple: f32 }, Rule(HardRule), Fallback(Fallback) }`, `pub enum HardRule { First, Tune, Attachment, Long, NotDeck }`, `pub enum Fallback { NotReady, TooSlow, Failed }`; all `Serialize`/`Deserialize` snake_case
  - `pub struct Route { pub role: Role, pub reason: RouteReason }`
  - `pub fn hard_rule(facts: &TurnFacts) -> Option<HardRule>` (order: NotDeck, First, Tune, Attachment, Long; `LONG_CHARS = 1_500`, counted in `char`s)
  - `pub fn prompt(template: &str, facts: &TurnFacts) -> String` (template from `router.md`; facts appended in a fixed English layout)
  - `pub fn decide(simple_logit: f32, complex_logit: f32, threshold: f32) -> Route` (softmax over the two, simple only when `p_simple > threshold`; the threshold comes from `AgentSettings::router_threshold()`, default 0.168 from the bake-off)
  - `pub fn files() -> Vec<PinnedFile>`, `pub fn total_size() -> u64`, `pub fn path(models_dir: &Path) -> PathBuf` (pins from Task 1)

- [ ] **Step 1: Failing tests:** `hard_rule_first_turn_is_first`, `hard_rule_non_deck_wins_over_first`, `hard_rule_1500_chars_is_none_1501_is_long` (with multibyte text), `hard_rule_any_attachment_is_attachment`, `decide_equal_logits_is_complex`, `decide_simple_far_ahead_is_simple`, `prompt_ends_with_the_turn_text`, `route_serializes_as_snake_case` (insta snapshot), `files_total_size_matches_pins`.
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-router` → FAIL.
- [ ] **Step 3: Implement** the signatures above.
- [ ] **Step 4: Run** → PASS.
- [ ] **Step 5: Commit** `feat(router): decide a turn's route from its facts and the model's logits (t-1997)`.

### Task 4: Router runtime

**Files:**
- Create: `crates/oku-slides-router/src/router.rs`, `src/backend.rs`, `src/error.rs` (+ tests); Fluent keys only if an error reaches the user (it should not: errors are logged)

**Interfaces:**
- Consumes: Task 3, Task 1 `Loaded`, `oku_slides_platform::models::{download, is_complete}`.
- Produces:
  - `pub trait Backend: Send + 'static { fn logits(&mut self, prompt: &str) -> Result<(f32, f32), RouterError>; }` (the real one wraps `Loaded`; tests use a fake)
  - `#[derive(Clone)] pub struct Router` with `Router::start(models_dir: PathBuf, settings: ModelsSettings, storage: Storage) -> Router` (spawns nothing until first use) and `Router::with_backend(b: impl Backend) -> Router` (tests)
  - `pub async fn classify(&self, facts: TurnFacts, template: String, budget: Duration) -> Route` — hard rule first (still triggers `warm()`), then the backend on the router thread; `NotReady` until loaded; `TooSlow` past `budget`; `Failed` on error (logged with `snafu::Report`)
  - `pub fn warm(&self)` — starts download (if not complete) then load, once; idempotent
  - `pub async fn ready(&self) -> Result<(), RouterError>` — resolves when loaded (download + load), for replay
  - `pub const APP_BUDGET: Duration = Duration::from_secs(1)`

- [ ] **Step 1: Failing tests (fake backend):** `classify_before_ready_is_not_ready_and_warms`, `classify_hard_rule_skips_the_backend_but_warms`, `classify_over_budget_is_too_slow` (backend sleeps 50 ms, budget 10 ms), `classify_backend_error_is_failed`, `warm_twice_downloads_once`, `ready_resolves_after_load`, `ready_reports_a_download_failure`.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement**: one `std::thread` owning the backend, fed by a channel; replies over oneshot; `tokio::time::timeout` for the budget (a late answer is discarded). Device: Metal when available, else CPU.
- [ ] **Step 4: Run** → PASS; plus `#[ignore]` test `real_model_classifies_a_short_edit_as_simple` run once by hand with the downloaded model.
- [ ] **Step 5: Commit** `feat(router): run the router model on its own thread with a time budget (t-1997)`.

### Task 5: Route each turn in the agent

**Files:**
- Modify: `crates/oku-slides-core/src/usage.rs` (+ tests), `crates/oku-slides-agent/src/instructions.rs`, new `instructions/router.md` and `instructions/recap.md`, `tab_agent.rs`, `usage_board.rs`, `stack.rs`, `link.rs`, the tab entry that owns a tab's agent, `Cargo.toml`; `config.default.toml` + `docs/usage.md` (list both files)
- Create: `crates/oku-slides-agent/src/recap.rs` (+ tests) — the per-tab turn log and the recap block
- Test: sibling `*_tests.rs` with `fake_agent`

**Interfaces:**
- Consumes: Task 2 `AgentSettings::simple/complex/routed`, `Target`; Task 4 `Router::classify`, `APP_BUDGET`.
- Produces: `UsageRecord.route: Option<UsageRoute>` with `pub struct UsageRoute { pub role: String, pub reason: String }` (strings, so core does not depend on the router crate; `#[serde(default, skip_serializing_if = "Option::is_none")]`); `Ctx.router: Option<Router>`; `InstructionSource::router()` / `::recap()`; `recap::TurnLog` with `push(target: &str, user: &str, reply: &str)` and `recap_for(&self, target: &str, framing: &str) -> Option<String>` (target = preset id).

- [ ] **Step 1: Failing tests:**
  - `routed_short_edit_runs_on_the_simple_target` (fake backend returning simple; two fake presets)
  - `routed_first_tab_turn_runs_on_the_complex_target`
  - `equal_targets_never_start_the_router`
  - `same_preset_targets_share_one_session_and_switch_model`
  - `recap_lists_the_other_targets_turns_since_its_last_turn`, `recap_caps_20_turns_and_600_chars`, `recap_is_none_when_the_target_ran_last`
  - `simple_target_start_failure_reports_the_agent_error_and_next_turn_routes_again` (Review Focus 3)
  - `replaced_prompt_drops_the_late_route` (Review Focus 4)
  - `usage_record_without_route_reads_and_writes_unchanged` (core)
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement**: the tab holds a link per target preset (complex first; simple lazily); in `prompt`, start `classify` (facts from the instruction, tab kind, slide count, turn log empty → `first`) before connecting; run the turn on the chosen target's link with its model as the wanted model (`ensure_model` takes the wanted model as a parameter instead of reading `Link::wanted_model`); prefix the recap block when present; push the turn to the log when it ends; log `route`/`reason` at `info` without text; pass the route to `record_turn` with the link that ran. `Stack` builds one `Router::start` when the targets differ.
- [ ] **Step 4: Run** → PASS; `just check` green.
- [ ] **Step 5: Stage** `feat(agent): route each turn to the simple or complex agent, with a recap of missed turns (t-1997)`.

### Task 6: Remove the box's agent and model pickers

**Files:**
- Modify/delete: `crates/oku-slides-agent/src/choice.rs`, `voice_port.rs`, `session_model.rs` (model list view), `crates/oku-slides-session/src/voice_view.rs` and `voice_panel.rs` (`SelectAgent`, `SelectAgentModel`, their parsing), `crates/oku-slides-mcp/src/voice_tools.rs` and `lexicon.rs` (entries for picking the agent/model), the UI rendering those lists, the Fluent keys only they used (20 locales), `crates/oku-slides-agent/tests/models.rs`, `ARCHITECTURE.md`/`AGENTS.md` lines about the box choosing the model

**Interfaces:**
- Consumes: Task 2 targets, Task 5 routing.
- Produces: nothing new; the box keeps showing the agent status and usage (which agent/model ran a turn).

- [ ] **Step 1: Failing tests:** `voice_view_ignores_select_and_agent_model_events` (unknown event names fall through as other unknown events do), `box_view_has_no_agent_or_model_list`; delete the tests of the removed behaviour.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Remove** the pickers and everything left dead (memory rule: helpers, config writes, i18n, tests, deps); `rg` for the removed names returns nothing.
- [ ] **Step 4: Run** → PASS; `just check` green, and the UI's typecheck.
- [ ] **Step 5: Stage** `refactor(agent)!: drop the box's agent and model pickers, settings choose the targets (t-1997)`.

### Task 7: Routed replay

**Files:**
- Modify: `crates/oku-slides-replay/src/run.rs` (+ errors, locales), `crates/oku-slides-cli/src/replay/settings.rs`, `step.rs`, `driver.rs`, compare/report
- Test: matching `*_tests.rs`

**Interfaces:**
- Consumes: Task 2 `Target`, Task 4 `Router::ready`, Task 5 `UsageRecord.route`.
- Produces: `AgentSpec { simple: Target, complex: Target }`; `parse("a")` → both `a`; `parse("a+b")` → simple `a`, complex `b`; more than one `+` or an empty side → `BadAgent`; `dir_name` → the target's name, or `<simple>+<complex>` sanitized; `StepRecord.route: Option<UsageRoute>` plus the agent and model that ran.

- [ ] **Step 1: Failing tests:** `parse_one_target_sets_both_sides`, `parse_pair`, `parse_two_plus_is_bad_agent`, `pair_dir_name`, `run_settings_sets_both_targets`, `other_model_accepts_the_model_of_the_target_that_ran`, `step_record_keeps_the_route_and_target`, `compare_counts_fallback_steps`.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement**: the driver awaits `Router::ready()` before step 1 when the sides differ (fails up front with a localized error if it cannot); a fallback during the run is recorded, not hidden.
- [ ] **Step 4: Run** → PASS; `just check` green.
- [ ] **Step 5: Stage** `feat(replay): replay a routed agent pair and record each step's route (t-1997)`.

### Task 8: Docs, measurement, landing

**Files:**
- Modify: `crates/oku-slides-router/ARCHITECTURE.md` + `AGENTS.md` (new), `crates/oku-slides-agent/ARCHITECTURE.md` + `AGENTS.md` (invariants: settings alone choose the targets, no manual override; router failure routes complex; never send the message text out of process; recap in memory only), `crates/oku-slides-platform/ARCHITECTURE.md`, `crates/oku-slides-cli`/`replay` docs, `docs/agents/prompt-tuning.md` (routed agents, tuning `router.md`), `docs/usage.md`

- [ ] **Step 1: Write the docs** above.
- [ ] **Step 2: Measure** (not committed): `just oku-slides replay run data/coba-backtest/scenario.toml --steps 26..45 --base data/coba-backtest/runs/20261201-123105/claude --agent claude:claude-haiku-5-5+claude:claude-sonnet-5-5 --judge-samples 2`, then `replay compare` against the Haiku-only and Sonnet-only 26..45 run. Report to the user: mean score per agent, regressions, cost, share routed simple, fallback count.
- [ ] **Step 3: Whole-branch review**, `just ci`, commit with a `Reviewed-by:` trailer naming the review and gates, squash onto main per AGENTS.md, push, remove the worktree, close t-1997 with the measurement in `--result`.
