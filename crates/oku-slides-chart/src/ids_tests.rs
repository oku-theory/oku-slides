use oku_slides_data::{DataCell, Dataset};
use rstest::rstest;
use speculoos::prelude::*;

use super::validate_ids;

fn dataset(ids: &[&str]) -> Dataset {
    Dataset {
        source: vec![vec![DataCell::Text("h".into())], vec![DataCell::Number(1.0)], vec![DataCell::Number(2.0)]],
        ids: ids.iter().map(|s| (*s).to_owned()).collect(),
        columns: Vec::new(),
    }
}

#[rstest]
#[case::none(&[])]
#[case::all_named(&["h", "r1", "r2"])]
#[case::empty_header(&["", "r1", "r2"])]
fn validate_ids_well_formed_ids_pass(#[case] ids: &[&str]) {
    assert_that!(validate_ids(&dataset(ids)).is_ok()).is_true();
}

#[rstest]
#[case::empty_row(&["h", "", "r2"])]
#[case::short(&["", "r1"])]
#[case::duplicate(&["", "r1", "r1"])]
#[case::bad_char(&["", "r 1", "r2"])]
fn validate_ids_bad_ids_fail(#[case] ids: &[&str]) {
    assert_that!(validate_ids(&dataset(ids)).is_err()).is_true();
}
