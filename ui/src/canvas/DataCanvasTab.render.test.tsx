// The data canvas tab's shell: the owner's revision decides between a loading line, the history
// notice and the canvas; a graph the host withholds outside history is an error, never the notice;
// ⌘Z / ⇧⌘Z outside an editor undo and redo on the owner; the shell wears the owner deck's theme,
// read again at each new look.

import { afterAll, afterEach, beforeAll, describe, expect, test } from "bun:test";
import "../test/dom";
import type { Appearance, DataRevision } from "../api";
import type { DataCanvasCalls } from "./DataCanvasTab";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { DataCanvasTab } = await import("./DataCanvasTab");
const { t } = await import("../i18n");

/** An owner appearance whose slide background is `bg`. */
function appearance(bg: string): Appearance {
  return { scheme: "light", slide: { bg }, app: {}, variants: {}, metrics: {}, font_display: [], font_body: [], chart_palette: [] };
}

/** What the host answers `data_graph` and `snapshot`; the other commands it was asked; snapshots read. */
let graph: unknown = null;
let owner: Appearance = appearance("#112233");
let asked: string[] = [];
let snapshots = 0;
const realFetch = globalThis.fetch;
beforeAll(() => {
  globalThis.fetch = (async (_url: string, init?: { body?: string }) => {
    const cmd = (JSON.parse(init?.body ?? "{}") as { req?: { cmd?: string } }).req?.cmd ?? "";
    if (cmd === "snapshot") {
      snapshots += 1;
      return new Response(JSON.stringify({ appearance: owner }), { status: 200 });
    }
    asked.push(cmd);
    return new Response(JSON.stringify(cmd === "data_graph" ? graph : null), { status: 200 });
  }) as typeof fetch;
});
afterAll(() => {
  globalThis.fetch = realFetch;
});

let mounted: { root: ReturnType<typeof createRoot>; host: HTMLElement } | null = null;
afterEach(async () => {
  graph = null;
  owner = appearance("#112233");
  asked = [];
  snapshots = 0;
  document.documentElement.style.removeProperty("--t-bg");
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

const LIVE: DataRevision = { graph: "1", in_history: false };

/** The shell of owner `t-1` at look `look`; its children mark themselves and hand out their calls. */
function shell(revision: DataRevision | undefined, look: string, onCalls: (c: DataCanvasCalls) => void) {
  return createElement(DataCanvasTab, {
    tab: "t-9",
    owner: "t-1",
    revision,
    look,
    canvasOpen: () => true,
    children: (c: DataCanvasCalls) => {
      onCalls(c);
      return createElement("p", { className: "canvas-body" }, "canvas");
    },
  });
}

/** Renders the shell at look `look`; `rerender` shows it again at another look. */
async function render(revision: DataRevision | undefined, look = "l-1") {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  let calls: DataCanvasCalls | null = null;
  const keep = (c: DataCanvasCalls) => void (calls = c);
  await act(async () => root.render(shell(revision, look, keep)));
  const rerender = (next: string) => act(async () => root.render(shell(revision, next, keep)));
  return { host, calls: () => calls, rerender };
}

describe("DataCanvasTab", () => {
  test("DataCanvasTab_in_history_shows_notice", async () => {
    const { host, calls } = await render({ graph: "1", in_history: true });
    expect(host.textContent).toContain(t("ui-data-canvas-in-history"));
    expect(host.querySelector(".canvas-body")).toBeNull();
    expect(calls()).toBeNull();
  });

  test("DataCanvasTab_loading_without_revision", async () => {
    const { host } = await render(undefined);
    expect(host.textContent).toBe(t("ui-loading"));
    expect(host.querySelector(".canvas-body")).toBeNull();
    expect(asked).toEqual([]);
  });

  test("DataCanvasTab outside history shows its canvas", async () => {
    const { host, calls } = await render(LIVE);
    expect(host.querySelector(".canvas-body")?.textContent).toBe("canvas");
    expect(calls()?.revision).toEqual(LIVE);
    expect(calls()?.canvas).toBe("t-9");
    expect(host.textContent).not.toContain(t("ui-data-canvas-in-history"));
  });

  test("DataCanvasTab a null graph outside history is an error toast, never the notice", async () => {
    const { host, calls } = await render(LIVE);
    let got: unknown = "unread";
    await act(async () => {
      got = await calls()!.graph();
    });
    expect(got).toBeNull();
    expect(asked).toEqual(["data_graph"]);
    expect(host.querySelector('[role="alert"]')?.textContent).toBe(t("ui-data-canvas-graph-failed"));
    expect(host.textContent).not.toContain(t("ui-data-canvas-in-history"));
  });

  test("DataCanvasTab a graph read is handed over without a toast", async () => {
    graph = { data: [], slides: [], reads: [], shows: [], lang: null };
    const { host, calls } = await render(LIVE);
    let got: unknown = null;
    await act(async () => {
      got = await calls()!.graph();
    });
    expect(got).not.toBeNull();
    expect(host.querySelector('[role="alert"]')).toBeNull();
  });

  test("DataCanvasTab_cmd_z_undoes_on_owner", async () => {
    const { host } = await render(LIVE);
    const press = (target: EventTarget, shiftKey = false) =>
      act(async () => void target.dispatchEvent(new KeyboardEvent("keydown", { key: "z", metaKey: true, shiftKey, bubbles: true, cancelable: true })));
    await press(host);
    await press(host, true);
    // In a field, the key is the field's own undo.
    const field = document.createElement("textarea");
    host.append(field);
    await press(field);
    expect(asked).toEqual(["undo", "redo"]);
  });

  test("DataCanvasTab_applies_owner_deck_appearance", async () => {
    const { host } = await render(LIVE);
    expect(snapshots).toBe(1);
    expect(document.documentElement.style.getPropertyValue("--t-bg")).toBe("#112233");
    expect(host.querySelector('[role="alert"]')).toBeNull();
  });

  test("DataCanvasTab_new_look_rereads_owner_appearance", async () => {
    const { rerender } = await render(LIVE);
    owner = appearance("#445566");
    await rerender("l-1");
    expect(snapshots).toBe(1);
    await rerender("l-2");
    expect(snapshots).toBe(2);
    expect(document.documentElement.style.getPropertyValue("--t-bg")).toBe("#445566");
  });
});
