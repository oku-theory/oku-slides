// The catalog's schemas against the host's surfaces. In the render pass: since 0.13,
// @a2ui/react extends HTMLElement when it loads, so it needs the test DOM.

import { describe, expect, test } from "bun:test";
import "../test/dom";
import { MessageProcessor } from "@a2ui/web_core/v0_9";
import agentSurfaces from "./fixtures/agent-surfaces.json";

// Bun does not evaluate static imports in written order: the catalog loads after
// `../test/dom`, through dynamic imports.
const { CATALOG_ID, CheckedSlider, CheckedStepper, STEPPER_DEFAULT_MAX, STEPPER_DEFAULT_MIN, catalog, sixDigits } =
  await import("./catalog");
const { buildSurface } = await import("./SurfaceView");

const surface = (components: unknown[], data: unknown = {}) => [
  { version: "v0.9", createSurface: { surfaceId: "s", catalogId: CATALOG_ID } },
  { version: "v0.9", updateComponents: { surfaceId: "s", components } },
  { version: "v0.9", updateDataModel: { surfaceId: "s", value: data } },
];

/** The component types of surface `s`, by id. */
function typesOf(components: unknown[], data: unknown = {}) {
  const processor = new MessageProcessor([catalog]);
  processor.processMessages(surface(components, data) as Parameters<typeof processor.processMessages>[0]);
  const model = processor.model.surfacesMap.get("s");
  return Object.fromEntries((components as { id: string }[]).map((c) => [c.id, model?.componentsModel.get(c.id)?.type]));
}

const V5 = [
  "Column", "Row", "Card", "Text", "TextField", "RichTextField", "Stepper", "Button", "ChoiceChips", "Slider", "ColorField", "Select", "Switch",
  "ListTable", "SlideThumb", "ThemeChoice", "DiffText", "Prompt", "Timeline", "Receipt", "Disclosure", "Badge", "Markdown", "Notice",
  "ChartData", "TableData", "DataList", "DataSheet", "TagList",
];

describe("catalog v5", () => {
  test("catalog declares each component of the Rust catalog", () => {
    expect([...catalog.components.keys()].sort()).toEqual([...V5].sort());
  });

  test("catalog accepts the surfaces the Rust session produces", () => {
    for (const s of agentSurfaces as { id: string; messages: unknown[] }[]) {
      const processor = new MessageProcessor([catalog]);
      processor.processMessages(s.messages as Parameters<typeof processor.processMessages>[0]);
      const model = processor.model.surfacesMap.get(s.id);
      expect(model?.catalog.id).toBe(CATALOG_ID);
      expect(model?.componentsModel.get("root")).toBeDefined();
    }
  });

  test("ListTable from the Rust session passes its catalog schema", () => {
    const hosts = (agentSurfaces as { id: string; messages: { updateComponents?: { components: Record<string, unknown>[] } }[] }[])
      .filter((s) => s.id === "host-widget" || s.id === "host-element");
    const components = hosts.flatMap((h) => h.messages.flatMap((m) => m.updateComponents?.components ?? []));
    const tables = components.filter((c) => c.component === "ListTable");
    // The preview's list, then the element's bound list under its data header.
    expect(tables.map((c) => "data" in c)).toEqual([false, true]);
    for (const { id: _id, component: _component, ...props } of tables) {
      expect(catalog.components.get("ListTable")?.schema.safeParse(props).success).toBe(true);
    }
  });

  test("ListTable schema refuses an unknown key in data", () => {
    const data = {
      name: "steps", views: [], view_count: 0, choices: [{ id: "d7", name: "steps" }], read_only: false,
      invalid: [], invalid_count: 0, bind_action: { event: { name: "bind" } },
    };
    const table = (d: unknown) => ({
      label: "l", rows: [], change: "", markdown: "", columns: [], min: 0, palette: [], data: d,
    });
    expect(catalog.components.get("ListTable")?.schema.safeParse(table(data)).success).toBe(true);
    expect(catalog.components.get("ListTable")?.schema.safeParse(table({ ...data, href: "javascript:x" })).success).toBe(false);
    const dup = [{ id: "d7", name: "a" }, { id: "d7", name: "b" }];
    expect(catalog.components.get("ListTable")?.schema.safeParse(table({ ...data, choices: dup })).success).toBe(false);
    const many = Array.from({ length: 257 }, (_, i) => ({ id: `d${i}`, name: `n${i}` }));
    expect(catalog.components.get("ListTable")?.schema.safeParse(table({ ...data, choices: many })).success).toBe(false);
  });

  describe("ListData refused cells", () => {
    const data = {
      name: "steps", views: [], view_count: 0, choices: [{ id: "d7", name: "steps" }], read_only: false,
      invalid: [{ row: "r1", column: "texte" }], invalid_count: 1, bind_action: { event: { name: "bind" } },
    };
    const parses = (d: unknown) =>
      catalog.components.get("ListTable")?.schema.safeParse({
        label: "l", rows: [], change: "", markdown: "", columns: [], min: 0, palette: [], data: d,
      }).success;

    test("ListData schema accepts listed refused cells", () => {
      expect(parses(data)).toBe(true);
    });

    test("ListData schema accepts exactly 256 invalid cells", () => {
      const invalid = Array.from({ length: 256 }, (_, i) => ({ row: `r${i}`, column: "texte" }));
      expect(parses({ ...data, invalid, invalid_count: 256 })).toBe(true);
    });

    test("ListData schema accepts a 256-char row", () => {
      expect(parses({ ...data, invalid: [{ row: "r".repeat(256), column: "texte" }] })).toBe(true);
    });

    test("ListData schema rejects a 257-char column", () => {
      expect(parses({ ...data, invalid: [{ row: "r1", column: "c".repeat(257) }] })).toBe(false);
    });

    test("ListData schema rejects 257 invalid cells", () => {
      const invalid = Array.from({ length: 257 }, (_, i) => ({ row: `r${i}`, column: "texte" }));
      expect(parses({ ...data, invalid, invalid_count: 257 })).toBe(false);
    });

    test("ListData schema rejects a 257-char row", () => {
      expect(parses({ ...data, invalid: [{ row: "r".repeat(257), column: "texte" }] })).toBe(false);
    });

    test("ListData schema rejects count below cells", () => {
      expect(parses({ ...data, invalid_count: 0 })).toBe(false);
    });

    test("ListData schema rejects invalidCount", () => {
      const { invalid_count: count, ...rest } = data;
      expect(parses({ ...rest, invalidCount: count })).toBe(false);
    });
  });

  test("ChartData and TableData from the Rust session pass their schemas", () => {
    const data = (agentSurfaces as { id: string; messages: { updateComponents?: { components: Record<string, unknown>[] } }[] }[])
      .filter((s) => s.id === "host-data")
      .flatMap((s) => s.messages.flatMap((m) => m.updateComponents?.components ?? []))
      .filter((c) => c.component === "ChartData" || c.component === "TableData");
    expect(data.map((c) => c.component)).toEqual(["ChartData", "TableData"]);
    for (const { id: _id, component, ...props } of data) {
      expect(catalog.components.get(component as string)?.schema.safeParse(props).success).toBe(true);
    }
  });

  describe("ChartData row_colors", () => {
    const base = {
      kind: "waterfall", source: [["S", "A"], ["a", 1], ["b", 2]], row_ids: ["a", "b"], column_ids: ["s", "a"], checkbox_columns: [],
      series: [{ name: "Positives", auto: "#2e7d32" }], palette: ["#0077b6"], data: { id: "d1", name: "d", users: 1 }, choices: [],
      edit: { path: "/edit" }, action: { event: { name: "data" } },
    };
    const parses = (extra: Record<string, unknown>) => catalog.components.get("ChartData")?.schema.safeParse({ ...base, ...extra }).success;
    const rows = (n: number) => Array.from({ length: n }, (_, i) => ({ row: `r${i}` }));

    test.each([
      ["a color and an auto color", [{ row: "a", color: "#ef6c00", auto: "#2e7d32" }]],
      ["a row with neither", [{ row: "b" }]],
      ["a short hex color, as Hex allows", [{ row: "a", color: "#ABC", auto: "#abc" }]],
      ["an alpha color, as Hex allows", [{ row: "a", color: "#ef6c0080" }]],
    ])("accepts %s", (_, row_colors) => {
      expect(parses({ row_colors })).toBe(true);
    });

    test("accepts a chart without row_colors", () => {
      expect(parses({})).toBe(true);
    });

    test("accepts 99 entries over 99 rows", () => {
      expect(parses({ row_ids: rows(99).map((r) => r.row), row_colors: rows(99) })).toBe(true);
    });

    test.each([
      ["a duplicate row", [{ row: "a" }, { row: "a" }]],
      ["a bad hex color", [{ row: "a", color: "red" }]],
      ["a bad hex auto color", [{ row: "a", auto: "#12" }]],
      ["a row outside row_ids", [{ row: "zz" }]],
      ["a __proto__ row outside row_ids", [{ row: "__proto__" }]],
      ["a 65-char row id", [{ row: "a".repeat(65) }]],
      ["an empty row id", [{ row: "" }]],
      ["a row with a forbidden character", [{ row: "a b" }]],
      ["an extra key", [{ row: "a", colour: "#ffffff" }]],
    ])("refuses %s", (_, row_colors) => {
      // Ids the id rule refuses are in row_ids, so only that rule can refuse them.
      expect(parses({ row_ids: ["a", "b", "a".repeat(65), "", "a b"], row_colors })).toBe(false);
    });

    test("refuses 100 entries", () => {
      expect(parses({ row_ids: rows(100).map((r) => r.row), row_colors: rows(100) })).toBe(false);
    });
  });

  test("accepte les composants de l'agent", () => {
    expect(
      typesOf([
        { id: "root", component: "Column", children: ["row", "chips", "diff", "thumb", "slider", "color", "select", "ok"] },
        { id: "row", component: "Row", children: [] },
        { id: "chips", component: "ChoiceChips", options: [{ id: "a", label: "A" }, { id: "b", label: "B", hint: "h" }], value: { path: "/choice" },
          action: { event: { name: "choose", context: { choice: { path: "/choice" } } } } },
        { id: "diff", component: "DiffText", segments: [{ kind: "keep", text: "Nos " }, { kind: "del", text: "objectifs" }, { kind: "ins", text: "paris" }] },
        { id: "thumb", component: "SlideThumb", svg: "<svg/>", label: "1 · A", action: { event: { name: "variant", context: { index: 0 } } } },
        { id: "slider", component: "Slider", label: "Espacement", value: { path: "/f0" }, min: 0, max: 64, step: 4 },
        { id: "color", component: "ColorField", label: "Accent", value: { path: "/f1" }, palette: ["#c2573a", "#fff"] },
        { id: "select", component: "Select", label: "Thème", value: { path: "/f2" }, options: [{ id: "pro", label: "Pro" }] },
        { id: "ok", component: "Button", label: "OK", primary: true, action: { event: { name: "confirm", context: { confirmed: true } } } },
      ], { choice: "", f0: 16, f1: "#c2573a", f2: "pro" }),
    ).toEqual({
      root: "Column", row: "Row", chips: "ChoiceChips", diff: "DiffText", thumb: "SlideThumb",
      slider: "Slider", color: "ColorField", select: "Select", ok: "Button",
    });
  });

  test("accepte les composants du fil", () => {
    expect(
      typesOf([
        { id: "root", component: "Column", children: ["p", "t", "r", "d", "b", "m"] },
        { id: "p", component: "Prompt", text: "Change le fond" },
        { id: "t", component: "Timeline", steps: { path: "/steps" }, collapsed: { path: "/c" }, summary: { path: "/s" } },
        { id: "r", component: "Receipt", title: "x", facts: ["a"], swatch: "#00154e" },
        { id: "d", component: "Disclosure", summary: "Pourquoi", child: "m" },
        { id: "b", component: "Badge", text: "3", tone: "accent" },
        { id: "m", component: "Markdown", text: "**x**" },
      ], { steps: [], c: false, s: "" }),
    ).toEqual({ root: "Column", p: "Prompt", t: "Timeline", r: "Receipt", d: "Disclosure", b: "Badge", m: "Markdown" });
  });

  test("Prompt with pasted images is accepted", () => {
    expect(typesOf([{ id: "root", component: "Prompt", text: "x", images: [{ mime: "image/png", width: 4, height: 3 }] }])).toEqual({ root: "Prompt" });
  });

  test("v5 surface with a remove icon button is accepted", () => {
    expect(CATALOG_ID).toBe("urn:oku-slides:a2ui:catalog:v10");
    expect(
      typesOf([
        { id: "root", component: "Row", children: ["up", "down", "rm"] },
        { id: "up", component: "Button", label: "Monter", icon: "up", action: { event: { name: "extends" } } },
        { id: "down", component: "Button", label: "Descendre", icon: "down", action: { event: { name: "extends" } } },
        { id: "rm", component: "Button", label: "Retirer", icon: "remove", action: { event: { name: "extends" } } },
      ]),
    ).toEqual({ root: "Row", up: "Button", down: "Button", rm: "Button" });
  });

  const action = { event: { name: "x" } };
  test.each([
    ["un bouton à pictogramme inconnu", { component: "Button", label: "x", icon: "spin", action }, /Button/],
    ["un reçu avec une couleur qui n'est pas en hexadécimal", { component: "Receipt", title: "x", facts: [], swatch: "red" }, /Receipt/],
    ["un badge d'une teinte inconnue", { component: "Badge", text: "x", tone: "loud" }, /Badge/],
    ["une carte d'une teinte inconnue", { component: "Card", child: "x", tone: "loud" }, /Card/],
    ["un détail sans enfant", { component: "Disclosure", summary: "x" }, /Disclosure/],
    ["un segment de nature inconnue", { component: "DiffText", segments: [{ kind: "moved", text: "x" }] }, /DiffText/],
    ["un bouton sans action", { component: "Button", label: "OK" }, /Button/],
    ["une rangée sans enfants", { component: "Row" }, /Row/],
    ["des pastilles sans options", { component: "ChoiceChips", value: "a" }, /ChoiceChips/],
    ["une option avec une clé en trop", { component: "ChoiceChips", value: "a", options: [{ id: "a", label: "A", icon: "x" }] }, /ChoiceChips/],
    ["un curseur sans borne", { component: "Slider", label: "l", value: 1, max: 2 }, /Slider/],
    ["une couleur sans palette", { component: "ColorField", label: "l", value: "#000000" }, /ColorField/],
    ["une palette qui n'est pas en hexadécimal", { component: "ColorField", label: "l", value: "#000000", palette: ["#fff url(x)"] }, /ColorField/],
    ["une liste sans options", { component: "Select", label: "l", value: "a" }, /Select/],
    ["une miniature sans SVG", { component: "SlideThumb", label: "l", action }, /SlideThumb/],
    ["une propriété hors du catalogue", { component: "Text", text: "a", colour: "red" }, /Text/],
    ["un compteur sans valeur", { component: "Stepper", label: "n" }, /Stepper/],
    ["une image de consigne avec ses octets", { component: "Prompt", text: "x", images: [{ mime: "image/png", width: 1, height: 1, data: "x" }] }, /Prompt/],
  ])("refuse %s", (_, component, error) => {
    expect(() => typesOf([{ id: "root", ...component }])).toThrow(error);
  });
});

describe("sixDigits", () => {
  test.each([
    ["#abc", "#aabbcc"],
    ["#ABCD", "#aabbcc"],
    ["#C2573A", "#c2573a"],
    ["#c2573a80", "#c2573a"],
    ["rouge", "#000000"],
    [undefined, "#000000"],
  ])("%s → %s", (input, expected) => expect(sixDigits(input)).toBe(expected));
});

describe("buildSurface", () => {
  test("une surface invalide rend l'erreur, pas d'exception", () => {
    const built = buildSurface(surface([{ id: "root", component: "Nope?" , text: 1 }, { id: "x", component: "Text" }]) as never, "s", () => {});
    expect(built.surface).toBeNull();
    expect(built.error).toMatch(/Text/);
  });

  test("un identifiant absent des messages ne rend rien", () => {
    const built = buildSurface(surface([{ id: "root", component: "Text", text: "a" }]) as never, "autre", () => {});
    expect(built.surface).toBeNull();
    expect(built.error).toBeNull();
  });

  test("aucun message, aucune surface", () => {
    expect(buildSurface([], "s", () => {})).toEqual({ processor: null, surface: null, error: null });
  });
});

describe("validation des entrées de l'agent (t-195)", () => {
  const schemaOf = (name: string) => catalog.components.get(name)?.schema;
  const opts = (...ids: string[]) => ids.map((id) => ({ id, label: id.toUpperCase() }));
  const slider = (min: number, max: number) => ({ label: "n", value: 1, min, max });

  test("Slider refuse min >= max", () => {
    expect(CheckedSlider.safeParse(slider(0, 10)).success).toBe(true);
    expect(CheckedSlider.safeParse(slider(10, 2)).success).toBe(false);
    expect(CheckedSlider.safeParse(slider(5, 5)).success).toBe(false);
  });

  test("buildSurface refuse une surface dont un Slider a une plage inversée", () => {
    const build = (min: number, max: number) =>
      buildSurface(
        surface([{ id: "root", component: "Slider", label: "n", value: 1, min, max }]) as Parameters<typeof buildSurface>[0],
        "s",
        () => {},
      );
    expect(build(0, 10).error).toBeNull();
    expect(build(10, 2).error).toContain("min must be < max");
  });

  const stepper = (bounds: { min?: number; max?: number }) => ({ label: "n", value: 4, ...bounds });
  test.each([
    [{}, true],
    [{ min: STEPPER_DEFAULT_MAX - 4 }, true],
    [{ min: 30, max: 40 }, true],
    [{ min: STEPPER_DEFAULT_MAX + 6 }, false],
    [{ min: STEPPER_DEFAULT_MAX }, false],
    [{ max: STEPPER_DEFAULT_MIN - 1 }, false],
    [{ min: 5, max: 5 }, false],
    [{ min: 1, max: 2 ** 53 }, false],
    [{ min: 1e19, max: 2e19 }, false],
  ])("Stepper %j : bornes effectives valides = %p, une borne absente prenant sa valeur par défaut (t-1204)", (bounds, ok) => {
    expect(CheckedStepper.safeParse(stepper(bounds)).success).toBe(ok);
  });

  test("buildSurface refuse une surface dont un Stepper a une plage effective inversée (t-1204)", () => {
    const build = (bounds: { min?: number; max?: number }) =>
      buildSurface(
        surface([{ id: "root", component: "Stepper", label: "n", value: 4, ...bounds }]) as Parameters<typeof buildSurface>[0],
        "s",
        () => {},
      );
    expect(build({ min: 2 }).error).toBeNull();
    expect(build({ min: 30 }).error).toContain("min must be < max");
  });

  test("ChoiceChips et Select refusent des options aux identifiants en double", () => {
    expect(schemaOf("ChoiceChips")?.safeParse({ options: opts("a", "b"), value: "a" }).success).toBe(true);
    expect(schemaOf("ChoiceChips")?.safeParse({ options: opts("a", "b", "a"), value: "a" }).success).toBe(false);
    expect(schemaOf("Select")?.safeParse({ label: "n", options: opts("a", "b"), value: "a" }).success).toBe(true);
    expect(schemaOf("Select")?.safeParse({ label: "n", options: opts("a", "a"), value: "a" }).success).toBe(false);
  });

  test("une colonne de liste refuse des options en double", () => {
    const column = (options: unknown[]) => ({ key: "k", label: "K", kind: "select", options });
    const table = (options: unknown[]) => ({
      label: "l", rows: [], change: "", markdown: "", columns: [column(options)], min: 0, palette: [],
    });
    expect(catalog.components.get("ListTable")?.schema.safeParse(table(opts("a", "b"))).success).toBe(true);
    expect(catalog.components.get("ListTable")?.schema.safeParse(table(opts("a", "a"))).success).toBe(false);
  });

  test("une colonne de liste imbriquée refuse un second niveau et max sous min", () => {
    const text = { key: "t", label: "T", kind: "text", options: [] };
    const nested = (list: unknown) => ({
      label: "l", rows: [], change: "", markdown: "", min: 0, palette: [],
      columns: [{ key: "k", label: "K", kind: "list", options: [], list }],
    });
    expect(catalog.components.get("ListTable")?.schema.safeParse(nested({ columns: [text], min: 0, max: 3 })).success).toBe(true);
    expect(catalog.components.get("ListTable")?.schema.safeParse(nested({ columns: [text], min: 4, max: 3 })).success).toBe(false);
    const deep = { ...text, kind: "list" };
    expect(catalog.components.get("ListTable")?.schema.safeParse(nested({ columns: [deep], min: 0 })).success).toBe(false);
    const withList = { ...text, list: { columns: [], min: 0 } };
    expect(catalog.components.get("ListTable")?.schema.safeParse(nested({ columns: [withList], min: 0 })).success).toBe(false);
  });
});
