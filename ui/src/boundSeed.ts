// A table's or a chart's seed bound to a data of the deck: what the "Which data?" picker inserts.

import type { Params } from "./api";
import { BASE } from "./builtinKinds";

/** The view param of each widget the picker binds: a table's `data`, a chart's `option`. */
const VIEW_PARAM: ReadonlyMap<string, string> = new Map([
  [BASE.table, "data"],
  [BASE.chart, "option"],
]);

/** The kinds whose view may be its data alone: a table without projection shows every column. */
const DATA_ONLY_VIEW: ReadonlySet<string> = new Set([BASE.table]);

/** The view object of `params` under `param`, or `null` when it holds none. */
function viewOf(params: Params, param: string): Params | null {
  const view = params[param];
  return typeof view === "object" && view !== null && !Array.isArray(view) ? (view as Params) : null;
}

/**
 * Whether inserting a `kind` element seeded with `params` asks which data it shows: a table, or
 * a chart whose seed has its view. A Base pinned from before data entities seeds none, its
 * inline-data example dropped by the grid; a chart cannot be bound without series (t-1943).
 */
export function bindsData(kind: string, params: Params): boolean {
  const param = VIEW_PARAM.get(kind);
  return param !== undefined && (DATA_ONLY_VIEW.has(kind) || viewOf(params, param) !== null);
}

/** Whether a `kind` element seeded with `params` shows data but cannot be bound from its seed. */
export function unbindableSeed(kind: string, params: Params): boolean {
  return VIEW_PARAM.has(kind) && !bindsData(kind, params);
}

/**
 * `params` (a grid seed) with its view naming `data`, a copy; `null` for a kind the picker does
 * not bind, which the caller inserts as today. A table seed without its view gets `{ data }`.
 *
 * Throws when a chart seed has no view object: callers ask only when `bindsData` holds.
 */
export function boundSeed(kind: string, params: Params, data: string): Params | null {
  const param = VIEW_PARAM.get(kind);
  if (param === undefined) return null;
  const view = viewOf(params, param) ?? (DATA_ONLY_VIEW.has(kind) ? {} : null);
  if (view === null) {
    throw new Error(`the ${kind} seed has no ${param} view`);
  }
  return { ...structuredClone(params), [param]: { ...structuredClone(view), data } };
}
