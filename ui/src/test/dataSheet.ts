// `data-sheet` surfaces for render tests, built as the session builds them (`DataSheet` under a
// root column, its gestures written into `/edit`). Needs a DOM: the catalog imports React.

import { CATALOG_ID } from "../a2ui/catalog";
import type { Surface } from "../api";

/** A query's view in a sheet surface. */
export interface Query { sql: string; state: "pending" | "ready" | "failed"; error?: string; inputs: { id: string; name: string }[] }

/** The `data-sheet` surface of `data`, as the session builds it. */
export function sheetSurface(data: string, query?: Query): Surface {
  const sheet = {
    id: "sheet", component: "DataSheet", data: { id: data, name: data, users: 0 },
    source: query ? [] : [["a", "b"], ["x", 1]], row_ids: query ? [] : ["r1"], column_ids: query ? [] : ["c1", "c2"],
    types: query ? [] : ["text", "number"], offset: 0, total: query ? 0 : 1, ...(query ? { query } : {}),
    edit: { path: "/edit" }, action: { event: { name: "data", context: { edit: { path: "/edit" } } } },
  };
  return {
    id: "data-sheet", place: "thread", live: true, turn: null,
    messages: [
      { version: "v0.9", createSurface: { surfaceId: "data-sheet", catalogId: CATALOG_ID } },
      { version: "v0.9", updateComponents: { surfaceId: "data-sheet", components: [{ id: "root", component: "Column", children: ["sheet"] }, sheet] } },
      { version: "v0.9", updateDataModel: { surfaceId: "data-sheet", value: { edit: null } } },
    ],
  } as unknown as Surface;
}
