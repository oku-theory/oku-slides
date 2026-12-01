// The data canvas tab's shell: the owner's revision decides between a loading line, the history
// notice and the canvas; a graph the host withholds outside history is an error, never the notice;
// ⌘Z / ⇧⌘Z outside an editor undo and redo on the owner.

import { afterAll, afterEach, beforeAll, describe, expect, test } from "bun:test";
import "../test/dom";
import type { DataRevision } from "../api";
import type { DataCanvasCalls } from "./DataCanvasTab";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { DataCanvasTab } = await import("./DataCanvasTab");
const { t } = await import("../i18n");

/** What the host answers `data_graph`; the commands it was asked. */
let graph: unknown = null;
let asked: string[] = [];
const realFetch = globalThis.fetch;
beforeAll(() => {
  globalThis.fetch = (async (_url: string, init?: { body?: string }) => {
    const cmd = (JSON.parse(init?.body ?? "{}") as { req?: { cmd?: string } }).req?.cmd ?? "";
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
  asked = [];
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

const LIVE: DataRevision = { graph: "1", in_history: false };

/** Renders the shell of owner `t-1`; its children mark themselves and hand out their calls. */
async function render(revision: DataRevision | undefined) {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  let calls: DataCanvasCalls | null = null;
  await act(async () =>
    root.render(
      createElement(DataCanvasTab, {
        tab: "t-9",
        owner: "t-1",
        revision,
        canvasOpen: () => true,
        children: (c: DataCanvasCalls) => {
          calls = c;
          return createElement("p", { className: "canvas-body" }, "canvas");
        },
      }),
    ),
  );
  return { host, calls: () => calls };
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
});
