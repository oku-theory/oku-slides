// A view the host broadcasts: shown, then the active tab's snapshot read again. In the web build,
// a view reread at a dev server ping: the active tab's snapshot read again only when its deck moved.

import type { TabInfo, WorkspaceView } from "./workspaceApi";

/** What showing a broadcast needs from the workspace window. */
export interface BroadcastDeps {
  /** False once the window unmounted. */
  alive: { current: boolean };
  /** Shows the view, unless a newer one is shown. */
  setView: (view: WorkspaceView) => void;
  /** Makes the active App read its snapshot again. */
  bump: () => void;
}

/**
 * Shows a broadcast view, then always makes the active App re-read its snapshot.
 *
 * Always, not only when the active tab's TabInfo changed: a notice set on the active tab
 * changes no info, and an owner deck changed by its deck-pack tab's forward must redraw.
 */
export function showBroadcast(view: WorkspaceView, deps: BroadcastDeps): void {
  if (!deps.alive.current) return;
  deps.setView(view);
  deps.bump();
}

/** Tab `tab`'s info in `view`, if it holds it. */
function infoOf(view: WorkspaceView | null, tab: string): TabInfo | undefined {
  return view?.windows.flatMap((w) => w.tabs).find((x) => x.id === tab);
}

/** Whether tab `tab`'s deck moved from `before` to `after`: its dirty or data revision changed. */
export function deckMoved(before: WorkspaceView | null, after: WorkspaceView, tab: string): boolean {
  const was = infoOf(before, tab);
  const now = infoOf(after, tab);
  if (!was || !now) return false;
  return (
    was.dirty !== now.dirty ||
    was.dirty_revision !== now.dirty_revision ||
    was.data?.graph !== now.data?.graph ||
    was.data?.in_history !== now.data?.in_history
  );
}

/** What showing a reread view needs: the view shown before it, and the tab the active App shows. */
export interface RereadDeps extends BroadcastDeps {
  shown: WorkspaceView | null;
  /** The tab whose App this window shows; null while the window is not known. */
  active: string | null;
}

/**
 * Shows a view the web build reread at a dev server ping, which comes from any page's request.
 *
 * As a broadcast when the active tab's deck moved (another page edited it: a data canvas's undo,
 * redo, derive or SQL edit), else only shown: a page's own command already rereads its snapshot.
 */
export function showReread(view: WorkspaceView, deps: RereadDeps): void {
  // An older view than the one shown is not shown (`newest`): nothing moved.
  const fresh = !deps.shown || view.generation >= deps.shown.generation;
  if (fresh && deps.active !== null && deckMoved(deps.shown, view, deps.active)) return showBroadcast(view, deps);
  if (deps.alive.current) deps.setView(view);
}
