use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use speculoos::prelude::*;

use super::*;

fn en() -> Localizer {
    Localizer::new(Some("en"))
}

#[test]
fn timeout_localizes_in_whole_seconds_at_least_one() {
    let l = en();
    assert_that!(RenderError::timeout(250).localize(&l))
        .is_equal_to(l.tr_with("render-timeout", &[("seconds", 1u64.into())]));
    assert_that!(RenderError::timeout(10_000).localize(&l))
        .is_equal_to(l.tr_with("render-timeout", &[("seconds", 10u64.into())]));
}

#[test]
fn out_of_memory_localizes_with_its_limit() {
    let l = en();
    assert_that!(RenderError::out_of_memory(2048).localize(&l))
        .is_equal_to(l.tr_with("render-out-of-memory", &[("mib", 2048u64.into())]));
}

#[test]
fn pack_disabled_localizes_with_its_pack() {
    let l = en();
    assert_that!(RenderError::pack_disabled("mien").localize(&l))
        .is_equal_to(l.tr_with("render-pack-disabled", &[("pack", "mien".into())]));
}

#[rstest]
#[case(RenderError::stale(), "render-stale")]
#[case(RenderError::protocol(2, Some(1)), "render-protocol")]
#[case(NoPageSnafu { index: 3usize }.build().into(), "render-no-page")]
#[case(ImageSnafu { message: "x".to_owned() }.build().into(), "render-image")]
fn worker_and_export_errors_localize_to_their_key(#[case] e: RenderError, #[case] key: &str) {
    let l = en();
    assert_that!(e.localize(&l)).is_equal_to(l.tr(key));
}

#[test]
fn page_too_large_is_a_frame_error_with_its_own_message() {
    let l = en();
    let e = RenderError::page_too_large(128);
    assert_that!(e.kind()).is_equal_to(RenderErrorKind::Frame);
    assert_that!(e.localize(&l)).is_equal_to(l.tr_with("render-page-too-large", &[("mib", 128u64.into())]));
    assert_that!(e.localize(&l)).is_not_equal_to(l.tr("render-frame"));
}

#[rstest]
#[case("en")]
#[case("fr")]
fn protocol_mismatch_is_its_own_unbounded_kind_with_its_message(#[case] locale: &str) {
    let l = Localizer::new(Some(locale));
    let e = RenderError::protocol(2, None);
    assert_that!(e.kind()).is_equal_to(RenderErrorKind::Protocol);
    assert_that!(e.kind().is_bounded()).is_false();
    assert_that!(e.localize(&l)).is_equal_to(l.tr("render-protocol"));
    assert_that!(e.localize(&l)).is_not_equal_to(l.tr("render-setup"));
}

#[rstest]
#[case("en")]
#[case("fr")]
fn remote_failure_has_its_own_message_not_the_setup_one(#[case] locale: &str) {
    let l = Localizer::new(Some(locale));
    let e: RenderError = RemoteSnafu { message: "unknown slot 3".to_owned() }.build().into();
    assert_that!(e.kind()).is_equal_to(RenderErrorKind::Setup);
    assert_that!(e.localize(&l)).is_equal_to(l.tr_with("render-remote", &[("reason", "unknown slot 3".into())]));
    assert_that!(e.localize(&l)).is_not_equal_to(l.tr("render-setup"));
}

#[rstest]
#[case("en", RenderError::worker_lost("signal: 9 (SIGKILL)"), "render-worker-lost")]
#[case("fr", RenderError::worker_lost("signal: 9 (SIGKILL)"), "render-worker-lost")]
#[case("en", RenderError::frame("signal: 9 (SIGKILL)"), "render-frame")]
#[case("fr", RenderError::frame("signal: 9 (SIGKILL)"), "render-frame")]
fn worker_failures_localize_with_their_cause(#[case] locale: &str, #[case] e: RenderError, #[case] key: &str) {
    let l = Localizer::new(Some(locale));
    let text = e.localize(&l);
    assert_that!(text).is_equal_to(l.tr_with(key, &[("reason", "signal: 9 (SIGKILL)".into())]));
    assert_that!(text).contains("signal: 9 (SIGKILL)");
}

#[rstest]
#[case("en", "reinstall the app")]
#[case("fr", "réinstallez")]
fn builtin_pack_failure_is_its_own_kind_and_localizes_with_its_file(#[case] locale: &str, #[case] fragment: &str) {
    let l = Localizer::new(Some(locale));
    let e: RegistryError = BuiltinPackSnafu { file: "essentiel/layouts.json".to_owned() }.build().into();
    assert_that!(e.kind()).is_equal_to(RegistryErrorKind::BuiltinPack);
    let text = e.localize(&l);
    assert_that!(text).contains("essentiel/layouts.json");
    assert_that!(text).contains(fragment);
}

#[test]
fn schema_from_a_widget_error_keeps_it() {
    let source = oku_slides_core::WidgetError::bad_schema("cover", oku_slides_core::SchemaFault::PackCategory);
    let e = RegistryError::schema(source);
    let kinds = (e.kind(), e.widget_error().map(oku_slides_core::WidgetError::kind));
    assert_that!(kinds).is_equal_to((
        RegistryErrorKind::Schema,
        Some(oku_slides_core::WidgetErrorKind::BadSchema(oku_slides_core::SchemaFault::PackCategory)),
    ));
}
