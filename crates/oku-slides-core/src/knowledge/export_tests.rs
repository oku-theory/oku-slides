use std::collections::BTreeMap;

use rstest::rstest;
use speculoos::prelude::*;

use super::*;
use crate::error::SourcesErrorKind;
use crate::knowledge::check_text;
use crate::knowledge::test_support::{GIF, HEX, JPEG, PNG, SVG, assets, knowledge};

fn path(text: &str) -> KnowledgePath {
    KnowledgePath::parse(text).expect("a valid test path")
}

fn keys(bundle: &OkfBundle) -> Vec<&str> {
    bundle.files.keys().map(KnowledgePath::as_str).collect()
}

#[test]
fn okf_bundle_empty_knowledge_no_files() {
    let bundle = okf_bundle(&BTreeMap::new(), &assets(PNG)).expect("bundle");
    assert_that!(bundle.files).is_equal_to(BTreeMap::new());
    assert_that!(bundle.left_out).is_equal_to(BTreeMap::new());
}

#[test]
fn okf_bundle_without_root_index_adds_okf_version() {
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", "a")]), &BTreeMap::new()).expect("bundle");
    assert_that!(keys(&bundle)).is_equal_to(vec!["/a.md", "/index.md"]);
    assert_that!(bundle.files[&path("/index.md")].as_slice()).is_equal_to(ROOT_INDEX.as_bytes());
    assert_that!(ROOT_INDEX.contains(&format!("okf_version: \"{OKF_VERSION}\""))).is_true();
    assert_that!(check_text(&path("/index.md"), ROOT_INDEX)).is_ok();
}

#[test]
fn okf_bundle_agent_root_index_kept_verbatim() {
    let text = "---\ntitle: X\n---\nhome\n";
    let bundle = okf_bundle(&knowledge(&[("1", "/index.md", text)]), &BTreeMap::new()).expect("bundle");
    assert_that!(keys(&bundle)).is_equal_to(vec!["/index.md"]);
    assert_that!(bundle.files[&path("/index.md")].as_slice()).is_equal_to(text.as_bytes());
}

#[test]
fn okf_bundle_texts_byte_for_byte() {
    let text = "\u{feff}---\r\ntype: Note\r\n---\r\nÉté, 夏, 🌞\r\n";
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", text)]), &BTreeMap::new()).expect("bundle");
    assert_that!(bundle.files[&path("/a.md")].as_slice()).is_equal_to(text.as_bytes());
}

#[test]
fn okf_bundle_cited_png_written_at_cited_path() {
    let text = format!("![x](../references/assets/{HEX}.png)");
    let bundle = okf_bundle(&knowledge(&[("1", "/topic/a.md", &text)]), &assets(PNG)).expect("bundle");
    let at = path(&format!("/references/assets/{HEX}.png"));
    assert_that!(bundle.files.get(&at).map(Vec::as_slice)).is_equal_to(Some(PNG));
    assert_that!(bundle.left_out).is_equal_to(BTreeMap::new());
}

#[test]
fn okf_bundle_one_asset_two_extensions_both_written() {
    let text = format!("![x](/references/assets/{HEX}.jpg) ![y](/references/assets/{HEX}.jpeg)");
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", &text)]), &assets(JPEG)).expect("bundle");
    for ext in ["jpg", "jpeg"] {
        let at = path(&format!("/references/assets/{HEX}.{ext}"));
        assert_that!(bundle.files.get(&at).map(Vec::as_slice)).named(ext).is_equal_to(Some(JPEG));
    }
}

#[test]
fn okf_bundle_svg_named_png_left_out_not_image() {
    let text = format!("![x](/references/assets/{HEX}.png)");
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", &text)]), &assets(SVG)).expect("bundle");
    let at = path(&format!("/references/assets/{HEX}.png"));
    assert_that!(bundle.files.contains_key(&at)).is_false();
    assert_that!(bundle.left_out).is_equal_to(BTreeMap::from([(at, LeftOut::NotImage)]));
}

#[test]
fn okf_bundle_absent_asset_left_out_missing() {
    let text = format!("![x](/references/assets/{HEX}.png)");
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", &text)]), &BTreeMap::new()).expect("bundle");
    let at = path(&format!("/references/assets/{HEX}.png"));
    assert_that!(bundle.files.contains_key(&at)).is_false();
    assert_that!(bundle.left_out).is_equal_to(BTreeMap::from([(at, LeftOut::Missing)]));
}

#[test]
fn okf_bundle_uncited_asset_not_written() {
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", "no image")]), &assets(PNG)).expect("bundle");
    assert_that!(keys(&bundle)).is_equal_to(vec!["/a.md", "/index.md"]);
}

#[test]
fn okf_bundle_invalid_text_path_fails_bad_name() {
    let err = okf_bundle(&knowledge(&[("1", "/A.md", "a")]), &BTreeMap::new()).expect_err("an invalid path");
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::BadName);
}

#[test]
fn okf_bundle_same_input_equal_output() {
    let text = format!("![x](/references/assets/{HEX}.png)");
    let files = knowledge(&[("2", "/z.md", "z"), ("1", "/b/a.md", &text), ("3", "/a.md", "a")]);
    let first = okf_bundle(&files, &assets(PNG)).expect("bundle");
    let second = okf_bundle(&files, &assets(PNG)).expect("bundle");
    assert_that!(first).is_equal_to(&second);
    let mut sorted = keys(&first);
    sorted.sort_unstable();
    assert_that!(keys(&first)).is_equal_to(sorted);
}

#[test]
fn left_out_key_names_each_reason() {
    assert_that!([LeftOut::Missing.key(), LeftOut::NotImage.key()]).is_equal_to(["asset-missing", "not-image"]);
}

#[test]
fn okf_bundle_two_texts_on_one_path_fail_bad_name() {
    let files = knowledge(&[("1", "/a.md", "a"), ("2", "/a.md", "b")]);
    let err = okf_bundle(&files, &BTreeMap::new()).expect_err("a duplicate path");
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::BadName);
}

#[test]
fn okf_bundle_image_cited_on_a_text_path_keeps_the_text() {
    let at = format!("/references/assets/{HEX}.md");
    let text = format!("![x]({at})");
    let files = knowledge(&[("1", "/a.md", &text), ("2", &at, "kept")]);
    let bundle = okf_bundle(&files, &assets(PNG)).expect("bundle");
    assert_that!(bundle.files[&path(&at)].as_slice()).is_equal_to(b"kept".as_slice());
    assert_that!(bundle.left_out).is_equal_to(BTreeMap::new());
}

#[rstest]
#[case::gif_as_html(GIF, "html")]
#[case::gif_as_js(GIF, "js")]
#[case::gif_as_svg(GIF, "svg")]
#[case::gif_as_md(GIF, "md")]
#[case::png_as_jpg(PNG, "jpg")]
#[case::jpeg_as_png(JPEG, "png")]
fn okf_bundle_extension_not_of_the_sniffed_raster_left_out_not_image(#[case] bytes: &[u8], #[case] ext: &str) {
    let at = format!("/references/assets/{HEX}.{ext}");
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", &format!("![x]({at})"))]), &assets(bytes)).expect("bundle");
    assert_that!(bundle.files.contains_key(&path(&at))).is_false();
    assert_that!(bundle.left_out).is_equal_to(BTreeMap::from([(path(&at), LeftOut::NotImage)]));
}

#[rstest]
#[case::png(PNG, "png")]
#[case::jpeg_as_jpg(JPEG, "jpg")]
#[case::jpeg_as_jpeg(JPEG, "jpeg")]
#[case::gif(GIF, "gif")]
fn okf_bundle_extension_of_the_sniffed_raster_written(#[case] bytes: &[u8], #[case] ext: &str) {
    let at = format!("/references/assets/{HEX}.{ext}");
    let bundle = okf_bundle(&knowledge(&[("1", "/a.md", &format!("![x]({at})"))]), &assets(bytes)).expect("bundle");
    assert_that!(bundle.files.get(&path(&at)).map(Vec::as_slice)).is_equal_to(Some(bytes));
    assert_that!(bundle.left_out).is_equal_to(BTreeMap::new());
}

#[test]
fn okf_bundle_text_under_a_text_path_fails_bad_name() {
    let files = knowledge(&[("1", "/a.md", "a"), ("2", "/a.md/b.md", "b")]);
    let err = okf_bundle(&files, &BTreeMap::new()).expect_err("a file under a file");
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::BadName);
}

#[rstest]
#[case::written(PNG)]
#[case::left_out(SVG)]
fn okf_bundle_text_under_a_cited_image_fails_bad_name(#[case] bytes: &[u8]) {
    let image = format!("/references/assets/{HEX}.png");
    let under = format!("{image}/x.md");
    let files = knowledge(&[("1", "/a.md", &format!("![x]({image})")), ("2", &under, "x")]);
    let err = okf_bundle(&files, &assets(bytes)).expect_err("a text under an image");
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::BadName);
}

#[test]
fn okf_bundle_sibling_sorting_between_folder_and_file_no_clash() {
    // `/a.md-x.md` and `/a.md.d/…` sort between `/a.md` and `/a.md/`: none is under `/a.md`.
    let files = knowledge(&[("1", "/a.md", "a"), ("2", "/a.md-x.md", "b"), ("3", "/a.md.d/c.md", "c")]);
    assert_that!(okf_bundle(&files, &BTreeMap::new())).is_ok();
}
