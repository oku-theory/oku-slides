// The canvas nodes, rendered directly: a slide node shows its slide when clicked; names and
// titles, untrusted, render as text.

import { afterEach, describe, expect, test } from "bun:test";
import "../test/dom";
import { dataNode, queryNode, slideNode } from "../test/dataGraph";
import type { TabApi } from "../api";
import type { DataNode, SlideNode as Slide } from "../dataGraph";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { ReactFlowProvider } = await import("@xyflow/react");
const { SlideNode, OnSlide } = await import("./SlideNode");
const { CanvasCalls, DataNode: DataNodeView } = await import("./DataNode");
const { t } = await import("../i18n");

let mounted: { root: ReturnType<typeof createRoot>; host: HTMLElement } | null = null;
afterEach(async () => {
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

/** The props React Flow hands a node component; only `data` and `id` matter here. */
const nodeProps = <D,>(id: string, data: D) => ({
  id, data, type: "", selected: false, dragging: false, draggable: false, selectable: true, deletable: false,
  isConnectable: false, zIndex: 0, positionAbsoluteX: 0, positionAbsoluteY: 0,
});

/** A collapsed data node reads nothing: any call is a bug. */
const CALLS = {
  api: {} as TabApi, run: () => Promise.reject(new Error("no call")), say: () => {}, showSlide: () => {}, opening: null, opened: () => {},
};

async function render(children: ReturnType<typeof createElement>, onSlide: (slide: string) => void = () => {}) {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  await act(async () =>
    root.render(
      createElement(ReactFlowProvider, null, createElement(CanvasCalls.Provider, { value: CALLS }, createElement(OnSlide.Provider, { value: onSlide }, children))),
    ),
  );
  return host;
}
const slide = (s: Slide) => createElement(SlideNode, nodeProps(`s:${s.slide}`, { slide: s }) as never);
const data = (d: DataNode) => createElement(DataNodeView, nodeProps(`d:${d.id}`, { node: d }) as never);

const HOSTILE = ["<script>alert(1)</script>", "<img src=x onerror=alert(1)>", "‮exe.txt"];

describe("canvas nodes", () => {
  test("SlideNode_click_calls_onSlide", async () => {
    const got: string[] = [];
    const host = await render(slide(slideNode("s-2", 3, { title: "Results" })), (s) => got.push(s));
    const button = host.querySelector("button")!;
    expect(button.textContent).toContain(t("ui-slide-alt", { n: 3 }));
    expect(button.textContent).toContain("Results");
    await act(async () => button.click());
    expect(got).toEqual(["s-2"]);
  });

  test("DataCanvas_hostile_names_render_as_text", async () => {
    for (const name of HOSTILE) {
      const host = await render(
        createElement("div", null, data(dataNode("a", { name })), slide(slideNode("s-1", 1, { title: name }))),
      );
      expect(host.querySelector("script, img")).toBeNull();
      expect(host.querySelector(".data-node-name")?.textContent).toBe(name);
      expect(host.querySelector(".slide-node-title")?.textContent).toBe(name);
      await act(async () => mounted!.root.unmount());
      mounted!.host.remove();
      mounted = null;
    }
  });

  test("DataNode_collapsed_shows_kind_size_state", async () => {
    const host = await render(data(queryNode("q", { rows: 12, columns: 4, state: "failed" })));
    expect(host.querySelector('[role="img"]')?.getAttribute("aria-label")).toBe(t("ui-data-kind-query"));
    expect(host.textContent).toContain(t("ui-data-canvas-size", { rows: 12, columns: 4 }));
    expect(host.querySelector(".data-node-state.is-failed")?.textContent).toBe(t("ui-data-state-failed"));
  });

  test("DataNode_manual_shows_no_state", async () => {
    const host = await render(data(dataNode("m")));
    expect(host.querySelector('[role="img"]')?.getAttribute("aria-label")).toBe(t("ui-data-kind-manual"));
    expect(host.querySelector(".data-node-state")).toBeNull();
  });
});
