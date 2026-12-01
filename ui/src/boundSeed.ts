// A table's or a chart's seed bound to a data of the deck: what the "Which data?" picker inserts.

import type { Params } from "./api";
import { BASE } from "./builtinKinds";

/** The view param of each widget the picker binds: a table's `data`, a chart's `option`. */
const VIEW_PARAM: ReadonlyMap<string, string> = new Map([
  [BASE.table, "data"],
  [BASE.chart, "option"],
]);

/** Whether inserting a `kind` element asks which data it shows. */
export function bindsData(kind: string): boolean {
  return VIEW_PARAM.has(kind);
}

/**
 * `params` (a grid seed) with its view naming `data`, a copy; `null` for a kind the picker does
 * not bind, which the caller inserts as today.
 *
 * Throws when the seed has no view object: the grid's seed of a table or chart always has one.
 */
export function boundSeed(kind: string, params: Params, data: string): Params | null {
  const param = VIEW_PARAM.get(kind);
  if (param === undefined) return null;
  const view = params[param];
  if (typeof view !== "object" || view === null || Array.isArray(view)) {
    throw new Error(`the ${kind} seed has no ${param} view`);
  }
  return { ...structuredClone(params), [param]: { ...structuredClone(view), data } };
}
