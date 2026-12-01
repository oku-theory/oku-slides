// The data canvas layout: dagre places the graph left to right in fixed boxes, inputs before the
// queries reading them, slides in a last column of their own, data with no edge in the first.
// It is recomputed only when `layoutKey` changes: a cell edit, a rename or a state change keeps
// every node where it is.

import dagre from "@dagrejs/dagre";
import type { DataGraph, ReadEdge } from "../dataGraph";

/** The fixed box of each node kind: a data's sheet scrolls inside its box. */
export const NODE_BOX = { data: { w: 360, h: 280 }, slide: { w: 180, h: 64 } } as const;

/** Space between two nodes of a column, and between two columns. */
const NODE_GAP = 40;
const RANK_GAP = 120;

/** A node's top-left corner. */
export interface Point {
  x: number;
  y: number;
}

/** The canvas id of data `id` and of slide `slide`. */
export const dataId = (id: string) => `d:${id}`;
export const slideId = (slide: string) => `s:${slide}`;

/** A read's version, as a key: empty for the current one. */
export const atKey = (at: ReadEdge["at"]) => (at === null ? "" : at.kind === "tag" ? `tag:${at.name}` : "previous");

/** The graph's shape: node ids and edge endpoints, sorted; nothing a cell edit or a rename changes. */
export function layoutKey(g: DataGraph): string {
  const sorted = (xs: string[][]) => xs.map((x) => JSON.stringify(x)).sort();
  return JSON.stringify([
    sorted(g.data.map((d) => [dataId(d.id)])),
    sorted(g.slides.map((s) => [slideId(s.slide)])),
    sorted(g.reads.map((r) => [r.from, r.to, atKey(r.at)])),
    sorted(g.shows.map((s) => [s.data, s.slide])),
  ]);
}

/** Each node's top-left corner, by canvas id. */
export function layout(g: DataGraph): Map<string, Point> {
  const linked = new Set([...g.reads.flatMap((r) => [r.from, r.to]), ...g.shows.map((s) => s.data)]);
  const shown = new Set(g.shows.map((s) => s.slide));
  const dg = new dagre.graphlib.Graph();
  dg.setGraph({ rankdir: "LR", nodesep: NODE_GAP, ranksep: RANK_GAP, marginx: 0, marginy: 0 });
  dg.setDefaultEdgeLabel(() => ({}));
  for (const d of g.data) if (linked.has(d.id)) dg.setNode(dataId(d.id), { width: NODE_BOX.data.w, height: NODE_BOX.data.h });
  for (const s of g.slides) if (shown.has(s.slide)) dg.setNode(slideId(s.slide), { width: NODE_BOX.slide.w, height: NODE_BOX.slide.h });
  for (const r of g.reads) dg.setEdge(dataId(r.from), dataId(r.to));
  for (const s of g.shows) dg.setEdge(dataId(s.data), slideId(s.slide));
  dagre.layout(dg);

  const pos = new Map<string, Point>();
  const centre = (id: string) => dg.node(id) as { x: number; y: number };
  for (const d of g.data) {
    if (!linked.has(d.id)) continue;
    const c = centre(dataId(d.id));
    pos.set(dataId(d.id), { x: c.x - NODE_BOX.data.w / 2, y: c.y - NODE_BOX.data.h / 2 });
  }
  const dataRight = Math.max(0, ...[...pos.values()].map((p) => p.x + NODE_BOX.data.w));
  const bottom = Math.max(0, ...[...pos.values()].map((p) => p.y + NODE_BOX.data.h + NODE_GAP));

  // Slides: one last column, in dagre's vertical order (fewer crossings), then those showing no
  // data in deck order; each pushed down past the one above it.
  const slideX = g.data.length === 0 ? 0 : Math.max(dataRight, NODE_BOX.data.w) + RANK_GAP;
  const dagreY = (slide: string) => (shown.has(slide) ? centre(slideId(slide)).y - NODE_BOX.slide.h / 2 : Infinity);
  const slides = g.slides.map((s, i) => ({ id: slideId(s.slide), y: dagreY(s.slide), i }));
  slides.sort((a, b) => a.y - b.y || a.i - b.i);
  let next = 0;
  for (const s of slides) {
    const y = Number.isFinite(s.y) ? Math.max(s.y, next) : next;
    pos.set(s.id, { x: slideX, y });
    next = y + NODE_BOX.slide.h + NODE_GAP;
  }

  // Data with no edge: the first column, below the rest.
  let orphanY = bottom;
  for (const d of g.data) {
    if (linked.has(d.id)) continue;
    pos.set(dataId(d.id), { x: 0, y: orphanY });
    orphanY += NODE_BOX.data.h + NODE_GAP;
  }
  return pos;
}
