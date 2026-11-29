// The data grid rendered in a happy-dom DOM.

import { afterEach, describe, expect, test } from "bun:test";
import "../test/dom";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { ChartDataGrid } = await import("./ChartDataGrid");
const { NumberLangContext } = await import("../a2ui/numberLang");
const { locale, t } = await import("../i18n");
const { formatNumber } = await import("../table/numbers");

type Root = ReturnType<typeof createRoot>;
let mounted: { root: Root; host: HTMLElement } | null = null;
afterEach(async () => {
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

const SOURCE = [["Mois", "Ventes"], ["Jan", 12345.5], ["Fév", 1234.5]];
const ROW_IDS = ["r-jan", "r-fev"];
const COLUMN_IDS = ["c-mois", "c-ventes"];

async function mount(numberLang: string | null | undefined, onEdit = (_edit: unknown) => {}, source: unknown[][] = SOURCE) {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  await act(async () => {
    const grid = createElement(ChartDataGrid, { source, rowIds: ROW_IDS, columnIds: COLUMN_IDS, onEdit });
    // `undefined`: no provider; `null`: the provider of a deck without a language.
    root.render(numberLang === undefined ? grid : createElement(NumberLangContext.Provider, { value: numberLang }, grid));
  });
  return [...host.querySelectorAll("input.cdg-number")] as HTMLInputElement[];
}

describe("ChartDataGrid", () => {
  test("ChartDataGrid numbers follow the deck language fr", async () => {
    const inputs = await mount("fr");
    expect(inputs.map((i) => i.value)).toEqual(["12 345,5", "1234,5"]);
  });

  test("ChartDataGrid numbers follow the deck language en", async () => {
    const inputs = await mount("en");
    expect(inputs.map((i) => i.value)).toEqual(["12,345.5", "1234.5"]);
  });

  test("ChartDataGrid without a provider writes numbers in the UI language", async () => {
    const inputs = await mount(undefined);
    expect(inputs.map((i) => i.value)).toEqual([formatNumber(12345.5, locale()), formatNumber(1234.5, locale())]);
  });

  test("ChartDataGrid under a deck without a language writes numbers in the UI language", async () => {
    const inputs = await mount(null);
    expect(inputs.map((i) => i.value)).toEqual([formatNumber(12345.5, locale()), formatNumber(1234.5, locale())]);
  });

  test("ChartDataGrid with an invalid deck language label does not throw", async () => {
    const inputs = await mount("zz-!!");
    expect(inputs).toHaveLength(2);
    expect(inputs.map((i) => i.value)).toEqual(["12345.5", "1234.5"]);
  });

  test("ChartDataGrid shows negatives with the minus sign and the shortest decimals, like the slide", async () => {
    const source = [["Mois", "Ventes"], ["Jan", -12345.5], ["Fév", 0.1 + 0.2]];
    expect((await mount("fr", undefined, source)).map((i) => i.value)).toEqual([
      "\u221212\u202f345,5",
      "0,30000000000000004",
    ]);
  });

  test("ChartDataGrid in an unknown deck language writes the minus sign without groups", async () => {
    const source = [["Mois", "Ventes"], ["Jan", -12345.5]];
    expect((await mount("xx", undefined, source)).map((i) => i.value)).toEqual(["\u221212345.5"]);
  });

  test("ChartDataGrid blur on an unchanged grouped number sends nothing", async () => {
    const ops: unknown[] = [];
    const inputs = await mount("en", (op) => ops.push(op));
    await act(async () => {
      inputs[0].focus();
      inputs[0].blur();
    });
    expect(ops).toEqual([]);
  });

  test("ChartDataGrid edit keeping en grouping stays a number", async () => {
    const ops: Record<string, unknown>[] = [];
    const inputs = await mount("en", (op) => ops.push(op as Record<string, unknown>));
    await act(async () => {
      inputs[0].focus();
      inputs[0].value = "12,346.5";
      inputs[0].blur();
    });
    expect(ops[0]).toEqual({
      edit: "cells",
      change: { op: "set_cell", row: "r-jan", column: "c-ventes", value: 12346.5 },
    });
  });

  test("ChartDataGrid emits edit_data with row and column ids", async () => {
    const ops: unknown[] = [];
    await mount("en", (op) => ops.push(op));
    const host = mounted?.host as HTMLElement;
    const header = host.querySelector("thead input") as HTMLInputElement;
    await act(async () => {
      header.focus();
      header.value = "Month";
      header.blur();
    });
    const [removeColumn] = host.querySelectorAll("thead .cdg-remove");
    const [removeRow] = host.querySelectorAll("tbody .cdg-remove");
    const [addRow, addColumn] = host.querySelectorAll(".cdg-actions button");
    for (const b of [removeColumn, removeRow, addRow, addColumn]) await act(async () => (b as HTMLButtonElement).click());
    const cells = (change: unknown) => ({ edit: "cells", change });
    expect(ops).toEqual([
      cells({ op: "rename_column", column: "c-mois", name: "Month" }),
      cells({ op: "remove_column", column: "c-mois" }),
      cells({ op: "remove_row", row: "r-jan" }),
      // The pane may show only the first rows: a new row goes after the data's last one.
      { edit: "add_row" },
      cells({ op: "insert_column", after: "c-ventes", name: expect.any(String) }),
    ]);
  });

  test("ChartDataGrid paste emits one paste edit anchored by row and column ids", async () => {
    const edits: unknown[] = [];
    const inputs = await mount("en", (edit) => edits.push(edit));
    const paste = new Event("paste", { bubbles: true, cancelable: true });
    Object.defineProperty(paste, "clipboardData", { value: { getData: () => "1\t2\n3\t4" } });
    await act(async () => {
      inputs[1].dispatchEvent(paste);
    });
    expect(edits).toEqual([
      { edit: "paste", row: "r-fev", column: "c-ventes", cells: [[1, 2], [3, 4]], names: [expect.any(String)] },
    ]);
  });

  test("column header menu emits set-type", async () => {
    const types: unknown[] = [];
    const host = document.createElement("div");
    document.body.append(host);
    const root = createRoot(host);
    mounted = { root, host };
    await act(async () => {
      root.render(createElement(ChartDataGrid, {
        source: SOURCE, rowIds: ROW_IDS, columnIds: COLUMN_IDS, onEdit: () => {},
        columnTypes: ["text", "number"], onType: (column: string, type: string) => types.push([column, type]),
      }));
    });
    const menus = [...host.querySelectorAll("select.cdg-type")] as HTMLSelectElement[];
    expect(menus.map((m) => m.value)).toEqual(["text", "number"]);
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")?.set?.call(menus[0], "date");
      menus[0]?.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(types).toEqual([["c-mois", "date"]]);
  });

  test("ChartDataGrid without onType shows no type menu", async () => {
    await mount("en");
    expect(document.querySelector("select.cdg-type")).toBeNull();
  });
});

describe("ChartDataGrid color column", () => {
  const COLORS_SOURCE = [["Mois", "A", "B", "Total"], ["Jan", 1, 2, false], ["Fév", 3, 4, true], ["Mar", 5, 6, false]];
  const IDS = ["r1", "r2", "r3"];
  const COLUMNS = ["c0", "c1", "c2", "c3"];
  const PALETTE = ["#0077b6", "#e76f51"];
  const COLORS = [{ row: "r1", auto: "#aaaaaa" }, { row: "r2", color: "#e76f51", auto: "#bbbbbb" }, { row: "r3", auto: "#cccccc" }];

  type Props = Record<string, unknown>;
  async function mountColors(over: Props = {}) {
    const host = document.createElement("div");
    document.body.append(host);
    const root = createRoot(host);
    mounted = { root, host };
    const edits: unknown[] = [];
    const colored: [string, string | null][] = [];
    const props = (extra: Props) => ({
      source: COLORS_SOURCE, rowIds: IDS, columnIds: COLUMNS, checkboxColumns: [3], onEdit: (e: unknown) => edits.push(e),
      rowColors: COLORS, palette: PALETTE, onRowColor: (row: string, color: string | null) => colored.push([row, color]), ...over, ...extra,
    });
    const render = (extra: Props = {}) => act(async () => root.render(createElement(ChartDataGrid, props(extra))));
    await render();
    return { host, edits, colored, render };
  }

  const trigger = (host: HTMLElement, row: string) => host.querySelector(`[data-testid="cdg-color-${row}"] button`) as HTMLButtonElement;
  const menu = () => document.querySelector('[role="menu"]') as HTMLElement | null;
  const items = () => [...(menu()?.querySelectorAll('[role="menuitem"]') ?? [])] as HTMLButtonElement[];
  const open = async (host: HTMLElement, row: string) => {
    trigger(host, row).focus();
    await act(async () => trigger(host, row).click());
  };
  const key = (k: string) => act(async () => void document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true })));

  test("ChartDataGrid color cell sits after the three data columns and before the delete cell", async () => {
    const { host } = await mountColors({ source: [["Mois", "A", "B"], ["Jan", 1, 2]], rowIds: ["r1"], columnIds: ["c0", "c1", "c2"], checkboxColumns: [], rowColors: [{ row: "r1" }] });
    expect([...host.querySelectorAll("tbody tr:first-child td")].map((c) => c.className)).toEqual(["", "", "", "cdg-color", "cdg-gutter"]);
    const head = [...host.querySelectorAll("thead th")].map((c) => [c.className, c.getAttribute("scope")]);
    expect(head.slice(-2)).toEqual([["cdg-color", "col"], ["cdg-gutter", null]]);
  });

  test("ChartDataGrid color header is a labelled, visually hidden column header", async () => {
    const { host } = await mountColors();
    expect(host.querySelector("th.cdg-color")?.textContent).toBe(t("ui-chart-row-color-header"));
  });

  test("ChartDataGrid shows no color column off a waterfall", async () => {
    const { host } = await mountColors({ rowColors: undefined });
    expect([host.querySelector(".cdg-color"), host.querySelector("[data-testid^=cdg-color-]")]).toEqual([null, null]);
  });

  test("ChartDataGrid color button names its row like the cells do and shows own then automatic color", async () => {
    const { host } = await mountColors();
    const first = trigger(host, "r1");
    expect([first.getAttribute("aria-label"), first.getAttribute("aria-haspopup"), first.getAttribute("aria-expanded")]).toEqual([t("ui-chart-row-color-of", { row: 1 }), "menu", "false"]);
    const dots = ["r1", "r2", "r3"].map((r) => (trigger(host, r).querySelector(".swatch") as HTMLElement).style.background);
    expect(dots).toEqual(["#aaaaaa", "#e76f51", "#cccccc"]);
  });

  test("ChartDataGrid a row missing from the colors has a cell and no button", async () => {
    const { host } = await mountColors({ rowColors: [COLORS[0], COLORS[2]] });
    expect(host.querySelectorAll("tbody td.cdg-color")).toHaveLength(3);
    expect(host.querySelectorAll("tbody td.cdg-color button")).toHaveLength(2);
    expect(host.querySelector('[data-testid="cdg-color-r2"]')).toBeNull();
  });

  test("ChartDataGrid pasting at the last data column still anchors on its row and column ids", async () => {
    const { host, edits } = await mountColors({ source: [["Mois", "A", "B"], ["Jan", 1, 2], ["Fév", 3, 4], ["Mar", 5, 6]], columnIds: ["c0", "c1", "c2"], checkboxColumns: [] });
    const last = host.querySelector('[data-testid="cdg-cell-2-2"]') as HTMLInputElement;
    const paste = new Event("paste", { bubbles: true, cancelable: true });
    Object.defineProperty(paste, "clipboardData", { value: { getData: () => "7\t8" } });
    await act(async () => void last.dispatchEvent(paste));
    expect(edits).toEqual([{ edit: "paste", row: "r2", column: "c2", cells: [[7, 8]], names: [expect.any(String)] }]);
  });

  test("ChartDataGrid picking a color sends the row id and the color, closes the menu and refocuses the button", async () => {
    const { host, colored } = await mountColors();
    await open(host, "r3");
    expect(items()).toHaveLength(3);
    expect(document.activeElement).toBe(items()[0]);
    await act(async () => items()[2].click());
    expect(colored).toEqual([["r3", "#e76f51"]]);
    expect([menu(), document.activeElement === trigger(host, "r3")]).toEqual([null, true]);
  });

  test("ChartDataGrid picking Automatic on a colored row sends null; the color it already has sends nothing", async () => {
    const { host, colored } = await mountColors();
    await open(host, "r2");
    expect(items().map((b) => b.getAttribute("aria-current"))).toEqual([null, null, "true"]);
    await act(async () => items()[2].click());
    await open(host, "r2");
    await act(async () => items()[0].click());
    expect(colored).toEqual([["r2", null]]);
  });

  test("ChartDataGrid Escape closes the menu and gives the focus back to the button", async () => {
    const { host, colored } = await mountColors();
    await open(host, "r1");
    expect(trigger(host, "r1").getAttribute("aria-expanded")).toBe("true");
    await key("Escape");
    expect([menu(), document.activeElement === trigger(host, "r1"), colored]).toEqual([null, true, []]);
  });

  test("ChartDataGrid a second click on the button closes the menu instead of reopening it", async () => {
    const { host } = await mountColors();
    await open(host, "r1");
    const trig = trigger(host, "r1");
    // The pointer down must not reach the menu's own listener, or it would close and the click reopen.
    await act(async () => void trig.dispatchEvent(new Event("pointerdown", { bubbles: true })));
    expect(menu()).not.toBeNull();
    await act(async () => trig.click());
    expect([menu(), trig.getAttribute("aria-expanded")]).toEqual([null, "false"]);
  });

  test("ChartDataGrid opening another row's menu leaves exactly one menu open, the second's", async () => {
    const { host } = await mountColors();
    await open(host, "r1");
    const other = trigger(host, "r2");
    await act(async () => void other.dispatchEvent(new Event("pointerdown", { bubbles: true })));
    await act(async () => other.click());
    expect([document.querySelectorAll('[role="menu"]').length, trigger(host, "r1").getAttribute("aria-expanded"), other.getAttribute("aria-expanded")]).toEqual([1, "false", "true"]);
  });

  test("ChartDataGrid a keyboard click without a pointer down opens then closes the menu", async () => {
    const { host } = await mountColors();
    const trig = trigger(host, "r1");
    await act(async () => trig.click());
    expect(menu()).not.toBeNull();
    await act(async () => trig.click());
    expect(menu()).toBeNull();
  });

  test("ChartDataGrid focuses the button on click so Escape gives the focus back where no click focuses", async () => {
    const { host } = await mountColors();
    await act(async () => trigger(host, "r1").click());
    await key("Escape");
    expect([menu(), document.activeElement === trigger(host, "r1")]).toEqual([null, true]);
  });

  test("ChartDataGrid a pointer down elsewhere closes the menu", async () => {
    const { host } = await mountColors();
    await open(host, "r1");
    await act(async () => void document.body.dispatchEvent(new Event("pointerdown", { bubbles: true })));
    expect(menu()).toBeNull();
  });

  test("ChartDataGrid the menu closes when the grid scrolls and when the window is resized", async () => {
    const { host } = await mountColors();
    await open(host, "r1");
    await act(async () => void (host.querySelector(".cdg-scroll") as HTMLElement).dispatchEvent(new Event("scroll")));
    expect(menu()).toBeNull();
    await open(host, "r1");
    await act(async () => void window.dispatchEvent(new Event("resize")));
    expect(menu()).toBeNull();
  });

  test("ChartDataGrid the menu closes when its row goes, and stays closed for the row that takes its place", async () => {
    const { host, render } = await mountColors();
    await open(host, "r1");
    await render({ source: [COLORS_SOURCE[0], ...COLORS_SOURCE.slice(2)], rowIds: ["r2", "r3"], rowColors: COLORS.slice(1) });
    expect([menu(), host.querySelectorAll("tbody tr").length]).toEqual([null, 2]);
    expect(trigger(host, "r2").getAttribute("aria-expanded")).toBe("false");
  });

  test("ChartDataGrid the menu closes when its row loses its color entry and stays closed when it returns", async () => {
    const { host, render } = await mountColors();
    await open(host, "r2");
    await render({ rowColors: [COLORS[0], COLORS[2]] });
    expect(menu()).toBeNull();
    await render();
    expect([menu(), trigger(host, "r2").getAttribute("aria-expanded")]).toEqual([null, "false"]);
  });
});
