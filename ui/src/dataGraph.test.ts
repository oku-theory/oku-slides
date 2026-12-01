import { describe, expect, test } from "bun:test";
import fixture from "../../fixtures/ui/data-graph.json";
import { DataGraphSchema } from "./dataGraph";

describe("DataGraphSchema", () => {
  test("DataGraphSchema the graph the session serializes parses", () => {
    const graph = DataGraphSchema.parse(fixture);
    expect(graph.data.map((d) => d.id)).toEqual(["h", "m", "q", "q2", "q3"]);
    expect(graph.reads).toContainEqual({ from: "m", to: "q2", at: { kind: "previous" } });
    expect(graph.reads).toContainEqual({ from: "q", to: "q2", at: null });
    expect(graph.data.find((d) => d.id === "q3")?.query_error).toEqual(expect.any(String));
    expect(graph.data.every((d) => /^\d+$/.test(d.version))).toBe(true);
  });

  test("DataGraphSchema a hostile label parses as plain text", () => {
    const graph = DataGraphSchema.parse(fixture);
    expect(graph.data.find((d) => d.id === "h")?.label).toBe("<img src=x onerror=alert(1)>");
  });

  test("DataGraphSchema column names and the deck lang parse", () => {
    const graph = DataGraphSchema.parse(fixture);
    expect(graph.data.find((d) => d.id === "h")?.column_names).toEqual(["<b onmouseover=alert(1)>", '"; DROP']);
    expect(graph.data.find((d) => d.id === "q3")?.column_names).toEqual([]);
    expect(graph.lang).toBeNull();
    expect(DataGraphSchema.parse({ ...fixture, lang: "fr" }).lang).toBe("fr");
  });

  test("DataGraphSchema an unknown field is refused", () => {
    expect(() => DataGraphSchema.parse({ ...fixture, extra: 1 })).toThrow();
  });

  test("DataGraphSchema an empty id is refused", () => {
    const empty = { ...fixture, shows: [{ data: "", slide: "s-libre", count: 1 }] };
    expect(() => DataGraphSchema.parse(empty)).toThrow();
  });

  test("DataGraphSchema a numeric version is refused", () => {
    const [first, ...rest] = fixture.data;
    expect(() => DataGraphSchema.parse({ ...fixture, data: [{ ...first, version: 1 }, ...rest] })).toThrow();
  });

  test("DataGraphSchema null parses as no graph", () => {
    expect(DataGraphSchema.nullable().parse(null)).toBeNull();
  });
});
