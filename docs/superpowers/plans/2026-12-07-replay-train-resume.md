# replay train --resume (t-2123)

Goal: `replay train --resume` continues an interrupted training in its folder instead of
replaying everything (epic t-1969; seen in t-2095, about 15 USD lost twice in the baseline).

## Design

- `TrainSetup` (in `TrainConfig` and saved in `train.json`): scenario name, train and holdout
  ranges, start variant hash, judge label and samples, rubric hash, `--update-packs`, the
  checkpoint hash of each range's base. A resume is refused (`TrainNotResumable`) when the saved
  setup or the agents differ, or the log has no setup (older trainings).
- `train.json` is saved at the start and after every replay and proposal, so its cost always
  holds what was spent; it also keeps the loop's numbers (`TrainState`: best train scores, holdout
  floor, noise, spreads) once the baseline is done.
- Resume: every iteration in the log is restored as is when the baseline succeeded (no replay, no
  optimizer call); the best variant's hash is checked. A partial iteration's `variant-NN` and
  `evidence-NN` are renamed `*-interrupted-K`, never deleted. A failed or unfinished baseline is
  redone, reusing each finished, judged run (no failed step, final verdict) whose `run.json` meta
  matches the setup, agent, range and start variant; a run that failed mid-range is replayed.
  Reused runs add no cost (already in the log's cost); `resumes` in `train.json` records the
  restored count, reused runs and set-aside folders. `--iterations` and `--max-cost` count the
  whole training, so a resume may raise them.
- CLI: `--resume` takes the existing training folder (`--out` or the default), loads its log and
  every readable `runs/*/*/*/run.json`, numbers new runs after the last, and seeds the
  optimizer's evidence with each agent's last finished train run.

## Steps (sub-tasks of t-2123)

1. Library: `TrainSetup`, progressive saves, `TrainState`, `resume` with run reuse, error kind and
   Fluent message (all locales); unit tests with the scripted bench.
2. CLI: `--resume` flag, setup from preflight, run scan, bench numbering and evidence; smoke test
   with the fake agent and judge (baseline killed by a judge failure, then resumed).
3. Docs: docs/usage.md, docs/agents/prompt-tuning.md, both ARCHITECTURE.md.
