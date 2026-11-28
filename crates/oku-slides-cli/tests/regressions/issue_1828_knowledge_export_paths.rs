//! t-1828: a forged PDF's knowledge paths never take a file out of `knowledge/`.
//!
//! The paths are repaired on read (`/recovered/…`, lower case, no dot-led name, collisions
//! numbered from 2), and the export writes each one under `<out>/knowledge/` only.

use std::path::Path;

use speculoos::prelude::*;

use crate::common::{FIXTURE, files, oku_slides, workdir};

#[test]
fn open_out_forged_paths_stay_inside_knowledge() {
    let dir = workdir("forged-paths");
    let forged = ["/../x.md", "/a/.hidden.md", "/con.md", "/UP.md", "/same.md", "/same.md"];
    let mut deck: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(FIXTURE).unwrap()).unwrap();
    let knowledge: serde_json::Map<String, serde_json::Value> = forged
        .iter()
        .zip(1u8..)
        .map(|(path, n)| (format!("{n:032x}"), serde_json::json!({ "path": path, "text": format!("text {n}") })))
        .collect();
    deck["knowledge"] = knowledge.into();
    let json = dir.join("deck.json");
    std::fs::write(&json, deck.to_string()).unwrap();
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = oku_slides(&dir, "en").arg("save").arg(&json).arg(&pdf).output().unwrap();
    assert_that!(saved.status.success()).is_true();

    let out = dir.join("out");
    let opened = oku_slides(&dir, "en").arg("open").arg(&pdf).arg("--out").arg(&out).output().unwrap();
    assert_that!(opened.status.success()).is_true();

    let knowledge = out.join("knowledge");
    let mut written = Vec::new();
    files(&knowledge, &mut written);
    let names: Vec<String> =
        written.iter().map(|p| p.strip_prefix(&knowledge).unwrap().to_string_lossy().into_owned()).collect();
    assert_that!(names.len()).is_equal_to(7);
    assert_that!(written.iter().all(|p| p.starts_with(&knowledge))).is_true();
    assert_that!(names.iter().all(|n| n.split('/').all(|part| !part.starts_with('.')))).is_true();
    assert_that!(names.iter().filter(|n| n.starts_with("recovered/")).count()).is_equal_to(4);
    for lost in ["UP.md", "up.md", "con.md"] {
        assert_that!(knowledge.join(lost).exists()).is_false();
    }
    assert_that!(names).contains("same.md".to_owned());
    assert_that!(Path::new(&knowledge).join("same-2.md").exists()).is_true();
    assert_that!(out.join("x.md").exists()).is_false();
}
