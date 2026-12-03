use oku_slides_platform::storage::Storage;
use speculoos::prelude::*;

use super::{MemoryError, load, save};
use crate::session_model::{ModelValue, Remembered, RememberedModels};

fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

fn remembered() -> Remembered {
    let models = vec![
        ModelValue { id: "fast".into(), name: "Fast".into(), description: Some("quick".into()) },
        ModelValue { id: "deep".into(), name: "Deep".into(), description: None },
    ];
    [("codex".to_owned(), RememberedModels { agent: "fp".into(), models })].into()
}

#[test]
fn load_after_save_returns_the_saved_models() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("agent-models.json");
    save(&storage(), &file, &remembered()).unwrap();
    assert_that!(load(&storage(), &file).unwrap()).is_equal_to(remembered());
}

#[test]
fn load_without_a_file_returns_nothing_remembered() {
    let dir = tempfile::tempdir().unwrap();
    assert_that!(load(&storage(), &dir.path().join("agent-models.json")).unwrap().is_empty()).is_true();
}

#[test]
fn load_malformed_file_is_a_parse_error() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("agent-models.json");
    std::fs::write(&file, "{ not json").unwrap();
    assert_that!(matches!(load(&storage(), &file), Err(MemoryError::Parse { .. }))).is_true();
}

#[test]
fn load_file_over_the_limit_is_a_read_error() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("agent-models.json");
    std::fs::write(&file, vec![b' '; usize::try_from(super::MAX_BYTES).unwrap() + 1]).unwrap();
    assert_that!(matches!(load(&storage(), &file), Err(MemoryError::Read { .. }))).is_true();
}
