//! t-1848: `save` left a base a tag pins out of the file when the data store lacked it, and
//! only logged it in English. It now warns in the user's language, naming the file and the tags.

use std::process::Output;

use speculoos::prelude::*;

use crate::common::{assert_success, oku_slides, workdir};

/// A base id no store of the test holds.
const LOST: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn run(cmd: &mut std::process::Command) -> Output {
    cmd.output().unwrap_or_else(|e| panic!("oku-slides does not start: {e}"))
}

#[test]
fn issue_1848_cli_save_warns_a_tag_base_left_out() {
    let dir = workdir("issue-1848");
    let slides = serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT,
        "params": { "title": "T" } }]);
    let tag = serde_json::json!({ "name": "T1", "date": "2026-11-28T10:00:00Z", "frontier": "0a0b", "bases": [LOST] });
    let json = serde_json::json!({ "version": oku_slides_core::DECK_VERSION, "slides": slides, "tags": { "t1": tag } });
    let deck = dir.join("deck.json");
    std::fs::write(&deck, serde_json::to_vec(&json).unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or_else(|e| panic!("{e}"));
    let pdf = dir.join("deck.oku-slides.pdf");

    let out = run(oku_slides(&dir, "fr").arg("save").arg(&deck).arg(&pdf));

    assert_success("save", &out, &[]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_that!(stderr).contains("enregistré sans les données des versions étiquetées T1");
    assert_that!(stderr).contains(pdf.display().to_string().as_str());
}
