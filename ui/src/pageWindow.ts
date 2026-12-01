// A browser page's window, in the dev server build: every page shows one window of the view, the
// one its `?window=<label>` names (as the agent page's `?window=agent`), else the first.

import type { WorkspaceView } from "./api";

/** The window page query `search` names, if the view has it; else the first window. */
export function webWindowLabel(view: WorkspaceView, search: string): string {
  const named = new URLSearchParams(search).get("window");
  if (named !== null && view.windows.some((w) => w.label === named)) return named;
  return view.windows[0]?.label ?? "";
}

/**
 * Opens a page on the window holding deck tab `owner`'s data canvas, unless it is this page's
 * window `label`: a canvas the user moved to another window may be shown by no page yet.
 */
export function openCanvasPage(view: WorkspaceView, owner: string, label: string, open: (url: string) => void): void {
  const holder = view.windows.find((w) =>
    w.tabs.some((x) => x.document?.kind === "data_canvas" && x.document.deck_tab === owner),
  );
  if (!holder) {
    // The host answered open_data_canvas with a view lacking the canvas: a host bug.
    console.error("data canvas missing from the view", owner);
    return;
  }
  if (holder.label !== label) open(`?window=${encodeURIComponent(holder.label)}`);
}
