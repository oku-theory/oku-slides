// One data's `data-sheet` surface, read from the session: in the data pane (`useDeckData`) and in
// each data canvas node. Each caller holds its own surface, drawn by its own message processor
// (the surface id is single-instance per processor); like every session surface it is never
// freed in an effect cleanup (`useSessionSurface`).

import type { Snapshot, TabApi } from "./api";
import type { QuickAction } from "./agent/quick";
import { type HostSettings, useSessionSurface } from "./useHostSettings";

/** Surface of one data's rows. */
export const DATA_SHEET = "data-sheet";

/** The data and first row a sheet shows. */
export interface SheetScope {
  data: string;
  offset: number;
}

/**
 * The sheet of `data` from row `offset`, read while `active`, again when `key` (what else can
 * change it: a snapshot number, a data version) or the scope moves. `onGone` hears of a data
 * the session no longer holds (removed by an undo, the agent, a peer).
 */
export function useDataSheetSurface({ api, data, offset, active, key, send, run, say, onGone }: {
  api: TabApi;
  data: string;
  offset: number;
  active: boolean;
  key: string;
  send: (scope: SheetScope, action: QuickAction) => Promise<Snapshot> | null;
  run: (p: Promise<Snapshot>) => Promise<Snapshot | null>;
  say: (m: string, error?: boolean) => void;
  onGone?: (data: string) => void;
}): HostSettings {
  return useSessionSurface({
    ids: [DATA_SHEET],
    active,
    scope: { data, offset },
    key: [data, offset, key].join("|"),
    fetch: (scope) =>
      api.dataSheet(scope.data, scope.offset).then((read) => {
        if (!read) onGone?.(scope.data);
        return read;
      }),
    send,
    run,
    say,
  });
}
