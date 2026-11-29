// The series color chips: each opens the palette; a pick sends its series and color.

import { afterEach, describe, expect, test } from "bun:test";
import "../test/dom";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { SeriesColors } = await import("./SeriesColors");
const { t } = await import("../i18n");

const COLORS = ["#0077b6", "#e76f51", "#2a9d8f"];

type Root = ReturnType<typeof createRoot>;
let mounted: { root: Root; host: HTMLElement } | null = null;
/** Unmounts what the test mounted, to mount again in the same test. */
async function reset() {
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
}
afterEach(reset);

async function mount(series: { name: string; color?: string; auto?: string }[], colors: readonly string[] = COLORS) {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  const picks: [number, string | null][] = [];
  await act(async () => {
    root.render(createElement(SeriesColors, { series, colors, onColor: (i: number, c: string | null) => picks.push([i, c]) }));
  });
  return { host, picks };
}

const click = (el: Element | null) => act(async () => (el as HTMLButtonElement).click());
const dot = (host: HTMLElement, i: number) => (host.querySelectorAll(".series-chip .swatch")[i] as HTMLElement).style.background;

describe("SeriesColors", () => {
  test("SeriesColors chip shows the color set, else the automatic one, else the palette in turn", async () => {
    const { host } = await mount([{ name: "A", color: "#111111", auto: "#222222" }, { name: "B", auto: "#222222" }, { name: "C" }]);
    expect([0, 1, 2].map((i) => dot(host, i))).toEqual(["#111111", "#222222", "#2a9d8f"]);
  });

  test("SeriesColors shows nothing without a series or without a palette", async () => {
    expect((await mount([], COLORS)).host.querySelector(".series-colors")).toBeNull();
    await reset();
    expect((await mount([{ name: "A" }], [])).host.querySelector(".series-colors")).toBeNull();
  });

  test("SeriesColors opens one inline palette, named after the series, with its color pressed", async () => {
    const { host } = await mount([{ name: "A", color: "#e76f51" }, { name: "B" }]);
    await click(host.querySelectorAll(".series-chip")[0]);
    const group = host.querySelector(".swatches") as HTMLElement;
    expect(group.getAttribute("aria-label")).toBe(t("ui-chart-color-of", { name: "A" }));
    expect([...group.querySelectorAll("button")].map((b) => b.getAttribute("aria-pressed"))).toEqual(["false", "false", "true", "false"]);
    expect(host.querySelectorAll(".swatches")).toHaveLength(1);
  });

  test("SeriesColors a pick sends the series and the color then closes the palette", async () => {
    const { host, picks } = await mount([{ name: "A" }, { name: "B" }]);
    await click(host.querySelectorAll(".series-chip")[1]);
    await click(host.querySelectorAll(".swatches button")[3]);
    expect(picks).toEqual([[1, "#2a9d8f"]]);
    expect(host.querySelector(".swatches")).toBeNull();
  });

  test("SeriesColors picking Automatic on a colored series sends null; on an uncolored one sends nothing", async () => {
    const { host, picks } = await mount([{ name: "A", color: "#e76f51" }, { name: "B" }]);
    await click(host.querySelectorAll(".series-chip")[0]);
    await click(host.querySelectorAll(".swatches button")[0]);
    await click(host.querySelectorAll(".series-chip")[1]);
    await click(host.querySelectorAll(".swatches button")[0]);
    expect(picks).toEqual([[0, null]]);
  });
});
