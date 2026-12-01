use std::path::Path;

use oku_slides_i18n::Localizer;
use speculoos::prelude::*;

use super::*;

fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

fn localizer() -> Localizer {
    Localizer::new(Some("en"))
}

#[test]
fn failed_run_cost_unreadable_record_counts_an_unknown_turn() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    std::fs::write(dir.path().join(RUN_FILE), "{ not a record").unwrap_or_else(|e| panic!("write: {e}"));
    let cost = failed_run_cost(&storage(), Some(dir.path()), &localizer());
    assert_that!(cost.known_usd).is_equal_to(0.0);
    // The lost record and the failed turn: training stops unless `--allow-unknown-cost`.
    assert_that!(cost.unknown_turns).is_equal_to(2);
}

#[test]
fn failed_run_cost_without_record_counts_the_failed_turn_only() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let cost = failed_run_cost(&storage(), Some(dir.path()), &localizer());
    assert_that!(cost.unknown_turns).is_equal_to(1);
    assert_that!(failed_run_cost(&storage(), None, &localizer()).unknown_turns).is_equal_to(1);
}

#[test]
fn optimizer_argv_scopes_write_and_edit_to_variant() {
    let argv = default_optimizer_argv(
        Path::new("/bin/claude"),
        Path::new("/t/train/variant-03"),
        Path::new("/t/train/evidence-03"),
    );
    assert_that!(argv[0].as_str()).is_equal_to("/bin/claude");
    assert_that!(argv).contains("Write(//t/train/variant-03/**)".to_owned());
    assert_that!(argv).contains("Edit(//t/train/variant-03/**)".to_owned());
    assert_that!(argv).contains("Read".to_owned());
    let add = argv.iter().position(|a| a == "--add-dir").unwrap_or_else(|| panic!("no --add-dir in {argv:?}"));
    assert_that!(argv[add + 1..].to_vec())
        .is_equal_to(vec!["/t/train/variant-03".to_owned(), "/t/train/evidence-03".to_owned()]);
    let flag = |name: &str| {
        let at = argv.iter().position(|a| a == name).unwrap_or_else(|| panic!("no {name} in {argv:?}"));
        argv[at + 1].clone()
    };
    // Pinned, so a user's `defaultMode` (auto, acceptEdits) cannot widen what is approved.
    assert_that!(flag("--permission-mode")).is_equal_to("dontAsk".to_owned());
    assert_that!(flag("--tools")).is_equal_to("Read,Write,Edit".to_owned());
    // No settings file, no MCP server, file tools confined to the variant and the evidence.
    assert_that!(argv).contains("--restricted".to_owned());
    assert_that!(argv).contains("--strict-mcp-config".to_owned());
    assert_that!(argv.iter().any(|a| a.contains("bypass") || a.contains("dangerously"))).is_false();
    assert_that!(argv.iter().any(|a| a.contains("Bash"))).is_false();
}
