import { expect, test } from "bun:test";
import { BASE } from "./builtinKinds";
import { bindsData, boundSeed, unbindableSeed } from "./boundSeed";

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

// t-1943: a Base pinned from before data entities seeds no view (its inline-data example is
// dropped by the grid). A table's view may be its data alone; a chart's needs series.
test("boundSeed_table_seed_without_its_view_gets_data_only", () => {
  for (const view of [undefined, null, [], "x"]) {
    expect(boundSeed(BASE.table, { data: view, striped: true }, "d1")).toEqual({ data: { data: "d1" }, striped: true });
  }
});

test("boundSeed_chart_seed_without_its_view_throws", () => {
  for (const option of [undefined, null, [], "bar"]) {
    expect(() => boundSeed(BASE.chart, { option }, "d1")).toThrow();
  }
});

test("bindsData_table_true_with_or_without_its_view", () => {
  expect(bindsData(BASE.table, TABLE_SEED)).toBe(true);
  expect(bindsData(BASE.table, {})).toBe(true);
});

test("bindsData_chart_only_with_its_view", () => {
  expect(bindsData(BASE.chart, CHART_SEED)).toBe(true);
  for (const option of [undefined, null, [], "bar"]) {
    expect(bindsData(BASE.chart, { option })).toBe(false);
  }
});

test("bindsData_other_kind_false", () => {
  expect(bindsData(BASE.text, { data: { data: "x" } })).toBe(false);
});

test("unbindableSeed_only_a_chart_without_its_view", () => {
  expect(unbindableSeed(BASE.chart, {})).toBe(true);
  expect(unbindableSeed(BASE.chart, CHART_SEED)).toBe(false);
  expect(unbindableSeed(BASE.table, {})).toBe(false);
  expect(unbindableSeed(BASE.text, {})).toBe(false);
});
