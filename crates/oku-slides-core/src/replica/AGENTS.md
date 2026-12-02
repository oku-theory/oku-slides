# crates/oku-slides-core/src/replica — agent rules

Read `ARCHITECTURE.md` first for what this code is. This file is how to work on it.

## Invariants

- Treat DeckReplica as the source of truth; Deck is only a view equal to rereading the replica. (ADR-0002)
- Write empty or blank prose as an empty LoroText, never by removing the key; read it back as absent. (ADR-0002)
- Create prose, rich, list, tree, widgets, layouts and themes containers with their parent, even empty, and never delete the pin maps. (ADR-0002, plan:2026-09-27-sources-loro-fondation, t-1011, plan:2026-10-19-packs-lot3-essentiel, plan:2026-10-22-packs-lot4-themes)
- Keep DeckReplica deck() infallible: drop what cannot be read and report an Issue instead of an error. (ADR-0002)
- Keep the Loro change merge interval disabled so that each commit is exactly one labelled change. (ADR-0002, spec:2026-09-27-sources-loro-design)
- Build each history step as a causal prefix of the version vector, not one change's causal history. (ADR-0002, plan:2026-09-27-sources-loro-historique)
- When reordering tree children or data rows, keep a longest increasing subsequence in place and move only the rest; list items and columns keep the greedy reorder issue_0652 pins. (ADR-0005, plan:2026-10-09-elements-en-arbre, plan:2026-11-28-data-entities-phase1b)
- Bound slot depth by MAX_SLOT_DEPTH on read and write, return SlotsTooDeep before any deck write, and refuse saving a tree past MAX_TREE_DEPTH with TooDeep. (ADR-0005, ADR-0006, plan:2026-10-10-deck-en-arbre, t-866)
- Never drop an element because of its slot; repair it, falling back to orphans, and emit issue-slot-repaired. (ADR-0005, t-694)
- Keep apply of an unchanged deck write-free; only read repairs may write, once, on the first apply. (ADR-0005, plan:2026-10-10-deck-en-arbre)
- Remove nodes with this peer's deletion mark in their meta, never tree.delete; reconciling never clears a mark. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- Create a fresh node when a deleted id is added again; never match or revive a marked node. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- Remove a data by marking its map with this peer's deletion mark, so undo keeps a peer's edits; delete the key only when its id is added again. Unlike tree marks, `compact` never purges data marks: a removed table stays in the doc and `data_lost` traces edits to it through their creation ops on each merge. (plan:2026-11-21-data-entities-phase1, t-1690)
- Never read, index or write below a marked node; a marked node hides its whole subtree. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- Create the slot map only with ensure_mergeable_map, never get_or_create_container; key its entries by the parent TreeID string and ignore keys that are not canonical TreeIDs. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- On import and merge, refuse as corrupted only tree states no code path produces, undo and redo included. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- Identify slides and elements by the id in their meta, never by their TreeID. (ADR-0006, plan:2026-10-09-elements-en-arbre)
- Pair elements across slides only via move_element, or an id unique in two kept slides with the same kind. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- Never index with lengths read from the replica; use get and fail with TreeOrder, never a silent fallback. (plan:2026-10-10-deck-en-arbre)
- Keep reading, writing and input checks of an untrusted replica iterative, never unboundedly recursive. (plan:2026-10-10-deck-en-arbre)
- Keep reading the replica independent of the widget registry; only writing may consult it. (plan:2026-09-28-widgets-typst-2)
- Separate rich prose paragraphs in the replica text with U+2029. (plan:2026-09-27-sources-loro-fondation)
- Use a fresh random PeerID on every load and never persist it; two writers sharing a peer corrupt the doc. (spec:2026-09-27-sources-loro-design)
- Import untrusted bytes and do the first full read inside guarded; after a panic, forget the doc, never drop it. (spec:2026-09-27-sources-loro-design)
- Merge two replicas only when their deck_uid is equal; otherwise fail with Unrelated. (spec:2026-09-27-sources-loro-design)
- Never record a history version for a change whose message starts with PART (oku-part:); commit an open-time lift with LIFT through apply_lifted and nothing else, which data_lost, authors, history and PREVIOUS skip like a compaction. (t-290, plan:2026-11-30-data-entities-lifts, t-1852)
- Write choice, asset and other non-prose params as Loro atoms, never merged per character. (spec:2026-09-27-widgets-typst-design)
- Give each compaction epoch its own data layer and report edits to a replaced layer as lost, never drop them silently. (plan:2026-11-21-data-entities-phase1, t-1690)
- Keep the knowledge bundle in the root container `knowledge`, never under `deck`, and read its text verbatim; sync that root only when the bundle changed, the caller saying which, never a default; drop entries only past READ_FACTOR times a limit, measuring text with len_utf8 before copying it, and below that keep every readable file. (plan:2026-11-24-deck-knowledge-okf-lot1-core, plan:2026-11-25-deck-knowledge-okf-lot2-mcp-index, plan:2026-11-25-deck-knowledge-okf-lot3-approval, t-1730, t-1731)

## Pitfalls

- Do not rely on catch_unwind or byte caps against deeply nested Loro values; a stack overflow aborts. (ADR-0002, t-809)
- Silently skip, with their subtree, roots without the slide flag and nodes with empty meta; undo creates them. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- Expect undoing an element or slide add to be a real Loro delete that loses subtrees a peer moved under it. (ADR-0006, t-776)
- Mark only visible nodes; Loro skips an equal insert, which would leave undo nothing to revert. (plan:2026-10-10-deck-en-arbre)
- On import, check deck_uid, then the replica format, then check_trees, so unsupported replicas (below format 8 or above the current one) are refused as such. (plan:2026-10-10-deck-en-arbre, ADR-0016)
- Group undo steps in our own stack or by merge key; never use Loro group_start. (spec:2026-09-27-sources-loro-design)
- Never call get_deep_value or is_node_deleted on a received Loro document; both recurse, so use entry::deleted_nodes or Ancestry. (spec:2026-10-10-arbre-deck-robustesse-design, t-865)

## Testing

- Do not count issue-slot-repaired as a read loss in assertions or unreadable-issue filters. (plan:2026-10-09-elements-en-arbre)

## Settled decisions

- Apply edits by diffing the Deck into the replica; never translate Op variants into Loro mutations. (ADR-0002)
- Restore a version as one undoable apply, tried first on a fork; never use Loro revert_to. (ADR-0002, spec:2026-09-27-sources-loro-design)
- Store data only as deck data entities; the read keeps an inline `dataset` of an older shape for the session lift, never writes one. (ADR-0015, ADR-0016)
- Write each new data generation as a new table container under data/<id>; report edits to a losing table as issue-data-edits-lost, never merge them. On merge, every data entry map replaced (its key or its `deck.data` map lost) is kept whole in one silent `oku-migrate` commit or reported lost, never skipped: under its id when the winner lacks the key (unless marked removed), else, when changes the winning entry's creator never saw touched it and it differs from the winner (or the winner is removed), as a duplicate under an id drawn from its container, never overwriting one; report one not readable whole as lost. (spec:2026-11-21-data-entities-design, t-1880)
- Keep the whole deck in one LoroTree whose roots, and only they, are slides; elements are descendants. (ADR-0006, plan:2026-10-10-deck-en-arbre)
- Store one deletion mark key per peer, never a shared boolean, so one undo cannot cancel a peer's removal. (plan:2026-10-10-deck-en-arbre)
- Never add commits between the movs of an application, for lists or the deck tree. (ADR-0006, t-893)
- Use silent commits (oku-silent origin) for non-undoable changes such as load-time canonicalization. (plan:2026-09-27-sources-loro-fondation)
