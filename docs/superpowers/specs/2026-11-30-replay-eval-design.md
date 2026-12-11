# Replay and judge prompt scenarios (t-1898)

## Intent

Slides the agent builds are too basic: plain blocks, few widgets, flat layouts. It does not use
Typst to compose refined multi-zone layouts or custom widgets. The bar is the reference deck
built on claude.ai (its renders under `data/<scenario>/`): navigation pills, contrasted cards, callout
bands, split panels, on every content slide.

We need a bench that replays a real list of prompts step by step in Oku Slides with the real
agent, renders every step and scores it, so that:

1. **Phase 1, look:** Matthieu reads a side-by-side report (Oku vs reference) per step, spots
   failures and enriches the scenarios (annotations, expectations, new scenarios).
2. **Phase 2, train:** the same bench scores variants of what the repo controls (agent
   instructions `instructions/*.md` through `paths.instructions`, packs of layouts and widgets)
   and compares runs, so the best variant is kept.

"Training" means optimizing those repo levers, never the model.

## Goals

- `oku-slides replay <scenario>`: run each step's prompt in one deck tab with the configured
  agent preset, in a fresh temporary data and decks folder, and keep per step: PNG of every
  slide, the deck snapshot, the agent transcript (tool calls included), usage (tokens, cost,
  duration), and the judge's scores.
- Answer the agent's questions and confirmations from the scenario, so no turn stalls on a
  dialog (`save`, `ask_confirm`, `ask_choice`).
- Judge with a multimodal LLM against a rubric weighted on layout richness; JSON output, so
  scores aggregate.
- An HTML report per run, and `oku-slides replay compare <runA> <runB>` for score deltas.
- Resume from a checkpoint (`--from <step>` on a previous run), and run a step range, so a
  training iteration does not replay a hundred prompts or more (hours, real money).
- Run with a variant (`--variant <dir>`: instructions files and extra packs) and record which
  variant, git commit, preset and model each run used.
- Choose the ACP agent: `--agent <preset>[:<model>]`, a preset of `[agent.presets]`
  (`claude`, `codex`, `gemini`, `omp`, or a user one). Repeat it (`--agent claude --agent
  codex:o3`) to replay the same scenario with several agents and compare them (Matthieu's
  request).
- `oku-slides replay train`: an optimizer agent that proposes variants, replays them on a
  training subset, keeps the best (Matthieu's choice: in v1).

## Non-goals

- Fine-tuning a model.
- Reproducing the HTML deck: Oku renders Typst; we compare quality, not files.
- Running in CI or as a merge gate: runs are slow, costly and non-deterministic.
- Committing client data: `data/` stays git-ignored; only a small synthetic scenario is
  committed, for tests.
- Promoting a variant into the repo automatically: the optimizer proposes, Matthieu merges.

## Anti-goals

- A judge that rewards decoration for its own sake: richness counts only when it carries the
  content (the rubric says so, with examples of both).
- Silent answers: every answer the driver gives the agent is logged and shown in the report;
  a question the scenario does not cover is flagged, never hidden (invariant: no silent
  fallback).
- Touching the user's real data folders.

## Constraints

- Real agent through the existing `Stack` and ACP link, as `serve` does; MCP tools unchanged.
- All Typst work in the render worker (t-327).
- Fresh temp dirs per run (tempfile), as for e2e: a reused dir restores old tabs.
- CLI output localized through Fluent (`cli.ftl`), errors Snafu with Fluent messages.
- The reference deck is HTML from another tool: only its final renders (PNG), the per-version
  change logs (`changes/vNNN.md`) and its final sources exist. No per-step reference image.
- Prompts are verbatim speech-to-text; some cite things Oku lacks (a client theme, a logo
  URL, an attachment that is not available, slide numbers of the original deck).

## Approaches considered

- **A. Rust `oku-slides replay` in process (chosen).** Same wiring as `serve` (`Workspace`,
  agent `Stack`, render worker), no browser. Reliable enough to run hundreds of times; dialogs
  answered in process. Costs the most Rust.
- **B. Bun script over `oku-slides serve` (HTTP + SSE).** Faster to start, no Oku change, but
  dialogs and renders go through the UI API: brittle for a training loop.
- **C. Playwright on the web UI.** Closest to real use, slow and flaky. Dropped.

Matthieu picked A.

## Design

### Scenario file

One TOML file per scenario (hand-edited, so TOML over JSON):

```toml
name = "bakery-pitch"
locale = "en"
theme = "pro"                    # optional: start the deck with this theme
reference_dir = "renders"        # optional: final reference PNGs, relative to the file

[defaults]
confirm = "accept"               # accept | refuse, for confirmations not listed in a step
choice = "flag"                  # flag (answer first option, flagged) | fail (stop the run)

[[steps]]
id = 2
prompt = "Start the deck. Ask me if something is unclear."
attachments = []                 # paths relative to the file
reference = ["changes/v001.md"]
note = ""                        # Matthieu's annotation: what the step should show
expect = ["a cover slide", "an agenda listing five sections"]   # facts the judge checks
answers = [{ match = "audience", choice = "Investors" }]   # by question text or kind
judge = true                     # judge this step (default: true when slides changed)
skip = false
```

- `prompt` stays verbatim; `note` and `expect` carry the enrichment of phase 1.
- `reference` lists the change logs of the versions the prompt produced (from the reference's version index); the
  judge reads them as "what the reference did at this step".
- Steps with no deck effect (context prompts) still run: they build the
  agent's conversation.

The reference scenario is written once from the reference's prompts, version index and
conversation (Matthieu's answers to decision cards fill `answers`) and lives in
`data/<scenario>/scenario.toml`, git-ignored. A one-shot helper may generate the draft; it is not part of the product.

### Driver

1. Make a temp root; point `paths.data` and `paths.decks` at it. With `--variant <dir>`, copy
   its `instructions/` to `paths.instructions` and install its `packs/` in the run's pack
   library (`PackLibrary`), so the agent sees them as library packs.
2. Open a `Workspace` with one deck tab (theme from the scenario), start the agent `Stack`
   with the run's preset and model.
3. For each step in range: attach files, send the prompt, subscribe to the tab's
   `SurfaceHub` events and answer each ask from `answers`, then `defaults`; wait for
   `TurnEnded` (per-step timeout); render every slide to PNG in the render worker; save the
   deck snapshot (checkpoint); record transcript, answers given, usage, duration, warnings
   (`Snapshot.warnings`: overflow and Typst diagnostics are quality signals).
4. `--from N --base <run>`: load the step N-1 checkpoint of a previous run into the tab, then
   go on. The agent starts a new conversation there; the report marks the resume point.

`save` is never needed: checkpoints are written by the driver, not by the agent's save tool.

### Judge

Called per judged step and once on the final deck. Input: the step's prompt, `note`,
`expect`, the reference change log text, the PNGs of slides changed at this step (all slides
for the final pass), and for the final pass the reference PNGs. Output, JSON:

```json
{ "scores": { "layout_richness": 1-5, "widget_craft": 1-5, "hierarchy_polish": 1-5,
              "defects": 1-5, "instruction_fidelity": 1-5, "fact_fidelity": 1-5 },
  "per_slide": [{ "slide": 3, "comment": "…" }], "summary": "…" }
```

- Weights (in the scenario or a judge config): richness, widget craft and polish heaviest.
- `defects` counts overflow, clipping, overlap, low contrast; driver warnings are given too.
- The judge is an external command, configurable, default `claude -p` with the image paths
  and `--output-format json`; `--judge-samples N` averages N calls to damp variance. No
  Anthropic API client in Rust.
- `oku-slides replay judge <run>` re-judges an existing run (new rubric, no replay).

### Outputs and report

```
<out>/<scenario>/<run-id>/
  run.json                 # git sha, preset, model, variant hash, range, per-step costs
  step-023/ slides/*.png deck.json transcript.jsonl answers.json usage.json judge.json
  report.html
```

`report.html`: per step the prompt, note, reference change summary, Oku thumbnails, scores,
judge comments, flagged answers; then the final deck next to the reference renders.
`replay compare A B`: per-dimension and per-step deltas, as a table and HTML.

### Several agents

Each `--agent` gets its own run, temp root and agent process, one after the other in v1; a
multi-agent replay writes a `matrix.json` and `report.html` that put the agents side by side
per step and on the final deck (scores, cost, duration, flagged answers). All agents of one
replay are judged by the same judge command and model, so their scores are comparable; the
judge's model is reported, and it should belong to none of the compared agents when one is
available. `compare` also takes runs of different agents from the same start point.

### Missing inputs

A step may set `substitute = [{ for = "<text in the prompt>", file = "<local path>" }]`: the
file is attached to the step and the prompt is sent unchanged (a logo URL, a client theme
as a theme file, a missing attachment). Substitutions show in the report. The reference
scenario fills them for the inputs Oku cannot fetch (Matthieu's choice).

### Optimizer (`replay train`)

```
oku-slides replay train <scenario> --base <run> --train 23..60 --holdout 61..80 \
  --iterations 8 --max-cost <USD> [--variant <start dir>]
```

1. Baseline: replay the train and holdout ranges from `--base`'s checkpoint with the start
   variant (default: the embedded instructions, no extra pack), judge them.
2. Each iteration: an optimizer agent (external command, default `claude -p`, write access
   to a fresh copy of the current best variant only) reads the last reports (scores, judge
   comments, worst slides' PNGs, the variant's files) and edits the variant: instruction
   text, and new or changed widgets and layouts in its packs. It writes a short rationale.
3. Replay the train range with the new variant, judge. Keep it as the new best only if its
   headline beats the best by more than a noise margin **and** the holdout range does not
   regress past its margin. A margin is `z` (1.645) standard errors of the difference of mean
   headlines, at least 0.1; a range headline's variance is the judge's (the final deck's
   `--final-judge-samples`, at least 2, pooled over every judged range) or the replay's (the
   baseline's two train replays), whichever is larger. (t-2135: the largest single spread kept
   real gains out.)
   A variant whose packs fail to compile is rejected with its diagnostics shown to the next
   iteration.
   With several `--agent`, a variant is replayed with each agent; its headline is the mean
   over agents, and it is kept only if no agent regresses past its own, one-agent margin, so a variant
   tuned to one agent cannot hurt the others.
4. Stop at `--iterations`, at `--max-cost` (agent + judge + optimizer usage, summed from
   usage records), or after three iterations without gain.

Output: `train.json` (each iteration: variant hash, rationale, scores, kept or not), every
variant folder, and `report.html` with the score curve and the best variant's diff against
the start. The repo is never modified; Matthieu promotes a variant by hand (instructions into
`crates/oku-slides-agent/src/instructions/`, packs into `typst/oku-slides/packs/`).

### Placement

My call: a new library crate `oku-slides-replay` (scenario, driver, judge, report) and a
`replay` subcommand in `oku-slides-cli`, which already wires `Workspace` and `Stack` for
`serve`. Reuse that wiring rather than copying it.

## Calls made after the builder check (Claude's, for Matthieu to check)

- **Linear sequence.** One conversation, one tab, prompts in order, starting from an empty
  deck with the scenario's theme. The manual page edits of the reference
  are not replayed: the agent never saw them; the report marks where they happened.
- **Context steps** (no reference version) run with the same timeout and are not judged unless
  slides changed.
- **Resume is cold.** A run resumed at step N starts a new conversation from the checkpoint.
  `run.json` records the resume point; `compare` refuses to compare runs with different start
  points (training subsets always start from the same checkpoint, so they stay comparable).
- **Answer matching.** `match` is a case-insensitive substring of the question text, or a kind
  (`confirm`, `choice`); each answer is used once, in order. `choice` matches an option label
  (case-insensitive) or index. No matching answer: `defaults` applies, and the ask is flagged
  in `answers.json` and the report. A label not offered, or a free-text ask with no
  `text` answer, fails the step visibly (the run stops; `--from` resumes after a fix).
- **Judge wiring.** Images passed as file paths in the prompt; the judge runs in the run's
  folder with read access only (`--allowedTools Read`). Judge model configurable, default a
  different model from the agent's when the preset allows. Invalid JSON: one retry, then the
  step is recorded `unjudged` with the raw output, shown in the report. Samples run in
  sequence in v1.
- **Judge read access (accepted risk, D8).** The default judge is `claude -p --output-format json
  --restricted --strict-mcp-config --permission-mode dontAsk --tools Read --allowedTools
  "Read(//<run dir>/**)" --model <model>`, run with the run folder as its working folder and the
  reference files copied into `<run dir>/reference/` (a symlink or a non-regular file is refused),
  so every path its prompt names is under that folder. `--restricted` loads no user, project or
  local settings file (whose unscoped allow rules would otherwise approve any path), confines the
  file tools to the working folder and refuses a bypass mode; `--strict-mcp-config` skips MCP
  servers; the mode is pinned so a `defaultMode` cannot widen it, and the Read tool is the only
  one. Remaining accepted risks: the confinement is enforced by `claude`, not by Oku; managed
  settings and a `--settings` argument still apply; instruction files (`CLAUDE.md`, `AGENTS.md`)
  of an enclosing project are not shown to be skipped; a `--judge` command gets none of these flags
  and can read anything the user can. Accepted because the judge is a local tool of the user's
  choosing and its input is the user's own run; its answer is parsed as data, never acted on, and
  a `--judge` command is split like a shell line but never run through a shell. Checked for real
  with haiku: it read the slide and the reference copy, and was refused a file outside the run
  folder.
- **Optimizer write confinement (accepted risk, D7).** The default optimizer is `claude -p
  --output-format json --restricted --strict-mcp-config --permission-mode dontAsk --tools
  Read,Write,Edit --allowedTools Read "Write(//<variant>/**)" "Edit(//<variant>/**)" --add-dir
  <variant> <evidence>`, run in the variant folder with its evidence copied into a new
  `evidence-NN/`; its prompt inlines its instructions and the variant's file list, so it needs no
  other path. The flags act as for the judge (D8): no user, project or local settings file, no MCP
  server, the file tools confined by `claude` to the variant and the evidence, never a bypass
  mode, and what the allow list does not approve denied (writes to the evidence included). Checked
  for real with haiku: it edited a variant file and read the evidence, and was refused a write
  outside, a write to the evidence and a read outside. Remaining accepted risks: the confinement is
  `claude`'s, managed settings and `--settings` still apply, an enclosing project's instruction
  files are not shown to be skipped, and an `--optimizer` command gets none of these flags. Oku's
  write guard only detects. Before each optimizer call it fingerprints the scenario folder, the
  training folder, the `--base` run, the start variant and the evidence (lstat walk, a link
  fingerprinted by its target, never followed), and in the repository `HEAD`, `status
  --porcelain=v1 -z --ignored=matching`, the content of every file that status lists as modified,
  renamed or untracked, its hooks folders and its config; it compares once the optimizer's
  process group has exited, and any change stops training. Not detected, accepted for the same
  reason as D8: an `--optimizer` command's reads anywhere and writes outside those roots and the
  repository, a rewrite inside an already ignored path, and `.git` changes status does not show
  (other branches' refs, the stash). Another process editing a watched path during a call is
  reported as the optimizer's write: a false stop.
- **Scores.** Default weights: layout richness 3, widget craft 3, hierarchy and polish 2,
  defects 2, instruction fidelity 1, fact fidelity 1. Headline for `compare`: the final-deck
  score, with the mean of judged steps beside it. Claude writes the first rubric text (with
  rich-vs-decorative examples drawn from the reference renders); Matthieu reviews it in
  phase 1.
- **Final pass mapping.** No slide-to-slide pairing: the judge sees both decks as image sets,
  reference in `s01.png` order, and comments on Oku slides.
- **Attachments** go through `Session::attach`, as the draft's attachments do.
- **One run at a time** in v1; each run has its own temp root, so parallel runs stay possible.

## Left to the builder

- Extracting `serve`'s `Workspace` and `Stack` setup into a function both commands share
  (a prerequisite step if it is not one already); `--preset`/`--model` reuse the app's presets.
- How the driver answers asks: through `SurfaceHub` actions or a test port, whichever keeps
  the agent code unchanged.
- PNG resolution and how changed slides are detected (page hash).
- Report styling; exact TOML keys beyond those above.
- Tests: a committed synthetic scenario run with `fake_agent` and a fake judge command.

