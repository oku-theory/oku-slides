// Rendering of the deck's tags (`TagList`, in the `deck-data` surface) and its actions.

import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import "./test/dom";

// Dynamic imports after `./test/dom`: react-dom looks for the DOM when it loads.
const { act } = await import("react");
const { mountSurface, messagesOf } = await import("./test/surface");
const { t, tPlain } = await import("./i18n");
const { ARMING_MS } = await import("./modalFrame");
const { routeDataAction } = await import("./dataActions");

const action = { event: { name: "data", context: { edit: { path: "/edit" } } } };
const rows = [
  { id: "t1", name: "Q1", date: "2026-03-31T17:00:00Z", readable: true, previous: true },
  { id: "t2", name: "Q2", date: "2026-06-30T17:00:00Z", readable: false, previous: false },
];
const list = { id: "root", component: "TagList", rows, edit: { path: "/edit" }, action };

const mount = (root: Record<string, unknown>) => mountSurface(messagesOf([root], { edit: null }));
const edits = (actions: { context: Record<string, unknown> }[]) => actions.map((a) => a.context.edit);

let now = 0;
beforeEach(() => {
  now = 1_000;
  spyOn(Date, "now").mockImplementation(() => now);
});
afterEach(() => (Date.now as unknown as { mockRestore: () => void }).mockRestore());

/** Clicks `el`, once a dialog it opens would be armed. */
async function click(el: Element | null | undefined) {
  now += ARMING_MS + 1;
  await act(async () => (el as HTMLButtonElement).click());
}

describe("TagList", () => {
  test("TagList renders rows with previous badge", async () => {
    const { host } = await mount(list);
    expect(host.querySelector(".tag-list-title")?.textContent).toBe(t("ui-data-tags-title"));
    const names = [...host.querySelectorAll(".tag-row-name")].map((n) => n.textContent);
    expect(names).toEqual(["Q1", "Q2"]);
    const [q1, q2] = [...host.querySelectorAll(".tag-row")];
    expect(q1.querySelector(".tag-row-previous")?.textContent).toBe(t("ui-data-tags-previous"));
    expect(q2.querySelector(".tag-row-previous")).toBeNull();
    expect(q2.querySelector(".tag-row-unreadable")?.textContent).toBe(t("ui-data-tags-unreadable"));
    expect(q1.querySelector(".tag-row-unreadable")).toBeNull();
    expect(q1.querySelector("time")?.getAttribute("datetime")).toBe("2026-03-31T17:00:00Z");
  });

  test("TagList row without a date shows no time", async () => {
    const { host } = await mount({ ...list, rows: [{ id: "t1", name: "Q1", readable: true, previous: false }] });
    expect(host.querySelector(".tag-row-name")?.textContent).toBe("Q1");
    expect(host.querySelector(".tag-row time")).toBeNull();
  });

  test("TagList add sends name", async () => {
    const { host, actions } = await mount(list);
    const field = host.querySelector<HTMLInputElement>(".tag-list-name") as HTMLInputElement;
    expect(field.getAttribute("aria-label")).toBe(t("ui-data-tags-name"));
    await act(async () => {
      const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
      set?.call(field, "  Q3 ");
      field.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await click(host.querySelector(".tag-list-add"));
    expect(edits(actions)).toEqual([{ action: "tag-version", name: "Q3" }]);
    expect(field.value).toBe("");
    expect(routeDataAction({ action: "tag-version", name: "Q3" })).toEqual({ to: "session", action: { action: "tag-version", name: "Q3" } });
  });

  test("TagList add with a blank name sends nothing", async () => {
    const { host, actions } = await mount(list);
    await click(host.querySelector(".tag-list-add"));
    expect(actions).toHaveLength(0);
  });

  test("TagList remove asks first, then sends remove-tag", async () => {
    const { host, actions } = await mount(list);
    const remove = host.querySelector(".tag-row-remove");
    expect(remove?.getAttribute("aria-label")).toBe(t("ui-data-tags-remove", { name: "Q1" }));
    await click(remove);
    expect(actions).toHaveLength(0);
    expect(host.querySelector(".confirm-message")?.textContent).toBe(tPlain("ui-data-tags-remove", { name: "Q1" }));
    expect(host.querySelector(".confirm-ok")?.textContent).toBe(tPlain("ui-data-remove"));
    await click(host.querySelector(".confirm-ok"));
    expect(edits(actions)).toEqual([{ action: "remove-tag", tag: "t1" }]);
  });

  test("TagList remove cancelled sends nothing", async () => {
    const { host, actions } = await mount(list);
    await click(host.querySelector(".tag-row-remove"));
    await click(host.querySelector(".confirm-cancel"));
    expect(actions).toHaveLength(0);
    expect(host.querySelector(".confirm-message")).toBeNull();
  });

  test("TagList with duplicate tag ids or a date not RFC 3339 is refused", async () => {
    const { TagListApi } = await import("./a2ui/dataComponents");
    const { id: _id, component: _c, ...props } = { ...list, rows: [rows[0], { ...rows[1], id: "t1" }] };
    expect(TagListApi.schema.safeParse(props).success).toBe(false);
    const { id: _d, component: _e, ...undated } = { ...list, rows: [{ ...rows[0], date: "lundi" }] };
    expect(TagListApi.schema.safeParse(undated).success).toBe(false);
    const { id: _i, component: _k, ...ok } = list;
    expect(TagListApi.schema.safeParse(ok).success).toBe(true);
  });
});
