// The starting SQL of a data derived from the canvas selection: it reads the first selected
// data; the others are only counted in a comment, which holds no deck text. A name is quoted
// unless it is a plain identifier and no SQL keyword, so a deck name never escapes into the SQL.

import { tPlain } from "../i18n";

const PLAIN = /^[A-Za-z_][A-Za-z0-9_]*$/;

/** Keywords a name may collide with: DuckDB's reserved ones, `join`, and the version words `at`, `previous`, `version`. */
const KEYWORDS = new Set([
  "all", "analyse", "analyze", "and", "any", "array", "as", "asc", "asymmetric", "at", "both", "case", "cast",
  "check", "collate", "column", "constraint", "create", "default", "deferrable", "desc", "describe", "distinct",
  "do", "else", "end", "except", "false", "fetch", "for", "foreign", "from", "grant", "group", "having", "in",
  "initially", "intersect", "into", "join", "lateral", "leading", "limit", "not", "null", "offset", "on", "only",
  "or", "order", "pivot", "pivot_longer", "pivot_wider", "placing", "previous", "primary", "qualify",
  "references", "returning", "select", "show", "some", "summarize", "symmetric", "table", "then", "to",
  "trailing", "true", "union", "unique", "unpivot", "using", "variadic", "version", "when", "where", "window",
  "with",
]);

/** `name` as a SQL identifier: as is when plain, else between `"`, inner `"` doubled. */
function identifier(name: string): string {
  return PLAIN.test(name) && !KEYWORDS.has(name.toLowerCase()) ? name : `"${name.replaceAll('"', '""')}"`;
}

/** The SQL of a query reading `names[0]`, the others counted in a comment line. */
export function derivedSql(names: readonly string[]): string {
  const [first, ...others] = names;
  if (first === undefined) throw new Error("derivedSql: no data selected");
  const select = `SELECT * FROM ${identifier(first)}`;
  if (others.length === 0) return select;
  // A translation may not break the comment's line.
  const more = tPlain("ui-data-canvas-derive-more", { count: others.length }).replace(/[\r\n]+/g, " ");
  return `${select}\n-- ${more}`;
}
