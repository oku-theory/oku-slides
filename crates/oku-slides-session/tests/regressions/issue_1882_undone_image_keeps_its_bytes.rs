//! t-1882: the bytes of an image added then undone stay in the deck's assets: a redo, a tag, a
//! history version and a saved file still cite them. Only an apply failing before its replica
//! write takes them back: those cases need the crate's test failpoints, so they are unit tests
//! (`add_images_tests`, `carried_assets_tests`, `layout_examples_tests`).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use oku_slides_session::Session;
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{Isolated, data_dir, fixture_path, ok, req, session, session_in};
use crate::workspace_support::png;

/// The roadmap with one image dropped on `s-libre` (`add_images`); the image's asset id.
fn dropped() -> (Isolated, String) {
    let mut s = session();
    ok(s.open(&fixture_path()));
    let bytes = png();
    let id = oku_slides_core::asset_id(&bytes);
    let element = json!({
        "id": "e-drop", "kind": "base/image", "frame": { "x": 0, "y": 0, "w": 400, "h": 300 },
        "params": { "asset": id },
    });
    let ops = json!([{
        "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
        "element": element,
    }]);
    let images = [STANDARD.encode(&bytes)];
    ok(s.handle(req(json!({ "cmd": "add_images", "label": "image", "images": images, "ops": ops }))));
    assert_that!((shows_image(&s), holds(&s, &id))).is_equal_to((true, true));
    (s, id)
}

/// Whether the deck `s` shows holds the dropped image.
fn shows_image(s: &Session) -> bool {
    let deck = s.sources_for_tests().deck();
    deck.slides.iter().any(|slide| slide.locate("e-drop").is_some())
}

/// Whether the bundle of `s` holds the asset `id`.
fn holds(s: &Session, id: &str) -> bool {
    s.sources_for_tests().assets.contains_key(id)
}

#[test]
fn issue_1882_undo_then_redo_brings_the_image_back_with_its_bytes() {
    let (mut s, id) = dropped();
    ok(s.handle(req(json!({ "cmd": "undo" }))));
    assert_that!((shows_image(&s), holds(&s, &id))).is_equal_to((false, true));
    ok(s.handle(req(json!({ "cmd": "redo" }))));
    assert_that!((shows_image(&s), holds(&s, &id))).is_equal_to((true, true));
}

#[test]
fn issue_1882_undo_then_save_keeps_the_bytes_in_the_reopened_file() {
    let (mut s, id) = dropped();
    ok(s.handle(req(json!({ "cmd": "undo" }))));
    let path = s.data().join("annule.oku-slides.pdf");
    ok(s.save(Some(&path)));
    let data = data_dir();
    let mut reopened = session_in(data.as_ref());
    ok(reopened.open(&path));
    assert_that!((shows_image(&reopened), holds(&reopened, &id))).is_equal_to((false, true));
}

#[test]
fn issue_1882_tag_then_undo_keeps_the_bytes_the_tag_cites() {
    let (mut s, id) = dropped();
    ok(s.handle(req(json!({ "cmd": "apply", "label": "tag", "ops": [{ "op": "tag_version", "name": "T1" }] }))));
    ok(s.handle(req(json!({ "cmd": "undo" }))));
    // The tag's step undone first: the image is still shown.
    assert_that!((shows_image(&s), holds(&s, &id))).is_equal_to((true, true));
    ok(s.handle(req(json!({ "cmd": "undo" }))));
    assert_that!((shows_image(&s), holds(&s, &id))).is_equal_to((false, true));
}

#[test]
fn issue_1882_history_version_with_the_image_keeps_its_bytes() {
    let (mut s, id) = dropped();
    ok(s.handle(req(json!({ "cmd": "undo" }))));
    ok(s.handle(req(json!({ "cmd": "history_open" }))));
    let versions: Value = ok(serde_json::from_str(&ok(s.handle(req(json!({ "cmd": "history_versions" }))))));
    let versions = versions.as_array().map(Vec::as_slice).unwrap_or_default();
    let index = versions.iter().position(|v| v["label"] == json!("image"));
    let Some(index) = index else { panic!("no version labelled image: {versions:?}") };
    ok(s.handle(req(json!({ "cmd": "history_seek", "index": index }))));
    assert_that!((shows_image(&s), holds(&s, &id))).is_equal_to((true, true));
}
