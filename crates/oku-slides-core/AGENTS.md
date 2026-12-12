# crates/oku-slides-core — agent rules

Read `ARCHITECTURE.md` first for what this code is. This file is how to work on it.

## Invariants

- Bump SOURCES_VERSION whenever REPLICA_FORMAT changes. (ADR-0005, plan:2026-10-10-deck-en-arbre)
- Never write back a data in Deck.truncated; a cut or base-backed data stays read-only until it reads whole. (spec:2026-11-21-data-entities-design)
- Enforce list size bounds, nested totals included, in the core on every write path, agent included; define bound constants only there. (plan:2026-10-04-suivis-listes, t-528, t-495)
- Validate links and highlights in rich list columns with the same rules as other rich params, reported on bound manual cells too; read a rich data cell only through `markdown_to_paragraphs`, write one only through `paragraphs_to_markdown`. (plan:2026-10-04-suivis-listes, t-527, plan:2026-11-28-data-entities-phase1b, t-1856)
- In SourceBundle::new, canonicalize before and after normalize_hosts so exact copies are dropped first. (plan:2026-10-09-finitions-ids, t-688)
- Never add a top-level Slide or Element field starting with the at sign; such meta keys are reserved. (plan:2026-10-10-deck-en-arbre)
- Name widget files [a-z][a-z0-9-]* up to 64 chars or _commun (else, like non-hex64 pack dirs, BadName); an empty one, widgets.typ included, is absent from the hash. (plan:2026-10-02-creation-widgets)
- Keep unknown widget kinds and params verbatim as Value, never erroring on read; let validate report them. (spec:2026-09-27-widgets-typst-design)
- Refuse ops that would nest elements deeper than MAX_SLOT_DEPTH, since recursive walkers rely on that bound. (plan:2026-09-28-widgets-typst-2)
- Allow a bind or figure: true only on a plain parameter, a figure only unbound, top-level or a flat list column; check a key figure's new or changed value or list cell (by owner, param, item, column) on every op through figure::is_figure in figure_check, never guessing a figure from a name; validate reports a stored non-number the same way (issue-key-figure-not-number, figure_check::non_figures, visited in place inside its element loop, capped per param at LIST_INVALID_MAX), no second rule. (plan:2026-09-28-widgets-typst-2, t-1972, t-2007, plan:2026-12-05-key-figure-number, t-2060)
- Refuse set_grid and set_cell while a non-empty flow slot holds the content; a grid places only free elements. (plan:2026-09-28-widgets-typst-2, t-292)
- Take grid track bounds (1 to 24) only from core GRID_TRACKS; never redefine them elsewhere. (plan:2026-10-03-widgets-agent-a2ui)
- Discard only a pack version whose content does not hash to its folder name, report it, and open the rest. (spec:2026-10-01-packs-portables-design)
- Keep bundle assets, fonts, packs and the usage ledger add-only: merge by union, never remove one; only a save with [usage] store_in_deck off drops the ledger, and only an apply failing before its replica write takes back the assets it embedded; a failed write keeps them, as the doc may cite them. (spec:2026-09-27-sources-loro-design, plan:2026-10-01-packs-portables, spec:2026-10-30-deck-usage-ledger-design, t-1882)
- Keep usage out of Deck and the replica; read usage.jsonl last under its own cap, never failing the deck, and never bump SOURCES_VERSION for it. (spec:2026-10-30-deck-usage-ledger-design)
- Store empty or whitespace-only optional prose as None; never keep Some of an empty string. (spec:2026-09-27-sources-loro-design)
- Read sources zips with bounded take reads, capped capacity and a total budget; check deck.loro size before reading. (spec:2026-09-27-sources-loro-design)
- Restrict list column types to plain, rich, number, flag, choice, asset and a list nested one level deep; a flat list param is a data view, a nested one stays inline. (plan:2026-10-04-parametre-liste, t-495, plan:2026-11-28-data-entities-phase1b)
- Never name a list column id or kind, and never put a slash in a param name, column name or item id. (plan:2026-10-04-parametre-liste)
- Address list items by stable id, never by index; an item field or nested list path is list/itemId/column, parsed by ListPath. (spec:2026-10-04-parametre-liste-design, t-495)
- Treat an absent list as empty; seed schema defaults only on new objects, never on paste or replace_element. (spec:2026-10-04-parametre-liste-design)
- Normalize host ids and columns on every host write, and in SourceBundle::restore as in SourceBundle::new. (plan:2026-10-08-fusion-cellules, t-631)
- Keep the materialized deck canonical and equal to the replica re-read; canonicalize before writing to the replica. (spec:2026-09-27-sources-loro-design)
- Route all list edits, deck or widget trial values, through ListOp::apply. (spec:2026-10-04-parametre-liste-design)
- Revalidate host params with check_host_params whenever an op changes a widget kind, as Op::SetKind does. (t-591)
- Never serialize PackScope::Library, so library pack manifests keep their existing hashes. (ADR-0009, t-692)
- Resolve a theme's tokens only through theme_chain::linearize and tokens::theme_layer; never merge a theme chain by hand. (plan:2026-10-22-packs-lot4-themes)
- Change kinds::base or kinds::essentiel, ui/src/builtinKinds.ts and the built-in kind lists in the MCP widgets tool text together; a UI test compares BASE and ESSENTIEL with the registry fixture. (plan:2026-10-18-packs-lot2-base, plan:2026-10-19-packs-lot3-essentiel)

## Pitfalls

- Expect any change to widgets.json, including name or description, to produce a new content-addressed PackVersion. (plan:2026-10-01-packs-portables)
- Generate random element ids; concurrent adds with the same id produce duplicates that validate flags. (spec:2026-09-27-sources-loro-design)

## Testing

- Ensure proptest strategies provably generate non-empty lists, using a fixed seed or a count check. (plan:2026-10-04-suivis-listes, t-529)
- Commit the convergence proptest at with_cases(48); never restrict a strategy, pin minimal failures as tests. (plan:2026-10-10-deck-en-arbre)
- Test untrusted snapshots (truncated, random, huge): they must yield Corrupted or TooLarge, never panic. (spec:2026-09-27-sources-loro-design)
- Run deep-tree regression tests on a 256 KiB thread stack to catch Loro recursion overflows. (spec:2026-10-10-arbre-deck-robustesse-design)

## Settled decisions

- Never flatten or prune Loro history or assets when saving, so every past version still renders and merges. (ADR-0002)
- Open every deck written by app v12 or later and upgrade it; a format bump adds its read branch and a frozen fixture in fixtures/compat. (ADR-0016, spec:2026-11-29-deck-format-compat-design)
- Let an inconsistent deck open and report issues via validate, but make ops refuse badly typed values. (spec:2026-09-27-widgets-typst-design)
- Change a slide's kind with SetKind and its params with SetParam; slides have no name or description. (plan:2026-09-28-widgets-typst-2, plan:2026-10-19-packs-lot3-essentiel)
- Use the registry-resolved grid (Slide::resolved_grid) for set_cell, validation and preview. (plan:2026-10-03-widgets-agent-a2ui)
- Keep set_grid as a deck op visible to the agent, with placed elements rescaled in Rust. (plan:2026-10-03-widgets-agent-a2ui)
- Validate widget schemas in Rust check_widget; Typst asserts only the argument types serde reads, so one bad file fails alone. (spec:2026-10-04-parametre-liste-design, t-938)
- Keep deck.widgets and deck.layouts maps of whole PackPins by namespace, unique across both; never patch a pin field by field. (plan:2026-10-18-packs-lot1-widget-packs, plan:2026-10-19-packs-lot3-essentiel)
- Keep deck.themes exactly the extends closure of deck.theme via set_theme and check_closure; after a merge, issue-theme-closure reports a broken one and the session repairs it. (plan:2026-10-22-packs-lot4-themes)
- Read pack manifests through PackManifest::from_files, which refuses invalid tokens entries; never deserialize one directly. (plan:2026-10-22-packs-lot4-themes)
- Build a qualified kind only with qualify or take a built-in kind from kinds::base or kinds::essentiel; read one only with split_kind. (plan:2026-10-18-packs-lot1-widget-packs, plan:2026-10-18-packs-lot2-base, plan:2026-10-19-packs-lot3-essentiel)
