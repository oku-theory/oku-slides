// A data node rendered directly: its header alone fetches nothing; its sheet (expanded, as it is
// off screen in happy-dom) is the owner's `data-sheet` surface, read again only when the data's
// version moves; a query shows its SQL, sends its edits to the owner, and its error.

import { afterEach, describe, expect, test } from "bun:test";
import "../test/dom";
import type { Snapshot, Surface, TabApi } from "../api";
import type { DataNode as Info } from "../dataGraph";
import { dataNode, queryNode } from "../test/dataGraph";
import type { Query } from "../test/dataSheet";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { ReactFlow, ReactFlowProvider, useReactFlow } = await import("@xyflow/react");
const { measureFlow } = await import("../test/flow");
const { CanvasCalls, DataNode } = await import("./DataNode");
const { sheetSurface } = await import("../test/dataSheet");
const { t } = await import("../i18n");

/** An owner api answering sheets from `sheets`, recording what it is asked. */
function owner(sheets: Record<string, Surface>) {
  const reads: [string, number][] = [];
  const actions: unknown[] = [];
  const api = {
    dataSheet: async (data: string, offset: number) => (reads.push([data, offset]), sheets[data] ?? null),
    dataAction: async (a: unknown) => (actions.push(a), {} as Snapshot),
  } as unknown as TabApi;
  return { api, reads, actions };
}

const nodeProps = (d: Info) => ({
  id: `d:${d.id}`, data: { node: d }, type: "data", selected: false, dragging: false, draggable: false, selectable: true,
  deletable: false, isConnectable: false, zIndex: 0, positionAbsoluteX: 0, positionAbsoluteY: 0,
});

let mounted: { root: ReturnType<typeof createRoot>; host: HTMLElement } | null = null;
/** What the node told the user: an invalid surface or a failed call shows up here. */
let said: string[] = [];
afterEach(async () => {
  const m = mounted;
  mounted = null;
  expect(said).toEqual([]);
  said = [];
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

const settle = () => act(async () => void (await new Promise((r) => setTimeout(r, 30))));

async function render(node: Info, api: TabApi) {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  const calls = {
    api, run: async (p: Promise<Snapshot>) => p.catch(() => null), say: (m: string) => void said.push(m), showSlide: () => {},
    opening: null, opened: () => {},
  };
  const draw = (n: Info) =>
    act(async () =>
      root.render(createElement(ReactFlowProvider, null, createElement(CanvasCalls.Provider, { value: calls }, createElement(DataNode, nodeProps(n) as never)))),
    );
  await draw(node);
  await settle();
  return { host, draw };
}

type Flow = ReturnType<typeof useReactFlow>;

/** Node `node` alone in a React Flow whose viewport the test moves through the returned `flow`. */
async function renderInFlow(node: Info, api: TabApi) {
  const restore = measureFlow();
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  const calls = {
    api, run: async (p: Promise<Snapshot>) => p.catch(() => null), say: (m: string) => void said.push(m), showSlide: () => {},
    opening: null, opened: () => {},
  };
  const grab: { flow: Flow | null } = { flow: null };
  const Grab = () => ((grab.flow = useReactFlow()), null);
  const nodes = [{ id: `d:${node.id}`, type: "data", position: { x: 0, y: 0 }, data: { node } }];
  await act(async () =>
    root.render(
      createElement(ReactFlowProvider, null,
        createElement(CanvasCalls.Provider, { value: calls },
          createElement(ReactFlow, { nodes, nodeTypes: { data: DataNode }, minZoom: 0.1 } as never)),
        createElement(Grab)),
    ),
  );
  await settle();
  const view = async (x: number, zoom: number) => {
    await act(async () => void (await grab.flow?.setViewport({ x, y: 0, zoom })));
    await settle();
  };
  return { host, view, restore };
}

const expand = async (host: HTMLElement) => {
  await act(async () => (host.querySelector(".data-node-expand") as HTMLButtonElement).click());
  await settle();
};

describe("DataNode", () => {
  test("DataNode_header_mode_fetches_nothing", async () => {
    const o = owner({ a: sheetSurface("a") });
    const { host } = await render(dataNode("a"), o.api);
    expect(host.querySelector(".data-node-name")?.textContent).toBe("a");
    expect(host.querySelector(".data-node-expand")?.getAttribute("aria-label")).toBe(t("ui-data-canvas-expand"));
    expect(host.querySelector(".data-sheet")).toBeNull();
    expect(o.reads).toEqual([]);
  });

  test("DataNode_sheet_mode_renders_sheet", async () => {
    const o = owner({ a: sheetSurface("a") });
    const { host } = await render(dataNode("a"), o.api);
    await expand(host);
    expect(o.reads).toEqual([["a", 0]]);
    const sheet = host.querySelector(".data-sheet");
    expect(sheet).not.toBeNull();
    // Pan, zoom and drag stay with the sheet's own gestures.
    expect(sheet?.closest(".nodrag.nowheel.nopan")).not.toBeNull();
    // A sheet gesture goes to the owner: a page to the node's offset, an edit to the session.
    const cell = host.querySelectorAll<HTMLInputElement>("tbody input")[1] as HTMLInputElement;
    await act(async () => {
      cell.focus();
      cell.value = "8";
      cell.blur();
    });
    await settle();
    expect(o.actions).toHaveLength(1);
    expect((o.actions[0] as { action: string; data: string }).action).toBe("cells");
  });

  test("DataNode_query_shows_sql_and_error", async () => {
    const query: Query = { sql: "SELECT zzz FROM ventes", state: "failed", error: "no zzz", inputs: [] };
    const o = owner({ q: sheetSurface("q", query) });
    const { host } = await render(queryNode("q", { state: "failed", query_error: "no zzz" }), o.api);
    // Collapsed, the header still says why the query failed.
    expect(host.querySelector(".data-node-error")?.textContent).toBe("no zzz");
    await expand(host);
    const sql = host.querySelector(".data-query-sql") as HTMLTextAreaElement;
    expect(sql.value).toBe(query.sql);
    expect(host.querySelector(".data-query-error")?.textContent).toBe("no zzz");
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")?.set?.call(sql, "SELECT a FROM ventes");
      sql.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await act(async () => (host.querySelector(".data-query-apply") as HTMLButtonElement).click());
    await settle();
    expect(o.actions).toEqual([{ action: "set-query", data: "q", sql: "SELECT a FROM ventes" }]);
  });

  test("DataNode_header_shows_column_names_as_text", async () => {
    const hostile = "<img src=x onerror=alert(1)>";
    const o = owner({});
    const { host } = await render(dataNode("a", { column_names: [hostile, "b"] }), o.api);
    const names = [...host.querySelectorAll(".data-node-columns li")].map((li) => li.textContent);
    expect(names).toEqual([hostile, "b"]);
    expect(host.querySelector("img")).toBeNull();
  });

  test("DataNode_views_change_refetches", async () => {
    const o = owner({ a: sheetSurface("a") });
    const { host, draw } = await render(dataNode("a"), o.api);
    await expand(host);
    await draw(dataNode("a", { users: [{ slide: "s1", element: "e1", label: "Slide 1" }] }));
    await settle();
    expect(o.reads).toEqual([["a", 0], ["a", 0]]);
  });

  test("DataNode_far_zoom_forgets_shown_sheet", async () => {
    const o = owner({ a: sheetSurface("a") });
    const { host, view, restore } = await renderInFlow(dataNode("a"), o.api);
    try {
      await view(0, 1);
      expect(host.querySelector(".data-sheet")).not.toBeNull();
      expect(o.reads).toEqual([["a", 0]]);
      // Off screen, the node keeps the sheet it showed.
      await view(-5000, 1);
      expect(host.querySelector(".data-sheet")).not.toBeNull();
      // Below the collapse zoom it forgets it: zooming back in elsewhere fetches nothing.
      await view(-5000, 0.2);
      expect(host.querySelector(".data-sheet")).toBeNull();
      await view(-5000, 1);
      expect(host.querySelector(".data-sheet")).toBeNull();
      expect(o.reads).toEqual([["a", 0]]);
    } finally {
      restore();
    }
  });

  test("DataNode_same_version_no_refetch", async () => {
    const o = owner({ a: sheetSurface("a") });
    const { host, draw } = await render(dataNode("a"), o.api);
    await expand(host);
    await draw(dataNode("a", { name: "renamed", rows: 4 }));
    await settle();
    expect(o.reads).toEqual([["a", 0]]);
    await draw(dataNode("a", { version: "2" }));
    await settle();
    expect(o.reads).toEqual([["a", 0], ["a", 0]]);
  });
});
