// Tableau d'une liste au dock : chaque geste émet un seul changement de liste.

import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import "../test/dom";

// Voir catalog.render.test.tsx : React et la surface se chargent après le DOM.
const { act } = await import("react");
const { EditorView } = await import("@codemirror/view");
const { createElement } = await import("react");
const { mountSurface, messagesOf } = await import("../test/surface");
const { ActionOutcomeContext } = await import("./actionOutcome");
const { NumberLangContext } = await import("./numberLang");
const { deferred } = await import("../test/widgetApi");
const { ListTable, edgeScroll } = await import("./ListTable");
const { createRoot } = await import("react-dom/client");
const { expectIconOnly } = await import("../test/iconOnly");

type Change = { op: string } & Record<string, unknown>;

const TEXT = (key: string) => ({ key, label: key, kind: "text", options: [] });

const { t } = await import("../i18n");

/** The header of a list bound to `steps`, shared by two views, which can switch to `other`. */
const DATA = {
  name: "steps",
  views: ["fr on slide 1", "fr2 on slide 2"],
  view_count: 2,
  choices: [{ id: "d7", name: "steps" }, { id: "d8", name: "other", label: "Other" }],
  read_only: false,
  invalid: [] as { row: string; column: string }[],
  invalid_count: 0,
  bind_action: { event: { name: "bind", context: { field: 0, key: "etapes", data: { path: "/f0-change" } } } },
};

/**
 * Un `ListTable` lié à `/f0`, comme le construit la session ; son action envoie `change`.
 * `data`: its data header; a read-only one comes without the list action, as the session sends it.
 */
function table(o: { rows: unknown[]; min?: number; max?: number; columns?: unknown[]; markdown?: unknown; data?: typeof DATA }) {
  const root = {
    id: "root",
    component: "ListTable",
    label: "Étapes",
    rows: { path: "/f0" },
    change: { path: "/f0-change" },
    markdown: { path: "/f0-markdown" },
    columns: o.columns ?? [TEXT("date"), TEXT("texte")],
    min: o.min ?? 0,
    ...(o.max === undefined ? {} : { max: o.max }),
    item_label: "étape",
    palette: [],
    ...(o.data?.read_only
      ? {}
      : { action: { event: { name: "param", context: { field: 0, change: { path: "/f0-change" }, key: "etapes" } } } }),
    ...(o.data ? { data: o.data } : {}),
  };
  return messagesOf([root], { f0: o.rows, "f0-change": null, "f0-markdown": o.markdown ?? {} });
}

/**
 * Monte le tableau ; `outcome` rend l'issue de chaque action, comme les réglages de l'hôte
 * (sans lui, aucun fournisseur : toute action est acceptée).
 */
async function mount(messages: ReturnType<typeof table>, outcome?: () => Promise<boolean>) {
  const box = { current: null as Promise<boolean> | null };
  const m = outcome
    ? await mountSurface(
        messages,
        (s) => createElement(ActionOutcomeContext.Provider, { value: box }, s),
        () => (box.current = outcome()),
      )
    : await mountSurface(messages);
  /** Les changements reçus par l'action, dans l'ordre. */
  const changes = () => m.actions.map((a) => a.context?.change as Change);
  return { ...m, changes };
}

const click = (el: Element) => act(async () => (el as HTMLElement).click());
const cell = (host: HTMLElement, row: number, col: string) =>
  host.querySelectorAll("tbody tr")[row].querySelector(`[data-col="${col}"]`) as HTMLElement;
const input = (host: HTMLElement, row: number, col: string) => cell(host, row, col).querySelector("input") as HTMLInputElement;

/** Tape `value` dans un champ comme le navigateur (setter du prototype, voir catalog.render.test.tsx). */
async function typeInto(el: HTMLInputElement, value: string) {
  await act(async () => {
    el.focus();
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set?.call(el, value);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
}
const blur = (el: HTMLElement) => act(async () => el.blur());
const key = (el: Element, k: string, init: KeyboardEventInit = {}) =>
  act(async () => void el.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true, ...init })));

async function paste(el: Element, text: string) {
  await act(async () => {
    const e = new Event("paste", { bubbles: true, cancelable: true });
    Object.defineProperty(e, "clipboardData", { value: { getData: () => text } });
    el.dispatchEvent(e);
  });
}

/** Pointeur sur `el` ; `over` est la cellule que `elementFromPoint` rend (`null` : hors du tableau). */
async function pointer(el: Element, type: string, over: Element | null) {
  const original = document.elementFromPoint;
  document.elementFromPoint = () => over;
  try {
    await act(async () => void el.dispatchEvent(new PointerEvent(type, { bubbles: true, button: 0, pointerId: 1 })));
  } finally {
    document.elementFromPoint = original;
  }
}

describe("ListTable", () => {
  test("une ligne par item, une colonne par colonne du schéma", async () => {
    const { host } = await mount(table({ rows: [{ id: "d0", date: "2019", texte: "A" }, { id: "d1", date: "2021" }] }));
    expect(host.querySelectorAll("tbody tr").length).toBe(2);
    expect([...host.querySelectorAll("thead th")].map((th) => th.textContent)).toEqual(["", "date", "texte", ""]);
    expect([input(host, 0, "date").value, input(host, 1, "texte").value]).toEqual(["2019", ""]);
  });

  test("ListTable : « Ajouter » envoie un insert à la fin avec un id neuf", async () => {
    const { host, actions, changes } = await mount(table({ rows: [{ id: "d0", date: "2019" }], max: 3 }));
    await click(host.querySelector("[data-list-add]") as Element);
    const change = changes()[0] as { op: string; id: string; index?: number };
    expect(change.op).toBe("insert");
    expect(change.id.startsWith("i-")).toBe(true);
    expect(change.index).toBeUndefined();
    expect(actions.map((a) => a.name)).toEqual(["param"]);
    expect(actions[0].context?.key).toBe("etapes");
  });

  test("ListTable : « Ajouter » est un pictogramme nommé par son libellé", async () => {
    const { host } = await mount(table({ rows: [{ id: "d0" }], max: 3 }));
    expectIconOnly(host.querySelector("[data-list-add]"), "ui-list-add");
  });

  test("ListTable : « Ajouter » désactivé à max, « × » désactivé à min", async () => {
    const full = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }], min: 2, max: 2 }));
    const add = full.host.querySelector("[data-list-add]") as HTMLButtonElement;
    expect(add.disabled).toBe(true);
    expect(add.title).toBe("ui-list-full");
    const removes = [...full.host.querySelectorAll("[data-list-remove]")] as HTMLButtonElement[];
    expect(removes.map((b) => b.disabled)).toEqual([true, true]);
    await click(add);
    expect(full.actions).toHaveLength(0);
  });

  test("« × » au-dessus de min envoie le retrait de sa ligne", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }], min: 1 }));
    const removes = [...host.querySelectorAll("[data-list-remove]")] as HTMLButtonElement[];
    expect(removes.map((b) => b.disabled)).toEqual([false, false]);
    await click(removes[1]);
    expect(changes()).toEqual([{ op: "remove", item: "d1" }]);
  });

  test("ListTable : frappe dans une cellule texte → set_field au blur", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019" }] }));
    const el = input(host, 0, "date");
    await typeInto(el, " 2020 ");
    expect(changes()).toEqual([]);
    await blur(el);
    expect(changes()).toEqual([{ op: "set_field", item: "d0", field: "date", value: "2020" }]);
  });

  test("une cellule inchangée n'envoie rien ; Échap rétablit sans envoyer", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019" }] }));
    const el = input(host, 0, "date");
    await act(async () => el.focus());
    await blur(el);
    await typeInto(el, "autre");
    await key(el, "Escape");
    expect(el.value).toBe("2019");
    expect(changes()).toEqual([]);
  });

  test("nombre à virgule converti ; saisie qui n'est pas un nombre refusée et signalée", async () => {
    const columns = [{ key: "n", label: "n", kind: "number", options: [] }];
    const { host, changes } = await mount(table({ rows: [{ id: "d0", n: 1 }], columns }));
    const el = input(host, 0, "n");
    expect(el.inputMode).toBe("decimal");
    await typeInto(el, "abc");
    await blur(el);
    expect(changes()).toEqual([]);
    expect(cell(host, 0, "n").hasAttribute("data-invalid")).toBe(true);
    await typeInto(el, "3,5");
    await blur(el);
    expect(changes()).toEqual([{ op: "set_field", item: "d0", field: "n", value: 3.5 }]);
  });

  describe("nombres dans la langue du deck", () => {
    const columns = [{ key: "n", label: "n", kind: "number", options: [] }];
    const inLang = (lang: string, rows: unknown[]) =>
      mountSurface(table({ rows, columns }), (s) => createElement(NumberLangContext.Provider, { value: lang }, s)).then((m) => ({
        ...m,
        changes: () => m.actions.map((a) => a.context?.change as Change),
      }));

    test("fr : milliers, virgule et moins « − » comme la grille", async () => {
      const { host } = await inLang("fr", [{ id: "a", n: 12345.5 }, { id: "b", n: -3 }]);
      expect([input(host, 0, "n").value, input(host, 1, "n").value]).toEqual(["12\u202f345,5", "\u22123"]);
    });

    test("en : virgule des milliers et point décimal", async () => {
      const { host } = await inLang("en", [{ id: "a", n: 12345.5 }]);
      expect(input(host, 0, "n").value).toBe("12,345.5");
    });

    test("fr : « 1 234 567,5 » saisi est enregistré 1234567.5", async () => {
      const { host, changes } = await inLang("fr", [{ id: "a", n: 1 }]);
      const el = input(host, 0, "n");
      await typeInto(el, "1\u202f234\u202f567,5");
      await blur(el);
      expect(changes()).toEqual([{ op: "set_field", item: "a", field: "n", value: 1234567.5 }]);
    });

    test("en : « 12,345.5 » saisi est enregistré 12345.5", async () => {
      const { host, changes } = await inLang("en", [{ id: "a", n: 1 }]);
      const el = input(host, 0, "n");
      await typeInto(el, "12,345.5");
      await blur(el);
      expect(changes()).toEqual([{ op: "set_field", item: "a", field: "n", value: 12345.5 }]);
    });

    test("sans langue de deck (aucun fournisseur ou null) : langue de l'UI", async () => {
      const bare = await mountSurface(table({ rows: [{ id: "a", n: 12345.5 }], columns }));
      const nul = await inLang(null as unknown as string, [{ id: "a", n: 12345.5 }]);
      expect(input(bare.host, 0, "n").value).toBe("12,345.5");
      expect(input(nul.host, 0, "n").value).toBe("12,345.5");
    });

    test("fr : « −3 » saisi est relu, un non-nombre reste refusé", async () => {
      const { host, changes } = await inLang("fr", [{ id: "a", n: 1 }]);
      const el = input(host, 0, "n");
      await typeInto(el, "\u22123");
      await blur(el);
      await typeInto(el, "12 abc");
      await blur(el);
      expect(changes()).toEqual([{ op: "set_field", item: "a", field: "n", value: -3 }]);
      expect(cell(host, 0, "n").hasAttribute("data-invalid")).toBe(true);
    });
  });

  test("case et liste déroulante envoient leur valeur", async () => {
    const columns = [
      { key: "on", label: "on", kind: "flag", options: [] },
      { key: "ton", label: "ton", kind: "select", options: [{ id: "a", label: "A" }, { id: "b", label: "B" }] },
    ];
    const { host, changes } = await mount(table({ rows: [{ id: "d0", on: false, ton: "a" }], columns }));
    await click(input(host, 0, "on"));
    const select = cell(host, 0, "ton").querySelector("select") as HTMLSelectElement;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")?.set?.call(select, "b");
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(changes()).toEqual([
      { op: "set_field", item: "d0", field: "on", value: true },
      { op: "set_field", item: "d0", field: "ton", value: "b" },
    ]);
  });

  test("Entrée dans la dernière ligne ajoute un item", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019" }, { id: "d1", date: "2021" }] }));
    await key(input(host, 0, "date"), "Enter");
    expect(changes()).toEqual([]);
    await key(input(host, 1, "date"), "Enter");
    expect(changes().map((c) => c.op)).toEqual(["insert"]);
  });

  test("ListTable : saisie refusée par la session → la cellule revient à la valeur des lignes", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019" }] }), async () => false);
    const el = input(host, 0, "date");
    await typeInto(el, "2020");
    await blur(el);
    expect(changes()).toEqual([{ op: "set_field", item: "d0", field: "date", value: "2020" }]);
    expect(input(host, 0, "date").value).toBe("2019");
  });

  test("ListTable : Entrée sur la dernière ligne attend l'enregistrement de la cellule avant d'insérer", async () => {
    const saved = deferred<boolean>();
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019" }] }), () => saved.promise);
    const el = input(host, 0, "date");
    await typeInto(el, "2020");
    await key(el, "Enter");
    expect(changes().map((c) => c.op)).toEqual(["set_field"]);
    await act(async () => saved.resolve(true));
    expect(changes().map((c) => c.op)).toEqual(["set_field", "insert"]);
  });

  test("ListTable : Entrée sur la dernière ligne n'insère rien si l'enregistrement est refusé", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019" }] }), async () => false);
    const el = input(host, 0, "date");
    await typeInto(el, "2020");
    await key(el, "Enter");
    expect(changes().map((c) => c.op)).toEqual(["set_field"]);
  });

  test("ListTable : Entrée sur la dernière ligne n'insère rien si la saisie est invalide", async () => {
    const columns = [{ key: "n", label: "n", kind: "number", options: [] }];
    const { host, changes } = await mount(table({ rows: [{ id: "d0", n: 1 }], columns }));
    const el = input(host, 0, "n");
    await typeInto(el, "abc");
    await key(el, "Enter");
    expect(changes()).toEqual([]);
  });

  test("ListTable : Alt+↓ sur une ligne → move à l'index suivant", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }, { id: "d2" }] }));
    const handles = host.querySelectorAll("[data-list-handle]");
    expect(handles[0].getAttribute("aria-label")).toBe("ui-list-move");
    await key(handles[0], "ArrowDown", { altKey: true });
    await key(handles[2], "ArrowUp", { altKey: true });
    await key(handles[0], "ArrowUp", { altKey: true });
    await key(handles[1], "ArrowDown");
    expect(changes()).toEqual([
      { op: "move", item: "d0", to: 1 },
      { op: "move", item: "d2", to: 1 },
    ]);
  });

  test("ListTable : glisser une poignée → fantôme de la ligne, source estompée, repère sur la cible, puis move", async () => {
    const rows = [{ id: "d0", date: "2018", texte: "Fondation" }, { id: "d1" }, { id: "d2" }];
    const { host, changes } = await mount(table({ rows }));
    const handle = host.querySelectorAll("[data-list-handle]")[0];
    const target = cell(host, 2, "date");
    const original = document.elementFromPoint;
    document.elementFromPoint = () => target;
    const pointer = (el: Element, type: string) =>
      act(async () => void el.dispatchEvent(new PointerEvent(type, { bubbles: true, button: 0, pointerId: 1, clientX: 10, clientY: 90 })));
    try {
      await pointer(handle, "pointerdown");
      await pointer(handle, "pointermove");
      const trs = host.querySelectorAll("tbody tr");
      expect(host.querySelector(".lt-ghost")?.textContent).toContain("Fondation");
      expect(trs[0].hasAttribute("data-lifted")).toBe(true);
      expect(trs[2].getAttribute("data-drop")).toBe("after");
      await pointer(handle, "pointerup");
    } finally {
      document.elementFromPoint = original;
    }
    expect(changes()).toEqual([{ op: "move", item: "d0", to: 2 }]);
    expect(host.querySelector(".lt-ghost")).toBeNull();
    expect(host.querySelector("[data-lifted], [data-drop]")).toBeNull();
  });

  test("ListTable : glisser sans rendu entre les événements → move quand même", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }, { id: "d2" }] }));
    const handle = host.querySelectorAll("[data-list-handle]")[2];
    const target = cell(host, 0, "date");
    const original = document.elementFromPoint;
    document.elementFromPoint = () => target;
    const fire = (type: string) => handle.dispatchEvent(new PointerEvent(type, { bubbles: true, button: 0, pointerId: 1 }));
    try {
      // Un geste vif : React n'a pas rendu entre l'appui, le déplacement et le relâcher.
      await act(async () => ["pointerdown", "pointermove", "pointerup"].forEach(fire));
    } finally {
      document.elementFromPoint = original;
    }
    expect(changes()).toEqual([{ op: "move", item: "d2", to: 0 }]);
  });

  test("ListTable : glisser vers le haut → repère « avant » sur la cible", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }, { id: "d2" }] }));
    const handle = host.querySelectorAll("[data-list-handle]")[2];
    await pointer(handle, "pointerdown", cell(host, 2, "date"));
    await pointer(handle, "pointermove", cell(host, 0, "date"));
    expect(host.querySelectorAll("tbody tr")[0].getAttribute("data-drop")).toBe("before");
    await pointer(handle, "pointerup", cell(host, 0, "date"));
    expect(changes()).toEqual([{ op: "move", item: "d2", to: 0 }]);
  });

  test("ListTable : pointercancel → plus de fantôme, le relâcher ne déplace rien", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }] }));
    const handle = host.querySelectorAll("[data-list-handle]")[0];
    await pointer(handle, "pointerdown", cell(host, 0, "date"));
    await pointer(handle, "pointermove", cell(host, 1, "date"));
    await pointer(handle, "pointercancel", null);
    expect(host.querySelector(".lt-ghost, [data-lifted], [data-drop]")).toBeNull();
    await pointer(handle, "pointerup", cell(host, 1, "date"));
    expect(changes()).toEqual([]);
  });

  test("ListTable : relâcher hors du tableau → aucun move, plus de fantôme", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }] }));
    const handle = host.querySelectorAll("[data-list-handle]")[0];
    await pointer(handle, "pointerdown", cell(host, 0, "date"));
    await pointer(handle, "pointermove", null);
    await pointer(handle, "pointerup", null);
    expect(changes()).toEqual([]);
    expect(host.querySelector(".lt-ghost, [data-lifted]")).toBeNull();
  });

  test("ListTable : clic sur la poignée sans bouger → ni fantôme ni move", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0" }, { id: "d1" }] }));
    const handle = host.querySelectorAll("[data-list-handle]")[0];
    await pointer(handle, "pointerdown", cell(host, 0, "date"));
    expect(host.querySelector(".lt-ghost, [data-lifted]")).toBeNull();
    await pointer(handle, "pointerup", cell(host, 0, "date"));
    expect(changes()).toEqual([]);
  });

  test("ListTable : la ligne tirée disparaît pendant le geste → aucun move", async () => {
    const host = document.createElement("div");
    document.body.append(host);
    const root = createRoot(host);
    const sent: unknown[] = [];
    const props = (rows: { id: string }[]) => ({
      label: "Étapes", rows, columns: [TEXT("date")] as never, min: 0, max: null, itemLabel: null, palette: [], markdown: {},
      onChange: async (c: unknown) => (sent.push(c), true),
    });
    await act(async () => root.render(createElement(ListTable, props([{ id: "d0" }, { id: "d1" }, { id: "d2" }]))));
    const at = (r: number) => host.querySelectorAll("tbody tr")[r].querySelector('[data-col="date"]') as Element;
    const handle = host.querySelectorAll("[data-list-handle]")[0];
    await pointer(handle, "pointerdown", at(0));
    await pointer(handle, "pointermove", at(2));
    await act(async () => root.render(createElement(ListTable, props([{ id: "d1" }, { id: "d2" }]))));
    expect(host.querySelector(".lt-ghost")).toBeNull();
    // La poignée tirée est partie avec sa ligne : le relâcher arrive à une poignée restante.
    await pointer(host.querySelectorAll("[data-list-handle]")[0], "pointerup", at(1));
    expect(sent).toEqual([]);
    await act(async () => root.unmount());
    host.remove();
  });

  test("ListTable : collage TSV de deux lignes → un seul changement de liste entière", async () => {
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019", texte: "A" }], max: 5 }));
    await paste(input(host, 0, "date"), "2020\tB\n2021\tC\n");
    const all = changes();
    expect(all).toHaveLength(1);
    const change = all[0] as { op: string; items: { id: string }[] };
    expect(change.op).toBe("replace");
    expect(change.items[0]).toEqual({ id: "d0", date: "2020", texte: "B" });
    expect(change.items[1].id.startsWith("i-")).toBe(true);
    expect(change.items[1]).toEqual({ id: change.items[1].id, date: "2021", texte: "C" });
  });

  test("le collage s'arrête à max et laisse une cellule invalide, signalée", async () => {
    const columns = [TEXT("date"), { key: "n", label: "n", kind: "number", options: [] }];
    const { host, changes } = await mount(table({ rows: [{ id: "d0", date: "2019", n: 1 }], max: 2, columns }));
    await paste(input(host, 0, "date"), "2020\tabc\n2021\t2\n2022\t3");
    const change = changes()[0] as { op: string; items: Record<string, unknown>[] };
    expect(change.items.map((i) => [i.date, i.n])).toEqual([["2020", 1], ["2021", 2]]);
    expect(cell(host, 0, "n").hasAttribute("data-invalid")).toBe(true);
  });

  test("ListTable : cellule rich → popover avec RichTextField", async () => {
    const columns = [{ key: "texte", label: "Texte", kind: "rich", options: [] }];
    const rows = [{ id: "d0", texte: [{ runs: [{ t: "Un", bold: true }] }, { runs: [{ t: "Deux" }] }] }];
    const { host, changes } = await mount(table({ rows, columns, markdown: { d0: { texte: "**Un**\nDeux" } } }));
    const open = cell(host, 0, "texte").querySelector("[data-list-rich]") as HTMLButtonElement;
    expect(open.textContent).toBe("Un");
    expect(host.querySelector(".lt-popover")).toBeNull();
    await click(open);
    // Ancré à sa cellule : il porte son adresse et se place sous elle.
    expect(host.querySelector(".lt-popover")?.getAttribute("data-anchor")).toBe("d0/texte");
    const content = host.querySelector(".lt-popover .rich-field .cm-content") as HTMLElement;
    const view = EditorView.findFromDOM(content)!;
    expect(view.state.doc.toString()).toBe("**Un**\nDeux");
    await act(async () => view.dispatch({ changes: { from: view.state.doc.length - 4, to: view.state.doc.length, insert: "Trois" } }));
    await act(async () => content.dispatchEvent(new FocusEvent("blur")));
    expect(changes()).toEqual([
      { op: "set_field", item: "d0", field: "texte", value: [rows[0].texte[0], { runs: [{ t: "Trois" }] }] },
    ]);
  });

  test("ListTable : colonne asset en lecture seule", async () => {
    const columns = [{ key: "logo", label: "Logo", kind: "asset", options: [] }];
    const id = "sha256:0123456789abcdef0123456789abcdef";
    const { host } = await mount(table({ rows: [{ id: "d0", logo: id }], columns }));
    const c = cell(host, 0, "logo");
    expect(c.querySelector("input, select, button, textarea")).toBeNull();
    expect(c.textContent?.startsWith("sha256:0123")).toBe(true);
    expect(c.querySelector("[title]")?.getAttribute("title")).toBe(id);
  });

  test("edgeScroll : vitesse nulle loin des bords, croissante vers le bord, plafonnée au-delà", () => {
    expect(edgeScroll(50, 0, 100)).toBe(0);
    expect(edgeScroll(2, 0, 100)).toBeLessThan(0);
    expect(edgeScroll(98, 0, 100)).toBeGreaterThan(0);
    expect(edgeScroll(95, 0, 100)).toBeLessThan(edgeScroll(99, 0, 100));
    expect(edgeScroll(500, 0, 100)).toBe(edgeScroll(100, 0, 100));
    expect(edgeScroll(-500, 0, 100)).toBe(-edgeScroll(100, 0, 100));
  });

  describe("glisser une ligne dans un tableau qui défile", () => {
    /** Images d'animation en attente, jouées à la main. */
    let frames: FrameRequestCallback[] = [];
    let observers: { cb: ResizeObserverCallback; targets: Element[] }[] = [];
    const saved = {
      raf: globalThis.requestAnimationFrame,
      caf: globalThis.cancelAnimationFrame,
      ro: globalThis.ResizeObserver,
      rect: HTMLElement.prototype.getBoundingClientRect,
      from: document.elementFromPoint,
    };
    /** Largeur rendue des cellules (happy-dom ne fait pas de mise en page). */
    let cellWidth = 50;
    const rect = (left: number, top: number, width: number, height: number) =>
      ({ left, top, width, height, right: left + width, bottom: top + height, x: left, y: top, toJSON: () => ({}) }) as DOMRect;
    beforeEach(() => {
      frames = [];
      observers = [];
      cellWidth = 50;
      globalThis.requestAnimationFrame = (cb) => frames.push(cb);
      globalThis.cancelAnimationFrame = (id) => {
        frames[id - 1] = () => {};
      };
      globalThis.ResizeObserver = class {
        entry: { cb: ResizeObserverCallback; targets: Element[] };
        constructor(cb: ResizeObserverCallback) {
          this.entry = { cb, targets: [] };
          observers.push(this.entry);
        }
        observe(el: Element) {
          this.entry.targets.push(el);
        }
        unobserve() {}
        disconnect() {
          observers = observers.filter((o) => o !== this.entry);
        }
      } as unknown as typeof ResizeObserver;
      HTMLElement.prototype.getBoundingClientRect = function (this: HTMLElement) {
        if (this.classList.contains("lt-scroll")) return rect(0, 0, 300, 100);
        if (this.classList.contains("lt")) return rect(0, -20, 300, 160);
        if (this.tagName === "TR") return rect(0, 0, 300, 30);
        if (this.tagName === "TD") return rect(0, 0, cellWidth, 30);
        return saved.rect.call(this);
      };
    });
    afterEach(() => {
      globalThis.requestAnimationFrame = saved.raf;
      globalThis.cancelAnimationFrame = saved.caf;
      globalThis.ResizeObserver = saved.ro;
      HTMLElement.prototype.getBoundingClientRect = saved.rect;
      document.elementFromPoint = saved.from;
    });
    /** Joue les images en attente (celles qu'elles demandent attendent la suivante). */
    const tick = () =>
      act(async () => {
        const now = frames;
        frames = [];
        now.forEach((cb) => cb(0));
      });
    const at = (el: Element, type: string, clientY: number) =>
      act(async () => void el.dispatchEvent(new PointerEvent(type, { bubbles: true, button: 0, pointerId: 1, clientX: 10, clientY })));
    const rows = Array.from({ length: 12 }, (_, i) => ({ id: `d${i}`, date: `${2000 + i}` }));

    test("près du bord bas, le tableau défile tout seul ; il s'arrête au relâcher", async () => {
      const { host } = await mount(table({ rows }));
      const scroll = host.querySelector(".lt-scroll") as HTMLElement;
      const handle = host.querySelectorAll("[data-list-handle]")[0];
      document.elementFromPoint = () => cell(host, 3, "date");
      await at(handle, "pointerdown", 10);
      await at(handle, "pointermove", 98);
      await tick();
      await tick();
      expect(scroll.scrollTop).toBeGreaterThan(0);
      // Le défilement amène une autre ligne sous le pointeur : le repère la suit.
      document.elementFromPoint = () => cell(host, 6, "date");
      await tick();
      expect(host.querySelectorAll("tbody tr")[6].getAttribute("data-drop")).toBe("after");
      await at(handle, "pointerup", 98);
      const stopped = scroll.scrollTop;
      await tick();
      await tick();
      expect(scroll.scrollTop).toBe(stopped);
      expect(frames).toEqual([]);
    });

    test("près du bord haut, le tableau remonte ; loin des bords, il ne bouge pas", async () => {
      const { host } = await mount(table({ rows }));
      const scroll = host.querySelector(".lt-scroll") as HTMLElement;
      scroll.scrollTop = 200;
      const handle = host.querySelectorAll("[data-list-handle]")[5];
      document.elementFromPoint = () => cell(host, 5, "date");
      await at(handle, "pointerdown", 50);
      await at(handle, "pointermove", 52);
      await tick();
      expect(scroll.scrollTop).toBe(200);
      await at(handle, "pointermove", 1);
      await tick();
      expect(scroll.scrollTop).toBeLessThan(200);
      await at(handle, "pointercancel", 1);
      await tick();
      expect(frames).toEqual([]);
    });

    test("le fantôme suit le défilement horizontal du tableau", async () => {
      const { host } = await mount(table({ rows }));
      const scroll = host.querySelector(".lt-scroll") as HTMLElement;
      scroll.scrollLeft = 40;
      const handle = host.querySelectorAll("[data-list-handle]")[0];
      document.elementFromPoint = () => cell(host, 2, "date");
      await at(handle, "pointerdown", 10);
      await at(handle, "pointermove", 50);
      const ghost = host.querySelector(".lt-ghost") as HTMLElement;
      expect(ghost.scrollLeft).toBe(40);
      scroll.scrollLeft = 70;
      await tick();
      expect(ghost.scrollLeft).toBe(70);
      await at(handle, "pointerup", 50);
    });

    test("le dock change de taille pendant le geste : les largeurs du fantôme sont re-mesurées", async () => {
      const { host } = await mount(table({ rows }));
      const handle = host.querySelectorAll("[data-list-handle]")[0];
      document.elementFromPoint = () => cell(host, 2, "date");
      await at(handle, "pointerdown", 10);
      await at(handle, "pointermove", 50);
      const widths = () => [...host.querySelectorAll<HTMLElement>(".lt-ghost-cell")].map((c) => c.style.width);
      expect(widths()).toEqual(["50px", "50px"]);
      cellWidth = 80;
      const watching = observers.filter((o) => o.targets.some((t) => t.classList.contains("lt")));
      expect(watching.length).toBeGreaterThan(0);
      await act(async () => watching.forEach((o) => o.cb([], {} as ResizeObserver)));
      expect(widths()).toEqual(["80px", "80px"]);
      await at(handle, "pointerup", 50);
      expect(observers.filter((o) => o.targets.some((t) => t.classList.contains("lt")))).toEqual([]);
    });
  });

  describe("data header", () => {
    const rows = [{ id: "r1", date: "2019", texte: "Création" }, { id: "r2", date: "2021", texte: "Client" }];

    test("ListTable shows the data name and shared views", async () => {
      const { host, errors } = await mount(table({ rows, data: DATA }));
      expect(errors).toEqual([]);
      const header = host.querySelector("[data-list-data]") as HTMLElement;
      expect(header.querySelector("[data-list-data-name]")?.textContent).toBe("steps");
      const shared = header.querySelector("[data-list-shared]") as HTMLElement;
      expect(shared.textContent).toContain(t("ui-list-data-shared", { count: 2 }));
      expect([...shared.querySelectorAll("li")].map((li) => li.textContent)).toEqual(DATA.views);
      const bind = header.querySelector("[data-list-bind] select") as HTMLSelectElement;
      expect(bind.value).toBe("d7");
      expect([...bind.options].map((o) => o.textContent)).toEqual(["steps", "Other"]);
      expect(bind.disabled).toBe(false);
    });

    test("ListTable with its data alone has no shared line and a disabled picker", async () => {
      const { host } = await mount(table({ rows, data: { ...DATA, views: ["fr on slide 1"], view_count: 1, choices: [DATA.choices[0]] } }));
      expect(host.querySelector("[data-list-shared]")).toBeNull();
      expect((host.querySelector("[data-list-bind] select") as HTMLSelectElement).disabled).toBe(true);
    });

    test("ListTable bind picker emits bind", async () => {
      const { host, actions } = await mount(table({ rows, data: DATA }));
      const bind = host.querySelector("[data-list-bind] select") as HTMLSelectElement;
      await act(async () => {
        bind.value = "d8";
        bind.dispatchEvent(new Event("change", { bubbles: true }));
      });
      expect(actions.map((a) => [a.name, a.context])).toEqual([["bind", { field: 0, key: "etapes", data: "d8" }]]);
    });

    test("ListTable over a query offers no edit", async () => {
      const { host } = await mount(table({ rows, data: { ...DATA, read_only: true } }));
      expect(host.querySelector("[data-list-read-only]")?.textContent).toBe(t("ui-list-data-read-only"));
      expect(host.querySelectorAll("[data-list-handle], [data-list-remove], [data-list-add]")).toHaveLength(0);
      expect(host.querySelectorAll("tbody input, tbody select, tbody button")).toHaveLength(0);
      expect(cell(host, 1, "texte").textContent).toBe("Client");
    });

    test("ListTable shared by more views than it lists shows their true count", async () => {
      const views = Array.from({ length: 64 }, (_, i) => `fr${i} on slide ${i + 1}`);
      const { host } = await mount(table({ rows, data: { ...DATA, views, view_count: 70 } }));
      const shared = host.querySelector("[data-list-shared]") as HTMLElement;
      expect(shared.textContent).toContain(t("ui-list-data-shared", { count: 70 }));
      expect(shared.querySelectorAll("li")).toHaveLength(64);
    });

    test("ListTable over a query keeps its picker: rebinding edits the element", async () => {
      const { host, actions } = await mount(table({ rows, data: { ...DATA, read_only: true } }));
      const bind = host.querySelector("[data-list-bind] select") as HTMLSelectElement;
      expect(bind.disabled).toBe(false);
      await act(async () => {
        bind.value = "d8";
        bind.dispatchEvent(new Event("change", { bubbles: true }));
      });
      expect(actions.map((a) => a.name)).toEqual(["bind"]);
    });

    test("ListTable renders a markup-like data name as text", async () => {
      const name = '<img src=x onerror="alert(1)">';
      const view = "javascript:alert(1)";
      const data = { ...DATA, name, views: [view, "fr2"], choices: [{ id: "d7", name }, DATA.choices[1]] };
      const { host } = await mount(table({ rows, data }));
      expect(host.querySelector("img")).toBeNull();
      expect(host.querySelector("a")).toBeNull();
      expect(host.querySelector("[data-list-data-name]")?.textContent).toBe(name);
      expect(host.querySelector("[data-list-shared] li")?.textContent).toBe(view);
    });
  });

  describe("refused cells", () => {
    const RICH = { key: "texte", label: "Texte", kind: "rich", options: [] };
    const NUMBER = { key: "n", label: "n", kind: "number", options: [] };
    const listed = (...cells: [string, string][]) => ({
      ...DATA,
      invalid: cells.map(([row, column]) => ({ row, column })),
      invalid_count: cells.length,
    });
    /** The text of the element the control `el` names in `aria-describedby`. */
    const description = (host: HTMLElement, el: Element) =>
      host.querySelector(`[id="${el.getAttribute("aria-describedby")}"]`)?.textContent;
    const marked = (host: HTMLElement) => [...host.querySelectorAll("[data-invalid]")];

    test("ListTable refused cell is marked and its popover explains", async () => {
      const rows = [{ id: "r1", texte: [] }];
      const markdown = { r1: { texte: "bad *text" } };
      const { host } = await mount(table({ rows, columns: [RICH], markdown, data: listed(["r1", "texte"]) }));
      const td = cell(host, 0, "texte");
      expect(td.hasAttribute("data-invalid")).toBe(true);
      const button = td.querySelector("[data-list-rich]") as HTMLButtonElement;
      expect(button.getAttribute("aria-invalid")).toBe("true");
      expect(button.textContent).toBe("bad *text");
      // Named by its column; the reason is its description.
      expect(button.getAttribute("aria-label")).toBe("Texte");
      expect(description(host, button)).toBe(t("ui-list-cell-refused"));
      await click(button);
      const help = host.querySelector(".lt-popover .field-help") as HTMLElement;
      expect(help.textContent).toBe(t("ui-list-cell-refused"));
      const content = host.querySelector(".lt-popover .rich-field .cm-content") as HTMLElement;
      expect(content.getAttribute("aria-describedby")).toBe(help.id);
      expect(EditorView.findFromDOM(content)!.state.doc.toString()).toBe("bad *text");
    });

    test("ListTable refused cell message is its description and its title", async () => {
      const rows = [{ id: "r1", date: "2019", texte: "x" }];
      const { host } = await mount(table({ rows, data: listed(["r1", "date"]) }));
      const field = input(host, 0, "date");
      expect(field.getAttribute("aria-invalid")).toBe("true");
      expect(description(host, field)).toBe(t("ui-list-cell-refused"));
      expect(field.getAttribute("title")).toBe(t("ui-list-cell-refused"));
      expect(input(host, 0, "texte").hasAttribute("title")).toBe(false);
      expect(input(host, 0, "texte").hasAttribute("aria-invalid")).toBe(false);
    });

    test("ListTable refused number cell is marked without a popover", async () => {
      const rows = [{ id: "r1", n: 1 }];
      const { host } = await mount(table({ rows, columns: [NUMBER], data: listed(["r1", "n"]) }));
      expect(cell(host, 0, "n").hasAttribute("data-invalid")).toBe(true);
      expect(input(host, 0, "n").getAttribute("aria-invalid")).toBe("true");
      // The empty box says why on hover too.
      expect(input(host, 0, "n").getAttribute("title")).toBe(t("ui-list-cell-refused"));
      expect(cell(host, 0, "n").querySelector("button")).toBeNull();
      expect(host.querySelector(".lt-popover")).toBeNull();
    });

    test("ListTable refused cell of a query list says the query decides and opens no popover", async () => {
      const rows = [{ id: "1", texte: [] }];
      const data = { ...listed(["1", "texte"]), read_only: true };
      const { host } = await mount(table({ rows, columns: [RICH], data }));
      const read = cell(host, 0, "texte").querySelector(".lt-read") as HTMLElement;
      expect(read.tabIndex).toBe(0);
      expect(description(host, read)).toBe(t("ui-list-cell-refused-query"));
      expect(cell(host, 0, "texte").querySelector("button")).toBeNull();
      expect(host.querySelector(".lt-popover")).toBeNull();
    });

    test("ListTable refused asset cell says it has no editor here", async () => {
      const columns = [{ key: "logo", label: "Logo", kind: "asset", options: [] }];
      const rows = [{ id: "r1", logo: "sha256:00" }];
      const { host } = await mount(table({ rows, columns, data: listed(["r1", "logo"]) }));
      const asset = cell(host, 0, "logo").querySelector(".lt-asset") as HTMLElement;
      expect(cell(host, 0, "logo").hasAttribute("data-invalid")).toBe(true);
      expect(asset.tabIndex).toBe(0);
      expect(description(host, asset)).toBe(t("ui-list-cell-refused-asset"));
    });

    test("ListTable refused cell hostile text shows as plain text", async () => {
      const raw = "<img src=x onerror=alert(1)> [x](javascript:alert(1))";
      const rows = [{ id: "r1", texte: [] }];
      const { host } = await mount(table({ rows, columns: [RICH], markdown: { r1: { texte: raw } }, data: listed(["r1", "texte"]) }));
      const button = cell(host, 0, "texte").querySelector("[data-list-rich]") as HTMLButtonElement;
      expect(button.textContent).toBe(raw);
      await click(button);
      // CodeMirror's own widget buffers are the only images.
      expect(host.querySelector("img:not(.cm-widgetBuffer), img[src]")).toBeNull();
      expect(host.querySelector('a[href^="javascript"]')).toBeNull();
      const content = host.querySelector(".lt-popover .rich-field .cm-content") as HTMLElement;
      expect(EditorView.findFromDOM(content)!.state.doc.toString()).toBe(raw);
      // The editor hides a link's target until the caret enters it; the markup stays text.
      expect(content.textContent?.startsWith("<img src=x onerror=alert(1)> x")).toBe(true);
    });

    test("ListTable refused rich cell without text is a placeholder, not a button", async () => {
      const rows = [{ id: "r1", texte: [] }];
      const { host } = await mount(table({ rows, columns: [RICH], data: listed(["r1", "texte"]) }));
      const placeholder = cell(host, 0, "texte").querySelector(".lt-refused-empty") as HTMLElement;
      expect(placeholder.tagName).toBe("SPAN");
      expect(placeholder.textContent).toBe(t("ui-list-cell-refused-empty"));
      expect(placeholder.tabIndex).toBe(0);
      expect(description(host, placeholder)).toBe(t("ui-list-cell-refused-unread"));
      expect(cell(host, 0, "texte").querySelector("button, [data-list-rich]")).toBeNull();
      await click(placeholder);
      expect(host.querySelector(".lt-popover")).toBeNull();
    });

    test("ListTable row __proto__ column constructor reads no inherited markdown", async () => {
      const columns = [{ ...RICH, key: "constructor", label: "C" }, { ...RICH, key: "toString", label: "S" }];
      const rows = [{ id: "__proto__", constructor: [], toString: [{ runs: [{ t: "plain" }] }] }];
      const data = listed(["__proto__", "constructor"]);
      const { host } = await mount(table({ rows, columns, data }));
      // Refused, its text unsent: the placeholder, not an inherited function.
      const placeholder = cell(host, 0, "constructor").querySelector(".lt-refused-empty") as HTMLElement;
      expect(description(host, placeholder)).toBe(t("ui-list-cell-refused-unread"));
      // Not refused: its popover falls back to the item's own text.
      await click(cell(host, 0, "toString").querySelector("[data-list-rich]") as HTMLButtonElement);
      const content = host.querySelector(".lt-popover .rich-field .cm-content") as HTMLElement;
      expect(EditorView.findFromDOM(content)!.state.doc.toString()).toBe("plain");
    });

    test("ListTable cell both flagged and listed has one marker", async () => {
      const rows = [{ id: "r1", n: 1 }];
      const { host } = await mount(table({ rows, columns: [NUMBER], data: listed(["r1", "n"]) }));
      const field = input(host, 0, "n");
      await typeInto(field, "abc");
      await blur(field);
      expect(cell(host, 0, "n").hasAttribute("data-invalid")).toBe(true);
      expect(marked(host)).toEqual([cell(host, 0, "n")]);
    });

    test("ListTable row id with a slash is marked alone", async () => {
      const columns = [TEXT("c"), TEXT("b/c")];
      const rows = [{ id: "a/b", c: "1", "b/c": "2" }, { id: "a", c: "3", "b/c": "4" }];
      const { host } = await mount(table({ rows, columns, data: listed(["a/b", "c"]) }));
      expect(marked(host)).toEqual([cell(host, 0, "c")]);
    });

    test("ListTable shorter invalid list unmarks the cell", async () => {
      const rows = [{ id: "r1", date: "2019", texte: "x" }];
      const { host, extend } = await mount(table({ rows, data: listed(["r1", "date"]) }));
      expect(marked(host)).toHaveLength(1);
      await extend([table({ rows, data: listed() })[1]]);
      expect(marked(host)).toEqual([]);
      expect(input(host, 0, "date").hasAttribute("aria-invalid")).toBe(false);
      expect(host.querySelector(".lt-refused-note")).toBeNull();
    });

    test("ListTable refused cells past the cap show the more hint", async () => {
      const rows = [{ id: "r1", date: "2019", texte: "x" }];
      const { host } = await mount(table({ rows, data: { ...listed(["r1", "date"]), invalid_count: 5 } }));
      expect(host.querySelector(".lt-refused-more")?.textContent).toBe(t("ui-list-cells-refused-more", { count: 4 }));
    });
  });
});
