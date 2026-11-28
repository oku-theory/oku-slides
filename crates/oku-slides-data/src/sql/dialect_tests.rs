use speculoos::prelude::*;

use super::*;
use sqlparser::ast::Statement;
use sqlparser::parser::{Parser, ParserError};

/// The phase 2 query texts the Task 1 spike collected (t-1798): every `SELECT` string of the
/// workspace's tests and sources, the oracle cases included.
const CORPUS: &str = include_str!("../../tests/sql_corpus_phase2.json");

/// The one corpus text the dialects read differently: the phase 2 refusal of `AT`.
const VERSIONED: &str = "SELECT * FROM sales AT (VERSION => 'x')";

fn parse(dialect: &dyn sqlparser::dialect::Dialect, sql: &str) -> Result<Vec<Statement>, ParserError> {
    Parser::new(dialect).try_with_sql(sql).and_then(|mut parser| parser.parse_statements())
}

#[test]
fn oku_dialect_parses_phase2_corpus_like_duckdb() {
    let corpus: Vec<String> = serde_json::from_str(CORPUS).unwrap();
    assert_that!(corpus.len()).is_greater_than(800);
    let differing: Vec<&str> = corpus
        .iter()
        .filter(|sql| parse(&DuckDbDialect {}, sql) != parse(&OkuDialect::default(), sql))
        .map(String::as_str)
        .collect();
    assert_that!(differing).is_equal_to(vec![VERSIONED]);
}

#[test]
fn oku_dialect_reports_duckdb_and_reads_versions() {
    let dialect = OkuDialect::default();
    assert_that!(dialect.dialect()).is_equal_to(std::any::TypeId::of::<DuckDbDialect>());
    assert_that!(dialect.supports_timestamp_versioning()).is_true();
    assert_that!(parse(&dialect, VERSIONED)).is_ok();
    assert_that!(parse(&DuckDbDialect {}, VERSIONED)).is_err();
}
