# One ACP session per routed target (t-2066)

Spec: `docs/superpowers/specs/2026-12-05-turn-router-design.md` (amended in step 1).

## Why

t-1997 measured haiku+sonnet at 3.27 USD vs 2.55 for Sonnet alone on coba steps 26-45 (+28%).
Two targets on one preset shared one ACP session and switched its model before each turn: the
incoming model read the whole prefix cold, and the returning one wrote the other's turns (tool
calls and results) into its cache.

## Design

- Both targets of one preset keep sharing one agent process (one `Link`): an ACP agent serves
  several sessions, each on its own model, so the simple target starts no process and pays only a
  `session/new` on its first turn.
- Each lane carries a session key, `Lane::agent`: the link's `agent_id` for complex and for a
  simple target on its own preset (unchanged, so sessions saved before keep resuming);
  `Link::simple_agent_id` (built on `agent_fingerprint`, the id qualified by the simple role)
  only for a simple target sharing the complex link. Decided in `route()`, where `shares` is
  already tested.
- The key is used everywhere a session is looked up, resumed or kept: `known_session`,
  `open_or_reopen`/`reopen` (the agent check), `adopt` (`Keep::Session`). `known_session` drops
  a session the keeper returns under another key (`agent_session_for` falls back to the current
  session): the complex session, live on the shared link, is never reused by the simple lane.
  `conversation.rs` and `keeper.rs` keep their shape; the current/aside pair holds the two
  sessions of one routed pair. A third key (a preset changed mid-conversation) evicts the older
  one, which then reopens cold: accepted, as today.
- The turn log names a turn by its lane key, so two targets of one preset recap each other's
  turns, as two presets already do. The recap stays inside the turn's own message, which is
  after the cached prefix wherever it sits in that message.
- No model switch inside a session: a lane asks its own model (none when its target names none).
  The "restore the session's own model" fallback goes as a consequence: the `own` closure, the
  `before` values and `own @ None` block of `ensure_model`, `live`'s value (`live` becomes a
  `HashSet`), the `own` set in `adopt`. Accepted once: a conversation saved before this change
  whose shared session last ran the simple model resumes on the complex lane; with no complex
  model named, it stays on that model until a new conversation.
- A new conversation already forgets every live session (`forget_live`) and the whole saved
  conversation, aside included: both sessions go.
- Unchanged and out of scope: the shared work folder (turns of a tab are serialized; one
  session per tab already used it), no pre-start of the simple process, no retry of an unusable
  simple target (t-2042), the in-memory turn log (empty after a restart: a resumed session
  holds its own history).
- Replay: `StepRecord` gets `cache: Option<CacheTokens>` (`input`, `read`, `write`; the share
  needs the input too, and one field keeps the three known together) with
  `#[serde(default, skip_serializing_if = "Option::is_none")]` (old runs load; unknown is
  `None`, never 0), filled by `driver.rs` from the usage records' `UsageTokens`; `None` unless
  every record reports both cache read and write. `report` and
  `compare` show the cache read share, `cache_read / (input + cache_read + cache_write)` as the
  agent reports them, absent when unknown or when the denominator is 0.

## Steps

1. Keep one ACP session per routed target (t-2067). `routing.rs` (`Lane::agent`), `link.rs`
   (`simple_agent_id`), `tab_agent.rs`, `recap.rs` docs. Tests, fake agent session ids per
   session:
   - replace `same_preset_targets_share_one_session_and_switch_model` and delete the two
     `same_preset_complex_target_…restores…` tests (`tests/routing.rs`);
   - same preset, complex/simple/complex: two `session/new`, prompts on `[s1, s2, s1]`, model
     set once per session (`{s1: big, s2: small}`), never again; complex without a model asks
     nothing;
   - recap both ways on one preset, and none on a repeat of the same lane;
   - restart after each order (complex last, simple last): both sessions resumed on their lane,
     no `session/new`;
   - a session saved under the plain `agent_id` (before upgrade) resumes on complex only;
   - new conversation: both sessions forgotten, the next simple turn opens a new session;
   - `routing_tests.rs`: lane keys (shared link qualified, own link plain);
   - regression `tests/regressions/issue_2066_simple_lane_never_reuses_the_complex_session.rs`.
   Docs: agent `ARCHITECTURE.md` (50 lines max), `AGENTS.md` settled decision on one session
   per tab, spec anti-goal (line 49) and the "share one session" recap exemption.
2. Record cache tokens per replay step (t-2068). `run.rs`, `driver.rs`, report, compare, Fluent
   keys (English plus the other locales), `docs/usage.md`, replay `ARCHITECTURE.md`. Tests:
   `step.json` with and without the fields, share absent when unknown or 0 input, compare
   against a run without cache data, keys tested in French.
3. Measure the routed pair on the coba backtest (t-2069). `oku-slides replay` on coba steps
   26-45, complex `claude:claude-sonnet-5-5`, simple claude haiku, same judge as t-1997. Pass:
   cost below 2.55 USD, score at least 2.69, cache read share per step reported. A miss is
   reported in the spec's measurement section and the task, and the merge waits for a decision.

Each step lands as its own commit citing its task, after `just test` and `just check`; `just ci`
before landing.
