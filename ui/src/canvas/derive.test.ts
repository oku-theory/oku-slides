// The starting SQL of a derived data: it reads the first selected data; names that are not plain
// identifiers, or are SQL keywords, are quoted so a deck name never escapes into the SQL.

import { describe, expect, test } from "bun:test";
import { tPlain } from "../i18n";
import { derivedSql } from "./derive";

describe("derivedSql", () => {
  test("derivedSql_one", () => {
    expect(derivedSql(["ventes"])).toBe("SELECT * FROM ventes");
  });

  test("derivedSql_several_counts_others", () => {
    const sql = derivedSql(["ventes", "regions", "stock"]);
    const [first, comment, ...rest] = sql.split("\n");
    expect([first, comment, rest]).toEqual(["SELECT * FROM ventes", `-- ${tPlain("ui-data-canvas-derive-more", { count: 2 })}`, []]);
    // No deck text in the comment.
    expect(comment).not.toContain("regions");
    expect(comment).not.toContain("stock");
  });

  test("derivedSql_quotes_spaced_name", () => {
    expect(derivedSql(["my data"])).toBe('SELECT * FROM "my data"');
  });

  test("derivedSql_doubles_inner_quote", () => {
    expect(derivedSql(['a"b'])).toBe('SELECT * FROM "a""b"');
  });

  test("derivedSql_quotes_keyword_name", () => {
    expect(derivedSql(["select"])).toBe('SELECT * FROM "select"');
    expect(derivedSql(["Order"])).toBe('SELECT * FROM "Order"');
  });

  test("derivedSql_newline_name_stays_in_quotes", () => {
    const sql = derivedSql(["a\nDROP TABLE x; --"]);
    expect(sql).toBe('SELECT * FROM "a\nDROP TABLE x; --"');
    // The newline is inside the quoted identifier: nothing after it is a statement of its own.
    expect(sql.startsWith('SELECT * FROM "')).toBe(true);
    expect(sql.endsWith('"')).toBe(true);
  });
});
