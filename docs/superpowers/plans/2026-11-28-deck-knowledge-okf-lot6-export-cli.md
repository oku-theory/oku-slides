# Deck knowledge base — lot 6: export and CLI — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `oku-slides open deck.oku-slides.pdf --out dir/` also writes `dir/knowledge/`, a
conformant OKF 0.3 bundle (text files, cited images under `references/assets/`, a root
`index.md` with `okf_version: "0.3"` when the agent wrote none). `oku-slides check` reports
knowledge issues: the repairs made on read, and broken links as warnings.

**Architecture:** Core computes the bundle as data and never writes. `SourceBundle::okf_bundle`
returns every exported file (path → bytes) in path order. A pure `broken_links` reads that
result and gives one `Issue` per link or image naming no exported file. The CLI writes the
files through `Storage` under `dir/knowledge/`, and logs the broken links. `check` gains the
`.oku-slides.pdf` input, where knowledge repairs on read actually happen. It prints a stable code
(the Fluent message id) on every issue line.

**Tech Stack:** Rust, snafu, `pulldown-cmark` 0.13 (already a core dependency), OpenDAL
`Storage`, Fluent (20 locales), speculoos, rstest. No new dependency.

**Parent task:** t-1728 (still open after this lot: t-1792 and t-1763 remain under it).
Sub-tasks: Task 1 t-1827, Task 2 t-1828, Task 3 t-1829, Task 4 t-1830.

**Spec:** `docs/superpowers/specs/2026-11-24-deck-knowledge-okf-design.md`, sections « Export
and CLI », Goals, « Plan decisions » (lots 1–5) and « Plan decisions (lot 6 builder) » (written
with this plan). Model plan: `docs/superpowers/plans/2026-11-27-deck-knowledge-okf-lot5-knowledge-tab.md`.

## Plan decisions (builder calls; recorded in the spec with this plan)

### OKF version

- OKF `SPEC.md` is still « Version 0.3 » (last changed 2026-11-18): the generated root index
  carries `okf_version: "0.3"` (a quoted string, OKF §8). Core holds it once, as
  `pub const OKF_VERSION: &str = "0.3"`.

### What is exported

- **Every file, approved or not.** Approval (lot 3) guards what enters the agent's context, a
  prompt-injection defence. Export is the user's own act, writing the deck's own content to a folder
  they chose, and the same texts are already in the PDF they hold. Approvals live in the data
  folder of one machine (`knowledge-approvals.json`), so filtering by them would make the
  same PDF export differently on two machines. The CLI never reads the approvals file, and
  awaiting files are not marked.
- **No knowledge, no folder.** A deck with an empty bundle writes no `knowledge/` folder (no lone
  generated index).
- **Root index.** When no file sits at `/index.md`, the export adds
  `ROOT_INDEX = "---\nokf_version: \"0.3\"\n---\n"`, which passes `check_text` for the root
  index. An agent-written `/index.md` is exported byte for byte, even without `okf_version`
  (OKF says SHOULD; rewriting it would change approved text, and §8 has a regenerating
  producer keep its frontmatter).
- **Images.** Each `cited_images(path, text)` entry of every file is exported at its cited
  bundle path, `/references/assets/<hex>.<ext>`. Since every image link already names that path
  (relative or absolute), no link is rewritten and the texts are written verbatim. One asset
  cited under two extensions is written at both paths. A cited asset is written only when it
  is in `bundle.assets` and `media::sniff` of its bytes is one of `knowledge::RASTERS`, like
  lot 5's guarded asset route. Otherwise it is left out and reported as a broken link with reason
  `not-image` or `missing`. Nothing is skipped silently.
- **Paths.** Knowledge paths are repaired on every read and apply, so each is a valid
  `KnowledgePath` ending in `.md`. Asset paths are built from 64 lowercase hex digits and a
  `[a-z0-9]{1,10}` extension. Both never contain `.`-led segments, `..`, a backslash or an
  upper-case letter. The export re-parses every path anyway (`parse_writable` for texts,
  `parse` for assets) and fails with the existing `SourcesErrorKind::BadName` on a bug, never
  a fallback. A `.md` text and an asset never share a path, because asset extensions are not
  `md`. Files are joined under `dir/knowledge/` with the leading `/` stripped, so no path
  leaves it. All writes go through `Storage::write` (OpenDAL), never `std::fs`. Imported asset
  bytes are written as bytes and are never parsed beyond the sniff.
- **Over an existing folder.** As for `deck.json` and `assets/` today, files are written over
  and nothing is deleted. A file removed from the deck since an earlier export into the same
  `--out` stays on disk. This is documented in the `--out` help, `cli-arg-extract`.
- **Deterministic.** The files form a `BTreeMap<KnowledgePath, Vec<u8>>`, written in path order.
  Names come from the bundle alone, and the generated index is a constant. Exporting the same
  PDF twice gives byte-equal trees (tested).

### Broken links

- One rule, shared by `check` and `open --out`. Every link and image target in a file's body
  (pulldown-cmark, frontmatter skipped like `cited_images`) is classified the way the UI's
  `resolveLink` does (`ui/src/knowledge/knowledgeLinks.ts`):
  - a scheme is external or inert, and never broken;
  - a protocol-relative or UNC target, an encoded `.` or `/` (`%2e`, `%2f`), a malformed escape,
    a control character, a backslash or a climb above the root is inert, and never broken;
  - anything else resolves to a bundle path (percent-decoded, `?` and `#` cut, against the file's
    directory, `.` and `..` folded). An empty path names the file itself.
- **Difference from the UI.** A resolved path is broken when it names no file *of the export*,
  meaning a text, the generated root index, or a written image. The UI tab, which has no asset
  files, counts a plain link to an asset as broken; the exported bundle has the file, so `check`
  does not. The UI is unchanged.
- **Issue.** `issue-knowledge-link-broken`, with the args `path` (the file), `target` (the resolved
  bundle path) and `reason`. The reason is `missing` (no such file), `not-image` (a cited asset
  that is not a raster) or `asset-missing` (a cited asset absent from the deck). One issue is
  given per distinct (file, target) pair, ordered by file path then target.
- **Warnings only.** OKF §6 says consumers accept broken links, so they never stop `check` from
  printing `cli-deck-valid`, and they never fail `open --out`.

### `check`

- **Accepts `.oku-slides.pdf`.** The input is recognized by its content (`%PDF`, as in
  `parse_document`). Agent knowledge lives in PDFs, and repairs on read happen when the replica
  is read. A PDF goes through `load_bundle`, which already logs `Opened.issues` (repairs, frontmatter, limits, validation) and
  now also reports whether there were any. The JSON path is unchanged, plus
  `normalize(deck.knowledge.clone()).1` on the raw deck, before `SourceBundle::new` repairs it
  silently: these are the same repairs on read, reported.
- **Stable codes.** Every issue line becomes
  `cli-deck-issue = issue { $code }: { $issue }`, where `$code` is `issue.message.id()`, the
  Fluent key (for example `issue-knowledge-path-invalid`). Keys are stable, being part of the
  locale contract tested by the i18n crate. Messages are localized as before. Existing
  assertions on the text after the colon are unchanged.
- **Exit status.** Unchanged: issues are logged on stderr, and the command succeeds. Only
  `cli-deck-valid` depends on them, and broken links do not count.

### Out of scope

- t-1792 (receipts for writes, documents in sent turns) and t-1763 (XLS reader).
- The app's own export UI. No new HTTP route and no MCP tool.

## Global Constraints

- Every user-facing string goes through Fluent, in `en` and the 19 other locales (ar bn de es
  fr hi it ja ko nl pl pt ru th tr uk vi zh-Hans zh-Hant). Every locale has its keys in the
  same order as `en`. CLI keys go in `cli.ftl` with the `cli-` prefix, and core issues in
  `core.ftl`.
- Localized messages are tested on their key or variant plus one non-English locale.
- Write CLI results through `Out`, never `println!`, and files through `Storage`, never
  `std::fs` (tests may use `std::fs` to arrange and inspect).
- Rust tests go in sibling `_tests.rs` files, with speculoos and rstest cases. Test names follow
  `<unit>_<scenario>_<expected>`. Regressions go in `tests/regressions/issue_NNNN_topic.rs`.
  Use no thiserror, no chrono, no `#[allow]`, and leave no dead code.
- Run CLI integration tests through the `oku_slides()` helper (`tests/common`). It sets
  `OKU_SLIDES_PATHS__DATA` and `OKU_SLIDES_PATHS__DECKS` to a fresh tempfile dir. Every manual
  CLI run does the same, with a new `mktemp -d` each time.
- Each touched `ARCHITECTURE.md` stays at 50 lines or fewer (cli is at 50 and core at 49:
  compress) and is updated in the commit that changes its code. Files stay under 1000 lines
  (`main.rs` is at 582, so put new CLI code in `knowledge_cmd.rs`).
- Implementers stage only. The controller commits with a message file in
  `.superpowers/sdd/knowledge-okf-lot6/` and `git commit -F`. Messages follow Conventional
  Commits with the task ref, with the trailer `Reviewed-by: sdd task review (spec, quality)`,
  and no `Co-Authored-By`.
- Long runs (`just ci`, the full `just test`) use `nohup`, with logs under
  `.superpowers/sdd/knowledge-okf-lot6/`.

## Review Focus

1. **A hostile path or name in a forged PDF** (`/../x.md`, `/a/.hidden.md`, `/con.md`, an
   uppercase path, a 300-byte path, an image named `../../x.png`). Nothing is written outside
   `dir/knowledge/`, and no dot-file is written. Repaired paths land in `/recovered/`. Tested in
   Task 2 (`open_out_forged_paths_stay_inside_knowledge`) and Task 1.
2. **A cited asset that is not an image** (HTML or SVG bytes named `<hex>.png`), or is missing.
   It is not written, and it is reported as a broken link with its reason. Tested in Task 1.
3. **Hostile link targets** (`javascript:`, `//evil/x.md`, `\\host\x`, `%2e%2e/x.md`, `a%00.md`,
   `/../../x.md`, `#frag`, `?q`, a reference definition, an autolink). None of them is reported
   as broken, and none crashes. Tested in Task 1 with rstest cases that mirror
   `knowledgeLinks.test.ts`.
4. **Exporting twice into the same folder, and an agent-written `/index.md`.** The two trees are
   byte-equal, the agent's index is kept verbatim, and no index is generated over it. Tested in
   Tasks 1 and 2.
5. **`check` on a JSON deck whose knowledge needs repair** (malformed id, invalid path,
   colliding paths, bad frontmatter). Each repair is printed with its code, `cli-deck-valid` is
   absent, and the exit status is 0. Tested in Task 3.

---

### Task 1: Core OKF bundle and broken links (t-1827)

**Files:**
- Create: `crates/oku-slides-core/src/knowledge/export.rs`, `export_tests.rs`
- Create: `crates/oku-slides-core/src/knowledge/links.rs`, `links_tests.rs`
- Modify: `crates/oku-slides-core/src/knowledge/mod.rs`, `knowledge/issues.rs`,
  `crates/oku-slides-core/src/sources.rs`, `crates/oku-slides-core/src/lib.rs` (re-exports)
- Modify: `crates/oku-slides-i18n/src/locales/*/core.ftl` (20 locales), core `ARCHITECTURE.md`

**Interfaces:**
- Produces:
  - `pub const OKF_VERSION: &str = "0.3";` and `pub const ROOT_INDEX: &str` (exact text in
    « What is exported »).
  - `pub struct OkfBundle { pub files: BTreeMap<KnowledgePath, Vec<u8>>, pub left_out:
    BTreeMap<KnowledgePath, LeftOut> }` with `#[derive(Debug, Clone, PartialEq, Eq)]`.
  - `pub enum LeftOut { Missing, NotImage }`, with `fn key(self) -> &'static str` giving
    `asset-missing` or `not-image`.
  - `pub fn okf_bundle(knowledge: &BTreeMap<String, KnowledgeFile>, assets: &BTreeMap<String,
    Vec<u8>>) -> Result<OkfBundle, SourcesError>`, using `BadName { name: path }` on a path that
    does not parse.
  - `impl SourceBundle { pub fn okf_bundle(&self) -> Result<OkfBundle, SourcesError> }`, which
    delegates with `self.deck().knowledge` and `self.assets`.
  - `pub fn broken_links(knowledge: &BTreeMap<String, KnowledgeFile>, bundle: &OkfBundle) ->
    Vec<Issue>`
  - `Issue::knowledge_link_broken(path: &str, target: &str, reason: &str) -> Issue`, with key
    `issue-knowledge-link-broken` and args `path`, `target` and `reason` (every string through
    `peer_text`).
  - en text: `issue-knowledge-link-broken = knowledge file { $path } links to { $target },
    which is not in the bundle{ $reason -> [not-image] {" "}(not an image) [asset-missing]
    {" "}(asset missing from the deck) *[missing] {""} }`.

- [ ] **Step 1: Write the failing tests** in `export_tests.rs`. Use a helper that builds a
  knowledge map from `(id, path, text)` and a real 1×1 PNG and JPEG from the existing core test
  fixtures (or the `image` crate already used in core tests):
  - `okf_bundle_empty_knowledge_no_files`: `files` and `left_out` are empty, with no root index.
  - `okf_bundle_without_root_index_adds_okf_version`: `/a.md` only gives the `/a.md` and
    `/index.md` keys. `/index.md` equals `ROOT_INDEX`, and `check_text(/index.md, ROOT_INDEX)` is
    `Ok`.
  - `okf_bundle_agent_root_index_kept_verbatim`: an `/index.md` with `title: X` and no
    `okf_version` gives its exact bytes.
  - `okf_bundle_texts_byte_for_byte`: CRLF, a BOM and non-ASCII text are unchanged.
  - `okf_bundle_cited_png_written_at_cited_path`: `![x](../references/assets/<hex>.png)` from
    `/topic/a.md` gives the PNG bytes at `/references/assets/<hex>.png`.
  - `okf_bundle_one_asset_two_extensions_both_written`.
  - `okf_bundle_svg_named_png_left_out_not_image`: SVG bytes give `left_out` = `NotImage`, and
    the file is absent.
  - `okf_bundle_absent_asset_left_out_missing`.
  - `okf_bundle_uncited_asset_not_written`.
  - `okf_bundle_invalid_text_path_fails_bad_name`: a raw map with `/A.md` (not repaired) gives
    `Err` of kind `BadName`.
  - `okf_bundle_same_input_equal_output`: two calls are equal, and the `files` keys are in
    sorted order.
- [ ] **Step 2: Write the failing tests** in `links_tests.rs`:
  - An rstest `broken_links_inert_or_external_never_reported` with the cases `javascript:x`,
    `JaVaScRiPt:x`, `java\tscript:x`, `https://e/x.md`, `mailto:a@b`, `//evil/x.md`,
    `\\host\x.md`, `%2e%2e/x.md`, `a%2fb.md`, `a%00.md`, `%zz.md`, `/../../x.md`. Each gives
    no issue.
  - An rstest `broken_links_resolved_target_reported_when_absent` with the cases (from
    `/t/a.md`): `b.md` → `/t/b.md`, `../c.md` → `/c.md`, `/d.md` → `/d.md`, `./e.md#x` →
    `/t/e.md`, `f%20g.md` → `/t/f g.md`. Each gives one issue with reason `missing`.
  - `broken_links_existing_file_or_root_index_not_reported`: `[i](/index.md)` with no agent
    index (it is generated), `[s](#top)`, and `[q](?a)`.
  - `broken_links_link_to_written_asset_not_reported`.
  - `broken_links_left_out_image_reports_its_reason`: `not-image`, then `asset-missing`.
  - `broken_links_reference_definition_and_autolink_resolved`: `[x][r]` with `[r]: gone.md`
    gives one issue, and `<gone2.md>` is not a link (an autolink needs a scheme), so it gives
    none.
  - `broken_links_frontmatter_link_ignored`.
  - `broken_links_duplicate_target_reported_once_sorted`: two files with two links each give
    issues ordered by file, then by target.
  - `knowledge_link_broken_localized_fr`: the `fr` text names the target. This is asserted on
    `message.id()` and on one `fr` substring.
- [ ] **Step 3: Run** `cargo nextest run -p oku-slides-core okf_bundle broken_links` and expect
  it to FAIL (unresolved names).
- [ ] **Step 4: Implement.**
  - `export.rs`: collect the texts, then the union of `cited_images` over all files (a
    `BTreeMap<path, id>`). Sniff each present asset with `media::sniff` against `RASTERS`. Add
    `ROOT_INDEX` when `/index.md` is absent.
  - `links.rs`: walk `pulldown_cmark::Parser::new(body)` for `Tag::Link` and `Tag::Image`
    `dest_url`. pulldown-cmark has already decoded the escapes and the entities. Then port
    `schemeOf` and `bundlePath` from `knowledgeLinks.ts`, including the blank strip for the scheme. The
    percent-decoding is a small local function over UTF-8 that refuses a malformed escape. Do not
    reuse `oku-slides-import`'s, because core must not depend on import. An image target whose
    path is in `left_out` takes that reason, and any other absent path takes `missing`.
  - Add the `core.ftl` key to the 20 locales. Run `just check` (the agents-lint check covers
    the key order).
- [ ] **Step 5: Run** `cargo nextest run -p oku-slides-core` and `cargo nextest run -p
  oku-slides-i18n`, and expect PASS.
- [ ] **Step 6: Update** core `ARCHITECTURE.md` (the `knowledge/` line: `export.rs`
  `okf_bundle`, `links.rs` `broken_links`), keeping it at 50 lines or fewer.
- [ ] **Step 7: Stage.** The controller commits `feat(core): compute the OKF export bundle and
  its broken links (t-1827)`.

### Task 2: `open --out` writes `knowledge/` (t-1828)

**Files:**
- Create: `crates/oku-slides-cli/src/knowledge_cmd.rs`, `knowledge_cmd_tests.rs`
- Modify: `crates/oku-slides-cli/src/main.rs` (`extract_bundle` calls it, plus `mod`)
- Create: `crates/oku-slides-cli/tests/knowledge.rs` (integration), declared like the other test
  files
- Modify: `crates/oku-slides-i18n/src/locales/*/cli.ftl` (20 locales), cli `ARCHITECTURE.md`

**Interfaces:**
- Consumes: `SourceBundle::okf_bundle`, `broken_links`, `OkfBundle` (Task 1).
- Produces:
  - `pub(crate) fn export_knowledge(storage: &Storage, out: &mut Out<'_>, bundle:
    &SourceBundle, dir: &Path) -> Result<()>` in `knowledge_cmd.rs`. It writes nothing when
    `okf_bundle().files` is empty. Otherwise it writes each file at
    `dir.join("knowledge").join(path.as_str().trim_start_matches('/'))`, logs every
    `broken_links` issue as a warning through `main.rs`'s `log_issues`, and prints
    `cli-knowledge-extracted`.
  - `pub(crate) fn log_issues` (made `pub(crate)` in `main.rs`, unchanged otherwise).
  - en keys:
    - `cli-knowledge-extracted = knowledge: { $files } files, { $images } images in { $dir }`.
      Here `files` counts the texts (the generated index included) and `images` counts the
      written assets.
    - `cli-arg-extract = Folder to write deck.json, assets/, fonts/ and the knowledge base
      (knowledge/) into; existing files are overwritten, none are deleted`.
    - `cli-cmd-open = Reopen an .oku-slides.pdf: extract the deck, its assets and its knowledge
      base`.

- [ ] **Step 1: Write the failing integration tests** in `tests/knowledge.rs`. Each builds the
  PDF with `oku_slides(dir, "en").args(["save", deck.json, out.pdf, "--assets", assets_dir])`
  from a JSON deck whose `"knowledge"` map holds `{ "<32 hex>": { "path", "text" } }`:
  - `open_out_writes_knowledge_bundle`:
    - `knowledge/topic/a.md` equals the text;
    - `knowledge/index.md` equals `ROOT_INDEX`;
    - `knowledge/references/assets/<hex>.png` equals the PNG;
    - stdout contains `knowledge: 2 files, 1 images`.
  - `open_out_without_knowledge_writes_no_folder`: `knowledge/` does not exist.
  - `open_out_twice_same_tree`: two exports into two folders give equal file lists and bytes
    (walked with `std::fs` in the test).
  - `open_out_broken_link_warned_with_code`: stderr contains
    `issue-knowledge-link-broken` and `/topic/gone.md`, and the status is a success.
  - `open_out_unapproved_files_exported`: this runs with a fresh data dir, so nothing is
    approved, and every text is written.
- [ ] **Step 2: Write the failing regression**
  `tests/regressions/issue_1828_knowledge_export_paths.rs`, with
  `open_out_forged_paths_stay_inside_knowledge`. A JSON deck with the knowledge paths
  `/../x.md`, `/a/.hidden.md`, `/con.md`, `/UP.md` and two files at `/same.md` is saved, then
  opened with `--out`. Check that:
  - every file written is under `out/knowledge/`;
  - no name starts with `.`;
  - the recovered files are under `knowledge/recovered/`;
  - the collision gives `same.md` and `same-2.md` (core numbers from 2); `/UP.md` and `/con.md` go to `recovered/`;
  - nothing exists at `out/x.md`.
- [ ] **Step 3: Run** `cargo nextest run -p oku-slides-cli knowledge issue_1828` and expect it to
  FAIL.
- [ ] **Step 4: Implement** `export_knowledge`, and call it at the end of `extract_bundle`,
  before `cli-extracted`. Add the three keys to the 20 locales.
- [ ] **Step 5: Run** `cargo nextest run -p oku-slides-cli` and `just check`, and expect PASS.
  Check the CLI's `--help` in `fr` with a manual run:
  `D=$(mktemp -d); OKU_SLIDES_PATHS__DATA=$D/data OKU_SLIDES_PATHS__DECKS=$D/decks LANG=fr just oku-slides open --help`.
- [ ] **Step 6: Update** cli `ARCHITECTURE.md` (`knowledge_cmd.rs`), keeping it at 50 lines or
  fewer.
- [ ] **Step 7: Stage.** The controller commits `feat(cli): open --out writes the knowledge
  base as an OKF bundle (t-1828)`.

### Task 3: `check` reports knowledge issues (t-1829)

**Files:**
- Modify: `crates/oku-slides-cli/src/main.rs` (`check`, `load_bundle`, `log_issues`, clap help)
- Modify: `crates/oku-slides-cli/src/knowledge_cmd.rs` (`knowledge_warnings`)
- Test: `crates/oku-slides-cli/tests/knowledge.rs`, `crates/oku-slides-cli/tests/cli.rs`
- Modify: `crates/oku-slides-i18n/src/locales/*/cli.ftl` (20 locales), cli `ARCHITECTURE.md`

**Interfaces:**
- Consumes: `normalize`, `broken_links`, `SourceBundle::okf_bundle` (Task 1),
  `export_knowledge`'s module (Task 2).
- Produces:
  - `pub(crate) fn knowledge_warnings(l: &Localizer, bundle: &SourceBundle) -> Result<()>`,
    which logs `broken_links(...)` and changes no validity.
  - `load_bundle` returns `Result<(SourceBundle, ProbedWidgets, bool)>`, where the `bool` is
    `true` when no issue was logged. Callers that ignore it bind `_`.
  - en keys:
    - `cli-deck-issue = issue { $code }: { $issue }`;
    - `cli-arg-deck = Deck (JSON or .oku-slides.pdf)`;
    - `cli-cmd-check = Check a deck and its knowledge base`.

- [ ] **Step 1: Write the failing tests** in `tests/knowledge.rs`:
  - `check_json_knowledge_repairs_reported_with_codes`: a JSON deck with a malformed id, the
    path `/UP.md`, two files at `/same.md` and a `/plain.md` without frontmatter. stderr
    contains each of:
    - `issue-knowledge-unreadable`;
    - `issue-knowledge-path-invalid`;
    - `issue-knowledge-path-collision`;
    - `issue-knowledge-invalid`.

    stdout lacks `valid deck`, and the status is a success.
  - `check_pdf_reads_and_reports_knowledge`: a PDF saved from a clean deck with one broken link
    prints `valid deck: 1 slides` and warns `issue-knowledge-link-broken`.
  - `check_broken_link_alone_keeps_valid`: a JSON deck whose only problem is a broken link.
  - `check_issue_line_localized_fr_keeps_code`: in `fr`, stderr contains
    `problème issue-knowledge-path-invalid :`, with the exact separator from the `fr` key.
- [ ] **Step 2: Update** `cli.rs`'s
  `check_fixture_reports_the_missing_asset_in_each_language`. Its `contains` assertions still
  pass, and one assertion is added for `issue-missing-asset`.
- [ ] **Step 3: Run** `cargo nextest run -p oku-slides-cli check` and expect it to FAIL.
- [ ] **Step 4: Implement.**
  - `log_issues` passes `("code", issue.message.id().into())`.
  - `check` reads the bytes once through `storage.read`. On `%PDF` it calls `load_bundle`, then
    `pack_render::results`, and does not call `report_issues`, because the read already
    validated. Otherwise it keeps the JSON path and logs `normalize(deck.knowledge.clone()).1`
    before `sources_with_packs`.
  - Both paths end with `knowledge_warnings`, and validity is the AND of the issue sets without
    it.
  - Update the three keys in the 20 locales.
- [ ] **Step 5: Run** `cargo nextest run -p oku-slides-cli` and `just check`, and expect PASS.
- [ ] **Step 6: Update** cli `ARCHITECTURE.md` (`check` accepts PDF; issue codes).
- [ ] **Step 7: Stage.** The controller commits `feat(cli): check reports knowledge repairs and
  broken links with stable codes (t-1829)`.

### Task 4: Gate, review, land (t-1830)

- [ ] **Step 1: Run the gate.**
  `nohup just ci > .superpowers/sdd/knowledge-okf-lot6/ci.log 2>&1 &`, then wait for it to
  finish and expect a success. If tests time out on a loaded machine, rerun with
  `cargo nextest run --no-fail-fast` and run each failure alone.
- [ ] **Step 2: Review.** Run `/review origin/main..HEAD` and fix every finding, minor ones
  included, then re-review. The controller commits the fixes with the same `Reviewed-by:`
  trailer.
- [ ] **Step 3: Docs.**
  - In the spec, mark lot 6 done in the lot list.
  - Extend « Testing » with an export line: core bundle and links, CLI export tree, check
    codes, forged-path regression.
  - Touch any `ARCHITECTURE.md` not yet current.
- [ ] **Step 4: Land, per AGENTS.md.**
  1. `git fetch`. Merge `origin/main` if it moved, and run `bun install` in `ui/` if its deps
     changed. Rerun `just ci` after a merge.
  2. On main (`~/Projects/slider`), run `git merge --squash knowledge-export-ef7c9a`, then
     commit with `-F` and the trailer. Check that `git diff --quiet knowledge-export-ef7c9a
     HEAD` passes.
  3. `git fetch` again. If main moved, start over at step 1. Then push.
  4. Remove the worktree and the branch.
- [ ] **Step 5: Tasks.** Close t-1827 to t-1830 with `oku cli task done`. t-1728 stays open
  while t-1792 and t-1763 are open; say so in the report.
