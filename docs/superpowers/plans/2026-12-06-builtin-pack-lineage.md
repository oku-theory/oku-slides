# Built-in pins older than the previous release get no update (t-2085)

A deck pinned to a built-in version (`base`, `essentiel`, a built-in theme) two or more shipped
versions behind the current one is shown `Parallel`, not `Older`: no badge, no offer, and
`replay --update-packs` leaves it. Only `Older` counts (`recount_pack_updates`).

## Diagnosis

`Library::relation` walks the `parent` chain of the versions the library holds. For a built-in it
holds the current version (whose `parent` is the version shipped just before) and the versions decks
adopted, never the intermediate shipped ones. Pinned `cafccbcf`, `base` now at `98f5fa83`: the walk
goes `98f5fa83 → d0387861` and stops, `d0387861` being absent, so the pin is a `Sibling`. Same for
`essentiel` (`095df0ee`, two steps behind). The theme `pro` moved only because its pin was exactly
the current version's parent. Tests covered only that one-step case (`base-d0387861`).

The shipped histories are linear: at every commit that appended a line to a `versions.txt`, the
built-in's manifest `parent` was the line before (checked over git history for `base`, `essentiel`
and the three themes). A version's digest covers its manifest, so a held copy of a shipped version
carries that same parent: the shipped chain and held manifests cannot disagree.

## Steps

1. **t-2087 — failing tests.**
   - Regression `tests/regressions/issue_2085_older_builtin_pin_is_an_update.rs` (declared in
     `main.rs`): a synthetic deck pinning a `base` nine shipped versions behind (`fixtures/packs/base-100fe5ab`; the first one no longer compiles)
     counts one pack update, its panel drift is `Older`, and `adopt_pack_updates` (what
     `replay --update-packs` calls) moves it to the current version.
   - `library_tests.rs`: for `base` and `essentiel`, each shipped version is an `Ancestor` of the
     next and of the current one, with nothing stored; a shipped digest under a user pack id and an
     unknown digest under `base` stay `Sibling` (`relation_with_a_dangling_parent_chain_is_sibling`
     stays green); the `fixtures/packs/base-*` manifests' parent is the line before them; no digest
     repeats in a history.
   - `theme_tests.rs`: the same ancestry per theme namespace (`pro`'s first version is an ancestor
     of the current one, two rounds behind), no repeated digest.
2. **t-2088 — fix.**
   - `LibraryKind::shipped(id) -> &'static [PackVersion]` (required): the built-in's shipped history,
     oldest first, empty for any other id. Packs: the `BuiltinPack` whose namespace's
     `builtin_owner` is `id`; themes: `themes/versions.txt` lines of the namespace of the built-in
     theme with that id. Parsed once (`LazyLock`); an unparsable line is logged as a broken repo
     file, as unreadable built-ins are, and the digest tests keep it from shipping.
   - `Library::relation` completes its parent map with consecutive shipped pairs for versions it
     does not hold (`entry().or_insert`). A pin neither held nor shipped stays `Sibling` on purpose.
   - `guide_origin::is_shipped` reuses `shipped`, keeping the owner-id check by construction.
   - Other `relation` callers: `resume_pack.rs` and `resume_theme.rs` accept a resumed edit whose
     `parent` is an unheld older shipped version of its built-in base (it is an ancestor);
     intended, as the relation was the wrong one.
   - Session `ARCHITECTURE.md` (stays at 50 lines) and an `AGENTS.md` rule: keep each built-in's
     `versions.txt` append-only, one linear chain per pack or theme namespace.

Tests and fix land in one squashed commit.
