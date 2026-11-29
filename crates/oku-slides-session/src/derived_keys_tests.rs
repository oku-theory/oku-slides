use std::sync::Arc;

use oku_slides_data::sql::parse_query;
use oku_slides_data::{DataError, DataErrorKind};
use serde_json::json;

use crate::Session;
use crate::derived::derived_tests::{TOP, apply, id, with_query};
use crate::tag_read::tag_read_tests::{add_query, assert_error_fr, assert_read_fails, failed, set_sql_unchecked, tag};

/// Adds to `s`'s deck, with no check, a copy of the data `data` as `copy`.
fn copy_unchecked(s: &mut Session, data: &str, copy: &str) {
    let mut deck = s.deck().clone();
    let copied = Arc::clone(&deck.data[&id(data)]);
    deck.data.insert(id(copy), copied);
    s.doc.sources.apply(deck, "copy", None).unwrap_or_else(|e| panic!("copy: {e:?}"));
}

#[test]
fn query_reading_at_a_tag_a_query_invalid_there_fails_saying_why() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    set_sql_unchecked(&mut s, "q2", "SELEC 1");
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![json!({ "op": "set_query", "data": "q2", "sql": "SELECT a FROM top" })]);
    apply(&mut s, vec![add_query("q3", "past", "SELECT a FROM firsts AT (VERSION => 'T1')")]);

    s.settle_queries();

    let error = failed(&s, "q3");
    assert_error_fr(error, DataErrorKind::QueryInvalidAtTag, "data-query-invalid-at-tag", &["firsts", "T1"]);
}

#[test]
fn data_read_at_tag_of_a_query_reading_a_cycle_there_names_the_cycle() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    apply(&mut s, vec![add_query("q3", "later", "SELECT a FROM firsts")]);
    set_sql_unchecked(&mut s, "q", "SELECT a FROM firsts");
    apply(&mut s, vec![tag("T1")]);

    let expected = DataError::query_cycle_at_tag("firsts", "T1");
    assert_read_fails(&s, "T1", "q3", DataErrorKind::QueryCycleAtTag, &expected, &["firsts", "T1"]);
}

#[test]
fn data_read_at_tag_of_a_query_reading_a_name_two_data_have_there_names_it() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    copy_unchecked(&mut s, "q", "q9");
    apply(&mut s, vec![tag("T1")]);

    let expected = DataError::query_ambiguous_at_tag("top", "T1");
    assert_read_fails(&s, "T1", "q2", DataErrorKind::QueryAmbiguousAtTag, &expected, &["top", "T1"]);
}

#[test]
fn query_reading_at_a_tag_a_query_whose_input_is_gone_there_names_it_as_now() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    apply(&mut s, vec![add_query("q3", "later", "SELECT a FROM firsts")]);
    set_sql_unchecked(&mut s, "q2", "SELECT a FROM Absente");
    apply(&mut s, vec![tag("T1")]);
    copy_unchecked(&mut s, "q", "q8");
    let mut deck = s.deck().clone();
    let mut renamed = (*deck.data[&id("q8")]).clone();
    renamed.name = "Absente".to_owned();
    deck.data.insert(id("q8"), Arc::new(renamed));
    s.doc.sources.apply(deck, "rename", None).unwrap_or_else(|e| panic!("rename: {e:?}"));

    let expected = DataError::query_missing_at_tag("Absente", "T1");
    assert_read_fails(&s, "T1", "q3", DataErrorKind::QueryMissingAtTag, &expected, &["Absente", "T1"]);
}

#[test]
fn query_reading_at_a_tag_two_queries_down_to_one_invalid_there_names_that_one() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    apply(&mut s, vec![add_query("q3", "later", "SELECT a FROM firsts")]);
    apply(&mut s, vec![add_query("q4", "latest", "SELECT a FROM later")]);
    set_sql_unchecked(&mut s, "q2", "SELEC 1");
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![json!({ "op": "set_query", "data": "q2", "sql": "SELECT a FROM top" })]);
    apply(&mut s, vec![add_query("q5", "past", "SELECT a FROM latest AT (VERSION => 'T1')")]);

    s.settle_queries();

    assert_error_fr(failed(&s, "q5"), DataErrorKind::QueryInvalidAtTag, "data-query-invalid-at-tag", &["firsts", "T1"]);
    let at_tag = DataError::query_invalid_at_tag("firsts", "T1", parse_error("SELEC 1"));
    assert_read_fails(&s, "T1", "q4", DataErrorKind::QueryInvalidAtTag, &at_tag, &["firsts", "T1"]);
}

#[test]
fn query_reading_at_a_tag_a_query_reading_a_cycle_there_fails_naming_the_cycle() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![add_query("q2", "firsts", "SELECT a FROM top")]);
    apply(&mut s, vec![add_query("q3", "later", "SELECT a FROM firsts")]);
    set_sql_unchecked(&mut s, "q", "SELECT a FROM firsts");
    apply(&mut s, vec![tag("T1")]);
    apply(&mut s, vec![json!({ "op": "set_query", "data": "q", "sql": "SELECT 1 AS a" })]);
    apply(&mut s, vec![add_query("q4", "past", "SELECT a FROM later AT (VERSION => 'T1')")]);

    s.settle_queries();

    assert_error_fr(failed(&s, "q4"), DataErrorKind::QueryCycleAtTag, "data-query-cycle-at-tag", &["firsts", "T1"]);
}

/// The error parsing `sql` fails with.
fn parse_error(sql: &str) -> DataError {
    parse_query(sql).err().unwrap_or_else(|| panic!("{sql} parses"))
}
