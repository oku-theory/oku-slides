use rstest::rstest;
use speculoos::prelude::*;

use super::{Licenses, Openverse, PhotoSource, credit_line, encode, is_allowed, parse_one, parse_results, search_url};

const UUID: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";

fn work(id: &str, license: &str) -> String {
    format!(
        r#"{{"id":"{id}","title":"A \u0007 sunrise","creator":"Ana","license":"{license}","license_version":"4.0","foreign_landing_url":"https://example.org/p/1"}}"#
    )
}

#[test]
fn encode_keeps_unreserved_and_escapes_the_rest() {
    assert_that!(encode("a b&c=é/~")).is_equal_to("a%20b%26c%3D%C3%A9%2F~".to_owned());
}

#[rstest]
#[case::free(Licenses::Free, "license=cc0,pdm&")]
#[case::attribution(Licenses::Attribution, "license=cc0,pdm,by&")]
fn search_url_is_on_the_one_host_with_the_licenses(#[case] licenses: Licenses, #[case] expect: &str) {
    let url = search_url("red fox", licenses);
    assert_that!(url.starts_with("https://api.openverse.org/v1/images/?q=red%20fox&")).is_true();
    assert_that!(url.contains(expect)).is_true();
    assert_that!(url.contains("mature=false")).is_true();
}

#[test]
fn results_are_parsed_cleaned_and_credited() {
    let body = format!(r#"{{"results":[{}]}}"#, work(UUID, "by"));
    let photos = parse_results(body.as_bytes()).unwrap_or_else(|e| panic!("results: {e}"));
    assert_that!(photos.len()).is_equal_to(1);
    assert_that!(photos[0].title.as_str()).is_equal_to("A  sunrise");
    assert_that!(photos[0].credit.as_str()).is_equal_to("A  sunrise / Ana / CC BY 4.0");
    assert_that!(photos[0].credit_required).is_true();
    assert_that!(photos[0].landing_url.as_deref()).is_equal_to(Some("https://example.org/p/1"));
}

#[test]
fn a_result_whose_id_is_not_a_uuid_is_left_out() {
    let body = format!(r#"{{"results":[{},{}]}}"#, work("../etc", "cc0"), work(UUID, "cc0"));
    let photos = parse_results(body.as_bytes()).unwrap_or_else(|e| panic!("results: {e}"));
    assert_that!(photos.iter().map(|p| p.id.as_str()).collect::<Vec<_>>()).is_equal_to(vec![UUID]);
}

#[test]
fn a_landing_page_that_is_not_https_is_dropped() {
    let body = work(UUID, "cc0").replace("https://example.org", "javascript://example.org");
    assert_that!(parse_one(body.as_bytes()).ok().and_then(|p| p.landing_url)).is_none();
}

#[test]
fn garbage_is_malformed() {
    assert_that!(parse_results(b"<html>").is_err()).is_true();
}

#[rstest]
#[case::cc0("cc0", true)]
#[case::pdm("pdm", true)]
#[case::by("by", true)]
#[case::share_alike("by-sa", false)]
#[case::non_commercial("by-nc", false)]
fn only_free_and_attribution_licenses_download(#[case] license: &str, #[case] ok: bool) {
    assert_that!(is_allowed(license)).is_equal_to(ok);
}

#[test]
fn credit_of_a_public_domain_work_names_no_version() {
    assert_that!(credit_line("Lake", None, "cc0", Some("1.0")).as_str()).is_equal_to("Lake / CC0");
}

#[tokio::test]
async fn an_empty_search_is_refused_before_any_request() {
    let r = Openverse.search("   ", Licenses::Free).await;
    assert_that!(r.is_err()).is_true();
}

#[tokio::test]
async fn an_id_that_is_not_a_uuid_is_refused_before_any_request() {
    let r = Openverse.fetch("https://evil.example/x").await;
    assert_that!(matches!(r, Err(super::PhotoError::BadId { .. }))).is_true();
}
