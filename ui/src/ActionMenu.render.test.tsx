// Rendu du menu d'actions dans un DOM happy-dom.

import { afterEach, describe, expect, test } from "bun:test";
import "./test/dom";

// Voir ./a2ui/catalog.render.test.tsx : React se charge après le DOM.
const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { ActionMenu } = await import("./ActionMenu");
const { keyLabel } = await import("./keys");

type Root = ReturnType<typeof createRoot>;
let mounted: { root: Root; host: HTMLElement } | null = null;
afterEach(async () => {
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

async function mount(extra: Record<string, unknown> = {}) {
  const picked: string[] = [];
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  await act(async () => {
    root.render(
      createElement(ActionMenu, {
        label: "Menu",
        triggerClass: "token ghost",
        entries: [
          { label: "Ouvrir…", shortcut: "⌘O", onSelect: () => picked.push("open") },
          { label: "Aide", onSelect: () => picked.push("help") },
        ],
        ...extra,
      }),
    );
  });
  const trigger = () => host.querySelector(".action-menu-trigger") as HTMLButtonElement;
  const menu = () => host.querySelector('[role="menu"]');
  const items = () => [...host.querySelectorAll('[role="menuitem"]')] as HTMLButtonElement[];
  return { host, trigger, menu, items, picked };
}

const key = (el: Element, k: string) => el.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true }));

describe("menu d'actions", () => {
  test("ActionMenu fermé par défaut, le bouton porte son nom", async () => {
    const { trigger, menu } = await mount();
    expect(menu()).toBeNull();
    expect(trigger().getAttribute("aria-label")).toBe("Menu");
    expect(trigger().getAttribute("aria-expanded")).toBe("false");
  });

  test("ActionMenu bouton dessine un burger de trois traits", async () => {
    const { trigger } = await mount();
    expect(trigger().querySelectorAll("svg line").length).toBe(3);
    expect(trigger().querySelectorAll("svg circle").length).toBe(0);
  });

  test("ActionMenu clic sur le bouton l'ouvre, avec ses entrées", async () => {
    const { trigger, items } = await mount();
    await act(async () => trigger().click());
    expect(items().map((b) => b.textContent)).toEqual([`Ouvrir…${keyLabel("⌘O")}`, "Aide"]);
    expect(trigger().getAttribute("aria-expanded")).toBe("true");
  });

  test("ActionMenu entry with an icon draws it before its label", async () => {
    const icon = createElement("svg", { "aria-hidden": true });
    const { trigger, items } = await mount({ entries: [{ label: "Aide", icon, onSelect: () => {} }] });
    await act(async () => trigger().click());
    const label = items()[0].querySelector(".menu-label");
    expect(label?.firstElementChild?.tagName.toLowerCase()).toBe("svg");
    expect(items()[0].textContent).toBe("Aide");
  });

  test("ActionMenu choisir une entrée l'exécute et ferme le menu", async () => {
    const { trigger, items, menu, picked } = await mount();
    await act(async () => trigger().click());
    await act(async () => items()[0].click());
    expect(picked).toEqual(["open"]);
    expect(menu()).toBeNull();
  });

  test("ActionMenu Échap ferme et rend le focus au bouton", async () => {
    const { trigger, menu } = await mount();
    await act(async () => trigger().click());
    await act(async () => key(menu() as Element, "Escape"));
    expect(menu()).toBeNull();
    expect(document.activeElement).toBe(trigger());
  });

  test("ActionMenu clic ailleurs ferme", async () => {
    const { trigger, menu } = await mount();
    await act(async () => trigger().click());
    await act(async () => document.body.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true })));
    expect(menu()).toBeNull();
  });

  test("ActionMenu ouvert : focus sur la première entrée, flèches pour descendre", async () => {
    const { trigger, items, menu } = await mount();
    await act(async () => trigger().click());
    expect(document.activeElement).toBe(items()[0]);
    await act(async () => key(menu() as Element, "ArrowDown"));
    expect(document.activeElement).toBe(items()[1]);
    await act(async () => key(menu() as Element, "ArrowDown"));
    expect(document.activeElement).toBe(items()[0]);
  });

  test("ActionMenu triggerClass donne le style du bouton", async () => {
    const { trigger } = await mount({ triggerClass: "object token" });
    expect(trigger().className).toBe("object token action-menu-trigger");
  });

  test("ActionMenu disabled entry does not call onSelect", async () => {
    const picked: string[] = [];
    const { trigger, items, menu } = await mount({
      entries: [{ label: "Grisée", disabled: true }, { label: "Aide", onSelect: () => picked.push("help") }],
    });
    await act(async () => trigger().click());
    expect(items()[0].getAttribute("aria-disabled")).toBe("true");
    await act(async () => items()[0].click());
    expect(picked).toEqual([]);
    expect(menu()).not.toBeNull();
  });

  test("ActionMenu arrow keys reach disabled entries", async () => {
    const { trigger, items, menu } = await mount({
      entries: [{ label: "Aide", onSelect: () => {} }, { label: "Grisée", disabled: true }],
    });
    await act(async () => trigger().click());
    await act(async () => key(menu() as Element, "ArrowDown"));
    expect(document.activeElement).toBe(items()[1]);
  });

  test("ActionMenu no entries focuses the list", async () => {
    const { trigger, menu } = await mount({ entries: [] });
    await act(async () => trigger().click());
    expect(document.activeElement).toBe(menu());
  });

  test("ActionMenu entries replaced while open keep focus in the menu", async () => {
    const { trigger, items, menu, host } = await mount();
    await act(async () => trigger().click());
    await act(async () => key(menu() as Element, "ArrowDown"));
    expect(document.activeElement).toBe(items()[1]);
    await act(async () => {
      mounted?.root.render(
        createElement(ActionMenu, {
          label: "Menu",
          triggerClass: "token ghost",
          entries: [{ key: "other", label: "Autre", onSelect: () => {} }],
        }),
      );
    });
    expect(host.contains(document.activeElement)).toBe(true);
    expect(document.activeElement).toBe(items()[0]);
  });

  test("ActionMenu custom trigger replaces the burger", async () => {
    const { trigger } = await mount({ trigger: createElement("span", { className: "count" }, "3") });
    expect(trigger().querySelector("svg")).toBeNull();
    expect(trigger().textContent).toBe("3");
  });

  test("ActionMenu className goes on the root", async () => {
    const { host } = await mount({ className: "warnings-menu" });
    expect(host.firstElementChild?.className).toBe("action-menu warnings-menu");
  });
});
