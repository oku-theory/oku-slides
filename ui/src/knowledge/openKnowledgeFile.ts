// A receipt's knowledge chip: the deck's knowledge tab opens (or shows), then the window holding
// it shows the file. One `useKnowledgeLink` per main window, in its Workspace: it stays mounted
// whichever tab is active, takes the chips clicked in the detached agent window, and the file
// requests meant for its own knowledge tabs.

import { useEffect, useRef } from "react";
import { errorText, knowledgeTabOf, workspace, type WorkspaceView } from "../api";
import { linkTransport, type LinkTransport } from "../agent/link";
import { t } from "../i18n";
import { requestFile } from "./subTabs";

/** Applies a workspace request's view; `null` once it said the refusal (Workspace's `run`). */
export type RunView = (p: Promise<WorkspaceView>) => Promise<WorkspaceView | null>;

/**
 * Opens deck tab `deckTab`'s knowledge tab through `run`, then asks the window holding it, over
 * the link, to show file `file` there: the tab may lie in another window. Resolves without asking
 * when `run` refused; rejects when the view has no knowledge tab for the deck (a host bug).
 */
export async function openKnowledgeFile(deckTab: string, file: string, run: RunView, transport: LinkTransport): Promise<void> {
  const view = await run(workspace.openKnowledge(deckTab));
  if (!view) return;
  const tab = knowledgeTabOf(view.windows, deckTab);
  const win = tab && view.windows.find((w) => w.tabs.some((x) => x.id === tab.id));
  if (!tab || !win) {
    // The banner shows the localized message; the English detail is for diagnostics.
    console.error(`open_knowledge left no knowledge tab for ${deckTab}`);
    throw new Error(t("ui-knowledge-open-failed"));
  }
  transport.send({ to: "main", kind: "knowledge-file", window: win.label, tab: tab.id, file });
}

export interface KnowledgeLinkInput {
  /** This window's label; `null` until known (nothing is taken). */
  label: string | null;
  view: WorkspaceView | null;
  run: RunView;
  /** Shows an error in the window. */
  fail: (message: string) => void;
  transport?: LinkTransport;
}

/**
 * The window's knowledge chip handling. Requests a `knowledge-file` addressed to this window;
 * opens a chip clicked in the detached agent window when this window holds its deck tab (exactly
 * one window does). Returns the opener for this window's own receipts.
 */
export function useKnowledgeLink({ label, view, run, fail, transport = linkTransport() }: KnowledgeLinkInput): (deckTab: string, file: string) => void {
  const latest = useRef({ label, view, run, fail, transport });
  latest.current = { label, view, run, fail, transport };
  const open = useRef((deckTab: string, file: string) => {
    const l = latest.current;
    void openKnowledgeFile(deckTab, file, l.run, l.transport).catch((e) => latest.current.fail(errorText(e)));
  }).current;
  useEffect(
    () => transport.listen((m) => {
      const { label: own, view: v } = latest.current;
      if (m.to !== "main" || own === null) return;
      if (m.kind === "knowledge-file" && m.window === own) requestFile(m.tab, m.file);
      const holds = v?.windows.find((w) => w.label === own)?.tabs.some((x) => x.id === m.tab) ?? false;
      if (m.kind === "open-knowledge" && v?.agent_detached && holds) open(m.tab, m.file);
    }),
    [transport, open],
  );
  return open;
}
