# ADR-0016: Deck format compatibility from app v12

- **Status:** accepted
- **Date:** 2026-11-29
- **Tasks:** t-1875, t-1877
- **Amends:** [ADR-0015](0015-deck-data-entities.md) (its "Compatibility: none" section)
- **Spec:** [deck-format-compat-design.md](../superpowers/specs/2026-11-29-deck-format-compat-design.md)

## Context

Up to v13, every format bump refused older decks: the core rule was "Add no
backward compatibility", and ADR-0015 refused v12's decks (replica format 8,
sources 14) because reading them would drop their charts' and tables' inline
data. A user who updated the app could no longer open the decks they had made
a few weeks before.

## Decision

- **Floor at app v12.** A deck written by app v12.0.0 or later opens: replica
  `meta.format` 8 to `REPLICA_FORMAT`, sources 14 to `SOURCES_VERSION`,
  `deck.version` 9 to `DECK_VERSION`. Older ones are refused as before
  (`UnsupportedVersion`, `NotSources`); newer ones ask the user to update the
  app (`replica-newer-version`, `sources-unsupported-version`).
- **Tolerant, shape-driven read.** The core read stays registry-free and
  recognizes each older shape where it reads it, never by `meta.format` (one
  LWW key that no longer describes ops merged after an upgrade): v12's
  `{columns, rows}` dataset containers and a format-9 opaque `dataset` are kept
  on the read deck; inline flat lists already read as lists. `Op::apply` still
  refuses inline data.
- **Then lift, then `oku-migrate`.** The session lifts the inline data into
  deck data with the deck's registry, in one silent commit (`oku-migrate`)
  that also sets `meta.format`; History, merge and restore go through the same
  read and lift.

## Consequences

- Read branches accumulate: each format bump adds the read of the shape it
  replaces, kept for as long as the floor stays.
- Fixtures stay frozen: `fixtures/compat` holds one deck per supported format,
  made by the app that wrote it and never regenerated; a bump adds one.
- Two copies upgraded on their own lift with their own ids: merged, they hold
  duplicate data, the unused one reported for the user to remove.
- Merge salvages replaced data entries: when two copies each wrote
  `deck.data`, the losing map's entries are kept whole under their id, or
  written as unused duplicates under `m<peer><counter>` ids (then `_2`, `_3`…),
  or reported as `issue-data-edits-lost` when they cannot be read whole. This
  happens in one silent `oku-migrate` commit, which is not a user edit and
  counts neither for tags nor History
  (`crates/oku-slides-core/src/replica/data_salvage.rs`).
