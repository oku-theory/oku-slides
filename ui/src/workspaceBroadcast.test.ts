// A view broadcast by the host: shown, then the active tab's snapshot read again.
import { describe, expect, test } from "bun:test";
import { showBroadcast, showReread } from "./workspaceBroadcast";
import type { TabInfo, WorkspaceView } from "./workspaceApi";

const tab = (dirty: boolean): TabInfo => ({
  id: "t-1",
  title: "deck",
  dirty,
  pristine: false,
  theme: null,
  document: { kind: "deck", path: null, deck_uid: null },
});
const view = (generation: number, dirty: boolean): WorkspaceView => ({
  generation,
  focused: "w-1",
  agent_detached: false,
  import_picks: [],
  windows: [{ label: "w-1", active: "t-1", tabs: [tab(dirty)] }],
});

describe("showBroadcast", () => {
  test("Workspace re-reads the active tab snapshot when its TabInfo changes", () => {
    const shown: WorkspaceView[] = [];
    let bumps = 0;
    const deps = { alive: { current: true }, setView: (v: WorkspaceView) => shown.push(v), bump: () => (bumps += 1) };
    showBroadcast(view(2, true), deps);
    expect(shown.map((v) => v.windows[0]?.tabs[0]?.dirty)).toEqual([true]);
    expect(bumps).toBe(1);
  });

  test("showBroadcast after unmount shows nothing", () => {
    let calls = 0;
    const deps = { alive: { current: false }, setView: () => (calls += 1), bump: () => (calls += 1) };
    showBroadcast(view(2, true), deps);
    expect(calls).toBe(0);
  });
});

/** A deck page's view: tab t-1 active, at dirty revision `revision` and data graph `graph`. */
const deckAt = (generation: number, revision: number | null, graph = "1"): WorkspaceView => ({
  ...view(generation, revision !== null),
  windows: [{ label: "w-1", active: "t-1", tabs: [{ ...tab(revision !== null), dirty_revision: revision, data: { graph, in_history: false } }] }],
});

/** Shows `next` over `shown` as a reread view; the views shown and the bumps asked. */
function reread(shown: WorkspaceView | null, next: WorkspaceView, active: string | null = "t-1") {
  const out = { shown: [] as WorkspaceView[], bumps: 0 };
  const deps = { alive: { current: true }, setView: (v: WorkspaceView) => out.shown.push(v), bump: () => (out.bumps += 1) };
  showReread(next, { ...deps, shown, active });
  return out;
}

describe("showReread", () => {
  test("deck page rereads its snapshot when another page's undo moved its dirty revision", () => {
    const out = reread(deckAt(2, 3), deckAt(3, 4));
    expect(out.shown).toHaveLength(1);
    expect(out.bumps).toBe(1);
  });

  test("deck page rereads its snapshot when another page's derive moved its data graph", () => {
    expect(reread(deckAt(2, 3, "1"), deckAt(3, 3, "2")).bumps).toBe(1);
  });

  test("deck page rereads its snapshot when an undo back to the save cleared its dirty revision", () => {
    expect(reread(deckAt(2, 3), deckAt(3, null)).bumps).toBe(1);
  });

  test("showReread with the active deck unmoved only shows the view", () => {
    const out = reread(deckAt(2, 3), deckAt(3, 3));
    expect(out.shown).toHaveLength(1);
    expect(out.bumps).toBe(0);
  });

  test("showReread of an older view asks no reread", () => {
    expect(reread(deckAt(5, 4), deckAt(3, 3)).bumps).toBe(0);
  });

  test("showReread before the window is known asks no reread", () => {
    expect(reread(null, deckAt(3, 4)).bumps).toBe(0);
    expect(reread(deckAt(2, 3), deckAt(3, 4), null).bumps).toBe(0);
  });

  test("showReread after unmount shows nothing", () => {
    const shown: WorkspaceView[] = [];
    let bumps = 0;
    const deps = { alive: { current: false }, setView: (v: WorkspaceView) => shown.push(v), bump: () => (bumps += 1) };
    showReread(deckAt(3, 4), { ...deps, shown: deckAt(2, 3), active: "t-1" });
    expect(shown).toHaveLength(0);
    expect(bumps).toBe(0);
  });
});
