use std::collections::BTreeMap;
use std::path::Path;

use oku_slides_core::{KnowledgePath, LeftOut, OkfBundle};
use speculoos::prelude::*;

use super::{counts, target};

fn path(text: &str) -> KnowledgePath {
    KnowledgePath::parse(text).unwrap()
}

#[test]
fn target_absolute_path_joined_under_knowledge() {
    assert_that!(target(Path::new("out"), &path("/topic/a.md")))
        .is_equal_to(Path::new("out/knowledge/topic/a.md").to_owned());
}

#[test]
fn counts_images_apart_from_texts() {
    let hex = "a".repeat(64);
    let files = BTreeMap::from([
        (path("/index.md"), Vec::new()),
        (path("/topic/a.md"), Vec::new()),
        (path(&format!("/references/assets/{hex}.png")), Vec::new()),
    ]);
    let bundle = OkfBundle { files, left_out: BTreeMap::<KnowledgePath, LeftOut>::new() };
    assert_that!(counts(&bundle)).is_equal_to((2, 1));
}

#[test]
fn counts_text_under_the_assets_folder_as_a_text() {
    let files = BTreeMap::from([(path("/references/assets/notes.md"), Vec::new())]);
    let bundle = OkfBundle { files, left_out: BTreeMap::<KnowledgePath, LeftOut>::new() };
    assert_that!(counts(&bundle)).is_equal_to((1, 0));
}
