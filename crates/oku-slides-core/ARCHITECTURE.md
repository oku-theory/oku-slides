# oku-slides-core

Deck model, ops, Loro replica (CRDT), validation, sources zip. Free of Typst and Tauri; the other crates build on it.

## Data flow

`apply_all` applies `Op`s atomically to a `Deck`, checked against the deck's `WidgetRegistry`, and leaves it canonical (`canonicalize`); `SourceBundle::apply` commits it into the `DeckReplica`.
The replica is authoritative; `SourceBundle.deck` is only a view of it, used for rendering, `validate` and `locate`. Merging another copy goes through `SourceBundle::merge`. Every apply site runs `prepare_ops` (`prepare.rs`) first: `check_external` refuses an outside batch over `MAX_BATCH_CELLS`, naming a base or overlay, or holding `PutViewData`; missing ids are drawn (`IdGen`); `prepare_view.rs` lifts a view's inline data into a sealed `PutViewData` put before its op.

## Modules

- `model.rs`: `Deck` (slides, generic elements `{id, kind, params}`, `theme` (a `Namespace`) and `themes` (its `extends`
  closure: a `ThemePin` per namespace), `vars`, `widgets` and `layouts`: a `PackPin` per `Namespace`, unique across both; `data`: deck-level `Data` by `DataId`, `truncated`: read-only ones; `tags`: `Tag` by `TagId`, at most `MAX_TAGS`),
  `Style`, JSON schema via `schemars`. `params.rs`: `Params`, `ParamValue`, `ListItem`. `heading_level.rs`: `HeadingLevel`. `shape_path.rs`: `ShapePath`. `tag.rs`: `Tag` (name, UTC date, `TagFrontier`: an encoded replica frontier, hex in JSON, pinned bases), `check_tag_name`, `Deck::tag_named`, `Deck::manual_bases` / `Deck::pinned_bases`, `Deck::previous_tag` (the caller orders frontiers).
- `namespace.rs`: `Namespace` (`deck` reserved), `qualify` / `split_kind` (every kind is `ns/name`). `kinds.rs`: `kinds::base`,
  `kinds::essentiel`, `is_builtin_kind`. `pack_kind.rs`: `PackKind` (`widgets`: elements, `layouts`: slides).
- `widget.rs`: `WidgetRegistry`, `WidgetSchema` and its param types, declared in Typst; ops and `validate` ask it. Probe
  `{"packs": [{namespace, kind, widgets}]}`, names qualified before the checks; a widget whose category is not its pack kind's is refused; every schema text and list is capped; label, description (and a parameter's label, help): `LocalizedText` (`localized_text.rs`).
- `ops/`: `Op`, `apply_all`, `ops_schema` (`mod.rs`; `set_theme` checks `check_closure`); `edit.rs` applies the multi-step variants (checks, then the write); `check.rs` types subtrees; `knowledge.rs` applies the knowledge ops (write and edit refused past a limit);
  `value.rs` converts `set_param` values; `list.rs` (`ListOp`, items by id); `list_path.rs` (`ListPath`: `param` or
  `param/item/column`, one level); `grid.rs` (`set_grid` on `Slide::resolved_grid`); `host.rs` (`host(chart|table)`,
  option ops); `moving.rs` (`move_element`); `packs.rs` (`add_pack`, `remove_pack` by kind, `pack_users`); `data.rs` (`add_data` with a table or a query, `edit_data`, `bind_data` and `bind_choices`, the data a view may switch to, `remove_data` refused while shown or read, `rename_data` rewriting its readers' SQL, `set_column_type`; a query data's rows are refused, `op-data-derived`); `query.rs` (`set_query`; a query's inputs must exist, its `AT` tags resolve, with no cycle); `tag.rs` (`tag_version`, alone in its batch, stamped by `prepare_ops` with the replica frontier before it; `remove_tag` refused while a query reads it, `TagStamp`); `view_data.rs` (`PutViewData`, host-only, `Seal`); `refs.rs` (data refs in options: absent data, rebind, the inline flag).
- `data_users.rs`: `Deck::data_users`, the `ViewRef`s showing a data in document order. `query_order.rs`: `Deck::data_readers` (parsing queries only, current and `AT` reads: a rename leaves an unparsed one on the old name), `Deck::query_order` (`QueryOrder`: compute order, `QueryFault`s a merge leaves; `AT` reads add no edge). `views.rs`: `plan_views`, each view's columns and rows within the render budgets (`Derived` over a query), and its issues.
- `knowledge/`: the deck's OKF bundle (`KnowledgeFile` by id); two parsers, `path.rs` (`KnowledgePath`)
  and `frontmatter.rs` (`check_text`, bounded YAML); `header.rs`: `knowledge_header`, the lenient display fields (tags, sources, generated, verified; lists capped), and `body`; `stamp.rs` (an agent write's provenance); `limits.rs` (with `READ_FACTOR`, the replica read ceiling); `issues.rs`: the `Issue::knowledge_*`; `normalize.rs` repairs a read bundle (its ceiling scan is `knowledge_over_limits`); `assets.rs` (`cited_images(path, text)`: CommonMark images into `/references/assets/`, each id with its bundle path); `extract.rs`: the extraction contract (`DocumentType`, `ExtractLimits`, `Cut`, `ExtractRefusal` with its Fluent key); `sanitize.rs`: the characters imported text never keeps (`clean_text`, `is_clean_text`, the host's check of a worker's Markdown) and `escape_inline`. `export.rs`: `okf_bundle` (`OkfBundle`: texts verbatim, `ROOT_INDEX` when no `/index.md`, cited rasters under an extension of their sniffed type; `LeftOut` the others; a file under another refused); `links.rs`: `broken_links`, targets classified like the UI's `knowledgeLinks.ts`.
- `replica/`: `DeckReplica`, the deck in a `LoroDoc` (merge, history, undo): [`src/replica/ARCHITECTURE.md`](src/replica/ARCHITECTURE.md).
- `pack.rs`: content-addressed `PackVersion` (sha-256 of `layouts\0` for a layout pack, the canonical manifest and widget files),
  `PackPin` (id, version, `requires`), `PackFiles` (with its `PackKind`), `WidgetFile`, `PackManifest` (`examples`, `styles`, read in
  `pack_examples.rs`, an inline-data value dropped; `data`: the examples' data, 16 at most while parsing (manifest bytes capped first), `pack_data.rs`: `check_pack_data`, count, no base, cells; `tokens`: `ComponentToken`s checked on read; `profiles`: `LayoutProfile`; `order`: item order, `pack_order.rs`: `item_order`, `normalized_order`, `check_order`; `guides`: `Guides` (`pack_guides.rs`: the agent's `edit` and `use` guides, `GuideKind`, unwritten when empty)). A theme version
  (`ThemeManifest`: `namespace`, ordered `extends`) is a prefix-free `PackFiles` without widgets, manifest `theme.json`
  (`PackFiles::theme`, `verified_theme`). `PackScope`, packs only (`library` default, unwritten; `deck`: an import's).
- `theme_chain.rs`: `ThemePin`, `linearize` (post-order, each theme once, the deck's last), `check_closure`.
  `token_spec.rs`: `Control` (an editor control), `ComponentToken` (a pack manifest `tokens` entry). `capabilities.rs`: `Capabilities::of`, what a version holds (items, requires, tokens, fonts, profiles, code bytes).
- `sources.rs`: `SourceBundle` (`SOURCES_VERSION`); its zip in `sources_zip.rs`: Loro snapshot, assets, fonts, `<kind>/<hex>/
  {<kind>.json, <kind>/<name>.typ}` per `PackKind` (`sources_packs.rs`), `themes/<hex>/theme.json` (`sources_themes.rs`, pins
  checked against manifests and closure), `usage.jsonl` (read last, own cap, never fails), `bases/<hex>.parquet` (`sources_bases.rs`, `BaseFiles`: the current bases, then those tags pin while within the deck's base budget, a missing or unfitting one logged and left out, named by `to_zip_pinned`; `kept_bases`), `data/<key hex>.json` query results (`sources_results.rs`: `CachedResult` naming its base in `bases/`, within the deck's base budget; a bad entry dropped, logged), all add-only, verified on read
  (a forged version reported once, as a namespace under both kinds), unioned on merge; reads bounded by `SourceLimits`.
- `tokens.rs`: `merge`, effective tokens, `theme_layer` (pack component defaults, then the chain). `validate.rs`: `Issue`s, cited assets (`asset_refs`, `element_asset_refs`, `knowledge_asset_refs`); `validate_data.rs`: data issues (capped at 200); `data_bounds.rs`: `check_deck_bounds`, `DeckLoad`;
  `canonical.rs`: `canonicalize`. `fields.rs`, `locate.rs`, `color.rs`: text fields, element lookup, colors (`color_names`: those a deck uses). `media.rs`: `sniff`, `dimensions`, `raster_extensions` (png, jpg|jpeg, gif, webp), `sniff_document` (a document's kind or its `SniffRefusal`).
  `num.rs`: named float/int casts (import, session, `count_u64`). `link.rs`: `encode_link_url`, the one Markdown link encoder. `error/` (Snafu, Fluent): `OpError`, `ReplicaError`…; `reason.rs`: refusal reasons. `usage.rs`: `UsageLedger`; `usage_report.rs`: `aggregate`, `Range`.

## Extension points

- A model field: `model.rs`, classified in `replica/schema.rs`, covered by the replica read tests.
- An operation: an `Op` variant (`ops/mod.rs`) + `ops_schema`, plus its function in `ops/edit.rs` if not trivial; applied to `Deck`, never the replica. A host type: `HostType` + `ParamType::host` + `ops/host.rs`.

## Dependencies

`oku-slides-i18n`, `oku-slides-chart`, `oku-slides-data` (`Data`, `Table`, ids, limits), `loro`, `zip`, `sha2` / `hex`, `uuid`, `schemars`, `time` (usage dates), `saphyr-parser` (knowledge frontmatter), `pulldown-cmark` (knowledge image links).
