use serde_json::json;
use speculoos::prelude::*;

use super::{MAX_WARNINGS, with_warnings};

#[test]
fn with_warnings_none_leaves_the_reply() {
    assert_that!(with_warnings(json!({ "ok": true }), Vec::new())).is_equal_to(json!({ "ok": true }));
}

#[test]
fn with_warnings_some_are_listed_untrusted() {
    let reply = with_warnings(json!({ "ok": true }), vec!["w".into()]);
    assert_that!(reply).is_equal_to(json!({ "ok": true, "untrusted": true, "warnings": ["w"] }));
}

#[test]
fn with_warnings_past_the_cap_counts_the_rest() {
    let warnings: Vec<String> = (0..MAX_WARNINGS + 3).map(|i| i.to_string()).collect();
    let reply = with_warnings(json!({ "ok": true }), warnings);
    assert_that!(reply["warnings"].as_array().map(Vec::len)).is_equal_to(Some(MAX_WARNINGS));
    assert_that!(reply["more_warnings"]).is_equal_to(json!(3));
}
