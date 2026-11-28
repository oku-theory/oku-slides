//! `oku-slides open --out` writes the deck's knowledge base as an OKF bundle in `knowledge/`.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

mod common;

use std::path::{Path, PathBuf};
use std::process::Output;

use common::{FIXTURE, files, oku_slides, workdir};
use oku_slides_core::{ROOT_INDEX, asset_id};
use speculoos::prelude::*;

/// A PNG signature followed by filler: only its type is sniffed.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfiller";

/// The value of `result`, or the test fails with `what` and the error.
fn ok<T, E: std::fmt::Display>(what: &str, result: Result<T, E>) -> T {
    result.unwrap_or_else(|e| panic!("{what} : {e}"))
}

fn id(n: u8) -> String {
    format!("{n:032x}")
}

/// The roadmap deck holding `knowledge`, `(path, text)` pairs, saved with `assets` (their bytes)
/// in `dir/deck.oku-slides.pdf`.
fn saved(dir: &Path, knowledge: &[(&str, &str)], assets: &[&[u8]]) -> PathBuf {
    let mut deck: serde_json::Value =
        ok("fixture", serde_json::from_str(&ok("fixture", std::fs::read_to_string(FIXTURE))));
    let map: serde_json::Map<String, serde_json::Value> = knowledge
        .iter()
        .zip(1u8..)
        .map(|((path, text), n)| (id(n), serde_json::json!({ "path": path, "text": text })))
        .collect();
    deck["knowledge"] = map.into();
    let json = dir.join("deck.json");
    ok("deck.json", std::fs::write(&json, deck.to_string()));
    let folder = dir.join("assets-in");
    ok("assets folder", std::fs::create_dir_all(&folder));
    for (n, bytes) in assets.iter().enumerate() {
        ok("asset", std::fs::write(folder.join(format!("a{n}.bin")), bytes));
    }
    let pdf = dir.join("deck.oku-slides.pdf");
    let out = oku_slides(dir, "en").arg("save").arg(&json).arg(&pdf).arg("--assets").arg(&folder).output();
    let out = ok("save", out);
    assert_that!(out.status.success()).is_true();
    pdf
}

fn open(dir: &Path, pdf: &Path, out: &Path) -> Output {
    ok("open", oku_slides(dir, "en").arg("open").arg(pdf).arg("--out").arg(out).output())
}

fn hex_of(bytes: &[u8]) -> String {
    asset_id(bytes).trim_start_matches("sha256:").to_owned()
}

/// Every file under `dir` with its bytes, by path relative to `dir`.
fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut paths = Vec::new();
    files(dir, &mut paths);
    paths.sort();
    paths.into_iter().map(|p| (ok("prefix", p.strip_prefix(dir)).to_owned(), ok("read", std::fs::read(&p)))).collect()
}

#[test]
fn open_out_writes_knowledge_bundle() {
    let dir = workdir("knowledge");
    let hex = hex_of(PNG);
    let text = format!("# A\n\n![logo](/references/assets/{hex}.png)\n");
    let pdf = saved(&dir, &[("/topic/a.md", &text)], &[PNG]);
    let extract = dir.join("extract");
    let opened = open(&dir, &pdf, &extract);
    assert_that!(opened.status.success()).is_true();
    assert_that!(String::from_utf8_lossy(&opened.stdout).into_owned()).contains("knowledge: 2 files, 1 images");
    let knowledge = extract.join("knowledge");
    assert_that!(std::fs::read_to_string(knowledge.join("topic/a.md")).unwrap()).is_equal_to(text);
    assert_that!(std::fs::read_to_string(knowledge.join("index.md")).unwrap()).is_equal_to(ROOT_INDEX.to_owned());
    assert_that!(std::fs::read(knowledge.join(format!("references/assets/{hex}.png"))).unwrap())
        .is_equal_to(PNG.to_vec());
}

#[test]
fn open_out_without_knowledge_writes_no_folder() {
    let dir = workdir("knowledge-none");
    let pdf = saved(&dir, &[], &[]);
    let extract = dir.join("extract");
    assert_that!(open(&dir, &pdf, &extract).status.success()).is_true();
    assert_that!(extract.join("deck.json").exists()).is_true();
    assert_that!(extract.join("knowledge").exists()).is_false();
}

#[test]
fn open_out_twice_same_tree() {
    let dir = workdir("knowledge-twice");
    let hex = hex_of(PNG);
    let pdf =
        saved(&dir, &[("/b.md", &format!("![](/references/assets/{hex}.png)")), ("/a/c.md", "[b](../b.md)")], &[PNG]);
    let (first, second) = (dir.join("first"), dir.join("second"));
    assert_that!(open(&dir, &pdf, &first).status.success()).is_true();
    assert_that!(open(&dir, &pdf, &second).status.success()).is_true();
    let (a, b) = (tree(&first.join("knowledge")), tree(&second.join("knowledge")));
    assert_that!(a.len()).is_equal_to(4);
    assert_that!(a == b).is_true();
}

#[test]
fn open_out_broken_link_warned_with_code() {
    let dir = workdir("knowledge-broken");
    let pdf = saved(&dir, &[("/topic/a.md", "[gone](/topic/gone.md)")], &[]);
    let extract = dir.join("extract");
    let opened = open(&dir, &pdf, &extract);
    assert_that!(opened.status.success()).is_true();
    let stderr = String::from_utf8_lossy(&opened.stderr).into_owned();
    assert_that!(stderr).contains("/topic/gone.md");
    assert_that!(stderr).contains("links to /topic/gone.md");
    assert_that!(stderr).contains("issue-knowledge-link-broken");
    assert_that!(extract.join("knowledge/topic/a.md").exists()).is_true();
}

#[test]
fn open_out_unapproved_files_exported() {
    // A fresh data dir holds no approvals: every text is written all the same.
    let dir = workdir("knowledge-unapproved");
    let pdf = saved(&dir, &[("/a.md", "one"), ("/b.md", "two")], &[]);
    let extract = dir.join("extract");
    assert_that!(open(&dir, &pdf, &extract).status.success()).is_true();
    assert_that!(std::fs::read_to_string(extract.join("knowledge/a.md")).unwrap()).is_equal_to("one".to_owned());
    assert_that!(std::fs::read_to_string(extract.join("knowledge/b.md")).unwrap()).is_equal_to("two".to_owned());
}

/// A one-slide deck JSON holding `knowledge`, `(id, path, text)` triples, in `dir/deck.json`.
fn json_deck(dir: &Path, knowledge: &[(&str, &str, &str)]) -> PathBuf {
    let map: serde_json::Map<String, serde_json::Value> = knowledge
        .iter()
        .map(|(id, path, text)| ((*id).to_owned(), serde_json::json!({ "path": path, "text": text })))
        .collect();
    let deck = serde_json::json!({ "slides": [{ "id": "s", "kind": "essentiel/title" }], "knowledge": map });
    let json = dir.join("deck.json");
    ok("deck.json", std::fs::write(&json, deck.to_string()));
    json
}

fn check(dir: &Path, lang: &str, deck: &Path) -> Output {
    ok("check", oku_slides(dir, lang).arg("check").arg(deck).output())
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn check_json_knowledge_repairs_reported_with_codes() {
    let dir = workdir("knowledge-check-repairs");
    let note = "---\ntype: note\n---\nbody";
    let deck = json_deck(
        &dir,
        &[
            ("XYZ", "/a.md", note),
            (&id(1), "/UP.md", note),
            (&id(2), "/same.md", note),
            (&id(3), "/same.md", note),
            (&id(4), "/plain.md", "no frontmatter"),
        ],
    );
    let out = check(&dir, "en", &deck);
    assert_that!(out.status.success()).is_true();
    let stderr = stderr_of(&out);
    for code in [
        "issue-knowledge-unreadable",
        "issue-knowledge-path-invalid",
        "issue-knowledge-path-collision",
        "issue-knowledge-invalid",
    ] {
        assert_that!(stderr.clone()).contains(code);
    }
    assert_that!(String::from_utf8_lossy(&out.stdout).into_owned()).does_not_contain("valid deck");
}

#[test]
fn check_pdf_reads_and_reports_knowledge() {
    let dir = workdir("knowledge-check-pdf");
    let json = json_deck(&dir, &[(&id(1), "/a.md", "---\ntype: note\n---\n[gone](/gone.md)")]);
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = ok("save", oku_slides(&dir, "en").arg("save").arg(&json).arg(&pdf).output());
    assert_that!(saved.status.success()).is_true();
    let out = check(&dir, "en", &pdf);
    assert_that!(out.status.success()).is_true();
    assert_that!(String::from_utf8_lossy(&out.stdout).into_owned()).contains("valid deck: 1 slides");
    assert_that!(stderr_of(&out)).contains("issue-knowledge-link-broken");
}

#[test]
fn check_broken_link_alone_keeps_valid() {
    let dir = workdir("knowledge-check-link");
    let deck = json_deck(&dir, &[(&id(1), "/a.md", "---\ntype: note\n---\n[gone](/gone.md)")]);
    let out = check(&dir, "en", &deck);
    assert_that!(out.status.success()).is_true();
    assert_that!(String::from_utf8_lossy(&out.stdout).into_owned()).contains("valid deck: 1 slides");
    assert_that!(stderr_of(&out)).contains("issue-knowledge-link-broken");
}

#[test]
fn check_issue_line_localized_fr_keeps_code() {
    let dir = workdir("knowledge-check-fr");
    let deck = json_deck(&dir, &[(&id(1), "/UP.md", "---\ntype: note\n---\nbody")]);
    let out = check(&dir, "fr", &deck);
    assert_that!(stderr_of(&out)).contains("problème issue-knowledge-path-invalid :");
}

#[test]
fn check_json_image_of_a_missing_asset_warned_with_its_reason() {
    let dir = workdir("knowledge-check-asset-missing");
    let target = format!("/references/assets/{}.png", hex_of(PNG));
    let text = format!("---\ntype: note\n---\n![x]({target})");
    let deck = json_deck(&dir, &[(&id(1), "/a.md", &text)]);
    let out = check(&dir, "en", &deck);
    assert_that!(out.status.success()).is_true();
    let stderr = stderr_of(&out);
    assert_that!(stderr.clone()).contains("issue issue-knowledge-link-broken");
    // The message shortens a long target: its folder is enough to tell the image.
    assert_that!(stderr.clone()).contains("/a.md links to /references/assets/");
    assert_that!(stderr).contains("(asset missing from the deck)");
}
