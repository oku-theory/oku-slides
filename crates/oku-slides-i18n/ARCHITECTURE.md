# oku-slides-i18n

Oku Slides languages: every user-facing message as Fluent, compiled into the binary.
English is the reference; 20 locales ship. No oku-slides dependency: every crate uses it.

## Modules

- `lib.rs`: the `locales!` macro list (code and English name per locale) builds `LOCALES`
  and `ENGLISH_NAMES`; `locale!` embeds one locale's `.ftl` files with `include_str!`.
  - `Localizer`: one locale's `FluentBundle`, with an English `Localizer` as fallback for
    a missing message; `tr`, `tr_with`, `try_tr`, `has`.
  - `Localize`: trait for errors and reports shown to the user; `Display` stays English.
  - `resolve`, `shipped`, `available`, `english_name`, `english`, `REFERENCE`.
  - `ui_messages`: the raw `ui.ftl` sources (English, then the chosen locale) handed to
    the React UI's own Fluent engine.
- `live.rs`: `LiveLocalizer`, the interface language shared by its clones and switched
  hot (`set`); texts shown after a switch read `current` at each use.
- `message.rs`: `Message` (Fluent id plus `Arg` values: text, number or a nested message), built
  without a locale inside an error and spoken later in the user's language or in English.
- `keys.rs`: `platform_keys` and `pc_keys` rewrite macOS shortcuts (`⌘⇧S`) as `Ctrl+Shift+S` off macOS.
- `fold.rs`: `fold`, the one case and accent fold (shortcuts, help search, namespaces); `shortcut.rs`:
  `THEME_SHORTCUT`, `theme_shortcuts` (its words in every locale, for the UI); `forms.rs`: `own_forms` (a locale's
  own comma-separated forms, never borrowed from English: lint number words); `voice.rs`: `voice_forms` (them, folded).
- `hidden.rs`: `is_hidden_control`, `is_line_control`, `clean_arg`; `tr_with` cleans string arguments, as UI `t()` does; only `t()` also isolates them (t-1380).

## Locale choice

`Localizer::new(requested)` → `resolve`: the requested locale if shipped, else the system
locale (`sys-locale`), else `en`. `shipped` maps regional tags (`fr-CA` → `fr`) and
Chinese regions to `zh-Hans` or `zh-Hant`. Bidi isolation marks are off so paths and
numbers print as is in a terminal and agent text carries no marks; interpolated strings lose their bidi controls and line breaks instead.

## On-disk layout

`src/locales/<locale>/` holds one file per domain: `core.ftl`, `document.ftl`, `session.ftl`, `stt.ftl`, `cli.ftl`, `chart.ftl`, `data.ftl`, `agent.ftl`, `voice.ftl`, `mcp.ftl`, then `ui.ftl` last (the React UI).
Keys are prefixed by domain (`cli-…`, `chart-…`, `data-…`, `import-…`, `mcp-…`).

## Outside Fluent

The agent's instructions (`oku-slides-agent/src/instructions/*.md`) are prompts, English
only, never translated; each turn passes the interface language.

## Extension points

- A locale: one line in `locales!` and a `src/locales/<locale>/` folder with every file.
- A domain: a new `.ftl` file in every locale and one `include_str!` line in `locale!`.

## Dependencies

No oku-slides crate. External: `fluent-bundle`, `unic-langid`, `sys-locale`, `unicode-normalization`.
