# replay run --update-packs (t-2053)

A replay resumed with `--base` opens a checkpoint pinned to the pack and theme versions of the
run that wrote it, so engine and pack changes made since never reach the measurement. The opt-in
flag `--update-packs` (run and train) adopts every library update at the start deck.

## Steps

1. **t-2057 — session.** `Session::adopt_pack_updates` (own module `pack_updates_adopt.rs`): in deck
   mode, every pin whose drift is `Older` (what `pack_updates` counts) goes through `pack_use_mine`,
   then an outdated theme through `update_deck_theme`; no second update path. Returns the adopted
   pins (`AdoptedPin`: pack kind or theme, namespace, from, to). A refusal is returned as is.
   Tests with `pack_fixture::pin_behind_library` and an up-to-date deck.
2. **t-2058 — replay model.** `RunMeta.packs_updated: bool` and `adopted: Vec<AdoptedVersion>`
   (`serde(default)`, older runs read `false`); `compare` refuses runs differing on `packs_updated`
   (`compare_mismatch("packs_updated")`), as for the rubric or checkpoint. The adopted versions are
   not compared: they differ by build, which is what compare measures.
3. **t-2059 — CLI.** `--update-packs` on `replay run` and `replay train` (`DriveOptions.update_packs`),
   applied in `run_steps` after the scenario's theme and before the first step; recorded in the meta;
   a refusal fails the run with `PackUpdateRefused` (Fluent, every locale), never a skip. A line tells
   how many pins moved. Smoke test (fake agent): a base run pins pack v0 from a variant, a resumed run
   with a variant holding v1 adopts it with the flag and keeps v0 without. `docs/usage.md`, the replay
   and session `ARCHITECTURE.md`.

Without the flag nothing changes.
