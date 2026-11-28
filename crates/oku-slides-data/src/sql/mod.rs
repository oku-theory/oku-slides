//! SQL front end of query data: parse, whitelist, rename and rewrite; it never executes SQL.
//!
//! [`parse_query`] accepts one `SELECT` of the phase 2 `DuckDB` subset and refuses anything else
//! with a Fluent-localized error naming the construct, plus table reads `AT (VERSION => …)`
//! (phase 3). [`Query::for_engine`] applies the rewrites that need no input schema and turns
//! each versioned read into a frame; the worker applies the schema-dependent rewrites (spec,
//! "Phase 2 spike", rows marked (s)) and binds the frames.

mod ast;
mod diagnose;
mod dialect;
mod functions;
mod rename;
mod rewrite;
mod rewrite_select;
#[cfg(feature = "engine")]
mod typed;
#[cfg(feature = "engine")]
mod typed_expr;
#[cfg(feature = "engine")]
mod typed_pivot;
#[cfg(feature = "engine")]
mod typed_star;
mod whitelist;
mod whitelist_expr;

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use serde::{Deserialize, Serialize};
use snafu::ensure;
use sqlparser::ast::{Expr, Ident, Statement, TableFactor, TableVersion, VisitMut, VisitorMut};
use sqlparser::dialect::DuckDbDialect;
use sqlparser::parser::Parser;

use crate::DataError;
use crate::error::{
    QueryConstructSnafu, QueryParseSnafu, QueryRewriteSnafu, QueryTooDeepSnafu, QueryTooLongSnafu, QueryVersionCteSnafu,
};
use crate::limits::{MAX_SQL_BYTES, MAX_SQL_NESTING};
use dialect::OkuDialect;
pub use functions::functions;
#[cfg(feature = "engine")]
pub(crate) use typed::{Schemas, Ty, typed_sql};
use whitelist::Names;

/// Nesting the parser accepts before it refuses the query as too deep.
const PARSER_RECURSION_LIMIT: usize = 64;

/// Brackets the rewritten SQL may nest: the rewrites add at most a few per user bracket.
const ENGINE_NESTING: usize = 4 * MAX_SQL_NESTING;

/// The parser's recursion limit on the rewritten SQL, kept out of reach: sqlparser backtracks
/// at every level once a limit is met, which takes exponential time near it.
const ENGINE_RECURSION_LIMIT: usize = 4 * PARSER_RECURSION_LIMIT;

/// Version of the whitelist and its rewrites: a change to what a query means bumps it, and with
/// it the key of every query result.
pub const WHITELIST_VERSION: u32 = 2;

/// A parsed query that passed the whitelist; its text is [`Query::to_sql`].
#[derive(Debug, Clone, PartialEq)]
pub struct Query(sqlparser::ast::Query);

/// The version a table is read at.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VersionRef {
    /// `VERSION => '<name>'`: the tag of that name, as written (quotes undone).
    Tag(String),
    /// `VERSION => PREVIOUS`: the version before the current one.
    Previous,
}

/// A data read at a version: `name AT (VERSION => …)`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VersionedInput {
    /// The data name, lowercased.
    pub name: String,
    /// The version it is read at.
    pub at: VersionRef,
}

/// What the worker runs: the SQL with every schema-free rewrite applied.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct EngineQuery {
    /// The rewritten SQL; the worker still applies the rewrites that need input schemas.
    pub sql: String,
    /// The frames the SQL reads in place of versioned reads, each with the read it holds, in
    /// [`Query::versioned_inputs`] order: `__at_0`, `__at_1`, …
    pub frames: Vec<(String, VersionedInput)>,
}

/// Parses `sql` and checks it against the whitelist and the rewrites.
///
/// # Errors
///
/// `QueryTooLong` past [`MAX_SQL_BYTES`], `QueryTooDeep` past [`MAX_SQL_NESTING`] brackets or
/// the parser's or the whitelist's depth, `QueryParse` naming the line and column (never the
/// text), `QueryConstruct` naming a refused construct, and
/// `QueryUnknownFunction` naming a function outside the whitelist, `QueryVersionArg` for a
/// table version other than a quoted tag name or `PREVIOUS`, and `QueryVersionCte` naming a
/// `WITH` table read at a version.
pub fn parse_query(sql: &str) -> Result<Query, DataError> {
    ensure!(sql.len() <= MAX_SQL_BYTES, QueryTooLongSnafu { max: MAX_SQL_BYTES });
    // A text that does not tokenize gets the parser's error, which names its position.
    let nesting = diagnose::bracket_nesting(sql).unwrap_or_default();
    ensure!(nesting <= MAX_SQL_NESTING, QueryTooDeepSnafu);
    let dialect = OkuDialect::default();
    let parsed = Parser::new(&dialect)
        .with_recursion_limit(PARSER_RECURSION_LIMIT)
        .try_with_sql(sql)
        .and_then(|mut parser| parser.parse_statements());
    let mut statements = parsed.map_err(|error| diagnose::parse_failure(sql, &error))?;
    ensure!(statements.len() < 2, QueryConstructSnafu { construct: ";" });
    let Some(statement) = statements.pop() else {
        return Err(QueryParseSnafu { line: 1_u64, column: 1_u64 }.build().into());
    };
    let Statement::Query(query) = statement else {
        return Err(QueryConstructSnafu { construct: diagnose::first_word(sql) }.build().into());
    };
    whitelist::check(&query, Names::User)?;
    if let Some(name) = rename::reads(&query).versioned_cte {
        return Err(QueryVersionCteSnafu { name }.build().into());
    }
    let query = Query(*query);
    // Rewriting at parse time surfaces the forms the rewriter refuses before the data is stored.
    query.for_engine()?;
    Ok(query)
}

impl Query {
    /// The data names the query reads now, lowercased; names of its `WITH` tables and reads
    /// `AT (VERSION => …)` are not inputs.
    #[must_use]
    pub fn inputs(&self) -> BTreeSet<String> {
        rename::inputs(&self.0)
    }

    /// The data the query reads `AT (VERSION => …)`, names lowercased.
    #[must_use]
    pub fn versioned_inputs(&self) -> BTreeSet<VersionedInput> {
        rename::reads(&self.0).versioned
    }

    /// The lowercased names the query gives its own relations: `WITH` tables and aliases.
    ///
    /// A rename to one of them would be captured: the query would read its own relation.
    #[must_use]
    pub fn bound_names(&self) -> BTreeSet<String> {
        rename::bound_names(&self.0)
    }

    /// The query reading data `new` wherever it read data `old`; columns and `WITH` names keep theirs.
    #[must_use]
    pub fn renamed(&self, old: &str, new: &str) -> Query {
        Query(rename::renamed(&self.0, old, new))
    }

    /// The query's SQL text, normalized by the parser's printer.
    #[must_use]
    pub fn to_sql(&self) -> String {
        let mut query = self.0.clone();
        let _ = query.visit(&mut VersionBeforeAlias);
        query.to_string()
    }

    /// The query for the worker, with the rewrites that need no input schema applied.
    ///
    /// # Errors
    ///
    /// `QueryConstruct` when a form the rewrites cannot express is met, and `QueryRewrite`
    /// when the rewritten SQL fails its own check (both also met by [`parse_query`], so a
    /// parsed query never fails here).
    pub fn for_engine(&self) -> Result<EngineQuery, DataError> {
        let frames: Vec<(String, VersionedInput)> =
            self.versioned_inputs().into_iter().enumerate().map(|(i, input)| (format!("__at_{i}"), input)).collect();
        let sql = rewrite::engine_query(&self.0, &frames)?.to_string();
        let mut reads = self.inputs();
        reads.extend(frames.iter().map(|(frame, _)| frame.clone()));
        ensure!(engine_sql_holds(&sql, &reads), QueryRewriteSnafu);
        Ok(EngineQuery { sql, frames })
    }
}

/// Moves the alias of a versioned table after its version for printing: the printer writes
/// `t AS a AT (…)`, which no parser reads back, where SQL has `t AT (…) AS a`.
struct VersionBeforeAlias;

impl VisitorMut for VersionBeforeAlias {
    type Break = ();

    fn pre_visit_table_factor(&mut self, factor: &mut TableFactor) -> ControlFlow<()> {
        if let TableFactor::Table { alias, version: Some(version), .. } = factor
            && let Some(alias) = alias.take()
        {
            // An unquoted identifier prints verbatim: the version, then the alias.
            *version = TableVersion::Function(Expr::Identifier(Ident::new(format!("{version} {alias}"))));
        }
        ControlFlow::Continue(())
    }
}

/// Whether the rewritten `sql` parses back to one query that passes the whitelist and reads
/// exactly `inputs`: the last guard before SQL reaches the engine.
fn engine_sql_holds(sql: &str, inputs: &BTreeSet<String>) -> bool {
    if diagnose::bracket_nesting(sql).is_none_or(|nesting| nesting > ENGINE_NESTING) {
        return false;
    }
    let dialect = DuckDbDialect {};
    let parsed = Parser::new(&dialect)
        .with_recursion_limit(ENGINE_RECURSION_LIMIT)
        .try_with_sql(sql)
        .and_then(|mut parser| parser.parse_statements());
    match parsed.as_deref() {
        Ok([Statement::Query(query)]) => {
            whitelist::check(query, Names::Engine).is_ok() && rename::inputs(query) == *inputs
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod mod_tests;
