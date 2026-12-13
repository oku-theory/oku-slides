use oku_slides_session::lint::WriteCheck;
use serde_json::json;
use speculoos::prelude::*;

use super::{MAX_ERRORS, MAX_WARNINGS, with_checks};

fn warned(warnings: Vec<String>) -> WriteCheck {
    WriteCheck { warnings, ..WriteCheck::default() }
}

#[test]
fn with_checks_none_leaves_the_reply() {
    assert_that!(with_checks(json!({ "ok": true }), WriteCheck::default())).is_equal_to(json!({ "ok": true }));
}

#[test]
fn with_checks_some_warnings_are_listed_untrusted() {
    let reply = with_checks(json!({ "ok": true }), warned(vec!["w".into()]));
    assert_that!(reply).is_equal_to(json!({ "ok": true, "untrusted": true, "warnings": ["w"] }));
}

#[test]
fn with_checks_past_the_cap_counts_the_rest() {
    let warnings: Vec<String> = (0..MAX_WARNINGS + 3).map(|i| i.to_string()).collect();
    let reply = with_checks(json!({ "ok": true }), warned(warnings));
    assert_that!(reply["warnings"].as_array().map(Vec::len)).is_equal_to(Some(MAX_WARNINGS));
    assert_that!(reply["more_warnings"]).is_equal_to(json!(3));
}

#[test]
fn with_checks_unchanged_is_its_own_field_beside_full_warnings() {
    let warnings: Vec<String> = (0..MAX_WARNINGS).map(|i| i.to_string()).collect();
    let check = WriteCheck { unchanged: Some("u".into()), warnings, ..WriteCheck::default() };
    let reply = with_checks(json!({ "ok": true }), check);
    assert_that!(reply["unchanged"]).is_equal_to(json!("u"));
    assert_that!(reply["warnings"].as_array().map(Vec::len)).is_equal_to(Some(MAX_WARNINGS));
    assert_that!(reply.get("more_warnings")).is_none();
    assert_that!(reply["untrusted"]).is_equal_to(json!(true));
}

#[test]
fn with_checks_slides_alone_are_listed_untrusted() {
    let check = WriteCheck { slides: Some(vec!["1 \"a\"".into()]), ..WriteCheck::default() };
    let reply = with_checks(json!({ "ok": true }), check);
    assert_that!(reply).is_equal_to(json!({ "ok": true, "untrusted": true, "slides": ["1 \"a\""] }));
}

#[test]
fn with_checks_errors_come_apart_from_warnings_each_with_its_own_cap() {
    let errors: Vec<String> = (0..MAX_ERRORS + 2).map(|i| format!("e{i}")).collect();
    let check = WriteCheck { errors, warnings: vec!["w".into()], ..WriteCheck::default() };
    let reply = with_checks(json!({ "ok": true }), check);
    assert_that!(reply["errors"].as_array().map(Vec::len)).is_equal_to(Some(MAX_ERRORS));
    assert_that!(reply["more_errors"]).is_equal_to(json!(2));
    assert_that!(reply["warnings"]).is_equal_to(json!(["w"]));
    assert_that!(reply.get("more_warnings")).is_none();
}

#[test]
fn with_checks_errors_alone_are_listed_untrusted() {
    let check = WriteCheck { errors: vec!["e".into()], ..WriteCheck::default() };
    let reply = with_checks(json!({ "ok": true }), check);
    assert_that!(reply).is_equal_to(json!({ "ok": true, "untrusted": true, "errors": ["e"] }));
}
