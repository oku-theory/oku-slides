use std::collections::BTreeMap;

use serde_json::{Value, json};
use speculoos::prelude::*;

use super::*;

fn vars() -> BTreeMap<String, Value> {
    BTreeMap::from([("name".to_owned(), json!("Oku")), ("year".to_owned(), json!(2026))])
}

#[test]
fn interp_known_variables_are_replaced() {
    assert_that!(interp("{{name}} in {{ year }}", &vars())).is_equal_to("Oku in 2026".to_owned());
}

#[test]
fn interp_unknown_variable_stays_as_written() {
    assert_that!(interp("a {{other}} b", &vars())).is_equal_to("a {{other}} b".to_owned());
}

#[test]
fn interp_unclosed_braces_stay_as_written() {
    assert_that!(interp("a {{name", &vars())).is_equal_to("a {{name".to_owned());
}
