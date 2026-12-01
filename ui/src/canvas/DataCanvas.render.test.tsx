// The whole canvas in happy-dom: the graph is read once per data revision, and an untrusted tag
// name on an edge renders as text; "New derived data" adds one query reading the selection and
// opens its SQL editor; the selection reaches the owner, debounced, and is cleared on unmount
// unless the canvas itself closed (the host cleared it then); a refused clear is reported.

import { afterEach, describe, expect, test } from "bun:test";
import "../test/dom";
import type { Snapshot, TabApi } from "../api";
import type { DataGraph } from "../dataGraph";
import { dataNode, graphOf, queryNode } from "../test/dataGraph";
import { measureFlow } from "../test/flow";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { DataCanvas } = await import("./DataCanvas");
const { sheetSurface } = await import("../test/dataSheet");
const { locale, t } = await import("../i18n");

const HOSTILE_TAG = "<img src=x onerror=alert(1)>";
const G = graphOf({
  data: [dataNode("a"), queryNode("q")],
  reads: [{ from: "a", to: "q", at: { kind: "tag", name: HOSTILE_TAG } }],
});
/** Longer than the canvas's refetch delay. */
const settle = () => act(async () => void (await new Promise((r) => setTimeout(r, 200))));

let cleanup: (() => Promise<void>) | null = null;
afterEach(async () => {
  await cleanup?.();
  cleanup = null;
});

/** What the owner was asked: data actions and canvas selections. */
interface Owner {
  api: TabApi;
  actions: unknown[];
  selects: [string, number, string[]][];
}

/** An owner whose sheets are queries, or manual ones; `refuse` selection reports it refuses. */
function fakeOwner({ manual = false, refuse = 0 } = {}): Owner {
  const actions: unknown[] = [];
  const selects: [string, number, string[]][] = [];
  let refusals = refuse;
  const api = {
    dataSheet: async (data: string) =>
      manual ? sheetSurface(data) : sheetSurface(data, { sql: "SELECT * FROM a", state: "pending", inputs: [] }),
    dataAction: async (a: unknown) => (actions.push(a), {} as Snapshot),
    canvasSelect: async (canvas: string, seq: number, data: string[]) => {
      if (refusals > 0) {
        refusals -= 1;
        throw new Error("refused");
      }
      selects.push([canvas, seq, data]);
      return null;
    },
  } as unknown as TabApi;
  return { api, actions, selects };
}

async function render(
  revision: string, reads: string[], owner: Owner = fakeOwner(), graphs: () => DataGraph = () => G,
  canvasOpen: () => boolean = () => true,
) {
  const restore = measureFlow();
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  const graph = async (): Promise<DataGraph> => (reads.push("read"), graphs());
  const draw = (graph_: string) =>
    act(async () =>
      root.render(
        createElement(DataCanvas, {
          canvas: "t-9", graph, revision: { graph: graph_, in_history: false }, showSlide: () => {}, api: owner.api, canvasOpen,
          run: async (p: Promise<Snapshot>) => p.catch(() => null), say: () => {},
        }),
      ),
    );
  await draw(revision);
  const unmount = async () => {
    await act(async () => root.unmount());
    host.remove();
    restore();
  };
  cleanup = unmount;
  return { host, draw, unmount };
}

/** Clicks node `id` (a canvas id): React Flow selects it alone. */
const pick = (host: HTMLElement, id: string) =>
  act(async () => (host.querySelector(`.react-flow__node[data-id="${id}"]`) as HTMLElement).click());
const pause = (ms: number) => act(async () => void (await new Promise((r) => setTimeout(r, ms))));

describe("DataCanvas", () => {
  test("DataCanvas_hostile_tag_renders_as_text", async () => {
    const { host } = await render("1", []);
    await settle();
    expect(host.querySelector(".react-flow__edge-text")?.textContent).toBe(HOSTILE_TAG);
    expect(host.querySelector("img, script")).toBeNull();
  });

  test("DataCanvas reads the graph again only when the revision moves", async () => {
    const reads: string[] = [];
    const { draw } = await render("1", reads);
    await settle();
    await draw("1");
    await settle();
    expect(reads).toEqual(["read"]);
    await draw("2");
    await draw("3");
    await settle();
    // A burst of revisions within the delay is read once.
    expect(reads).toEqual(["read", "read"]);
  });

  test("derive_sends_one_add_query_with_sql", async () => {
    const owner = fakeOwner();
    let g = G;
    const { host, draw } = await render("1", [], owner, () => g);
    await settle();
    const derive = host.querySelector(".data-canvas-derive") as HTMLButtonElement;
    expect(derive.textContent).toContain(t("ui-data-canvas-derive"));
    expect(derive.disabled).toBe(true);
    await pick(host, "d:a");
    expect(derive.disabled).toBe(false);
    await act(async () => derive.click());
    expect(owner.actions).toEqual([{ action: "add-query", sql: "SELECT * FROM a" }]);
    // The new node, found after the refetch as the data the graph did not hold, opens its SQL editor.
    g = graphOf({ data: [...G.data, queryNode("n", { name: "query" })], reads: G.reads });
    await draw("2");
    await settle();
    await settle();
    const sql = host.querySelector('.react-flow__node[data-id="d:n"] .data-query-sql');
    expect(sql).not.toBeNull();
    expect(document.activeElement).toBe(sql);
  });

  test("derive_later_add_opens_nothing", async () => {
    const owner = fakeOwner();
    let g = G;
    // Each read is a new graph, as the host's reply parsed.
    const { host, draw } = await render("1", [], owner, () => ({ ...g }));
    await settle();
    await pick(host, "d:a");
    await act(async () => (host.querySelector(".data-canvas-derive") as HTMLButtonElement).click());
    // The graph after the derive holds no new data (the add was undone at once, say).
    await draw("2");
    await settle();
    // A data a peer or the agent adds later is not the derived one.
    g = graphOf({ data: [...G.data, queryNode("p", { name: "peer" })], reads: G.reads });
    await draw("3");
    await settle();
    await settle();
    const expand = host.querySelector('.react-flow__node[data-id="d:p"] .data-node-expand');
    expect(expand?.getAttribute("aria-pressed")).toBe("false");
    expect(document.activeElement?.closest(".data-query-sql")).toBeNull();
  });

  test("derive_focus_keeps_scroll_and_fits_node", async () => {
    const owner = fakeOwner();
    let g = G;
    const { host, draw } = await render("1", [], owner, () => g);
    await settle();
    await pick(host, "d:a");
    await act(async () => (host.querySelector(".data-canvas-derive") as HTMLButtonElement).click());
    const focused: unknown[] = [];
    const focus = HTMLElement.prototype.focus;
    HTMLElement.prototype.focus = function (this: HTMLElement, options?: FocusOptions) {
      if (this.matches(".data-query-sql")) focused.push(options);
      return focus.call(this, options);
    };
    try {
      g = graphOf({ data: [...G.data, queryNode("n", { name: "query" })], reads: G.reads });
      await draw("2");
      await settle();
      await settle();
    } finally {
      HTMLElement.prototype.focus = focus;
    }
    expect(focused).toEqual([{ preventScroll: true }]);
    // The viewport moved to the new node: it is drawn inside the canvas's box.
    const viewport = host.querySelector(".react-flow__viewport") as HTMLElement;
    const node = host.querySelector('.react-flow__node[data-id="d:n"]') as HTMLElement;
    const [x, y, k] = (viewport.style.transform.match(/-?[\d.]+/g) ?? []).map(Number);
    const [nx, ny] = (node.style.transform.match(/-?[\d.]+/g) ?? []).map(Number);
    expect([x! + nx! * k! < 100, y! + ny! * k! < 100, x! + (nx! + 360) * k! > 0]).toEqual([true, true, true]);
  });

  test("deck_lang_reads_typed_numbers", async () => {
    expect(locale().startsWith("en")).toBe(true);
    const owner = fakeOwner({ manual: true });
    const fr = graphOf({ data: [dataNode("a")], lang: "fr" });
    const { host } = await render("1", [], owner, () => fr);
    await settle();
    await act(async () => (host.querySelector('.react-flow__node[data-id="d:a"] .data-node-expand') as HTMLButtonElement).click());
    await settle();
    const cell = host.querySelectorAll<HTMLInputElement>('.react-flow__node[data-id="d:a"] tbody input')[1] as HTMLInputElement;
    await act(async () => {
      cell.focus();
      // 12500 in the UI's English, 12.5 in the deck's French.
      cell.value = "12,500";
      cell.blur();
    });
    await settle();
    expect(owner.actions).toHaveLength(1);
    expect((owner.actions[0] as { change: { value: unknown } }).change.value).toBe(12.5);
  });

  test("selection_refused_retried", async () => {
    const owner = fakeOwner({ refuse: 1 });
    const { host } = await render("1", [], owner);
    await settle();
    await pick(host, "d:a");
    await pause(350);
    expect(owner.selects).toEqual([]);
    // Back to the refused selection within the delay: it is sent again.
    await pick(host, "d:q");
    await pause(100);
    await pick(host, "d:a");
    await pause(350);
    expect(owner.selects.map(([, , d]) => d)).toEqual([["a"]]);
  });

  test("selection_reported_debounced_with_seq", async () => {
    const owner = fakeOwner();
    const { host } = await render("1", [], owner);
    await settle();
    await pause(350);
    owner.selects.length = 0;
    await pick(host, "d:a");
    await pause(100);
    expect(owner.selects).toEqual([]);
    await pick(host, "d:q");
    await pause(350);
    // One report for the burst: the last selection only.
    expect(owner.selects.map(([c, , d]) => [c, d])).toEqual([["t-9", ["q"]]]);
    await pick(host, "d:a");
    await pause(350);
    expect(owner.selects.map(([, , d]) => d)).toEqual([["q"], ["a"]]);
    expect(owner.selects[1]![1]).toBeGreaterThan(owner.selects[0]![1]);
  });

  test("selection_cleared_on_unmount", async () => {
    const owner = fakeOwner();
    const { host, unmount } = await render("1", [], owner);
    await settle();
    await pause(350);
    const before = owner.selects.length;
    await pick(host, "d:a");
    await pause(100);
    await unmount();
    cleanup = null;
    await pause(350);
    // The pending report is dropped; the clear goes out at once, after every earlier one.
    const after = owner.selects.slice(before);
    expect(after.map(([c, , d]) => [c, d])).toEqual([["t-9", []]]);
    expect(after[0]![1]).toBeGreaterThan(Math.max(0, ...owner.selects.slice(0, before).map(([, s]) => s)));
  });

  test("selection_not_cleared_when_the_canvas_closed", async () => {
    const owner = fakeOwner();
    let open = true;
    const { host, unmount } = await render("1", [], owner, () => G, () => open);
    await settle();
    await pick(host, "d:a");
    await pause(350);
    const before = owner.selects.length;
    // The canvas closes (alone, or with its deck tab): the host cleared its selection, and would
    // refuse one naming it now.
    open = false;
    await unmount();
    cleanup = null;
    await pause(50);
    expect(owner.selects.length).toBe(before);
  });

  test("selection_clear_refused_is_reported", async () => {
    const owner = fakeOwner({ refuse: 1 });
    const { unmount } = await render("1", [], owner);
    await settle();
    const logged: unknown[][] = [];
    const error = console.error;
    console.error = (...args: unknown[]) => void logged.push(args);
    try {
      await unmount();
      cleanup = null;
      await pause(50);
    } finally {
      console.error = error;
    }
    expect(owner.selects).toEqual([]);
    expect(logged.map((a) => a[0])).toEqual(["data canvas selection not cleared"]);
  });
});
