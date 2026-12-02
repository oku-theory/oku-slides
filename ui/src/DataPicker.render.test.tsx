// The "Which data?" picker, and the insert flow that opens it, rendered in happy-dom. Data names
// are untrusted: they render as text.

import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import "./test/dom";
import { dataNode, graphOf, queryNode } from "./test/dataGraph";
import type { DataGraph, DataNode } from "./dataGraph";
import type { AddWidget } from "./packTypes";
import { BASE } from "./builtinKinds";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { DataPicker, useDataPick } = await import("./DataPicker");
const { ARMING_MS } = await import("./modalFrame");
const { t } = await import("./i18n");

let mounted: { root: ReturnType<typeof createRoot>; host: HTMLElement } | null = null;
let now = 0;
beforeEach(() => {
  now = 1_000_000;
  spyOn(Date, "now").mockImplementation(() => now);
});
afterEach(async () => {
  (Date.now as unknown as { mockRestore: () => void }).mockRestore();
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

async function render(el: ReturnType<typeof createElement>) {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  await act(async () => root.render(el));
  return host;
}

const HOSTILE = "<img src=x onerror=alert(1)>";

/** Mounts the picker on `nodes`; returns its picks and cancels. */
async function picker(nodes: DataNode[]) {
  const picks: (string | null)[] = [];
  let cancels = 0;
  const host = await render(
    createElement(DataPicker, { nodes, onPick: (d: string | null) => void picks.push(d), onCancel: () => void cancels++ }),
  );
  const rows = () => [...host.querySelectorAll<HTMLButtonElement>("button.data-pick")];
  return { host, picks, cancels: () => cancels, rows };
}

/** Presses `key` on the focused element, after the opening guard. */
async function press(key: string) {
  now += ARMING_MS + 1;
  const target = document.activeElement ?? document.body;
  await act(async () => void target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true })));
}

async function click(el: HTMLElement) {
  now += ARMING_MS + 1;
  await act(async () => el.click());
}

describe("DataPicker", () => {
  test("DataPicker_new_data_first", async () => {
    const { host, rows } = await picker([dataNode("d1", { name: "Sales", rows: 12, columns: 4 }), queryNode("q1", { name: HOSTILE })]);
    expect(host.querySelector('[role="dialog"]')?.getAttribute("aria-labelledby")).toBeTruthy();
    expect(rows().length).toBe(3);
    expect(rows()[0].textContent).toBe(t("ui-data-picker-new"));
    expect(document.activeElement).toBe(rows()[0]);
    expect(rows()[1].querySelector(".data-pick-name")?.textContent).toBe("Sales");
    expect(rows()[1].textContent).toContain(t("ui-data-kind-manual"));
    expect(rows()[1].textContent).toContain(t("ui-data-size", { columns: 4, rows: 12 }));
    expect(rows()[2].textContent).toContain(t("ui-data-kind-query"));
    // A hostile name is text, never markup.
    expect(rows()[2].querySelector(".data-pick-name")?.textContent).toBe(HOSTILE);
    expect(host.querySelector("img")).toBeNull();
  });

  test("DataPicker_pick_returns_id", async () => {
    const { picks, rows } = await picker([dataNode("d1"), dataNode("d2")]);
    await click(rows()[2]);
    expect(picks).toEqual(["d2"]);
  });

  test("DataPicker_new_data_returns_null", async () => {
    const { picks, rows } = await picker([dataNode("d1")]);
    await click(rows()[0]);
    expect(picks).toEqual([null]);
  });

  test("DataPicker_escape_cancels", async () => {
    const { picks, cancels } = await picker([dataNode("d1")]);
    await press("Escape");
    expect(cancels()).toBe(1);
    expect(picks).toEqual([]);
  });

  test("DataPicker_keys_move_and_pick", async () => {
    const { picks, rows } = await picker([dataNode("d1"), dataNode("d2")]);
    await press("ArrowDown");
    expect(document.activeElement).toBe(rows()[1]);
    await press("ArrowDown");
    await press("ArrowDown");
    // The last row stays focused.
    expect(document.activeElement).toBe(rows()[2]);
    await press("ArrowUp");
    expect(document.activeElement).toBe(rows()[1]);
    await press("Enter");
    expect(picks).toEqual(["d1"]);
  });

  test("DataPicker_enter_during_guard_picks_nothing", async () => {
    const { picks } = await picker([dataNode("d1")]);
    await act(async () =>
      void document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true })),
    );
    expect(picks).toEqual([]);
  });

  test("DataPicker_enter_on_close_left_to_the_button", async () => {
    const { host, picks } = await picker([dataNode("d1")]);
    const close = host.querySelector<HTMLButtonElement>(".picker-head button")!;
    close.focus();
    now += ARMING_MS + 1;
    const enter = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    await act(async () => void close.dispatchEvent(enter));
    expect(enter.defaultPrevented).toBe(false);
    expect(picks).toEqual([]);
  });

  test("DataPicker_failed_data_marked", async () => {
    const { rows } = await picker([queryNode("ok"), queryNode("bad", { state: "failed", query_error: "no zzz" })]);
    expect(rows()[1].querySelector(".is-failed")).toBeNull();
    expect(rows()[2].querySelector(".is-failed")?.textContent).toBe(t("ui-data-state-failed"));
  });
});

const TABLE: AddWidget = {
  name: BASE.table, label: "Table", description: null, seed: { params: { data: { data: "base-example-table" } } },
};
const CHART: AddWidget = { name: BASE.chart, label: "Chart", description: null, seed: { params: {} } };
const TEXT: AddWidget = { name: BASE.text, label: "Text", description: null, seed: { params: { body: [] } } };

/** Mounts `useDataPick` on a `dataGraph` read giving `graph`; returns what it added and said. */
async function flow(graph: () => Promise<DataGraph | null>) {
  const added: AddWidget[] = [];
  const said: string[] = [];
  let reads = 0;
  let insert: (w: AddWidget) => void = () => {};
  let busy = false;
  // Which render's `add` and `say` the hook got: a later render passes new ones.
  function Harness({ gen }: { gen: number }) {
    const pick = useDataPick({
      api: { dataGraph: () => (reads++, graph()) },
      add: (w) => void added.push({ ...w, label: `${w.label}@${gen}` }),
      say: (m) => void said.push(m),
    });
    insert = pick.insert;
    busy = pick.busy;
    return pick.picker;
  }
  const host = await render(createElement(Harness, { gen: 0 }));
  const rerender = (gen: number) => act(async () => mounted!.root.render(createElement(Harness, { gen })));
  const rows = () => [...host.querySelectorAll<HTMLButtonElement>("button.data-pick")];
  const run = async (w: AddWidget) => act(async () => insert(w));
  return { host, added, said, rows, run, rerender, reads: () => reads, busy: () => busy };
}

/** `w` as the harness's `add` of render `gen` records it. */
const at = (w: AddWidget, gen = 0): AddWidget => ({ ...w, label: `${w.label}@${gen}` });

describe("insert flow", () => {
  test("insert_with_no_data_skips_picker", async () => {
    const f = await flow(() => Promise.resolve(graphOf({})));
    await f.run(TABLE);
    expect(f.rows()).toEqual([]);
    expect(f.added).toEqual([at(TABLE)]);
  });

  test("insert_new_data_keeps_example_copy", async () => {
    const f = await flow(() => Promise.resolve(graphOf({ data: [dataNode("d1")] })));
    await f.run(TABLE);
    expect(f.added).toEqual([]);
    await click(f.rows()[0]);
    // The seed still names the pack example's data: the session copies it, as today.
    expect(f.added).toEqual([at(TABLE)]);
    expect(f.rows()).toEqual([]);
  });

  test("insert_picked_data_binds_the_seed", async () => {
    const f = await flow(() => Promise.resolve(graphOf({ data: [dataNode("d1")] })));
    await f.run(TABLE);
    await click(f.rows()[1]);
    expect(f.added.map((w) => w.seed.params)).toEqual([{ data: { data: "d1" } }]);
    expect(f.added[0].name).toBe(BASE.table);
    expect(TABLE.seed.params).toEqual({ data: { data: "base-example-table" } });
  });

  test("insert_cancel_adds_nothing", async () => {
    const f = await flow(() => Promise.resolve(graphOf({ data: [dataNode("d1")] })));
    await f.run(TABLE);
    await press("Escape");
    expect(f.rows()).toEqual([]);
    expect(f.added).toEqual([]);
  });

  test("insert_other_kind_reads_no_data", async () => {
    const f = await flow(() => Promise.reject(new Error("no read")));
    await f.run(TEXT);
    expect(f.reads()).toBe(0);
    expect(f.added).toEqual([at(TEXT)]);
  });

  test("insert_failed_read_says_it_and_adds_nothing", async () => {
    const f = await flow(() => Promise.reject(new Error("boom")));
    await f.run(TABLE);
    expect(f.added).toEqual([]);
    expect(f.said.length).toBe(1);
    const n = await flow(() => Promise.resolve(null));
    await n.run(TABLE);
    expect(n.added).toEqual([]);
    expect(n.said).toEqual([t("ui-data-picker-failed")]);
  });

  test("insert_while_reading_is_ignored_and_busy", async () => {
    let answer: (g: DataGraph) => void = () => {};
    const f = await flow(() => new Promise((r) => (answer = r)));
    await f.run(TABLE);
    expect(f.busy()).toBe(true);
    await f.run(TABLE);
    expect(f.reads()).toBe(1);
    await act(async () => answer(graphOf({})));
    expect(f.added).toEqual([at(TABLE)]);
    expect(f.busy()).toBe(false);
  });

  test("insert_read_answer_uses_the_latest_add", async () => {
    let answer: (g: DataGraph) => void = () => {};
    const f = await flow(() => new Promise((r) => (answer = r)));
    await f.run(TABLE);
    await f.rerender(1);
    await act(async () => answer(graphOf({})));
    expect(f.added).toEqual([at(TABLE, 1)]);
  });

  test("insert_busy_while_asking_until_closed", async () => {
    const f = await flow(() => Promise.resolve(graphOf({ data: [dataNode("d1")] })));
    await f.run(TABLE);
    expect(f.busy()).toBe(true);
    await press("Escape");
    expect(f.busy()).toBe(false);
  });

  // t-1943: a Base pinned from before data entities seeds no view to bind.
  test("insert_table_seed_without_its_view_binds_its_data_alone", async () => {
    const old: AddWidget = { ...TABLE, seed: { params: { striped: true } } };
    const f = await flow(() => Promise.resolve(graphOf({ data: [dataNode("d1")] })));
    await f.run(old);
    await click(f.rows()[1]);
    expect(f.added.map((w) => w.seed.params)).toEqual([{ striped: true, data: { data: "d1" } }]);
    expect(f.said).toEqual([]);
  });

  test("insert_chart_seed_without_its_view_adds_it_and_says_to_update_base", async () => {
    const old: AddWidget = { ...CHART, seed: { params: {} } };
    const f = await flow(() => Promise.resolve(graphOf({ data: [dataNode("d1")] })));
    await f.run(old);
    expect(f.reads()).toBe(0);
    expect(f.rows()).toEqual([]);
    expect(f.added).toEqual([at(old)]);
    expect(f.said).toEqual([t("ui-data-picker-old-chart")]);
  });
});
