# Tuning the agent's instructions with `replay train`

Read before tuning the agent's instruction overrides or packs. Steps for an LLM agent to follow
end to end. User-facing reference: `docs/usage.md` ("Replay and judge"); design:
`docs/superpowers/specs/2026-11-30-replay-eval-design.md`; code: `crates/oku-slides-replay`
(`train.rs`, `variant.rs`, `optimizer.md`) and `crates/oku-slides-cli/src/replay/`.

## What is tuned

- The agent's instructions are ten embedded files in `crates/oku-slides-agent/src/instructions/`:
  `agent.md`, `deck.md`, `knowledge.md`, `pack.md`, `theme.md`, `widgets.md`, `design.md`, `import.md`,
  and the turn router's `router.md` (its prompt) and `recap.md` (the framing of missed turns).
- At run time a file of the same name in `[paths] instructions` (`OKU_SLIDES_PATHS__INSTRUCTIONS`,
  default `<data>/instructions`) replaces its embedded text. A missing, empty, non-UTF-8 or
  over-256 KiB file keeps the embedded text, with a warning.
- A **variant** is a folder `instructions/*.md` (at least one, none empty, each at most 256 KiB)
  plus optional `packs/<name>/**` (each with its `manifest.json`); regular files only, no links,
  at most 512 files and 8 MiB. Any other entry rejects it.
- `router.md` matters only when the agent is routed, that is when `[agent] simple` and `complex`
  differ (a pair `--agent <simple>+<complex>` in a replay). With one target nothing reads it and
  tuning it changes nothing. It is the few-shot prompt of the local router model (Qwen3-0.6B), not
  an instruction to the agent: the model compares the logits of "simple" and "complex" after it, and
  the turn goes to the simple target only when the probability of "simple" is above
  `[agent] router_threshold` (0.168). That threshold was fitted with the shipped text of `router.md`:
  any edit of its examples or wording shifts the probabilities, so refit the threshold (the bake-off
  in `crates/oku-slides-router/examples/bakeoff.rs`) and replay the routed pair against the
  simple-only and complex-only runs before promoting it.
- `recap.md` only frames the recap an agent reads of the turns the other target handled; it matters
  under the same condition.
- `replay train` replays one `--agent` or a pair: a variant is judged on the routed pair's scores,
  which a changed `router.md` also moves through the route each step takes. Judge routed variants
  against the same pair, never against a single agent.
- `replay train` never changes the repository. Promotion (step 6) is a manual commit.

## Rules

- Training costs real money and hours: ask the user for the scenario, the ranges, the agents and
  the `--max-cost` budget before starting; never pick a budget yourself.
- Never replay client material with an agent, judge or optimizer its owner has not cleared.
  Keep scenarios and runs of real decks in a folder outside the repository, or git-ignored.
- Never copy a client deck's content or names into `rubric.md`, `optimizer.md` or a promoted
  instruction file: examples stay synthetic.
- Training is a local bench, never part of CI. Launch long commands with `nohup` and a log file,
  in the background, and wait for them to exit.
- Use `just oku-slides replay …` from the repository root (or the built `oku-slides` binary).
  Each agent run makes its own temporary data, decks and instruction folders.

## Procedure

1. **Scenario.** Use the user's `scenario.toml` (format: `docs/usage.md` "Scenario file"). Check
   it loads with a short unjudged run: `replay run <scn> --steps 1..2 --no-judge`. Every ask the
   agent may raise needs an answer rule, or the run takes `[defaults]` and flags it.
2. **Base run.** Replay once, unjudged, up to the step before the **holdout** range: training
   replays the train range from the base checkpoint of the step before it, and the holdout range
   from the base checkpoint of the step before the holdout, so the base must hold both:
   `replay run <scn> --steps 1..<H-1> --no-judge --agent <preset[:model]>` → `<scn>/runs/<stamp>/<agent>`.
   A base that stops before the train range makes `train` fail at once ("le point de reprise de
   l'étape N manque"). Training always needs it, since the holdout comes after the train range.
3. **Ranges.** Pick `--train` and `--holdout` as disjoint ranges, holdout after train (for
   example `21..40` and `41..50`, base `1..40`). Keep each range short (10 to 20 steps): the
   baseline replays train twice and holdout once, then every iteration replays both, per agent.
4. **Train.**

   ```sh
   nohup just oku-slides replay train <scn>/scenario.toml \
     --base <scn>/runs/<stamp>/<agent> --agent <preset[:model]> \
     --train 21..40 --holdout 41..50 --max-cost <USD> --iterations 8 \
     [--variant <start dir>] [--out <dir>] > train.log 2>&1 &
   ```

   - The start variant defaults to the embedded instructions. To resume from a promising earlier
     result, pass its `variant-NN/` as `--variant`.
   - The judge is `claude -p` with `--judge-model opus` and two samples by default; use a judge
     model none of the trained agents uses. The optimizer is `claude -p`, confined by `claude`
     to its variant folder (read only on its evidence).
   - Several `--agent` train one variant for all of them: it is kept only when no agent regresses.
   - Stops at `--iterations`, at `--max-cost`, after three iterations without a kept variant, or
     when the write guard sees the optimizer write outside its variant folder.
   - Interrupted (a crash, a killed process, a failed baseline replay)? Rerun the same command
     with `--resume`: completed iterations and finished, judged baseline runs are reused, only
     what is missing is replayed, and the cost already spent counts against `--max-cost`
     (raise `--iterations` or `--max-cost` to go further). Any other option changed is refused:
     start a new `--out` instead. Ask the user before resuming past the agreed budget.
5. **Read the result** in the training folder (default `train/` beside the scenario):
   - The last line of the log names the best variant folder, the iteration count and the cost.
   - `train.json`: per iteration the variant hash, the optimizer's rationale, the train and holdout
     headlines per agent, `kept`, and `reason` (`gain X over margin Y`, or the regression).
   - `report.html`: score curve and the best variant's diff against the start.
   - A kept variant beat the best by more than the noise margin (1.645 standard errors of the
     difference, from the pooled judge and baseline replay noise, at least 0.1) with no agent
     regressing on train or holdout. If no iteration was kept,
     report that to the user with the main judge criticisms from `evidence-NN/`; do not promote.
6. **Confirm before promoting.** Replay from the training start to the end of the scenario
   (`--from` runs to the last step), with and without the best variant, then compare; the steps
   after the holdout are the ones training never scored:

   ```sh
   just oku-slides replay run <scn> --from <T> --base <base run> --variant <train dir>/variant-NN
   just oku-slides replay run <scn> --from <T> --base <base run>
   just oku-slides replay compare <start run> <variant run>
   ```

   Give the user the cost estimate first. Show them `report.html`'s diff and `compare.html`;
   promote only with their agreement.
7. **Promote** in a worktree, on a branch citing an Oku task:
   - Copy each `instructions/<name>.md` of the best variant over
     `crates/oku-slides-agent/src/instructions/<name>.md`, keeping the repository file's ending
     (with or without a final newline): the text goes out as is. Read
     `crates/oku-slides-agent/AGENTS.md` first.
   - Copy each `packs/<name>/` into `typst/oku-slides/packs/<name>/` after reading
     `typst/oku-slides/AGENTS.md`.
   - Run `just test` and `just check`. `instructions_tests` refuses a text naming a tool its tab
     kind does not list, a built-in layout or component group name, or the old template terms:
     fix the text by hand rather than the test.
   - Commit with the training folder's `train.json` iteration and gain in the message
     (for example `feat(agent): sharpen the design instructions (t-N)`, body: scenario name,
     ranges, agents, kept iteration, gain over margin), then land as `AGENTS.md` Workflow says.

## Pitfalls

- An output folder inside a git work tree is refused unless git ignores it, and `train` refuses
  a folder that already holds a training: pass a fresh `--out`.
- An unknown cost (an agent that reports none) stops training; `--allow-unknown-cost` only when
  the user accepts an unbounded bill.
- Judge scores vary between runs: never promote on a single run's gain, only on a kept iteration
  confirmed by step 6.
- A variant the layout check refuses, or one identical to an earlier one, is recorded as not kept
  (`refused: …`, `skipped: …`) and counts toward the three iterations without gain.
