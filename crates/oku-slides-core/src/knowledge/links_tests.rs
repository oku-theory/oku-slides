use std::collections::BTreeMap;

use oku_slides_i18n::{Localize, Localizer, Message};
use pulldown_cmark::{Event, Parser, Tag};
use rstest::rstest;
use speculoos::prelude::*;

use super::*;
use crate::knowledge::okf_bundle;
use crate::knowledge::test_support::{HEX, PNG, SVG, assets, knowledge};

/// The broken links of the files `(id, path, text)`, the deck holding `deck_assets`.
fn broken(files: &[(&str, &str, &str)], deck_assets: &BTreeMap<String, Vec<u8>>) -> Vec<Issue> {
    let knowledge = knowledge(files);
    let bundle = okf_bundle(&knowledge, deck_assets).expect("bundle");
    broken_links(&knowledge, &bundle)
}

fn issue(path: &str, target: &str, reason: &str) -> Issue {
    Issue::knowledge_link_broken(path, target, reason)
}

#[rstest]
#[case::javascript("javascript:x")]
#[case::mixed_case_scheme("JaVaScRiPt:x")]
#[case::blank_in_scheme("java\tscript:x")]
#[case::web("https://e/x.md")]
#[case::mail("mailto:a@b")]
#[case::protocol_relative("//evil/x.md")]
#[case::unc("\\\\host\\x.md")]
#[case::encoded_dots("%2e%2e/x.md")]
#[case::encoded_slash("a%2fb.md")]
#[case::encoded_nul("a%00.md")]
#[case::malformed_escape("%zz.md")]
#[case::climb_above_root("/../../x.md")]
fn broken_links_inert_or_external_never_reported(#[case] target: &str) {
    let text = format!("[l](<{target}>) ![i](<{target}>)");
    // Both parse as a link and an image with that destination, so the case is not vacuous.
    let dests: Vec<String> = Parser::new(&text)
        .filter_map(|event| match event {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => Some(dest_url.to_string()),
            _ => None,
        })
        .collect();
    assert_that!(dests.len()).is_equal_to(2);
    assert_that!(broken(&[("1", "/t/a.md", &text)], &BTreeMap::new())).is_empty();
}

#[rstest]
#[case::sibling("b.md", "/t/b.md")]
#[case::parent("../c.md", "/c.md")]
#[case::absolute("/d.md", "/d.md")]
#[case::fragment_cut("./e.md#x", "/t/e.md")]
#[case::percent_decoded("f%20g.md", "/t/f g.md")]
fn broken_links_resolved_target_reported_when_absent(#[case] target: &str, #[case] resolved: &str) {
    let text = format!("[l]({target})");
    assert_that!(broken(&[("1", "/t/a.md", &text)], &BTreeMap::new()))
        .is_equal_to(vec![issue("/t/a.md", resolved, "missing")]);
}

#[test]
fn broken_links_existing_file_or_root_index_not_reported() {
    let text = "[i](/index.md) [s](#top) [q](?a) [b](b.md)";
    assert_that!(broken(&[("1", "/t/a.md", text), ("2", "/t/b.md", "b")], &BTreeMap::new())).is_empty();
}

#[test]
fn broken_links_link_to_written_asset_not_reported() {
    let text = format!("![x](/references/assets/{HEX}.png) [x](/references/assets/{HEX}.png)");
    assert_that!(broken(&[("1", "/a.md", &text)], &assets(PNG))).is_empty();
}

#[test]
fn broken_links_left_out_image_reports_its_reason() {
    let text = format!("![x](/references/assets/{HEX}.png)");
    let target = format!("/references/assets/{HEX}.png");
    assert_that!(broken(&[("1", "/a.md", &text)], &assets(SVG))).is_equal_to(vec![issue(
        "/a.md",
        &target,
        "not-image",
    )]);
    assert_that!(broken(&[("1", "/a.md", &text)], &BTreeMap::new())).is_equal_to(vec![issue(
        "/a.md",
        &target,
        "asset-missing",
    )]);
}

#[test]
fn broken_links_reference_definition_and_autolink_resolved() {
    let text = "[x][r]\n\n[r]: gone.md\n\n<gone2.md> <a@b.c>\n";
    assert_that!(broken(&[("1", "/a.md", text)], &BTreeMap::new()))
        .is_equal_to(vec![issue("/a.md", "/gone.md", "missing")]);
}

#[test]
fn broken_links_frontmatter_link_ignored() {
    let text = "---\ntype: Note\nsee: \"[x](gone.md)\"\n---\nbody\n";
    assert_that!(broken(&[("1", "/a.md", text)], &BTreeMap::new())).is_empty();
}

#[test]
fn broken_links_duplicate_target_reported_once_sorted() {
    let files = [("1", "/z.md", "[a](y.md) [b](x.md) [c](y.md)"), ("2", "/b.md", "[a](q.md) [b](p.md) [c](p.md)")];
    assert_that!(broken(&files, &BTreeMap::new())).is_equal_to(vec![
        issue("/b.md", "/p.md", "missing"),
        issue("/b.md", "/q.md", "missing"),
        issue("/z.md", "/x.md", "missing"),
        issue("/z.md", "/y.md", "missing"),
    ]);
}

#[test]
fn knowledge_link_broken_localized_fr() {
    let fr = Localizer::new(Some("fr"));
    let issue = issue("/a.md", "/gone.md", "missing");
    assert_that!(issue.message.id()).is_equal_to("issue-knowledge-link-broken");
    let shown = issue.localize(&fr);
    assert_that!(shown.contains("/gone.md")).is_true();
    assert_that!(shown.contains("pointe vers")).is_true();
}

#[rstest]
#[case::missing("missing", None)]
#[case::not_image("not-image", Some("(pas une image)"))]
#[case::asset_missing("asset-missing", Some("(asset absent du deck)"))]
fn knowledge_link_broken_carries_its_args_and_is_localized_fr(#[case] reason: &str, #[case] said: Option<&str>) {
    let issue = issue("/a.md", "/b.png", reason);
    let expected =
        Message::new("issue-knowledge-link-broken").arg("path", "/a.md").arg("target", "/b.png").arg("reason", reason);
    assert_that!(issue.message).is_equal_to(&expected);
    let shown = issue.localize(&Localizer::new(Some("fr")));
    let reasons = ["(pas une image)", "(asset absent du deck)"];
    let named: Vec<&str> = reasons.into_iter().filter(|text| shown.contains(text)).collect();
    assert_that!(named).is_equal_to(said.into_iter().collect::<Vec<_>>());
}

#[test]
fn broken_links_plain_link_to_left_out_path_takes_its_reason() {
    let target = format!("/references/assets/{HEX}.png");
    let text = format!("![x]({target})\n\n[x]({target})");
    let plain = format!("[x]({target})");
    // The image puts the path in `left_out`; the other file links to it with a plain link only.
    let issues = broken(&[("1", "/a.md", &text), ("2", "/b.md", &plain)], &assets(SVG));
    assert_that!(issues).is_equal_to(vec![issue("/a.md", &target, "not-image"), issue("/b.md", &target, "not-image")]);
}

#[rstest]
#[case::root("/", "/")]
#[case::current_dir("./", "/t")]
#[case::sub_dir("sub/", "/t/sub")]
fn broken_links_folder_target_reported_missing(#[case] target: &str, #[case] resolved: &str) {
    // As the UI's `resolveLink`: a folder resolves to a path, which names no file of the bundle.
    let text = format!("[l]({target})");
    assert_that!(broken(&[("1", "/t/a.md", &text)], &BTreeMap::new()))
        .is_equal_to(vec![issue("/t/a.md", resolved, "missing")]);
}
