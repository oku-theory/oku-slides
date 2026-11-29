//! t-1849: an input missing at a tag was named lowercased, not as the deck names it; a query
//! reading at a tag a query broken there failed with `data-query-input-failed` instead of that
//! query's own fault.

use oku_slides_core::{Op, OpError, OpErrorKind, SourceBundle, SourceLimits};
use oku_slides_data::sql::VersionRef;
use oku_slides_data::{Data as DeckData, DataError, DataErrorKind, DataId};
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_session::{Session, TagRead};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{Data, data_dir, fixture_path, ok, registry, session_in};

const LIMITS: SourceLimits = SourceLimits { replica_bytes: 1 << 26, total_bytes: 1 << 28, compact_after_secs: 0 };

/// The data error kind a read at a tag failed with.
fn data_kind(err: &oku_slides_session::SessionError) -> Option<DataErrorKind> {
    let op = std::error::Error::source(err).and_then(|e| e.downcast_ref::<OpError>());
    match op.map(OpError::kind) {
        Some(OpErrorKind::Data(kind)) => Some(kind),
        _ => None,
    }
}

fn ops(values: Vec<Value>) -> Vec<Op> {
    values.into_iter().map(|v| serde_json::from_value(v).unwrap_or_else(|e| panic!("op: {e}"))).collect()
}

/// A session on a copy of the roadmap whose query `q2`, named `firsts`, is `sql`, and whose
/// query `q4`, named `later`, reads it; then tagged `T1`.
fn tagged_with(sql: &str) -> (Session, Data) {
    let data = data_dir();
    let text = std::fs::read_to_string(fixture_path()).unwrap_or_else(|e| panic!("{e}"));
    let mut deck: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
    deck["data"] = json!({
        "q2": { "name": "firsts", "kind": "query", "sql": sql },
        "q4": { "name": "later", "kind": "query", "sql": "SELECT * FROM firsts" },
    });
    let path = data.as_ref().join("tagged.json");
    std::fs::write(&path, deck.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let mut s = session_in(data.as_ref());
    ok(s.open(&path));
    ok(s.apply("tag", ops(vec![json!({ "op": "tag_version", "name": "T1" })]), None));
    (s, data)
}

#[test]
fn issue_1849_input_missing_at_a_tag_is_named_as_the_deck_names_it() {
    let (mut s, _data) = tagged_with("SELECT 1 AS a FROM Ajout");
    // Ops refuse a capital in a name; a deck written by another tool may hold one.
    let zip = ok(s.sources_for_tests().to_zip());
    let (mut sources, _) = ok(SourceBundle::from_zip(&zip, LIMITS, registry()));
    let mut deck = sources.deck().clone();
    let added: DeckData =
        ok(serde_json::from_value(json!({ "name": "Ajout", "kind": "query", "sql": "SELECT 1 AS a" })));
    deck.data.insert(ok(DataId::try_from("q1".to_owned())), added.into());
    ok(sources.apply(deck, "add", None));
    ok(s.load(sources, None));

    let read = s.data_rows_at(&VersionRef::Tag("T1".to_owned()), "q2", 2, 0..10, 100);
    let Some(Err(err)) = read.map(|r| r.and_then(TagRead::run)) else { panic!("firsts read at T1") };
    assert_that!(data_kind(&err)).is_equal_to(Some(DataErrorKind::QueryMissingAtTag));
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(DataError::query_missing_at_tag("Ajout", "T1").localize(&fr));
    assert_that!(err.localize(&fr)).contains("« Ajout »");
}

#[test]
fn issue_1849_query_reading_a_query_invalid_at_a_tag_reports_why() {
    let (mut s, _data) = tagged_with("SELEC 1");
    ok(s.apply("fix", ops(vec![json!({ "op": "set_query", "data": "q2", "sql": "SELECT 1 AS a" })]), None));

    let read = s.data_rows_at(&VersionRef::Tag("T1".to_owned()), "q4", 2, 0..10, 100);
    let read = read.map(|r| r.and_then(TagRead::run).map(|_| ()));
    let Some(Err(err)) = read else { panic!("later read at T1: {read:?}") };
    assert_that!(data_kind(&err)).is_equal_to(Some(DataErrorKind::QueryInvalidAtTag));
    let fr = Localizer::new(Some("fr"));
    let reason = err.localize(&fr);
    assert_that!(reason.as_str()).starts_with("La requête de « firsts » à l’étiquette « T1 » est invalide");
}
