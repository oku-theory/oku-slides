# A library left behind its built-in (t-2162)

Symptom (`just dev`): the agent said `base` had 7 widgets and stat, timeline and process existed in
no installed version. The library's `widgets/<base>/current` named a local fork of an older shipped
`base` (an in-place save or a guide edit of a built-in writes a child under the built-in id and makes
it current). `choose` keeps any current the library holds, so every later built-in was masked: new
decks and the agent got the old widgets, and nothing offered the new ones (`pack_updates` compares
the deck to the library, both on the fork).

## Ruling

- No automatic rebase of the fork onto the new built-in: only the current built-in's files are
  embedded, older shipped versions are known by hash only (`versions.txt`), so no three-way merge.
- Detect at library level: `Library::builtin_ahead(id)` names the built-in when the current version
  is neither the built-in nor one of its descendants (`relation`, which walks the shipped history),
  unless the user kept theirs against this very built-in version (`<pack>/kept-builtin`).
- Offer on the pinned pack's card in "Packs du deck" (`PinnedPackView::builtin_newer`):
  - "Take the built-in" (`follow_builtin`): the built-in becomes current; local versions stay.
    The deck's pin then drifts (parallel for a fork, older for an old shipped version) and the
    card offers "Use my version".
  - "Keep mine" (`keep_mine`): writes `kept-builtin` with the built-in version; the next release
    offers again.
- `pack_updates` (the rail's dot) counts such a pin once, like an older pin; one test
  (`Session::builtin_behind`, never for a deck-only pin) drives the card, the count and the answer.
  `adopt_pack_updates` (replay) does not answer it: changing the library is the user's choice.
- While the offer shows, the card hides "Use my version"; the note says the library is shared by
  all decks.
- Both actions refuse (`BuiltinNotAhead`, Fluent) when the library is not behind, and take the same
  lease check under `DRAFTS` as `pack_make_current`, checking again once `DRAFTS` is held.
- Follow-ups, done:
  - Themes (t-2170): the theme section offers the same answers (`theme_follow_builtin`,
    `theme_keep_mine`) and the rail counts it, the lease check on the theme scope.
  - The agent (t-2171): `pack_update` takes `follow_builtin` and `keep_mine`, offered whenever
    the card shows them, drift or not. The theme's answers stay with the user, in the panel:
    `pack_update` takes pinned packs only.
  - Making the fork current again (t-2172) cannot happen: a fork of a built-in shares its id
    and `pack_make_current` refuses built-ins. No `kept-builtin` is written; a regression test
    keeps it so. A new edit from a deck still pinning the fork brings the offer back, rightly.

## Steps

1. Regression test `tests/regressions/issue_2162_library_fork_behind_builtin.rs` (red first).
2. `library_builtin.rs` (`builtin_ahead`, `follow_builtin`, `keep_mine`) with unit tests;
   `PackLibrary` wrappers.
3. Session: `deck_packs_builtin.rs`, `PinnedPackView::builtin_newer`, `pack_updates` count,
   `BuiltinNotAhead` error.
4. Panel: note and two buttons on the card, `PacksEvent::{FollowBuiltin, KeepMine}`; Fluent keys in
   all 20 locales (A2UI fixtures unchanged: their view is not behind).
5. e2e `485-builtin-behind.cjs` on its own server seeded with `fixtures/packs/base-100fe5ab`.
6. `ARCHITECTURE.md`, `just ci`, review, land.
