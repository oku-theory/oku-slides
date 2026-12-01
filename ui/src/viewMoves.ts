// Web build only: a page never learns from the host that another page changed a tab (a data
// canvas page edits its owner deck, a deck page edits the deck a canvas page draws). The dev
// server pings `workspace` when a tab request changed a tab's info or its deck, or a workspace
// request closed tabs, and sends an mcp `changed` when query results land or the agent edits;
// either rereads the view.

import { z } from "zod";

/** An mcp event saying a tab's deck changed, whichever tab. */
const Changed = z.object({ tab: z.string(), event: z.object({ kind: z.literal("changed") }) });

function isChanged(data: string | undefined): boolean {
  try {
    return Changed.safeParse(JSON.parse(data ?? "")).success;
  } catch {
    return false;
  }
}

/** Calls `onMove` at each view move the event stream `url` tells, and after each (re)connection. */
export function subscribeViewMoves(url: string, onMove: () => void): () => void {
  const source = new EventSource(url);
  source.addEventListener("workspace", () => onMove());
  source.addEventListener("mcp", (e) => {
    if (isChanged((e as MessageEvent<string>).data)) onMove();
  });
  // A reconnection may have missed a ping.
  source.addEventListener("open", () => onMove());
  return () => source.close();
}
