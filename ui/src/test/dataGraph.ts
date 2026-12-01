// Data graphs for the data canvas tests: every field filled, only what a test names changed.

import type { DataGraph, DataNode, SlideNode } from "../dataGraph";

/** Manual data `id`, 3 rows of 2 columns `a`, `b`, version 1. */
export const dataNode = (id: string, over: Partial<DataNode> = {}): DataNode => ({
  id, name: id, kind: "manual", columns: 2, rows: 3, users: [], query_error: null, column_names: ["a", "b"],
  version: "1", ...over,
});

/** Query data `id`, ready. */
export const queryNode = (id: string, over: Partial<DataNode> = {}): DataNode =>
  dataNode(id, { kind: "query", state: "ready", ...over });

/** Slide `slide`, number `number`, untitled. */
export const slideNode = (slide: string, number: number, over: Partial<SlideNode> = {}): SlideNode => ({
  slide, number, title: null, views: [], ...over,
});

/** A graph with only the parts given; the deck has no language. */
export const graphOf = (parts: Partial<DataGraph>): DataGraph => ({
  data: [], slides: [], reads: [], shows: [], lang: null, ...parts,
});
