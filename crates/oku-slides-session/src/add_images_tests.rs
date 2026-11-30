use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use oku_slides_core::Op;
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::json;
use speculoos::prelude::*;

use crate::agent::base64_len;
use crate::request_cap::ADD_IMAGES_BYTES;
use crate::test_support::{fresh_dir, png, session, session_on, session_with, settings_on};
use crate::{Request, Session, SessionErrorKind};

/// A session with `[paste]` set by `edit`; the guard of its data folder.
fn session_pasting(edit: impl FnOnce(&mut oku_slides_platform::config::PasteSettings)) -> (tempfile::TempDir, Session) {
    let data = fresh_dir("oku-slides-add-images-");
    let mut settings = settings_on(data.path());
    edit(&mut settings.paste);
    let s = session_with(settings);
    (data, s)
}

/// A minimal PDF header, enough for the magic sniff.
const PDF: &[u8] = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n1 0 obj\n<<>>\nendobj\n";

/// The op adding an image `id` citing `asset` to `slide` (roadmap.json).
fn add_image(slide: &str, id: &str, asset: &str) -> Op {
    serde_json::from_value(json!({
        "op": "add_element", "slot": { "owner": { "slide": slide }, "param": "elements" },
        "element": { "id": id, "kind": "base/image", "frame": { "x": 0, "y": 0, "w": 400, "h": 300 }, "params": { "asset": asset } }
    }))
    .unwrap()
}

/// Whether the deck of `s` holds element `id` on `s-libre`.
fn has_element(s: &Session, id: &str) -> bool {
    let slide = s.doc.sources.deck().slides.iter().find(|x| x.id == "s-libre").unwrap();
    slide.locate(id).is_some()
}

#[test]
fn add_images_png_adds_asset_and_element_in_one_undo_step() {
    let mut s = session();
    let bytes = png(4, 4, 1);
    let id = oku_slides_core::asset_id(&bytes);
    // As the interface sends it (`api.ts`).
    let req: Request = serde_json::from_value(json!({
        "cmd": "add_images", "label": "image", "images": [STANDARD.encode(&bytes)],
        "ops": [add_image("s-libre", "e-drop", &id)],
    }))
    .unwrap();
    s.handle(req).unwrap();
    assert_that!((s.doc.sources.assets.contains_key(&id), has_element(&s, "e-drop"))).is_equal_to((true, true));
    s.handle(Request::Undo).unwrap();
    assert_that!(has_element(&s, "e-drop")).is_false();
    assert_that!(s.carried.is_empty()).is_true();
}

#[test]
fn add_images_uncited_image_leaves_no_asset() {
    let mut s = session();
    let bytes = png(4, 4, 2);
    let id = oku_slides_core::asset_id(&bytes);
    s.add_images("image", &[STANDARD.encode(&bytes)], Vec::new()).unwrap();
    assert_that!((s.doc.sources.assets.contains_key(&id), s.carried.is_empty())).is_equal_to((false, true));
}

#[test]
fn add_images_failed_apply_holds_nothing() {
    let mut s = session();
    let bytes = png(4, 4, 3);
    let id = oku_slides_core::asset_id(&bytes);
    let e = s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-absente", "e-drop", &id)]);
    assert_that!(e.is_err()).is_true();
    assert_that!((s.doc.sources.assets.contains_key(&id), s.carried.is_empty())).is_equal_to((false, true));
}

#[test]
fn add_images_failed_commit_leaves_no_asset() {
    let mut s = session();
    let bytes = png(4, 4, 4);
    let id = oku_slides_core::asset_id(&bytes);
    s.failpoints.sources_apply = true;
    let e = s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-libre", "e-drop", &id)]);
    assert_that!(e.is_err()).is_true();
    assert_that!((s.doc.sources.assets.contains_key(&id), s.carried.is_empty())).is_equal_to((false, true));
    s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-libre", "e-drop", &id)]).unwrap();
    assert_that!(s.doc.sources.assets.get(&id)).is_equal_to(Some(&bytes));
}

#[test]
fn add_images_failed_replica_write_keeps_the_asset() {
    let mut s = session();
    let bytes = png(4, 4, 5);
    let id = oku_slides_core::asset_id(&bytes);
    s.failpoints.replica_write = true;
    let e = s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-libre", "e-drop", &id)]);
    assert_that!(e.is_err()).is_true();
    assert_that!(s.doc.sources.assets.get(&id)).is_equal_to(Some(&bytes));
}

#[rstest]
#[case::svg(b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(), "session-add-image-unsupported")]
#[case::document(PDF.to_vec(), "session-add-image-unsupported")]
#[case::truncated_png(b"\x89PNG\r\n\x1a\n\0\0".to_vec(), "session-paste-unreadable")]
fn add_images_refused_bytes_say_why(#[case] bytes: Vec<u8>, #[case] key: &str) {
    let mut s = session();
    let e = s.add_images("image", &[STANDARD.encode(&bytes)], Vec::new()).unwrap_err();
    assert_that!((e.kind(), e.paste_reason_key())).is_equal_to((SessionErrorKind::Paste, Some(key)));
    let fr = Localizer::new(Some("fr"));
    assert_that!(e.localize(&fr)).is_equal_to(fr.tr(key));
    assert_that!(s.carried.is_empty()).is_true();
}

#[test]
fn add_images_invalid_base64_is_unreadable() {
    let mut s = session();
    let e = s.add_images("image", &["pas du base64 !".to_owned()], Vec::new()).unwrap_err();
    assert_that!(e.paste_reason_key()).is_equal_to(Some("session-paste-unreadable"));
}

#[test]
fn add_images_over_the_byte_limit_is_too_large() {
    let data = fresh_dir("oku-slides-add-images-");
    let mut settings = settings_on(data.path());
    settings.paste.max_image_mib = 0;
    let mut s = session_with(settings);
    let e = s.add_images("image", &[STANDARD.encode(png(2, 2, 4))], Vec::new()).unwrap_err();
    assert_that!(e.paste_reason_key()).is_equal_to(Some("session-paste-too-large"));
}

#[test]
fn add_images_past_the_draft_count_are_too_many() {
    let data = fresh_dir("oku-slides-add-images-");
    let mut settings = settings_on(data.path());
    settings.paste.max_draft_images = 1;
    let mut s = session_with(settings);
    let images = [STANDARD.encode(png(2, 2, 5)), STANDARD.encode(png(2, 2, 6))];
    let e = s.add_images("image", &images, Vec::new()).unwrap_err();
    assert_that!(e.paste_reason_key()).is_equal_to(Some("session-add-image-too-many"));
    let fr = Localizer::new(Some("fr"));
    assert_that!(e.localize(&fr)).is_equal_to(fr.tr("session-add-image-too-many"));
}

/// A session whose `[paste]` image limit (20 MiB) is above what one request carries.
fn roomy_session() -> (tempfile::TempDir, Session) {
    let data = fresh_dir("oku-slides-add-images-");
    let mut settings = settings_on(data.path());
    settings.paste.max_image_mib = 20;
    settings.paste.max_draft_images = 4;
    let s = session_with(settings);
    (data, s)
}

/// Base64 of `len` characters, decoding to zeros: past the size checks, it is not an image.
fn zeros(len: usize) -> String {
    "A".repeat(len)
}

#[rstest]
#[case::at_bound(0, "session-add-image-unsupported")]
#[case::over_bound(4, "session-paste-too-large")]
fn add_images_one_image_is_bound_by_the_request_cap(#[case] extra: usize, #[case] key: &str) {
    let (_data, mut s) = roomy_session();
    let bound = s.snapshot().attach_limits.slide_image_bytes;
    let e = s.add_images("image", &[zeros(base64_len(bound) + extra)], Vec::new()).unwrap_err();
    assert_that!(e.paste_reason_key()).is_equal_to(Some(key));
}

#[rstest]
#[case::at_bound(0, "session-add-image-unsupported")]
#[case::over_bound(4, "session-paste-too-large")]
fn add_images_together_are_bound_by_the_request_cap(#[case] extra: usize, #[case] key: &str) {
    let (_data, mut s) = roomy_session();
    let half = base64_len(s.snapshot().attach_limits.slide_images_bytes) / 2;
    let e = s.add_images("image", &[zeros(half), zeros(half + extra)], Vec::new()).unwrap_err();
    assert_that!(e.paste_reason_key()).is_equal_to(Some(key));
    let fr = Localizer::new(Some("fr"));
    assert_that!(e.localize(&fr)).is_equal_to(fr.tr(key));
}

#[test]
fn add_images_one_image_is_bound_by_the_paste_limit() {
    let (_data, mut s) = session_pasting(|p| p.max_image_mib = 1);
    let bound = s.snapshot().attach_limits.slide_image_bytes;
    assert_that!(bound).is_equal_to(1 << 20);
    let at = s.add_images("image", &[zeros(base64_len(bound))], Vec::new()).unwrap_err();
    let over = s.add_images("image", &[zeros(base64_len(bound) + 4)], Vec::new()).unwrap_err();
    let keys = (at.paste_reason_key(), over.paste_reason_key());
    assert_that!(keys).is_equal_to((Some("session-add-image-unsupported"), Some("session-paste-too-large")));
}

#[test]
fn add_images_snapshot_bound_is_what_one_request_leaves() {
    let (_data, s) = roomy_session();
    let limits = s.snapshot().attach_limits;
    assert_that!((limits.slide_image_bytes, limits.slide_images_bytes))
        .is_equal_to((ADD_IMAGES_BYTES, ADD_IMAGES_BYTES));
}

#[test]
fn add_images_in_history_is_refused() {
    let mut s = session();
    s.apply("Thème", vec![crate::test_support::set_theme_op("pro")], None).unwrap();
    s.handle(serde_json::from_value(json!({ "cmd": "history_open" })).unwrap()).unwrap();
    let bytes = png(4, 4, 7);
    let id = oku_slides_core::asset_id(&bytes);
    let e = s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-libre", "e-drop", &id)]).unwrap_err();
    assert_that!(e.kind()).is_equal_to(SessionErrorKind::InHistory);
    assert_that!(s.carried.is_empty()).is_true();
}

#[test]
fn add_images_keeps_assets_a_paste_holds() {
    let mut s = session();
    let held = png(4, 4, 8);
    s.carry_assets(vec![held.clone()]);
    let bytes = png(4, 4, 9);
    let id = oku_slides_core::asset_id(&bytes);
    s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-libre", "e-drop", &id)]).unwrap();
    let held_id = oku_slides_core::asset_id(&held);
    assert_that!(s.carried.keys().cloned().collect::<Vec<_>>()).is_equal_to(vec![held_id]);
}

#[test]
fn add_images_image_a_paste_holds_is_embedded() {
    // Held by a paste whose op has not cited it yet: citing it here embeds it all the same.
    let mut s = session();
    let bytes = png(4, 4, 10);
    let id = oku_slides_core::asset_id(&bytes);
    s.carry_assets(vec![bytes.clone()]);
    s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-libre", "e-drop", &id)]).unwrap();
    assert_that!(s.doc.sources.assets.contains_key(&id)).is_true();
}

#[test]
fn add_images_image_already_in_the_bundle_is_cited_as_is() {
    let mut s = session();
    let bytes = png(4, 4, 11);
    let id = s.doc.sources.add_asset(bytes.clone());
    s.add_images("image", &[STANDARD.encode(&bytes)], vec![add_image("s-libre", "e-drop", &id)]).unwrap();
    assert_that!((has_element(&s, "e-drop"), s.carried.is_empty())).is_equal_to((true, true));
    assert_that!(s.doc.sources.assets.get(&id)).is_equal_to(Some(&bytes));
}

#[test]
fn add_images_same_image_twice_is_one_asset() {
    let mut s = session();
    let bytes = png(4, 4, 12);
    let id = oku_slides_core::asset_id(&bytes);
    let image = STANDARD.encode(&bytes);
    let ops = vec![add_image("s-libre", "e-a", &id), add_image("s-libre", "e-b", &id)];
    let before = s.doc.sources.assets.len();
    s.add_images("image", &[image.clone(), image], ops).unwrap();
    assert_that!((s.doc.sources.assets.len() - before, has_element(&s, "e-b"))).is_equal_to((1, true));
    assert_that!(s.carried.is_empty()).is_true();
}

#[test]
fn add_images_exactly_the_draft_count_is_taken() {
    let (_data, mut s) = session_pasting(|p| p.max_draft_images = 2);
    s.open(&std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/roadmap.json"))).unwrap();
    let images = [png(2, 2, 13), png(2, 2, 14)];
    let ops = images
        .iter()
        .enumerate()
        .map(|(i, b)| add_image("s-libre", &format!("e-{i}"), &oku_slides_core::asset_id(b)))
        .collect();
    let encoded = images.iter().map(|b| STANDARD.encode(b)).collect::<Vec<_>>();
    s.add_images("image", &encoded, ops).unwrap();
    assert_that!((has_element(&s, "e-0"), has_element(&s, "e-1"))).is_equal_to((true, true));
}

#[test]
fn add_images_past_the_pixel_limit_are_refused() {
    let (_data, mut s) = session_pasting(|p| p.max_image_pixels = 15);
    let e = s.add_images("image", &[STANDARD.encode(png(4, 4, 15))], Vec::new()).unwrap_err();
    assert_that!(e.paste_reason_key()).is_equal_to(Some("session-paste-too-many-pixels"));
    let fr = Localizer::new(Some("fr"));
    assert_that!(e.localize(&fr)).is_equal_to(fr.tr("session-paste-too-many-pixels"));
}

#[test]
fn add_images_in_a_theme_tab_is_refused_before_any_check() {
    let data = fresh_dir("oku-slides-add-images-");
    let mut s = session_on(data.path());
    s.open_theme_here(crate::theme::PAPIER_THEME).unwrap();
    let bytes = png(4, 4, 16);
    let id = oku_slides_core::asset_id(&bytes);
    let e = s
        .handle(Request::AddImages {
            label: "image".into(),
            images: vec![STANDARD.encode(&bytes)],
            ops: vec![add_image("s-libre", "e-drop", &id)],
        })
        .unwrap_err();
    assert_that!(e.kind()).is_equal_to(SessionErrorKind::WrongDocument);
    assert_that!(s.carried.is_empty()).is_true();
}
