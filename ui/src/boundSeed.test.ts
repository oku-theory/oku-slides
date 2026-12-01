import { expect, test } from "bun:test";
import { BASE } from "./builtinKinds";
import { boundSeed } from "./boundSeed";

const TABLE_SEED = { data: { data: "base-example-table" }, striped: true };
const CHART_SEED = { option: { data: "base-example-chart", xAxis: { type: "category" }, series: [{ type: "bar" }] } };

test("boundSeed_table", () => {
  const seed = structuredClone(TABLE_SEED);
  expect(boundSeed(BASE.table, seed, "d1")).toEqual({ data: { data: "d1" }, striped: true });
  // The grid's seed stays as it was: it is reused by the next insert.
  expect(seed).toEqual(TABLE_SEED);
});

test("boundSeed_chart", () => {
  const seed = structuredClone(CHART_SEED);
  expect(boundSeed(BASE.chart, seed, "d1")).toEqual({
    option: { data: "d1", xAxis: { type: "category" }, series: [{ type: "bar" }] },
  });
  expect(seed).toEqual(CHART_SEED);
});

test("boundSeed_other_kind_null", () => {
  for (const kind of [BASE.text, BASE.card, BASE.image, "acme/table"]) {
    expect(boundSeed(kind, { data: { data: "x" } }, "d1")).toBeNull();
  }
});

test("boundSeed of a seed without its view throws: the grid's seed is broken", () => {
  expect(() => boundSeed(BASE.table, {}, "d1")).toThrow();
  expect(() => boundSeed(BASE.chart, { option: "bar" }, "d1")).toThrow();
});
