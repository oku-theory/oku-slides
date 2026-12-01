// A slide node clicked in the data canvas: the owner deck tab is focused in its window, then that
// window, asked over the link (it may be another one), shows the slide. One `useShowSlideLink`
// per main window, in its Workspace: it takes the requests meant for its own deck tabs.

import { useEffect, useRef } from "react";
import { documentKind } from "../tabKind";
import { workspace, type WorkspaceView } from "../api";
import { linkTransport, type LinkMessage, type LinkTransport } from "../agent/link";
import { t } from "../i18n";
import type { RunView } from "../knowledge/openKnowledgeFile";
import { requestSlide } from "./slideRequests";

/**
 * Focuses deck tab `owner` through `run`, then asks the window the view names as holding it to
 * show slide `slide`. Resolves without asking when `run` refused; rejects when the view lacks
 * the owner (a host bug).
 */
export async function revealSlide(owner: string, slide: string, run: RunView, transport: LinkTransport): Promise<void> {
  const view = await run(workspace.focusTab(owner));
  if (!view) return;
  const win = view.windows.find((w) => w.tabs.some((x) => x.id === owner));
  if (!win) {
    // The toast shows the localized message; the English detail is for diagnostics.
    console.error(`focus_tab left no window holding ${owner}`);
    throw new Error(t("ui-data-canvas-reveal-failed"));
  }
  transport.send({ to: "main", kind: "show-slide", window: win.label, tab: owner, slide });
}

/** Requests the slide of a `show-slide` addressed to window `label`, for a deck tab it holds. */
export function receiveShowSlide(m: LinkMessage, label: string, view: WorkspaceView): void {
  if (m.kind !== "show-slide" || m.window !== label) return;
  const tab = view.windows.find((w) => w.label === label)?.tabs.find((x) => x.id === m.tab);
  if (tab && documentKind(tab.document) === "deck") requestSlide(m.tab, m.slide);
}

/** Takes the `show-slide` messages meant for this window (`label`, `null` until known). */
export function useShowSlideLink(label: string | null, view: WorkspaceView | null, transport: LinkTransport = linkTransport()): void {
  const latest = useRef({ label, view });
  latest.current = { label, view };
  useEffect(
    () =>
      transport.listen((m) => {
        const { label: own, view: v } = latest.current;
        if (own !== null && v) receiveShowSlide(m, own, v);
      }),
    [transport],
  );
}
