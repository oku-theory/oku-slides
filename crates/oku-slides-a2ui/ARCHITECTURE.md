# oku-slides-a2ui

The A2UI v0.9 protocol messages the session sends to the UI, and the catalog
`urn:oku-slides:a2ui:catalog:v10` (`CATALOG_ID`). The crate only describes data: no state, no
rendering, no disk access.

## Key types

- `ServerMessage` (`message.rs`): `createSurface`, `updateComponents`, `updateDataModel`,
  `deleteSurface`, serialized as v0.9; `CATALOG_ID` lives here.
- `Component { id, kind }` and `ComponentKind` (`component.rs`): the catalog (layout, text, card,
  buttons, the host's below…); constructors `card`, `column`, `row`, `text`, `button`;
  `button_builder` (`button.rs`, `ButtonBuilder`: `primary`, `danger`, `icon`, `build`).
- Prop types (`props.rs`): `Tone`, `TextVariant`, `ButtonIcon`, `ChoiceOption` (its docs stay free of
  rustdoc links: MCP input schemas embed it outside the playbook's cleaning), `TimelineStep`,
  `ToolCallDetail`, `PromptImage`, `PromptDocument`, `DiffSegment`, `SlideRef`.
- `ListColumn`, `SubList`, `ListData`, `CellRef` (`list.rs`): a `ListTable`'s columns, its nested
  list (`SubListFault`), a bound list's data header: `bind_action`, refused cells (capped, counted).
- `Dynamic<T>`, `Action`, `Event` (`action.rs`): a literal value or a `{path}` binding to the data
  model, and the event a component sends.
- `SlideRef { id, hash }`: a `Receipt`'s slide, named by its page hash, never by its rendering (the
  UI resolves the thumbnail; "state at receipt or current" is described in `oku-slides-session`).
- Helpers on `ComponentKind`: `children` (child ids), `actions` (actions it carries), `is_field` (a
  data-bound input, refused by `render`), `without_action` (the component without its action, or
  nothing), `agent_allowed` (allowed in `render`; `Prompt`, `Timeline`, `Receipt`, `SlideThumb`,
  `Notice`, `ThemeChoice`, `ChartData`, `TableData`, `DataList`, `DataSheet`, `TagList` are reserved to the host).
- `data.rs`: `SeriesSwatch`, `RowColor` (a `ChartData` series, a waterfall row: `color`, `auto`); `ChartData`/`TableData` carry a view's data, `DataList`
  (`DataRow`, `DataUser`, `DataState`) the deck's, `TagList` (`TagRow`) its tags, `DataSheet` a page of one data's rows (a query's
  `QueryView`: SQL, state, error, inputs, also a view's `query` over one); the UI writes one edit at `edit`, then sends `action`.

`ComponentKind` and its types derive `schemars::JsonSchema` (`oneOf`, one branch per component,
named in `properties.component`); their docs are what agents read. `playbook/`: `examples()`, every
component in its variants (`agent` = `render` accepts it); `agent_reference()` and
`render_components()`, that schema cut to what the agent examples use.

## Extension point

A new component is added here (a `ComponentKind` variant, with its helpers, its `kind_info` arm and
its playbook examples) **and** in `ui/src/a2ui/catalog.tsx`. The session contract test (`forms_tests.rs`,
`every_form_matches_the_ui_fixture`) compares the emitted forms with the UI fixture: it fails when
the two sides diverge.

## Dependencies

`serde`, `serde_json`, `schemars`, `snafu`; no internal dependency.

## Users

`oku-slides-session` (forms, turns, receipts, `render`, host panels; `examples()` in tests) and
`oku-slides-mcp` (surface validation; the reference for `render`'s description, `a2ui_examples`).
