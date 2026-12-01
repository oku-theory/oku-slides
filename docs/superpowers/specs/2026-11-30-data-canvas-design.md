# Data canvas: the deck's data lineage in its own tab — design

Date: 2026-11-30 · Task: t-1899 · Builds on: [data entities](2026-11-21-data-entities-design.md)
(ADR-0015), [deck knowledge](2026-11-24-deck-knowledge-okf-design.md) (the knowledge tab, the
precedent for a tab with no session of its own)

## Intent

A deck's data are entities (manual tables and SQL queries over them, tags to compare periods),
but today they are seen one at a time: the side panel's Data tab lists them, the data pane under
the stage shows one grid. Nothing shows **where a data comes from and how it is transformed**:
which data a query reads, at which tag, and which slides end up showing the result.

The data canvas is a tab, linked to its deck tab, that draws every data of the deck as a graph:
each data a node holding its grid, each query read an edge, automatically laid out from inputs to
results, ending on the slides that show them. From it the user (or the agent) derives new data by
SQL, sees and edits the SQL, and edits manual data in place. The user keeps it **side by side**
with the deck, in a second window, and goes back to the slide to place a result.

## Goals

1. One canvas tab per deck tab, showing all its data, in a tab right after the deck's, which the tab bar can move beside it (t-1933).
2. Lineage: an edge from each input to the query reading it; reads at a tag are distinguished.
3. Each data node shows the existing `DataSheet` grid: manual data editable, query data
   read-only with its SQL (highlighted, editable) and its error.
4. Derive: select data, create a query data reading them, by writing SQL or asking the agent.
5. On a slide, inserting a table or a chart asks which data it shows: an existing one or a new one.

## Non-goals

- Placing nodes by hand, or storing any layout: the layout is computed every time.
- Placing a data on a slide from the canvas (the user goes back to the slide).
- A split view inside one window; a graphical query builder; column-level lineage.
- A second agent conversation: the canvas uses its deck's.

## Anti-goals (a failure even if it works)

- The canvas and the deck disagreeing: an edit on either side, by the user, the agent or a peer,
  shows on the other at once.
- A canvas that writes to the deck file or holds its own copy of the deck: it is only a view of
  its deck tab's session.
- A graph that freezes or loads every grid of a large deck at once.
- A layout that jumps around after an unrelated edit (a cell edit must not move nodes).

## Approaches

**Where the canvas lives** (user's pick: a separate tab):

| | Trade-off |
|---|---|
| A mode of the deck tab (Slides ⇄ Data), like history | Free sync, but never side by side with the slides. |
| **A tab linked to its deck tab, no session of its own (picked)** | Side by side in two windows. Same shape as the knowledge tab: one per deck tab, closes with it, restored after it; its calls go to the owner's session. |

**Side by side** (user's pick: two windows): the tab bar's "Move to a new window" already exists;
the canvas first opened straight into a new window; since t-1933 it opens as a tab right after
its deck's, wearing the deck's theme, and the user moves it. A split view in one window was set aside.

**Layout** (user's pick: automatic): a layered layout, inputs left, results right. Manual
placement stored in the deck was rejected (positions in Loro and history for no meaning gain);
UI-only placement was rejected (lost on another machine).

**Drawing the canvas** (user's pick: React Flow):

| | Trade-off |
|---|---|
| Own React canvas (CSS transform, SVG edges, own layered layout) | No dependency, exact Papier styling; we write pan, zoom and layout. |
| **React Flow (`@xyflow/react`) + `@dagrejs/dagre` (picked)** | Pan, zoom, edges, minimap and fit-view ready; two dependencies, styling to override, dragging and connecting turned off. |
| A host-built A2UI `data-canvas` component | Catalog change (Rust + TS + version) for a layout that belongs to the UI. |

## The canvas tab (workspace, `src-tauri`, `ui`)

- New `TabDocument::DataCanvas { deck_tab }`, `DocumentKind::DataCanvas`, `Slot::View` (no
  session), modeled on `TabDocument::Knowledge` and `workspace_knowledge.rs`: at most one per deck
  tab, titled as its owner, never dirty, closes with its owner in any window
  (`remove_*_of`), restored only after its owner when that is a restored deck tab, dropped
  otherwise. The two kinds share their link code rather than duplicating it (see "Left to the
  builder").
- Opening: "Open data canvas" in the deck tab's menu, a button in the side panel's Data tab, and
  a shortcut. A new canvas opens **right after its deck tab**, in its window, active (t-1933); an
  open one is focused, in whatever window holds it. Only a deck tab in deck mode has one (not
  help, preview, pack or theme tabs).
- Every call of the canvas UI goes to its owner tab (the UI resolves it as `sessionTab` already
  does for the knowledge tab): data reads, data edits, undo and redo (⌘Z in the canvas undoes the
  owner's last step), and the hands-free context.
- Live: the canvas refetches its graph on the owner's change broadcast (any window), the same
  signal the Data tab uses today.
- Owner in history mode: the canvas shows a notice ("this deck is in history") in place of the
  graph and comes back when history closes. Owner read-only: the canvas shows read-only grids.

## The graph (session)

- One new host read, `data_graph`, on a deck tab: the nodes and edges the canvas draws, built
  from what `data_list` already computes plus each query's `Query::inputs` /
  `Query::versioned_inputs`.
  - Data node: id, name, label, kind, columns and rows count, query state (pending, ready,
    failed) and its error message (Fluent, as the pane shows it).
  - Slide node: one per slide that shows at least one data, with its title/number and the views
    on it (element id, kind table/chart/list, data id).
  - Edges: input → query (plain), input → query at a tag (with the tag name, or "previous"),
    data → slide (one edge per data per slide, carrying the view count).
- A data no query reads and no view shows is a node with no edge, laid out in its own column.
- A query whose input is missing (failed) keeps its node; the missing name has no node, and the
  error says it.

## Drawing (ui)

- React Flow, read-only interactions: pan, zoom, fit view, minimap, selection; no drag, no
  connecting. Layout by dagre, left to right; recomputed only when the graph's **shape** changes
  (nodes or edges added, removed or renamed), never on a cell edit or a state change.
- Data node: header (name, kind icon, size, state); body the existing `DataSheet` view fed by
  `dataSheet(data, offset)` from the owner (100 rows a page, as in the pane). Manual data edit in
  place through the existing sheet actions; query data show the SQL in the pane's existing query
  editor (a textarea), its result read-only, its error.
- Large decks: a node loads its sheet only while on screen; below a zoom threshold it collapses
  to its header and column names (no sheet fetched).
- Edges: solid for a read, dashed and labeled with the tag for a read at a tag; red from a failed
  query's inputs to it. Slide nodes are small, at the right end; clicking one focuses the deck
  window on that slide.
- Styling within the Papier design system (tokens, fonts); every string through Fluent.

## Deriving and the agent

- Selecting one or more data nodes and choosing "New derived data" adds a query data (existing
  `add_query` panel action) whose starting SQL reads the selection (`SELECT * FROM a` for one;
  the text for several is left to the builder), opens its SQL editor and lays it out right of its
  inputs.
- The agent: the canvas's selection (selected data ids) is reported as the owner's hands-free
  context, so "totals per region from these two" in the deck chat reaches the agent with the data
  named. The agent previews and writes through the existing MCP data tools; the new node appears
  by the live refetch. No new MCP tool.

## Picking a data on insert (session, ui)

- Inserting a `base/table` or a `base/chart` (and `show_as` is unchanged) in a deck that has
  data first asks "which data?": a list of the deck's data (name as text, kind, size, a failed
  query marked), "New data" first, read from `data_graph`; a deck without data inserts at once.
  "New data" keeps today's behavior (the pack example's data copied for the element); picking
  one inserts the element with its seed's view naming that data (`boundSeed`), one `apply` of one
  `add_element`: the example data copy only adds data the deck lacks, so nothing is copied.
- The agent's insert path is unchanged (it names a data or passes inline cells).

## Testing

- Session: `data_graph` cases (no data, manual only, chained queries, read at a tag and at
  previous, failed query with a missing input, data shown on several slides); the canvas tab's
  lifecycle as the knowledge tab's tests do (one per owner, closes with owner across windows,
  restored after owner, dropped without it, refused on non-deck tabs).
- UI: render tests for the node kinds, edge styles, the collapse threshold, the shape-only
  relayout; the insert picker.
- e2e: open the canvas from a deck, edit a manual cell in the canvas and see the slide change in
  the deck window; add a derived data and see its node and edge; insert a table bound to it.

## Calls made after the builder check (designer's, not the user's)

- **Insert picker scope**: only the user's insert gestures for a table or a chart (widget picker,
  tools tray). Paste keeps its rule (copies its data), the agent, layouts and pack examples are
  unchanged. Insert-bound-to-a-data is one `apply` of one `add_element` whose seed already names
  the data (one undo step, no new core op); a `bind_data` after it would add nothing but weight.
  A seed naming a data the deck lacks (and no pinned pack has) is refused by the core.
- **Agent context**: the canvas sends its selected data ids to the owner deck tab with
  `canvas_select {canvas, seq, data}` (TS `api.canvasSelect`), a session request of its own, not
  the page context, so the deck window's slide-selection report never overwrites it (and vice
  versa). The session keeps `canvas_selection` (canvas, seq, ids): a `seq` not above the last one
  of that canvas is ignored; more than `MAX_DATA` ids, an empty, over-long, malformed or repeated
  id refuses it whole (`session-canvas-selection-invalid`) and keeps the previous one; no ids
  clears it, as does the canvas closing alone (tab or window; never a slot lock under the
  workspace lock); a dormant rebuild drops it. Not dirty, not an edit, accepted in history,
  refused to the agent window. The turn's context, after the UI lines, reads
  `data canvas selection: "<name, 64 chars>" (id=<id>), …`, at most 10 then `… (+N)`, ids no
  longer in the deck dropped; names and the slide title go through `bounds::quoted` (one line,
  `<` as `\u003c`). The agent chat stays where it is (deck window or detached agent window); the
  canvas has no chat.
- **Slide node click**: activates the owner tab in its window, focuses that window and selects
  the slide, through a workspace request (new if none fits; the builder checks
  `workspace_request.rs` first).
- **Undo**: focus inside a cell editor or the SQL editor uses that editor's own undo; elsewhere
  ⌘Z/⇧⌘Z go to the owner's undo. A derive is one step: `add_query` with its SQL (refused whole
  as `set_query` would refuse it); the user's later SQL edits are steps of their own.
- **Several reads of one input by one query**: one edge per distinct (input, query, version):
  plain, at a named tag (labeled with it), at previous (labeled "previous"). A failed query's
  incoming edges are all red.
- **Relayout key**: node ids plus edge (input, query, version) and (data, slide) endpoints; names,
  labels, sizes and states are not in it. A query edit that changes its inputs relays out: that
  is a real lineage change, not a jump. The viewport is kept across a relayout.
- **Windows**: the canvas restores in the window the layout saved for it (as every tab), does not
  follow its owner, and may be moved into the owner's window like any tab. An owner held while
  the agent window is detached changes nothing for the canvas.
- **Size**: a deck holds at most `MAX_DATA` = 256 data, so `data_graph` and dagre run over at most
  256 data nodes plus one per slide; no extra cap. Sheets load only on screen.
- **Dependencies**: if `just audit` refuses `@xyflow/react` or `@dagrejs/dagre`, stop and come back
  to the user (the own-canvas approach is the fallback, but it is their call).

## Left to the builder

- Sharing link code between `Knowledge` and `DataCanvas` (a common "view of a deck tab" helper or
  enum variant), names of types and modules.
- The starting SQL of a derived data with several inputs.
- The zoom threshold, the node sizes, the shortcut, where the new window opens.
- React Flow and dagre versions (current stable, at least two weeks old), and the dependency
  audit.
