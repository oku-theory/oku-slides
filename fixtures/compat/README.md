# Deck format compatibility fixtures

Sources zips (`SourceBundle::to_zip`) written by the core of past releases. Tests in
`crates/oku-slides-core/tests/compat.rs` (and later the session) open them with today's code.

**Never regenerated; a new format adds a fixture.** A replica or sources format bump adds a zip
made by the release that writes the new format, with its generator here. A format may have more
than one fixture when a test needs another shape (`v12.3.0-app.zip`: a deck as the app saves it).

The generators under `generators/` are **not compiled by this workspace**: each one is built and
run once, inside a worktree of its tag, against that tag's public API and test registry
(`crates/oku-slides-core/tests/common`, whose `test-el/liste` widget has the flat list `etapes`).
No builtin pack of either tag ships a list widget, so the test widget stands in for one; open the
fixtures with `common::list_registry()`. `v12.3.0-app.rs` is a session example instead: copy it
to `crates/oku-slides-session/examples/make_compat_fixture.rs` and run it with
`cargo run -p oku-slides-session --example make_compat_fixture -- <out.zip>`.

## How each zip was made

```bash
git worktree add --detach "$TMPDIR/oku-<tag>" <tag>
cp fixtures/compat/generators/<tag>.rs "$TMPDIR/oku-<tag>/crates/oku-slides-core/examples/make_compat_fixture.rs"
cd "$TMPDIR/oku-<tag>" && cargo run -p oku-slides-core --example make_compat_fixture -- <out.zip>
cp <out.zip> fixtures/compat/<tag>.zip
git worktree remove --force "$TMPDIR/oku-<tag>"
```

Each run draws new ids, peers and timestamps: the bytes are not reproducible, which is why
the zips are frozen.

## Fixtures

| Zip | Tag | Generator | Replica `meta.format` | Sources manifest version | Deck version | sha256 |
| --- | --- | --- | --- | --- | --- | --- |
| `v12.3.0.zip` | `v12.3.0` | `generators/v12.3.0.rs` | 8 | 14 | 9 | `78f74fd0eb83b47897b5fcfd04ca4b8173ccb09d97bc53cc6123add8931dbc7b` |
| `v12.3.0-app.zip` | `v12.3.0` | `generators/v12.3.0-app.rs` | 8 | 14 | 9 | `5f6c709ae9033b641f676bee13efe23e6282a3a0cfa8a843caaa303b3f434a74` |
| `v13.0.1.zip` | `v13.0.1` | `generators/v13.0.1.rs` | 12 | 18 | 13 | `018f80c4ebe8e2ab35d52c112ea2ebc18e6034ff1be6bf6734a87fbbba18a1e6` |

All v12.x releases write 8 / 14; v13.0.0 and v13.0.1 write 12 / 18.

## Content

`v12.3.0.zip` and `v13.0.1.zip`: authors `Alice` (creation and the first edits) then `Bob` (after a save and a reopen, a new
peer); slide `s1`: title and a `base/text` paragraph with bold, italic, a link and a highlight 1
(`==…==`); slide `s2`: a `base/chart` `g1` (columns `Month`, `Sales`, `Cost`; rows Jan
`1234.56789012345` (15 significant digits) / 800, Feb 1500 / empty, Mar 1720.5 / 950, Apr 1810 /
1020) and a `base/table` `tb1` (`City`, `Country`, `Note`; 3 rows, Paris's note is
`**Capital** city`); slide `s3`: a `test-el/liste` `l1` with 3 items `a`, `b`, `c` (item `a`
has a rich note); one knowledge file `/notes/brief.md`.

- **v12.3.0** — 6 History versions (creation, `Slide 1`, `Slide 2`, `Slide 3` by Alice;
  `Knowledge`, `Roadmap title` by Bob). Chart, table and list data are inline (the v12 shape);
  no `data`, no `tags` (v12 has neither).
- **v13.0.1** — 9 History versions (creation, `Slide 1`, `Slide 2`, `Tag v1`, `Slide 3` by
  Alice; `Edit cell`, `Knowledge`, `Inline list`, `Roadmap title` by Bob). Chart, table and `l1`
  data lifted into 3 deck data by `prepare_ops`; tag `v1` between `Slide 2` and `Slide 3`; Mar's
  cost edited to 975 by `edit_data`. A second `test-el/liste` `l2` keeps an inline flat list that
  cannot be lifted (item id `étape-1` is not a valid row id), written into the deck directly
  through `SourceBundle::apply`, since ops refuse inline lists; this is how v13.0.1 keeps a list
  its open lift refuses (its session tests write it the same way).
- **v12.3.0-app** — a deck as the v12.3.0 app saves it: built-in packs `base` and `essentiel`
  pinned and embedded, theme `papier` (`adopt_default_packs`, `adopt_default_theme`); author
  `Alice`, 2 History versions (creation, `Figures`); slide `s1` (`essentiel/content`, title
  `Figures`): the same `g1` chart and `tb1` table as above, data inline (Lyon's note empty).
  Open it with the built-in registry alone.
