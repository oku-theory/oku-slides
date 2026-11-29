// The color choices shared by the series chips and a waterfall row's menu.

import { afterEach, describe, expect, test } from "bun:test";
import "../test/dom";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { ColorPalette } = await import("./ColorPalette");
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

async function mount(props: { own?: string | null; auto?: string; variant: "inline" | "menu" }) {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  const picks: (string | null)[] = [];
  await act(async () => {
    root.render(createElement(ColorPalette, { colors: COLORS, onPick: (c: string | null) => picks.push(c), label: "Couleur", ...props }));
  });
  const buttons = [...host.querySelectorAll("button")] as HTMLButtonElement[];
  return { host, picks, buttons };
}

const click = (el: Element) => act(async () => (el as HTMLButtonElement).click());

describe("ColorPalette", () => {
  test("ColorPalette offers Automatic then each palette color, named by its number", async () => {
    const { buttons } = await mount({ variant: "inline" });
    expect(buttons.map((b) => b.getAttribute("aria-label"))).toEqual([
      t("ui-chart-color-auto"), t("ui-chart-color-pick", { n: 1 }), t("ui-chart-color-pick", { n: 2 }), t("ui-chart-color-pick", { n: 3 }),
    ]);
  });

  test("ColorPalette treats an absent and a null own color alike: Automatic is current", async () => {
    for (const own of [undefined, null]) {
      const { buttons } = await mount({ own, variant: "inline" });
      expect(buttons.map((b) => b.getAttribute("aria-pressed"))).toEqual(["true", "false", "false", "false"]);
      await reset();
    }
  });

  test("ColorPalette marks the color set as the current one", async () => {
    const { buttons } = await mount({ own: "#e76f51", variant: "inline" });
    expect(buttons.map((b) => b.getAttribute("aria-pressed"))).toEqual(["false", "false", "true", "false"]);
  });

  test("ColorPalette picking Automatic sends null, never an empty string", async () => {
    const { buttons, picks } = await mount({ own: "#e76f51", variant: "inline" });
    await click(buttons[0]);
    await click(buttons[3]);
    expect(picks).toEqual([null, "#2a9d8f"]);
  });

  test("ColorPalette inline is a named group of pressed buttons, with no menu roles", async () => {
    const { host, buttons } = await mount({ own: "#0077b6", variant: "inline" });
    const group = host.querySelector(".swatches") as HTMLElement;
    expect([group.getAttribute("role"), group.getAttribute("aria-label")]).toEqual(["group", "Couleur"]);
    expect(buttons.map((b) => [b.getAttribute("role"), b.hasAttribute("aria-current")])).toEqual(Array(4).fill([null, false]));
  });

  test("ColorPalette as a menu makes menu items with aria-current on the current color only", async () => {
    const { host, buttons } = await mount({ own: "#0077b6", variant: "menu" });
    expect(host.querySelector(".swatches")?.getAttribute("role")).toBe("none");
    expect(buttons.map((b) => b.getAttribute("role"))).toEqual(Array(4).fill("menuitem"));
    expect(buttons.map((b) => b.getAttribute("aria-current"))).toEqual([null, "true", null, null]);
    expect(buttons.some((b) => b.hasAttribute("aria-pressed"))).toBe(false);
  });

  test("ColorPalette Automatic shows the known automatic color solid, else stripes of the palette", async () => {
    const known = await mount({ auto: "#123456", variant: "inline" });
    expect([known.buttons[0].style.background, known.buttons[0].classList.contains("auto-known")]).toEqual(["#123456", true]);
    await reset();
    const unknown = await mount({ variant: "inline" });
    expect([unknown.buttons[0].style.background.includes("repeating-linear-gradient"), unknown.buttons[0].classList.contains("auto-known")]).toEqual([true, false]);
  });
});
