use std::fs;
use std::path::Path;

use oku_slides_platform::storage::Storage;
use speculoos::prelude::*;

use super::*;
use crate::ReplayErrorKind;

fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    fs::write(&path, text).unwrap_or_else(|e| panic!("write: {e}"));
}

/// A valid variant: one instruction file.
fn variant(dir: &Path) {
    put(dir, "instructions/design.md", "Design well.\n");
}

fn refused_kind(dir: &Path) -> Option<ReplayErrorKind> {
    validate_variant(dir, &storage()).err().map(|e| e.kind())
}

#[test]
fn validate_variant_symlink_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    let outside = tempdir();
    put(outside.path(), "secret.md", "secret");
    std::os::unix::fs::symlink(outside.path().join("secret.md"), dir.path().join("instructions/link.md"))
        .unwrap_or_else(|e| panic!("symlink: {e}"));
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_stray_top_level_file_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    put(dir.path(), "notes.txt", "stray");
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_missing_instructions_is_refused() {
    let dir = tempdir();
    put(dir.path(), "packs/p/manifest.json", "{}");
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_empty_instruction_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    put(dir.path(), "instructions/deck.md", "");
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_instruction_over_the_agent_cap_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    let cap = usize::try_from(oku_slides_platform::config::MAX_INSTRUCTION_OVERRIDE_BYTES).unwrap_or(usize::MAX);
    put(dir.path(), "instructions/deck.md", &"a".repeat(cap + 1));
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
    put(dir.path(), "instructions/deck.md", &"a".repeat(cap));
    assert_that!(refused_kind(dir.path())).is_none();
}

#[test]
fn instruction_text_rules_apply_to_the_bytes_read() {
    // The bytes read, not the length lstat saw: a file may grow or shrink in between.
    let cap = usize::try_from(oku_slides_platform::config::MAX_INSTRUCTION_OVERRIDE_BYTES).unwrap_or(usize::MAX);
    let kind = |bytes: &[u8]| instruction_text(Path::new("deck.md"), bytes).err().map(|e| e.kind());
    assert_that!(kind(b"")).is_equal_to(Some(ReplayErrorKind::VariantLayout));
    assert_that!(kind(&vec![b'a'; cap + 1])).is_equal_to(Some(ReplayErrorKind::VariantLayout));
    assert_that!(kind(&vec![b'a'; cap])).is_none();
}

#[test]
fn validate_variant_non_md_in_instructions_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    put(dir.path(), "instructions/run.sh", "echo");
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_file_directly_in_packs_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    put(dir.path(), "packs/loose.typ", "x");
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_too_many_files_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    for i in 0..MAX_FILES {
        put(dir.path(), &format!("packs/p/f{i}.typ"), "x");
    }
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_too_many_bytes_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    let big = "x".repeat(usize::try_from(MAX_BYTES).unwrap_or(usize::MAX));
    put(dir.path(), "packs/p/big.typ", &big);
    assert_that!(refused_kind(dir.path())).is_equal_to(Some(ReplayErrorKind::VariantLayout));
}

#[test]
fn validate_variant_nested_pack_file_is_accepted() {
    let dir = tempdir();
    variant(dir.path());
    put(dir.path(), "packs/p/widgets/card/card.typ", "#let card = 1");
    let files = validate_variant(dir.path(), &storage()).unwrap_or_else(|e| panic!("{e}"));
    let paths: Vec<&str> = files.paths().collect();
    assert_that!(paths).is_equal_to(vec!["instructions/design.md", "packs/p/widgets/card/card.typ"]);
}

#[test]
fn copy_variant_refused_copies_nothing() {
    let dir = tempdir();
    variant(dir.path());
    put(dir.path(), "stray.txt", "x");
    let into = tempdir();
    let target = into.path().join("copy");
    let storage = storage();
    // A refused variant yields no files: there is nothing to copy from.
    let copied = validate_variant(dir.path(), &storage).and_then(|files| copy_variant(&files, &target, &storage));
    assert_that!(copied.map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::VariantLayout);
    assert_that!(target.exists()).is_false();
}

#[test]
fn copy_variant_existing_folder_is_refused() {
    let dir = tempdir();
    variant(dir.path());
    let storage = storage();
    let files = validate_variant(dir.path(), &storage).unwrap_or_else(|e| panic!("{e}"));
    let into = tempdir();
    let got = copy_variant(&files, into.path(), &storage).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayErrorKind::Write);
}

#[test]
fn copy_variant_writes_validated_bytes_not_current_files() {
    let dir = tempdir();
    variant(dir.path());
    let storage = storage();
    let files = validate_variant(dir.path(), &storage).unwrap_or_else(|e| panic!("{e}"));
    put(dir.path(), "instructions/design.md", "Changed after validation.\n");
    let into = tempdir();
    let target = into.path().join("copy");
    copy_variant(&files, &target, &storage).unwrap_or_else(|e| panic!("{e}"));
    let copied = fs::read_to_string(target.join("instructions/design.md")).unwrap_or_else(|e| panic!("read: {e}"));
    assert_that!(copied.as_str()).is_equal_to("Design well.\n");
}

#[test]
fn variant_hash_is_order_independent() {
    let (a, b) = (tempdir(), tempdir());
    put(a.path(), "instructions/a.md", "A");
    put(a.path(), "instructions/b.md", "B");
    put(b.path(), "instructions/b.md", "B");
    put(b.path(), "instructions/a.md", "A");
    let storage = storage();
    let hash = |d: &Path| variant_hash(&validate_variant(d, &storage).unwrap_or_else(|e| panic!("{e}")));
    assert_that!(hash(a.path())).is_equal_to(hash(b.path()));
}

#[test]
fn variant_hash_changes_with_content() {
    let (a, b) = (tempdir(), tempdir());
    put(a.path(), "instructions/a.md", "A");
    put(b.path(), "instructions/a.md", "A2");
    let storage = storage();
    let hash = |d: &Path| variant_hash(&validate_variant(d, &storage).unwrap_or_else(|e| panic!("{e}")));
    assert_that!(hash(a.path())).is_not_equal_to(hash(b.path()));
}

#[test]
fn variant_hash_moving_bytes_between_name_and_content_changes_it() {
    let (a, b) = (tempdir(), tempdir());
    put(a.path(), "instructions/ab.md", "c");
    put(b.path(), "instructions/a.md", "bc");
    let storage = storage();
    let hash = |d: &Path| variant_hash(&validate_variant(d, &storage).unwrap_or_else(|e| panic!("{e}")));
    assert_that!(hash(a.path())).is_not_equal_to(hash(b.path()));
}
