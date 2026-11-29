// A knowledge chip's click: the deck's knowledge tab opens, then the window holding it is asked
// for the file. Each test mounts the hook of one window at a time over one memory transport: the
// module that keeps requests is shared, so a request found there was made by the mounted window.

import { afterEach, describe, expect, spyOn, test } from "bun:test";
import "../test/dom";
import { memoryTransport } from "../test/link";
import { workspace, type TabInfo, type WorkspaceView } from "../api";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { useKnowledgeLink } = await import("./openKnowledgeFile");
const { t } = await import("../i18n");
const { pruneSubTabs, useRequestedFile } = await import("./subTabs");

const FILE = "0123456789abcdef0123456789abcdef";

const tabOf = (id: string, document: TabInfo["document"]) =>
  ({ id, title: id, dirty: false, dirty_revision: null, pristine: false, theme: null, document, created: null }) as TabInfo;
const DECK = tabOf("t-1", { kind: "deck", path: null, deck_uid: null });
const KNOWLEDGE = tabOf("t-4", { kind: "knowledge", deck_tab: "t-1" });
/** Deck tab `t-1` in `main`, its knowledge tab `t-4` in `other` (or in `main` when `together`). */
const viewOf = ({ together = false, detached = false } = {}): WorkspaceView => ({
  generation: 3, focused: "main", agent_detached: detached, import_picks: [],
  windows: together
    ? [{ label: "main", active: "t-4", tabs: [DECK, KNOWLEDGE] }]
    : [{ label: "main", active: "t-1", tabs: [DECK] }, { label: "other", active: "t-4", tabs: [KNOWLEDGE] }],
});

const mounted: (() => Promise<void>)[] = [];
afterEach(async () => {
  for (const unmount of mounted.splice(0)) await unmount();
  pruneSubTabs(new Set());
});

async function mount(node: () => null) {
  const root = createRoot(document.createElement("div"));
  await act(async () => root.render(createElement(node)));
  mounted.push(async () => act(async () => root.unmount()));
}

/** Mounts window `label`'s knowledge link over `transport`, its `run` applying nothing. */
async function windowLink(label: string, view: WorkspaceView, transport = memoryTransport()) {
  const failed: string[] = [];
  const ran: string[] = [];
  let open: (deckTab: string, file: string) => void = () => {};
  await mount(() => {
    open = useKnowledgeLink({
      label, view, transport, fail: (m) => void failed.push(m),
      run: (p) => (ran.push(label), p.catch(() => null)),
    });
    return null;
  });
  return { transport, failed, ran, open: (deckTab: string, file: string) => act(async () => open(deckTab, file)) };
}

/** The files knowledge tab `tab` is asked for, taken by a mounted listener. */
async function requested(tab: string) {
  const got: string[] = [];
  await mount(() => {
    useRequestedFile(tab, (file) => (got.push(file), true));
    return null;
  });
  return got;
}

describe("openKnowledgeFile", () => {
  test("openKnowledgeFile requests the file in the deck's knowledge tab", async () => {
    const view = viewOf({ together: true });
    const ws = spyOn(workspace, "openKnowledge").mockResolvedValue(view);
    try {
      const w = await windowLink("main", view);
      await w.open("t-1", FILE);
      expect(ws.mock.calls).toEqual([["t-1"]]);
      expect(w.transport.sent).toEqual([{ to: "main", kind: "knowledge-file", window: "main", tab: "t-4", file: FILE }]);
      expect(await requested("t-4")).toEqual([FILE]);
    } finally {
      ws.mockRestore();
    }
  });

  test("openKnowledgeFile asks the window holding the knowledge tab, never its own", async () => {
    const view = viewOf();
    const ws = spyOn(workspace, "openKnowledge").mockResolvedValue(view);
    try {
      const main = await windowLink("main", view);
      await main.open("t-1", FILE);
      expect(main.transport.sent).toEqual([{ to: "main", kind: "knowledge-file", window: "other", tab: "t-4", file: FILE }]);
      // The clicking window keeps no request for a tab of another window.
      const got = await requested("t-4");
      expect(got).toEqual([]);
      // The window holding it takes the request.
      const other = await windowLink("other", view);
      await act(async () => other.transport.send(main.transport.sent[0]));
      expect(got).toEqual([FILE]);
    } finally {
      ws.mockRestore();
    }
  });

  test("openKnowledgeFile refused by the host asks nothing", async () => {
    const ws = spyOn(workspace, "openKnowledge").mockRejectedValue(new Error("refused"));
    try {
      const w = await windowLink("main", viewOf({ together: true }));
      await w.open("t-1", FILE);
      expect([w.ran, w.transport.sent, w.failed]).toEqual([["main"], [], []]);
    } finally {
      ws.mockRestore();
    }
  });

  test("openKnowledgeFile without a knowledge tab in the view fails", async () => {
    const ws = spyOn(workspace, "openKnowledge").mockResolvedValue({ ...viewOf(), windows: [viewOf().windows[0]] });
    const log = spyOn(console, "error").mockImplementation(() => {});
    try {
      const w = await windowLink("main", viewOf());
      await w.open("t-1", FILE);
      // The banner gets the localized message, the English detail goes to the console.
      expect([w.transport.sent, w.failed]).toEqual([[], [t("ui-knowledge-open-failed")]]);
      expect(w.failed[0]).not.toContain("open_knowledge");
      expect(log.mock.calls.flat().join(" ")).toContain("open_knowledge left no knowledge tab for t-1");
    } finally {
      log.mockRestore();
      ws.mockRestore();
    }
  });

  test("useKnowledgeLink with the knowledge tab active opens a chip from the detached agent window", async () => {
    const view = viewOf({ together: true, detached: true });
    const ws = spyOn(workspace, "openKnowledge").mockResolvedValue(view);
    try {
      const w = await windowLink("main", view);
      await act(async () => w.transport.send({ to: "main", kind: "open-knowledge", tab: "t-1", file: FILE }));
      expect(ws.mock.calls).toEqual([["t-1"]]);
      expect(await requested("t-4")).toEqual([FILE]);
    } finally {
      ws.mockRestore();
    }
  });

  test("useKnowledgeLink leaves an agent window chip to the window holding the deck tab", async () => {
    const view = viewOf({ detached: true });
    const ws = spyOn(workspace, "openKnowledge").mockResolvedValue(view);
    try {
      const other = await windowLink("other", view);
      await act(async () => other.transport.send({ to: "main", kind: "open-knowledge", tab: "t-1", file: FILE }));
      expect(ws.mock.calls).toEqual([]);
    } finally {
      ws.mockRestore();
    }
  });

  test("a closed tab's request is pruned", async () => {
    const w = await windowLink("main", viewOf({ together: true }));
    await act(async () => w.transport.send({ to: "main", kind: "knowledge-file", window: "main", tab: "t-4", file: FILE }));
    pruneSubTabs(new Set());
    expect(await requested("t-4")).toEqual([]);
  });
});
