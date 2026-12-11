# crates/oku-slides-replay — agent rules

Read `ARCHITECTURE.md` first for what this code is. This file is how to work on it.

## Invariants

- Resolve every scenario path relative to the scenario folder, canonicalize it and refuse any that leaves the folder (absolute, `..`, symlink). (t-1898, t-1909)
- Read files through Storage, with a size cap; std::fs is limited to canonicalize in scenario.rs and the lstat walk (symlink_metadata, read_dir) in variant.rs. (t-1898, t-1916)
- Depend only on oku-slides-i18n and oku-slides-platform among workspace crates; keep the agent stack and child processes in the CLI. (t-1898)
- Never derive Eq, Ord or Hash on a type holding a score; compare floats with total_cmp. (t-1898)
- Keep rubric.md and optimizer.md examples synthetic; never copy a client deck's content or names into them. (t-1913, t-1916)
- Keep a variant only when it beats the best by more than the noise margin (z standard errors of the pooled judge and replay noise) and no agent regresses on train or holdout. (t-1916, t-2135)

## Testing

- Test errors on ReplayError::kind, never on English text. (t-1898)
