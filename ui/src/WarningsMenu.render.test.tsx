// Rendering of the deck warnings menu in a happy-dom DOM.

import { afterAll, afterEach, beforeAll, expect, test } from "bun:test";
import "./test/dom";
import type { SlideSummary, SnapshotWarning } from "./api";

// See ./a2ui/catalog.render.test.tsx: React loads after the DOM.
const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { WarningsMenu, WARNINGS_SHOWN } = await import("./WarningsMenu");
const { setMessages } = await import("./i18n");
const { resetMessages } = await import("./test/messages");

type Root = ReturnType<typeof createRoot>;
let mounted: { root: Root; host: HTMLElement } | null = null;
afterEach(async () => {
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});
beforeAll(async () => {
  const en = await Bun.file(new URL("../../crates/oku-slides-i18n/src/locales/en/ui.ftl", import.meta.url)).text();
  setMessages("en", [en]);
});
afterAll(resetMessages);

const slides: SlideSummary[] = [
  { id: "s1", kind: "content", title: "Intro", page: 1, hash: "h1" },
  { id: "s2", kind: "content", title: null, page: 2, hash: "h2" },
];

/** `s` with the isolation marks `t()` puts around string arguments removed. */
const plain = (s: string | null | undefined) => (s ?? "").replace(/[⁨⁩]/g, "");

type Opts = { total?: number; slides?: SlideSummary[]; locked?: boolean };

async function mount(warnings: SnapshotWarning[], opts: Opts = {}) {
  const shown: [string, string | null][] = [];
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  const onShow = (slide: string, element: string | null) => shown.push([slide, element]);
  const render = (o: Opts) =>
    act(async () =>
      root.render(
        createElement(WarningsMenu, {
          warnings,
          total: o.total ?? warnings.length,
          slides: o.slides ?? slides,
          locked: o.locked ?? false,
          onShow,
        }),
      ),
    );
  await render(opts);
  const trigger = () => host.querySelector(".warnings-menu .action-menu-trigger") as HTMLButtonElement | null;
  const items = () => [...host.querySelectorAll('[role="menuitem"]')] as HTMLButtonElement[];
  const open = async () => act(async () => trigger()?.click());
  return { host, trigger, items, open, shown, render };
}

const many = (n: number): SnapshotWarning[] =>
  Array.from({ length: n }, (_, i) => ({ slide: "s1", element: `e${i}`, text: `w${i}` }));

test("WarningsMenu no warnings renders nothing", async () => {
  const { host } = await mount([]);
  expect(host.innerHTML).toBe("");
});

test("WarningsMenu two warnings shows the count and lists their texts", async () => {
  const { trigger, items, open } = await mount([
    { slide: "s1", element: "e1", text: "List too long" },
    { slide: null, element: null, text: "Unknown query" },
  ]);
  expect(trigger()?.textContent).toBe("2 warnings");
  expect(trigger()?.getAttribute("aria-label")).toBe("2 warnings");
  await open();
  expect(items().map((b) => plain(b.textContent))).toEqual(["Intro: List too long", "Deck: Unknown query"]);
  // The text wraps whole: no tooltip repeats it.
  expect(items()[0].getAttribute("title")).toBeNull();
});

test("WarningsMenu anchored entry click calls onShow with slide and element", async () => {
  const { items, open, shown } = await mount([{ slide: "s2", element: "e7", text: "x" }]);
  await open();
  expect(plain(items()[0].textContent)).toBe("Slide 2: x");
  await act(async () => items()[0].click());
  expect(shown).toEqual([["s2", "e7"]]);
});

test("WarningsMenu slide warning click calls onShow with null element", async () => {
  const { items, open, shown } = await mount([{ slide: "s1", element: null, text: "x" }]);
  await open();
  await act(async () => items()[0].click());
  expect(shown).toEqual([["s1", null]]);
});

test("WarningsMenu unanchored entry is aria-disabled and focusable", async () => {
  const { items, open, shown } = await mount([{ slide: null, element: null, text: "x" }]);
  await open();
  const entry = items()[0];
  expect(entry.getAttribute("aria-disabled")).toBe("true");
  expect(entry.disabled).toBe(false);
  expect(document.activeElement).toBe(entry);
  await act(async () => entry.click());
  expect(shown).toEqual([]);
});

test("WarningsMenu entry whose slide is gone is disabled", async () => {
  const { trigger, items, open, shown } = await mount([{ slide: "s9", element: "e2", text: "gone" }]);
  expect(trigger()?.textContent).toBe("1 warning");
  await open();
  expect(items()[0].getAttribute("aria-disabled")).toBe("true");
  await act(async () => items()[0].click());
  expect(shown).toEqual([]);
});

test("WarningsMenu locked disables the anchored entries", async () => {
  const { items, open, shown, render } = await mount([{ slide: "s1", element: "e1", text: "a" }], { locked: true });
  await open();
  expect(plain(items()[0].textContent)).toBe("Intro: a");
  expect(items()[0].getAttribute("aria-disabled")).toBe("true");
  await act(async () => items()[0].click());
  expect(shown).toEqual([]);
  // Unlocked, the same entry shows its slide.
  await render({ locked: false });
  expect(items()[0].getAttribute("aria-disabled")).toBeNull();
  await act(async () => items()[0].click());
  expect(shown).toEqual([["s1", "e1"]]);
});

test("WarningsMenu 50 warnings shows them all and no more line", async () => {
  const { items, open } = await mount(many(WARNINGS_SHOWN));
  await open();
  expect(items().length).toBe(50);
  expect(items().every((b) => b.getAttribute("aria-disabled") !== "true")).toBe(true);
});

test("WarningsMenu 51 warnings shows 50 and a 1 more line", async () => {
  const { items, open } = await mount(many(51));
  await open();
  expect(items().length).toBe(51);
  const last = items()[50];
  expect(plain(last.textContent)).toBe("1 more warning");
  expect(last.getAttribute("aria-disabled")).toBe("true");
});

test("WarningsMenu warnings past the snapshot cap are counted in more", async () => {
  const { trigger, items, open } = await mount(many(500), { total: 600 });
  expect(trigger()?.textContent).toBe("600 warnings");
  await open();
  expect(plain(items()[50].textContent)).toBe("550 more warnings");
});

test("WarningsMenu hostile text renders as cleaned text", async () => {
  const { host, items, open } = await mount(
    [{ slide: "s1", element: "e1", text: "<img src=x onerror=alert(1)>‮evil\nline" }],
    { slides: [{ id: "s1", kind: "content", title: "Ti‮tle", page: 1, hash: "h" }] },
  );
  await open();
  expect(host.querySelector("img")).toBeNull();
  const text = items()[0].textContent ?? "";
  expect(text).toContain("<img src=x onerror=alert(1)>");
  expect(text).toContain("evil line");
  expect(text).not.toContain("‮");
  expect(items()[0].getAttribute("title")).toBeNull();
});
