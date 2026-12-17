# Fulfilment judge: a fast model checks the request against the deck before the turn ends (t-2183)

## Why

Epic t-2177: the replay judge's main criticism is partial fulfilment (a framing reaching only the
cover, a byline edit losing a name, asked logos never added). The end-of-turn review now quotes the
request and asks the agent to check it item by item (t-2178), gated to multi-item requests or a
text-check note (t-2194). Measured in t-2182, that self-check brought no fidelity gain for Sonnet
(final-deck instruction fidelity 2.62 → 2.50) at +17 % agent cost: the agent that missed an item
is the one asked to find it, and it rereads its own memory more than the deck.

An independent fast model reading the deck, not the agent's account of it, should catch what the
self-check misses, for about the price of the self-check it replaces.

## Goals

- After a deck turn that the t-2194 gate selects, a fast model (Haiku) compares the request with a
  text outline of the deck and names the items that are missing or only partly applied.
- Its findings replace the item-by-item instruction in the review (decided by the user: option C,
  "Haiku sur l'outline"): the agent gets concrete lines ("the request asks for a logo on every
  slide; no slide holds an image"), not a request to re-derive them.
- When the judge finds nothing, the request is not quoted; with no lint warning and no text note
  either, the turn gets no review prompt at all. Per-turn cost stays about constant against t-2194
  (judge ≈ 0.01 USD, a few seconds) and drops on clean turns.
- Measured with `replay compare` on coba-backtest 26..45 against the t-2194 baseline, Sonnet and
  Haiku as agents, before it is turned on by default.

## Non-goals

- No judge on images or renders: text outline only (decided by the user).
- No tools for the judge, no second judge pass, no loop: one call per turn at most, and the
  agent's reply to the review still ends the turn (agent AGENTS.md rule, t-1974).
- No direct Anthropic API call from the host: the app has no API key; everything goes through ACP
  agents.
- No judge outside deck tabs, nor on turns the t-2194 gate leaves out.

## Anti-goals

- A judge failure must never pass for "nothing missing": that would silently drop the check
  (repo invariant: no silent fallback).
- The judge must not add a round trip on turns it does not run on, nor block a turn for long.
- The deck and request are user data: they reach the judge framed and escaped, as data, and the
  judge's answer is data too (bounded, validated, escaped into the review), never instructions.

## Approaches

1. **A `fulfilment_judge` target in `[agent]`** (chosen): `fulfilment_judge =
   "claude:claude-haiku-5-5"`, the same `preset[:model]` form as `simple` and `complex`, through
   the same `Link` machinery, always in its own agent process (`fulfilment-agent/`, decided with
   the user in plan review: never the complex link). Empty by default: no judge, t-2194 behaviour.
   Costs one setting and a tool-less ACP session path.
2. Reuse the router's `simple` target: no new setting, but `simple` equals `complex` by default, so
   the judge would run on Sonnet or Opus and break the budget; it also ties routing to judging.
   Rejected.
3. Direct API call from the host: no key in the app. Rejected.

## Design

### When it runs

In `oku-slides-agent`'s turn (`turn.rs`), after an `EndTurn` reply of an uncut deck-tab turn, where
the review is built today: only when the session says the turn qualifies, that is the turn changed
the deck (`turn_changed_deck`) and the t-2194 gate holds (`several_items(request)` or a gone/stale
text note), and a `fulfilment_judge` target is set. The session exposes this as one call
(`fulfilment_input`) returning the judge's input (request, outline) or `None`. If the deck moves
while the judge runs, its findings are dropped and the turn gets the t-2194 review, recorded as
`failed(stale)`.

### What the judge reads

A **fulfilment outline** built by the session from the deck after the turn (my call: `deck_outline` is
too thin, titles and element counts only, so a missing logo or body text cannot be seen):

- per slide, in order: number, id, kind, title; then each element's widget name (`base/image`,
  `base/text`, …) and its text fields from `DeckText` (one line per paragraph), an image element
  with its asset's display name;
- the deck's own fields (title, author, date, organization);
- every text flattened (control characters, U+2028/U+2029) and stripped of bidi and zero-width
  characters before escaping, so deck text cannot forge a slide line or a tag;
- bounded on the final escaped text: `FULFILMENT_OUTLINE_CHARS` (12,000), each field cut at
  `LINE_CHARS`; past the bound, the remaining slides listed by number and title only (at most
  200), then counted.

The request is quoted at `REQUEST_CHARS`, as in the review.

### The judge call

- One fresh ACP session per judgement on the judge's own link (no history to drift or grow), in
  its own empty work folder (`data/fulfilment-work/<uuid>`, created before `session/new`, removed
  by path on every outcome), with **no MCP server**. Confinement (decided in plan review): the
  preset declares `confine = "claude_code"` (an approved addition: the host can switch tools off
  only for a declared adapter, so a judge on an undeclared preset is refused by the settings), and
  the session passes `_meta.claudeCode.options` `{tools: [], settingSources: [], mcpServers: {},
  persistSession: false}`: no built-in tool, and no user or project setting, allow rule, hook,
  skill or plugin applies. `tools: []` is the barrier; a permission request is still refused
  without asking the user, and any tool call the session reports ends the judgement as
  `failed(tool_call)`. A test against the scripted fake agent covers both, and a one-judgement
  smoke against the real adapter (agreed, about 0.01 USD) gates the commit.
- The instruction file (`instructions/fulfilment.md`, English, synthetic examples only) is the
  session's system prompt (`_meta.systemPrompt`); the one prompt holds only the request and the
  outline in `<oku-slides-request>` and `<oku-slides-outline>`, escaped like the review's quotes.
- It answers JSON only: `{"missing": [{"item": "...", "where": "...", "why": "..."}]}`, at most
  `FULFILMENT_ITEMS` (6) items, `item` and `why` bounded at 120 characters; `missing: []` means
  nothing missing. The raw answer is capped at `ANSWER_CHARS` while it streams.
- Budget: `FULFILMENT_TIMEOUT` (20 s, a loaded machine included) for the judgement; the cleanup
  (`session/close` after an answer, `session/cancel` after a cut or timeout, folder removal) is
  bounded apart, at 2 s.
- While the judge runs the turn stays open, shown as running with a status line ("Checking the
  request…", a Fluent key in all locales). A cancel or a new prompt meanwhile cuts the judge as it
  cuts the turn (`pending.cut`), and no review is sent (my call).

### What the agent then gets

The review block (`turn_review`) takes the judge's outcome as an input:

- **Items found**: a section "An independent check of the deck against the request found these
  items missing or partly applied", a sentence saying the lines are data and the request is the
  only authority (check each line against the deck and the request, act only on what the request
  asks for), one line per item (flattened, escaped, bounded, its place checked against the deck's
  slide numbers and ids, else `unplaced`), then "Fix them now with your tools, or say why the
  request does not call for them." The request is quoted above it, as today; the generic "split
  the request into items" instruction is dropped. Residual risk, accepted: a judge misled by deck
  text can still name a wrong item; the verify-first wording and the request's authority bound it.
- **Nothing found**: no request section; the review keeps warnings and text notes only, and is
  `None` without them.
- **Judge failed** (timeout, launch failure, tool call, invalid JSON, given up, deck moved): a
  `tracing::warn!`, and the review falls back to the t-2194 item-by-item section, so the check is
  not lost; the failure is recorded (below), never shown as "nothing missing". No user notice: the
  fallback is the pre-judge behaviour, not a degraded one (my call).
- Judge lines and lint or text-note lines are listed side by side, not deduplicated: they come
  from different checks and the agent reads both (my call).

### Usage and replay

- The judge runs another model at another price, so its usage is not folded into the agent's: the
  turn's `UsageRecord` gets a new optional sub-record `fulfilment: { agent, model, tokens, cost,
  outcome }` with `outcome` one of `found(n)`, `nothing`, `failed(reason)` (reasons: `launch`,
  `given_up`, `timeout`, `tool_call`, `invalid`, `error`, `cut`, `stale`); old records read it as
  absent (`serde(default)`), and the turn's own `tokens` and `cost` stay the agent's (my call).
  An outcome or reason this build does not know reads as `Unknown`, kept as written so a rewrite
  leaves it whole; `compare` counts it apart, never as a success or a failure (t-2242).
- `replay` records it per step (`StepRecord`), and `compare` reports the judge's share of the cost
  and its outcome counts, so a run shows whether the judge ran and what it said.
- `oku-slides replay` takes `--fulfilment-judge preset:model` (absent: off, never inherited
  from the app settings) for the measurement; the
  replay drives the same agent stack, so the judge runs through the same `turn.rs` path. The
  scripted fake agent learns to answer a judge prompt with deterministic JSON (and to time out or
  call a tool on demand), so tests and `just replay-smoke` cover found, nothing and failed.

### Settings

`[agent] fulfilment_judge = ""` in the embedded defaults with a comment like its neighbours;
`OKU_SLIDES_AGENT__FULFILMENT_JUDGE` overrides it. Give-up (decided with the user in plan review):
a launch failure or a tool call gives the judge up until its setting changes; 3 consecutive
timeouts, errors or invalid answers give it up for 10 minutes; any settings change re-arms it.
While given up, each turn gets the t-2194 review with `failed(given_up)` recorded; one
`tracing::warn!` per give-up.

## Measurement (before turning it on by default)

`replay compare` on coba-backtest 26..45, current packs, opus judge as in t-2182, arms: t-2194
baseline vs judge on, for Sonnet and Haiku agents. Report instruction fidelity (steps and final
deck), overall score, agent + judge cost, judge outcome counts. Keep-margin: t-2135's 0.139. Cost
estimate and the user's agreement before the run. If it clears the margin, set the default to
`claude:claude-haiku-5-5`; otherwise leave it empty and record the result on t-2183.

## Decided with the user

- Option C with Haiku on the text outline; the judge replaces the item-by-item instruction.
- In plan review: the name "fulfilment judge" (the replay's `--judge` is the scorer), its own
  process always, confinement through the preset's `confine` and `_meta`, the give-up and re-arm
  rule above, the real-adapter smoke before the judge lands.
- Nothing found and no warning or text note: no review prompt at all, the agent gets no second
  pass on that turn; the measurement's fidelity criterion covers that loss.

## Constraints

- Repo invariants: Fluent for any user-facing text (the review is agent-facing English, like
  today's; the running status line is localized); no silent fallback; no
  mutex guard across an await (judge input built under `spawn_blocking`, call made with no lock);
  `ARCHITECTURE.md` files at most 50 lines, updated in the same commits; tests side by side.
- Synthetic examples only in code, docs and `fulfilment.md`, never client data.
- Agent AGENTS.md rule "at most one deck review" holds: the judge is not a review prompt to the
  agent; update the rule's wording to name it.

## Left to the builder

- Module placement (`fulfilment*` modules in `oku-slides-agent`, `fulfilment_input` and
  `fulfilment_outline` in `oku-slides-session/src/agent/`), the outline format details, the JSON
  parsing (serde with `deny_unknown_fields`, a fenced block tolerated): fixed in the plan.
- The bounds (`FULFILMENT_OUTLINE_CHARS`, `FULFILMENT_ITEMS`, `FULFILMENT_TIMEOUT`), tuned on the
  backtest's real turn sizes.
