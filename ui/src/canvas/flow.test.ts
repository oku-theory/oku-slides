// The graph as React Flow nodes and edges: pure, from the graph and its layout.

import { describe, expect, test } from "bun:test";
import { dataNode, graphOf, queryNode, slideNode } from "../test/dataGraph";
import { t } from "../i18n";
import { selectChanges, toFlow } from "./flow";
import { NODE_BOX } from "./layout";

/** `q` reads `a` now and at tag `v1`; `q` is shown on `s1`. */
const G = graphOf({
  data: [dataNode("a"), queryNode("q", { state: "failed" })],
  slides: [slideNode("s1", 1)],
  reads: [{ from: "a", to: "q", at: null }, { from: "a", to: "q", at: { kind: "tag", name: "v1" } }, { from: "a", to: "q", at: { kind: "previous" } }],
  shows: [{ data: "q", slide: "s1", count: 2 }],
});
const POS = new Map([["d:a", { x: 0, y: 0 }], ["d:q", { x: 500, y: 0 }], ["s:s1", { x: 1000, y: 10 }]]);

describe("toFlow", () => {
  test("toFlow_edge_ids_unique", () => {
    const { edges } = toFlow(G, POS);
    const ids = edges.map((e) => e.id);
    expect(ids).toEqual(['r:["a","q",""]', 'r:["a","q","tag:v1"]', 'r:["a","q","previous"]', 's:["q","s1"]']);
    expect(new Set(ids).size).toBe(ids.length);
  });

  test("toFlow_edge_ids_hold_colons", () => {
    // `a:b` → `c` and `a` → `b:c` are two reads, and `x:y` shown on `z` differs from `x` on `y:z`.
    const g = graphOf({
      data: ["a:b", "c", "a", "b:c", "x:y", "x"].map((id) => dataNode(id)),
      slides: [slideNode("z", 1), slideNode("y:z", 2)],
      reads: [{ from: "a:b", to: "c", at: null }, { from: "a", to: "b:c", at: null }],
      shows: [{ data: "x:y", slide: "z", count: 1 }, { data: "x", slide: "y:z", count: 1 }],
    });
    const pos = new Map([...g.data.map((d) => `d:${d.id}`), "s:z", "s:y:z"].map((id) => [id, { x: 0, y: 0 }]));
    const ids = toFlow(g, pos).edges.map((e) => e.id);
    expect(new Set(ids).size).toBe(4);
  });

  test("toFlow nodes sit at their layout, in their fixed box", () => {
    const { nodes } = toFlow(G, POS);
    expect(nodes.map((n) => [n.id, n.type, n.position, n.width, n.height])).toEqual([
      ["d:a", "data", { x: 0, y: 0 }, NODE_BOX.data.w, NODE_BOX.data.h],
      ["d:q", "data", { x: 500, y: 0 }, NODE_BOX.data.w, NODE_BOX.data.h],
      ["s:s1", "slide", { x: 1000, y: 10 }, NODE_BOX.slide.w, NODE_BOX.slide.h],
    ]);
  });

  test("toFlow edges join their nodes and carry their style", () => {
    const { edges } = toFlow(G, POS);
    expect(edges.map((e) => [e.source, e.target, e.label ?? null, e.className])).toEqual([
      ["d:a", "d:q", null, "data-edge is-failed"],
      ["d:a", "d:q", "v1", "data-edge is-dashed is-failed"],
      ["d:a", "d:q", t("ui-data-canvas-previous"), "data-edge is-dashed is-failed"],
      ["d:q", "s:s1", null, "data-edge"],
    ]);
  });

  test("toFlow a node the layout lacks is a bug, not a node at the origin", () => {
    expect(() => toFlow(G, new Map())).toThrow();
  });
});

describe("selectChanges", () => {
  test("selectChanges tracks select changes and ignores the others", () => {
    const after = selectChanges(new Set(["d:a"]), [
      { type: "select", id: "d:q", selected: true },
      { type: "select", id: "d:a", selected: false },
      { type: "dimensions", id: "s:s1" },
    ]);
    expect([...after]).toEqual(["d:q"]);
  });

  test("selectChanges_no_selection_change_same_set", () => {
    // A new set would redraw the nodes, which React Flow measures again: a loop.
    const before = new Set(["d:a"]);
    expect(selectChanges(before, [{ type: "dimensions", id: "d:a" }, { type: "select", id: "d:a", selected: true }])).toBe(before);
  });
});
