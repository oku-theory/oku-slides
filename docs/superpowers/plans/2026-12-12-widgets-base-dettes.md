# Base widgets: small code and doc debts (t-2143)

Lot c of the t-2131 follow-ups to epic t-2043 (base widgets for judge fidelity). Source: the
t-2131 review minors listed on t-2143, scoped against main 4187bacdd. No spec: the rulings
below rest on the repo invariants in AGENTS.md.

Dropped: `core.typ` `stretched-grid` measuring rows twice. Typst memoizes `measure`, and hoisting
the heights would lose the early exit of `rows.all` (perf only, no observable gain).

## Global constraints

- Behaviour-preserving unless a task says otherwise; goldens
  (`golden::render_reference_decks_keeps_every_page_pixel_identical`) stay pixel-identical.
- Any edit under `typst/oku-slides/packs/base` (code or comment) changes the pack hash: all of
  them happen in Task 4 only, which adds exactly ONE line to `packs/base/versions.txt`.
- The edit guide (`packs/base/widgets.json` `guides.edit`) must stay under 5500 chars
  (`guides_builtin_tests.rs::builtin_guides_fit_the_default_limit`); it may only shrink here.
- Fluent: English is the reference; every locale keeps the same keys in the same order; plural
  selectors never hard-code 1 in a `[one]` branch (write the variable); locales without plural
  forms (ja, ko, zh-Hans, zh-Hant, th, vi) keep one form.
- Errors stay Fluent-localized; tests on localized text assert the key or variant plus at least
  one non-English locale.
- No dead code; no silent fallback; Rust unit tests in sibling `x_tests.rs` with speculoos.
- Comments and docs in English; French comments in an edited file are translated.
- Tasks 1-3 are independent; only Task 4 touches the pack hash.

## Rulings (plan review, 12 reviewers)

- Item 15 reversed: `set_column_type` stays guarded (number/bool to text creates text cells).
- Lint: no global dedup; duplicates, if any, are fixed in their rule.
- Out of scope, follow-up ticket: `Op::apply` returns before DataGuard restores when
  `refs::Guard::check` fails (`ops/mod.rs:760`).
- Schema: refuse (not support) a figure column beside a nested list: figure_check reads only
  flat lists, and supporting it would widen the guard for no shipped widget.

## Task 1 — Core figure guard and schema (oku-slides-core)

Files: `crates/oku-slides-core/src/ops/figure_check.rs`, `figure_check_tests.rs`,
`src/widget.rs`, `widget_tests.rs`, `src/error/schema.rs` and `crates/oku-slides-core/ARCHITECTURE.md`
(docs, only where they state the rules below).

- Keep `Op::SetColumnType` in DataGuard (scoping item 15 is reversed, see the ruling):
  `ColumnType::convert` maps any type to Text through `as_label` (`oku-slides-data`
  `column_type.rs:85`), so a number or bool column retyped to text creates text cells a figure
  column reads (`0`, `true`). Pin it: `set_column_type_number_to_text_under_a_figure_column_is_refused`
  (bind a figure column to text holding a figure, retype to number, edit the cell to `0`, retype
  to text: refused, data and slides unchanged). Reword the `take` doc to say why the arm exists.
- Save only what an op can change: `bind_data` and `put_view_data` change only their target
  slide (`saved_slides` = that slide if it exists), `edit_data` and `set_column_type` no slide
  (only `deck.data`/`deck.truncated`; verify against `ops` before relying on it). `saved_data`
  is unchanged: `put_view_data` and `edit_data` still save and restore the data. `saved_slides`
  is today also the gate: replace `if saved_slides.is_empty()` with
  `if !slides.iter().any(|id| deck.slide_index(id).is_some()) { return None; }`, i.e. exactly
  the old meaning (some listed slide exists). Tests:
  `put_view_data_refusal_restores_the_view_slide` (a refused put_view_data on a slide no figure
  list covers puts back that slide, `deck.data` and `deck.truncated`), `edit_data_refusal_still_restores_the_data` (existing
  `edit_data_word_on_a_figure_column_returns_not_a_figure_and_keeps_the_data` must still pass),
  `bind_data_on_a_missing_slide_takes_no_guard` (op outcome unchanged).
- Module doc: editing a query's input data can change a derived figure, which is not checked
  (derived cells are computed, not written by the agent). No test (doc of a known limit).
- Schema: `check_list` (`widget.rs` ~543) refuses a figure column only on a list column or
  inside a nested list; a top-level list with a figure column next to a nested `list` column
  passes, while the docs and `widget-fault-figure-not-plain` say the figure belongs to a flat
  list. Before the column loop, when `!nested`, compute `has_list = item.iter().any(|c|
  matches!(c.ty, ParamType::List { .. }))`; in the loop refuse `c.figure && (nested || is_list ||
  has_list)` with `SchemaFault::FigureNotPlain` (existing fault precedence unchanged; the same
  Fluent key, 20 locales, already covers it). Translate the French comment of `check_list` if
  touched. Behaviour change for third-party packs only: grep `fixtures/` and the builtin packs
  for a list with both a figure column and a list column (expected none) and record the
  result in the report. Tests in `widget_tests.rs`, asserting the fault variant and widget:
  `figure_column_before_a_nested_list_column_is_refused`,
  `figure_column_after_a_nested_list_column_is_refused`; the existing flat-list acceptance
  and nested refusal tests still pass.

## Task 2 — Render lint order and duplicates (oku-slides-render)

Files: `crates/oku-slides-render/src/lint/mod.rs`, `lint/mod_tests.rs`,
`crates/oku-slides-render/ARCHITECTURE.md` (line ~39 "deck-ordered").

- `lint/mod.rs:225-226` sorts by slide order, then by the findings' derived `Ord`, then
  `dedup`s. The tie-break undoes params.rs's declaration order (flow link faults), and the
  dedup silently merges equal param findings (two compare criteria short of cells). The
  overflow rule already reports one finding per box itself (`overflow.rs` `seen`/`paged`), so
  the global dedup guards nothing known. Replace both lines with a stable
  `sort_by_key(|f| scope.order(&f.slide))` and delete `dedup`. First check each rule
  (underfilled, overlap, placeholder, title_count, params) for a way to emit two equal
  findings; if one can and that is a bug, dedup inside that rule with a test, never globally
  (a global dedup hides rule bugs). Then delete what the change leaves dead: `PartialOrd`/`Ord`
  derives on `Finding` and its parts if nothing else orders them (grep session, mcp, replay).
- Pin the overflow rule's own uniqueness: `lint_overflow_reports_one_finding_per_box` (a box
  past both its zone and the page gives one finding).
- Behaviour change, stated in the module doc and ARCHITECTURE.md: within a slide, findings
  now come in rule order (underfilled, overflow, overlap, placeholder, title_count, params)
  then each rule's own order, and the `max_findings` cap keeps that prefix.
- Tests (`lint/mod_tests.rs`): `lint_flow_link_faults_come_in_declaration_order` (faults
  declared so the old `Ord` would reorder them; fails on the old code);
  `lint_repeated_param_faults_are_all_reported` (two compare criteria short of cells: two
  findings); `lint_findings_of_one_slide_come_in_rule_order` (one slide with findings from two
  rules, cap cutting inside it). Then grep session `lint_tests`, mcp, replay tests and fixtures
  for assertions on finding order or counts and update any that pinned the old order.
- Bar share rounding: `lint/params.rs` bar doc (:99-102) does not describe shares; the
  rounding note lives only in bar.typ (Task 4).

## Task 3 — Fluent lint and label wording (oku-slides-i18n, 20 locales)

Files: `crates/oku-slides-i18n/src/locales/*/document.ftl`, `*/session.ftl`; tests in
`crates/oku-slides-session/src/lint_tests.rs`.

- ko `document.ftl` `lint-param-missing-cells`, `-extra-cells`, `-several-recommended` use "; "
  where every other ko lint line uses ". "; fix, and reword ko missing-cells so it states
  found versus expected (it is tautological today).
- Plural selectors in `lint-param-weights-count` (parts, columns), `lint-param-span-columns`,
  `lint-param-missing-cells` / `-extra-cells` (found, expected), `lint-param-several-recommended`
  per CLDR in en, fr, de, es, it, nl, pt, pl, ru, uk, ar, bn, hi, tr.
- session.ftl: the three `session-widget-param-label-base-stack-{weights,align,hero}` keys sit
  among the help keys after `session-widget-param-help-base-stack-count`; move them right after
  `session-widget-param-label-base-stack-children` in all 20 locales.
- CLDR categories (cardinal) to write, `*[other]` last and default: en, de, es, it, nl, pt,
  bn, hi, tr: one/other (fr, pt: `one` covers 0 and 1); ru, uk: one/few/many/other; pl:
  one/few/many/other; ar: zero/one/two/few/many/other; ja, ko, zh-Hans, zh-Hant, th, vi: no
  selector. `[one]` writes the variable, never a literal 1. Check every plural variable is
  passed as a number by the session (`lint.rs` args).
- ko: missing-cells says "{found} found, {expected} expected"-style, same shape as en; ". "
  separators. Assert in a test that the ko line holds both numbers and no "; ".
- Tests: follow `crates/oku-slides-i18n/src/lib_tests.rs` `*_plurals_follow_each_language`:
  one test per changed key covering en, fr, pl or ru (one, few, many), ar (two) and ja;
  for several-recommended (count >= 2) the few/many/two forms. Confirm the key-order test
  checks order, not only the set (it must catch the session.ftl move).

## Task 4 — Base pack debts and the single base version

> Landed note: main shipped base `edcbe48f` (parent `daee00c4`) meanwhile; on merge this version
> became `308b6f9b` with parent `edcbe48f` and a `fixtures/packs/base-edcbe48f` fixture.

Files: `typst/oku-slides/packs/base/widgets/{_commun,bar,stat,compare,flow}.typ`,
`packs/base/widgets.json`, `packs/base/versions.txt`, a new `fixtures/packs/base-daee00c4/`, and
the tests naming the previous base.

- bar.typ: `let fills = ok and total > 0` — `ok` already implies `total > 0`; drop it. Document
  in the head comment that parts shares are each rounded (they may not sum to 100 %).
- stat.typ: `delta-line`'s empty branch re-implements `line-of`; build it with `line-of` and
  compute the arrow only when the delta is not blank (`arrow-of(none)` would fail).
- stat.typ: `line-of` must move above `delta-line` (a Typst closure sees only earlier
  bindings). stat's `line-of` (no measured-empty branch) stays local; only stat `value`
  maps to the shared helper.
- Shared helpers: `blank(v)` is defined in bar, compare and stat and inlined in flow; the
  measured-empty text field (`if blank(v) { field(.., box(width: 1em, hide(text(..style,
  "0"))), empty: true, ..) } else { field(.., text(..style, v), ..) }`) is copied as bar
  `label-of`, compare `text-field`, flow `line-of`, stat `value`. Move `blank` and one
  `text-line(c, name, v, style)` helper (a unit variant only if bar/compare/flow/stat unit copies are byte-identical apart from names; otherwise unit stays local, say which in the report) to `_commun.typ`,
  use them in the four widgets; translate `_commun.typ`'s French comment. Leave callout's
  rich-content test alone.
- flow.typ: the `n == 0` comment says what happens, not when: `n` is 0 only when `nodes` is
  empty (`min: 1` is a lint and schema bound, not a render guarantee).
- Edit guide: "stat `figures` (`value`, `figure` (key figure), ...)" lists `figure`, which is
  the `figure: true` attribute of `value`, not a column: "(`value` (key figure), `unit`, ...)".
- Version (last step, after every pack edit): copy the pre-edit pack to
  `fixtures/packs/base-daee00c4/` BEFORE editing (as `base-f3aab06c` was in 4187bacdd), then
  append one line to `versions.txt` with daee00c4 as parent (`widgets.json`
  `parent`), add `fixtures/packs/base-daee00c4/` as a copy of the current base with a README,
  and update the tests naming the previous base (`builtin_packs_tests.rs` count,
  `deck_packs_updates_tests.rs`, `guides_builtin_tests.rs`, a `library_tests.rs` case), as
  4187bacdd did. Keep `base-f3aab06c` and `base-3cb9ae1d`: the t-2091 regression loads both.
- The fixture holds the whole pack including `widgets.json` (the hash covers the manifest)
  and must recompute to daee00c4 (assert it as the t-2091 test does for the older ones).
- Regenerate `fixtures/widgets/builtin-registry.json` (fixtures/AGENTS.md: it must equal the
  live base registry; the version and guide change it).
- Name every name each widget imports from `_commun.typ`; drop imports left unused. stat's
  delta keeps the local `line-of` (a `none` body when blank), not the measured helper.
- Recompute the pack hash after the last edit (and after any later merge of main) and check
  it equals the appended line; grep tests for `daee00c4` and `f3aab06c` to find every pin.
- Pin the guide fix: the edit guide no longer contains "`figure` (key figure)".
- Before relying on goldens and issue_2044/2046/2047/2048/2049 (all must pass unchanged),
  confirm they cover an empty value, empty label, empty delta and flow without nodes; add
  the missing cases to those regression files.
- Run `just check` (fmt, clippy, fonts-lfs, agents-lint) and the guide-size test.
