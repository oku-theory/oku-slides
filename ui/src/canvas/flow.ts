// The data graph as React Flow nodes and edges, placed by the layout. Pure: the canvas keeps
// only which elements are selected beside it. Edge ids join their endpoints as JSON, so ids
// holding `:` never collide.

import type { Edge, Node } from "@xyflow/react";
import type { DataGraph, DataNode, SlideNode } from "../dataGraph";
import { edgeStyle } from "./edges";
import { atKey, dataId, NODE_BOX, slideId, type Point } from "./layout";

export type DataFlowNode = Node<{ node: DataNode }, "data">;
export type SlideFlowNode = Node<{ slide: SlideNode }, "slide">;

/** Nodes and edges for `g`, each node at its place in `pos`; a node `pos` lacks is a bug. */
export function toFlow(g: DataGraph, pos: ReadonlyMap<string, Point>): { nodes: (DataFlowNode | SlideFlowNode)[]; edges: Edge[] } {
  const at = (id: string) => {
    const p = pos.get(id);
    if (!p) throw new Error(`data canvas: no layout for ${id}`);
    return p;
  };
  const byId = new Map(g.data.map((d) => [d.id, d]));
  const nodes = [
    ...g.data.map((d): DataFlowNode => ({
      id: dataId(d.id), type: "data", position: at(dataId(d.id)), width: NODE_BOX.data.w, height: NODE_BOX.data.h, data: { node: d },
    })),
    ...g.slides.map((s): SlideFlowNode => ({
      id: slideId(s.slide), type: "slide", position: at(slideId(s.slide)), width: NODE_BOX.slide.w, height: NODE_BOX.slide.h, data: { slide: s },
    })),
  ];
  const edges: Edge[] = [
    ...g.reads.map((r): Edge => {
      const target = byId.get(r.to);
      if (!target) throw new Error(`data canvas: read into unknown data ${r.to}`);
      const look = edgeStyle(r, target);
      return {
        id: `r:${JSON.stringify([r.from, r.to, atKey(r.at)])}`, source: dataId(r.from), target: dataId(r.to),
        ...(look.label === null ? {} : { label: look.label }),
        className: ["data-edge", look.dashed && "is-dashed", look.failed && "is-failed"].filter(Boolean).join(" "),
      };
    }),
    ...g.shows.map((s): Edge => ({ id: `s:${JSON.stringify([s.data, s.slide])}`, source: dataId(s.data), target: slideId(s.slide), className: "data-edge" })),
  ];
  return { nodes, edges };
}

/**
 * `selected` after React Flow's changes: only `select` changes count. Unchanged, it is the same
 * set: a new one would redraw the nodes, which React Flow measures again, and so on.
 */
export function selectChanges(selected: ReadonlySet<string>, changes: readonly { type: string; id?: string; selected?: boolean }[]): ReadonlySet<string> {
  const next = new Set(selected);
  for (const c of changes) {
    if (c.type !== "select" || c.id === undefined) continue;
    if (c.selected) next.add(c.id);
    else next.delete(c.id);
  }
  return next.size === selected.size && [...next].every((id) => selected.has(id)) ? selected : next;
}
