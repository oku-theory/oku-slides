# Deck format compatibility from app v12

Task: t-1875. Status: design.

## Intent

Up to v13, every format change refused older decks (core `AGENTS.md`: "Add no backward
compatibility"). From now on, a deck written by **app v12.0.0 or later** opens in the current app
and is upgraded to the latest format automatically, with no prompt. Its history stays whole:
versions written before the upgrade can still be viewed and restored in History mode.

The formats each release wrote:

| App      | Replica `meta.format` | Sources manifest `version` |
|----------|-----------------------|----------------------------|
| v12.x    | 8                     | 14                         |
| v13.0.x  | 12                    | 18                         |

So the oldest supported formats are **replica 8 and sources 14**. Replica changes since then:
9 deck data (`deck.data`; charts and tables lose their inline `dataset` for a `data` ref),
10 query data, 11 root map `tags`, 12 flat list params as views on data.

## Goals

- Opening a sources zip of version 14 to current, whose replica is format 8 to current, gives the
  current deck. The deck is dirty after an upgrade, so the next save writes the latest format.
- History mode lists, shows and restores every version, before and after the upgrade. Restoring
  a pre-upgrade version writes it in the current format.
- Tab resume upgrades an older resume state instead of setting it aside (`Resumed::Outdated`).
- Merging (merge command, mirror updates, ADR-0010) accepts a copy in any supported format,
  including one that is not yet upgraded. Two copies upgraded on their own and then merged lose
  nothing, but may hold duplicate data (user decision, below).
- Every future format bump keeps this promise: the rule is written in core `AGENTS.md` and
  `replica/AGENTS.md`, and a frozen fixture per supported format is tested on every run.

## Non-goals

- Formats older than replica 8 or sources 14 (app v11 and before): still refused, as today.
- Opening a **newer** format than the app knows: refused with a localized message asking to
  update Oku Slides.
- Library packs, themes and `workspace.json`: a later step.
- `deck.json` (`Deck::from_json`): only the built-in help deck uses it, shipped with the app.
- A v12 or v13 app opening a deck the current app saved: older apps keep refusing newer formats.

## Anti-goals

- Losing text or data of an old deck, or of any version in its history.
- A migration that rewrites or drops history, or changes ops already written (copies could no
  longer merge).
- A silent fallback: a shape the reader cannot place is reported as an `Issue`, never dropped quietly.

## Approaches

- **A. Tolerant reader and a migration commit (chosen).** The reader reads the format in force
  at each cut and turns each older shape into the current model. On open, an older replica gets
  one silent commit that rewrites it in the current shape and sets `meta.format`. History, merge
  and restore all go through the same reader, so they handle older formats with no extra code.
  Cost: read branches for old shapes pile up, one per format bump, each kept forever.
- **B. One frozen reader per format, then `DeckV8 → … → Deck` conversions.** The old code stays
  isolated, but every model type is copied at each bump. That is a lot of duplicated code for
  little gain.
- **Rejected: rewrite the history at upgrade.** The ops change, so copies stop merging, and it is
  fragile.

## Design

### Sources zip

`sources_zip.rs` accepts `OLDEST_SOURCES_VERSION (14) ..= SOURCES_VERSION`. A version below 14
is still `NotSources`; above `SOURCES_VERSION` is `UnsupportedVersion`, whose Fluent message
says to update the app. Packs, themes, assets and fonts entries have not changed shape since
14; the builder checks each bump from 14 to 18 and adds a conversion for any that did.

### Replica read (core, registry-free)

The read stays registry-free and does not lift; it only stops refusing and stops dropping.

- `check_format` accepts `OLDEST_REPLICA_FORMAT (8) ..= REPLICA_FORMAT`; newer is refused as
  above. `read.rs::check_version` accepts `deck.version` 9 (app v12) to `DECK_VERSION`, and the
  deck read back always carries `DECK_VERSION`.
- The read is **shape-driven, not number-driven**: `meta.format` is one LWW key, so after an
  upgrade it no longer tells what an op merged later looks like. Each older shape is recognized
  where it is read: a `host(chart|table)` option's inline `dataset` (formats 8 and 9) is kept on
  the read deck instead of dropped (the format-9 `issue-data-inline-dropped` rule goes); inline
  flat lists (formats 8 to 11) are already read as `List` containers. Missing `tags` (8 to 10)
  and `deck.data` (8) read as empty, as they do now.
- So a read deck may hold inline data. `Apply` still refuses it (`op-data-inline`,
  `op-data-list-inline`): only the session lift below turns it into deck data.

### Upgrade on open (session)

The session already lifts inline charts, tables and flat lists at open
(`charts.rs::lift_inline_sources`, from `deck_file.rs`) with the deck's registry and the
localized `ChartLabels`, through `apply_silent` (no undo step). That lift becomes the upgrade:

- the same silent apply also sets `meta.format = REPLICA_FORMAT`, with the commit message
  `oku-migrate`; History, authors, `changed_outside_tags_since` and tags skip it as they skip
  `oku-compact*`. The next History step after it shows the lifted data. Every later lift (once
  the deck's own registry is installed, or after a merge) commits the same way, on a current
  replica too, raising the format only when it is older.
- It runs after import and compaction, before the undo manager starts, so it is below the undo
  floor.
- `lift_inline_sources` reports that it changed the deck; the session marks the deck dirty and
  the tab shows "deck upgraded" with an existing notice pattern. The file on disk changes only at
  the next save.
- A list whose pack is not installed cannot be lifted: it stays read-only with
  `issue-list-inline-kept`, as today, and nothing is lost.

### History of a pre-upgrade version

History reads a cut through the replica read, so a pre-upgrade cut gives a deck with inline
data. Before showing or restoring it, the session runs the same lift on that deck (ids from
`IdGen`, which is fine: preview data are thrown away, and a restore creates its data as any
edit does). Restore then applies a current-format deck.

### Merge

A merged copy in an older format goes through the same read; the session lifts after the merge
as it does after open. An inline `dataset` merged next to an element that already has a `data`
ref (an old peer edited after this copy upgraded) keeps the ref, does not overwrite the data,
and is reported with an issue naming the element (my call: never overwrite edits silently).

**Two copies upgraded on their own (user decision: duplicates accepted).** Each copy lifts with
its own `IdGen` ids, so merging them gives two data per lifted view: the element's `data` ref is
LWW and names one, the other has no user and is reported (`issue-data-unused`, or the existing
unused-data issue if there is one) so the user can remove it. No id is made deterministic.

### Tests

- `fixtures/compat/`: one deck per supported format, made by v12.3.0 (all v12.x write 8/14) and v13.0.1, each with charts and tables holding data, flat lists, tags (v13 only), several authors, and
  a history of several edits. Never regenerated: a new format adds a fixture.
- For each fixture: it opens; the upgraded deck equals the expected current deck; History lists
  every version; each version reads with no text or data lost (see the Markdown invariant);
  restoring the oldest version and saving gives a current-format file that opens again; merging
  the fixture into its own upgraded copy adds no data; two copies upgraded on their own merge
  with every text and cell kept and the extra data reported.
- A newer format is refused with the localized key; sources 13 and replica 7 are refused.

### Rules to change

- Core `AGENTS.md`: replace "Add no backward compatibility" with "Open every deck written by
  app v12 or later and upgrade it; a format bump adds its read branch and a frozen fixture".
- `replica/AGENTS.md`: the format-9 drop and "refuse older formats" rules become the lift rule.
- The data-entities spec, section "Old decks and inline data": point to this spec.
- An ADR records the compatibility promise and its floor (app v12).

## Left to the builder

- Sources 14 to 18: check each zip-level change (`bases/`, `data/` result caches, manifest
  fields) and confirm their absence is tolerated; add a conversion for any that is not.
- How `lift_inline_sources` reports "changed" and where the tab notice is shown.
