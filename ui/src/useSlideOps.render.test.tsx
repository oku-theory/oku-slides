// The slide gestures' add: the new element is selected only once the host applied it.

import { afterEach, expect, test } from "bun:test";
import "./test/dom";
import type { Op, Snapshot, SlideView, TabApi } from "./api";
import type { AddWidget } from "./packTypes";
import { BASE } from "./builtinKinds";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { useSlideOps } = await import("./useSlideOps");

let mounted: { root: ReturnType<typeof createRoot>; host: HTMLElement } | null = null;
afterEach(async () => {
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

const VIEW = { slide: { id: "s1", kind: "essentiel/content", params: {} } } as unknown as SlideView;
const CARD: AddWidget = { name: BASE.card, label: "Card", description: null, seed: { params: {} } };

/** Mounts the hook on a host whose apply answers `answer`; returns its add and the selections. */
async function mount(answer: Snapshot | null) {
  const selected: (string | null)[] = [];
  const applied: Op[][] = [];
  let add: (w: AddWidget) => void = () => {};
  function Harness() {
    const ops = useSlideOps({
      api: { apply: (_label: string, o: Op[]) => (applied.push(o), Promise.resolve(answer)) } as unknown as TabApi,
      snap: null, view: VIEW, current: "s1", run: (p) => p, dropCut: () => {}, setCurrent: () => {},
      setSelected: (id) => void selected.push(id), setEditing: () => {}, editWhenShown: () => {}, showSlide: () => {},
    });
    add = (w) => ops.addElement(w);
    return null;
  }
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  await act(async () => root.render(createElement(Harness)));
  return { add: async (w: AddWidget) => act(async () => add(w)), selected, applied };
}

test("addElement_selects_the_applied_element", async () => {
  const m = await mount({} as Snapshot);
  await m.add(CARD);
  expect(m.applied.length).toBe(1);
  expect(m.selected.length).toBe(1);
  expect(m.selected[0]).toMatch(/^c/);
});

test("addElement_refused_selects_nothing", async () => {
  const m = await mount(null);
  await m.add(CARD);
  expect(m.applied.length).toBe(1);
  expect(m.selected).toEqual([]);
});
