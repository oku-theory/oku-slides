// The canvas layout: dagre, left to right, recomputed only when the graph's shape changes.

import { describe, expect, test } from "bun:test";
import { dataNode, graphOf, queryNode, slideNode } from "../test/dataGraph";
import { layout, layoutKey, NODE_BOX } from "./layout";

/** Input `a` read by query `q`; `a` shown on slide `s1`, `q` on `s2`. */
const LINEAGE = graphOf({
  data: [dataNode("a"), queryNode("q")],
  slides: [slideNode("s1", 1), slideNode("s2", 2)],
  reads: [{ from: "a", to: "q", at: null }],
  shows: [{ data: "a", slide: "s1", count: 1 }, { data: "q", slide: "s2", count: 1 }],
});

type Box = { x: number; y: number; w: number; h: number };
/** Each placed node as a box, from its id prefix. */
function boxes(pos: Map<string, { x: number; y: number }>): Box[] {
  return [...pos].map(([id, p]) => ({ ...p, ...(id.startsWith("d:") ? NODE_BOX.data : NODE_BOX.slide) }));
}
const overlap = (a: Box, b: Box) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

describe("layoutKey", () => {
  test("layoutKey_cell_edit_is_stable", () => {
    const edited = graphOf({
      ...LINEAGE,
      data: [dataNode("a", { rows: 40, version: "99" }), queryNode("q", { state: "pending", rows: 7, version: "5" })],
    });
    expect(layoutKey(edited)).toBe(layoutKey(LINEAGE));
  });

  test("layoutKey_rename_is_stable", () => {
    const renamed = graphOf({
      ...LINEAGE,
      data: [dataNode("a", { name: "Sales" }), queryNode("q", { label: "Total" })],
      slides: [slideNode("s1", 2, { title: "Intro" }), slideNode("s2", 1)],
    });
    expect(layoutKey(renamed)).toBe(layoutKey(LINEAGE));
  });

  test("layoutKey_new_read_changes", () => {
    const base = layoutKey(LINEAGE);
    const tagged = graphOf({ ...LINEAGE, reads: [...LINEAGE.reads, { from: "a", to: "q", at: { kind: "tag", name: "v1" } }] });
    const shown = graphOf({ ...LINEAGE, shows: [...LINEAGE.shows, { data: "a", slide: "s2", count: 1 }] });
    const added = graphOf({ ...LINEAGE, data: [...LINEAGE.data, dataNode("b")] });
    expect(new Set([base, layoutKey(tagged), layoutKey(shown), layoutKey(added)]).size).toBe(4);
  });

  test("layoutKey ignores the order the host lists things in", () => {
    const reordered = graphOf({
      data: [...LINEAGE.data].reverse(),
      slides: [...LINEAGE.slides].reverse(),
      reads: LINEAGE.reads,
      shows: [...LINEAGE.shows].reverse(),
    });
    expect(layoutKey(reordered)).toBe(layoutKey(LINEAGE));
  });
});

describe("layout", () => {
  test("layout_empty_graph", () => {
    expect(layout(graphOf({})).size).toBe(0);
  });

  test("layout_inputs_left_of_queries", () => {
    const pos = layout(LINEAGE);
    expect(pos.get("d:a")!.x + NODE_BOX.data.w).toBeLessThan(pos.get("d:q")!.x);
  });

  test("layout_slides_last_rank", () => {
    const pos = layout(LINEAGE);
    const s1 = pos.get("s:s1")!;
    const s2 = pos.get("s:s2")!;
    // `s1` shows the input only: it still goes to the last column, after every data.
    expect(s1.x).toBe(s2.x);
    expect(s1.x).toBeGreaterThan(pos.get("d:q")!.x + NODE_BOX.data.w);
    expect(boxes(pos).some((a, i, all) => all.some((b, j) => i < j && overlap(a, b)))).toBe(false);
  });

  test("layout_orphan_data_in_rank_zero", () => {
    const pos = layout(graphOf({ ...LINEAGE, data: [...LINEAGE.data, dataNode("o")] }));
    expect(pos.get("d:o")!.x).toBe(pos.get("d:a")!.x);
    expect(boxes(pos).some((a, i, all) => all.some((b, j) => i < j && overlap(a, b)))).toBe(false);
  });

  test("layout_returns_top_left", () => {
    // dagre places centres; the first column's top-left corner is the origin.
    const pos = layout(graphOf({ data: [dataNode("a"), queryNode("q")], reads: [{ from: "a", to: "q", at: null }] }));
    expect(pos.get("d:a")).toEqual({ x: 0, y: 0 });
    expect(pos.get("d:q")!.y).toBe(0);
  });

  test("layout places every node of the graph", () => {
    expect([...layout(LINEAGE).keys()].sort()).toEqual(["d:a", "d:q", "s:s1", "s:s2"]);
  });
});
