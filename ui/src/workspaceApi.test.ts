import { afterEach, describe, expect, test } from "bun:test";
import {
  closeStays,
  linkedTabs,
  ownerLook,
  sessionTab,
  type TabDocument,
  type TabInfo,
  tabPath,
  type WindowView,
  type WorkspaceView,
  workspace,
} from "./workspaceApi";

const tab = (document: TabDocument): TabInfo => ({
  id: "t-1",
  title: "essai",
  dirty: false,
  pristine: false,
  theme: null,
  document,
});

describe("tabPath", () => {
  test("a deck with a file: its path", () => {
    expect(tabPath(tab({ kind: "deck", path: "/d/a.oku-slides.pdf", deck_uid: "u" }))).toBe("/d/a.oku-slides.pdf");
  });

  test("a deck without a file: null", () => {
    expect(tabPath(tab({ kind: "deck", path: null, deck_uid: null }))).toBeNull();
  });

  test("a help tab: null", () => {
    expect(tabPath(tab({ kind: "help", locale: "fr" }))).toBeNull();
  });

  test("a pack tab: null", () => {
    expect(tabPath(tab({ kind: "pack", pack: "a7e11e40-0000-4000-8000-000000000001" }))).toBeNull();
  });

  test("tabPath of a deck_pack tab is null", () => {
    expect(tabPath(tab({ kind: "deck_pack", deck_tab: "t-1", pack: "a7e11e40-0000-4000-8000-000000000001" }))).toBeNull();
  });

  test("tabPath of a data canvas tab is null", () => {
    expect(tabPath(tab({ kind: "data_canvas", deck_tab: "t-1" }))).toBeNull();
  });

  test("tabPath of a knowledge tab is null", () => {
    expect(tabPath(tab({ kind: "knowledge", deck_tab: "t-1" }))).toBeNull();
  });

  test("an unknown kind (a newer host): null, not a throw", () => {
    const unknown = { kind: "slides", path: "/x" } as unknown as TabDocument;
    expect(tabPath(tab(unknown))).toBeNull();
  });
});

const PACK = "a7e11e40-0000-4000-8000-000000000001";
/** Tab `id` editing `document`. */
const tabIn = (id: string, document: TabDocument = { kind: "deck", path: null, deck_uid: null }): TabInfo => ({ ...tab(document), id, title: id });
const linked = (id: string, owner: string) => tabIn(id, { kind: "deck_pack", deck_tab: owner, pack: PACK });
const win = (label: string, tabs: TabInfo[]): WindowView => ({ label, active: tabs[0]?.id ?? "", tabs });
const viewOf = (...windows: WindowView[]): WorkspaceView => ({ generation: 1, focused: "w-1", agent_detached: false, import_picks: [], windows });

describe("ownerLook", () => {
  const deck = { ...tab({ kind: "deck", path: null, deck_uid: "u" }), dirty_revision: null };

  test("ownerLook_changes_with_theme_and_each_edit", () => {
    const base = ownerLook(deck);
    expect(ownerLook({ ...deck, theme: "th-2" })).not.toBe(base);
    expect(ownerLook({ ...deck, dirty: true, dirty_revision: 1 })).not.toBe(base);
    expect(ownerLook({ ...deck, dirty: true, dirty_revision: 2 })).not.toBe(ownerLook({ ...deck, dirty: true, dirty_revision: 1 }));
  });

  test("ownerLook_same_info_same_look", () => {
    expect(ownerLook({ ...deck, id: "t-1", title: "renamed" })).toBe(ownerLook(deck));
  });
});

describe("linkedTabs", () => {
  test("linkedTabs of a deck tab lists its deck_pack tabs in every window", () => {
    const windows = [win("w-1", [tabIn("t-1"), linked("t-2", "t-1"), linked("t-3", "t-9")]), win("w-2", [linked("t-4", "t-1")])];
    expect(linkedTabs(windows, "t-1").map((x) => x.id)).toEqual(["t-2", "t-4"]);
  });
});

describe("sessionTab", () => {
  const view = () => viewOf(win("w-1", [tabIn("t-1"), tabIn("t-2", { kind: "knowledge", deck_tab: "t-1" })]));

  test("sessionTab of a knowledge tab is its owner deck tab", () => {
    expect(sessionTab(view(), "t-2")).toBe("t-1");
  });

  test("sessionTab_data_canvas_maps_to_owner", () => {
    expect(sessionTab(viewOf(win("w-1", [tabIn("t-1")]), win("w-2", [tabIn("t-3", { kind: "data_canvas", deck_tab: "t-1" })])), "t-3")).toBe("t-1");
  });

  test("sessionTab of a deck tab is itself", () => {
    expect(sessionTab(view(), "t-1")).toBe("t-1");
  });

  test("sessionTab of a tab the view lacks is itself", () => {
    expect(sessionTab(view(), "t-9")).toBe("t-9");
  });
});

describe("closeStays", () => {
  test("closeStays of an owner whose linked tab is the only other tab is true in the browser", () => {
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1"), linked("t-2", "t-1")])), "w-1", "t-1", false)).toBe(true);
  });

  test("closeStays in Tauri is false", () => {
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1")])), "w-1", "t-1", true)).toBe(false);
  });

  test("closeStays of a lone plain tab is true in the browser", () => {
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1")])), "w-1", "t-1", false)).toBe(true);
  });

  test("closeStays of a deck-pack tab beside its owner is false", () => {
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1"), linked("t-2", "t-1")])), "w-1", "t-2", false)).toBe(false);
  });

  test("closeStays of an owner with another plain tab is false", () => {
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1"), linked("t-2", "t-1"), tabIn("t-3")])), "w-1", "t-1", false)).toBe(false);
  });

  test("closeStays of an owner whose knowledge tab is the only other tab is true in the browser", () => {
    const knowledge = tabIn("t-2", { kind: "knowledge", deck_tab: "t-1" });
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1")]), win("w-2", [knowledge])), "w-1", "t-1", false)).toBe(true);
  });

  test("closeStays of an owner whose knowledge and data canvas are the only other tabs is true in the browser", () => {
    const knowledge = tabIn("t-2", { kind: "knowledge", deck_tab: "t-1" });
    const canvas = tabIn("t-3", { kind: "data_canvas", deck_tab: "t-1" });
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1"), knowledge]), win("w-2", [canvas])), "w-1", "t-1", false)).toBe(true);
  });

  test("closeStays of a data canvas tab alone in its window is false", () => {
    const canvas = tabIn("t-3", { kind: "data_canvas", deck_tab: "t-1" });
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1")]), win("w-2", [canvas])), "w-2", "t-3", false)).toBe(false);
  });

  test("closeStays of a knowledge tab beside its owner is false", () => {
    const knowledge = tabIn("t-2", { kind: "knowledge", deck_tab: "t-1" });
    expect(closeStays(viewOf(win("w-1", [tabIn("t-1"), knowledge])), "w-1", "t-2", false)).toBe(false);
  });
});

const realFetch = globalThis.fetch;
afterEach(() => {
  globalThis.fetch = realFetch;
});

/** Replaces fetch with a recorder answering `status` and `reply`; returns the sent bodies. */
function recordFetch(status: number, reply: unknown): unknown[] {
  const sent: unknown[] = [];
  globalThis.fetch = (async (_url: string, init?: RequestInit) => {
    sent.push(JSON.parse(String(init?.body)));
    return new Response(JSON.stringify(reply), { status });
  }) as unknown as typeof fetch;
  return sent;
}

describe("new pack and new theme requests", () => {
  test("newPack sends new_pack with the active tab and the kind", async () => {
    const sent = recordFetch(200, viewOf());
    await workspace.newPack("t-9", "layouts");
    expect(sent).toEqual([{ cmd: "new_pack", tab: "t-9", kind: "layouts" }]);
  });

  test("newTheme sends new_theme with the active tab", async () => {
    const sent = recordFetch(200, viewOf());
    await workspace.newTheme("t-9");
    expect(sent).toEqual([{ cmd: "new_theme", tab: "t-9" }]);
  });

  test("openKnowledge sends open_knowledge with the deck tab", async () => {
    const sent = recordFetch(200, viewOf());
    await workspace.openKnowledge("t-9");
    expect(sent).toEqual([{ cmd: "open_knowledge", tab: "t-9" }]);
  });

  test("openDataCanvas sends open_data_canvas with the deck tab", async () => {
    const sent = recordFetch(200, viewOf());
    await workspace.openDataCanvas("t-9");
    expect(sent).toEqual([{ cmd: "open_data_canvas", tab: "t-9" }]);
  });

  test("focusTab sends focus_tab with the tab", async () => {
    const sent = recordFetch(200, viewOf());
    await workspace.focusTab("t-9");
    expect(sent).toEqual([{ cmd: "focus_tab", tab: "t-9" }]);
  });

  test("newPack refused by the host rejects with its error", async () => {
    recordFetch(400, { error: "read only" });
    await expect(workspace.newPack("t-9", "widgets")).rejects.toThrow("read only");
  });
});
