import { afterEach, expect, test } from "bun:test";
import "./test/dom";
import { guardFileDrops } from "./fileDrops";

let cleanup: (() => void) | null = null;
afterEach(() => {
  cleanup?.();
  cleanup = null;
});

function drag(type: "dragover" | "drop", types: string[]) {
  const e = new Event(type, { bubbles: true, cancelable: true });
  Object.defineProperty(e, "dataTransfer", { value: { types, dropEffect: "copy" } });
  return e as DragEvent;
}

test("guardFileDrops file dropped outside a drop zone is refused", () => {
  cleanup = guardFileDrops(window);
  const over = drag("dragover", ["Files"]);
  const drop = drag("drop", ["Files"]);
  document.body.dispatchEvent(over);
  document.body.dispatchEvent(drop);
  const seen = [over.defaultPrevented, over.dataTransfer?.dropEffect, drop.defaultPrevented];
  expect(seen).toEqual([true, "none", true]);
});

test("guardFileDrops drop taken by a drop zone keeps its effect", () => {
  cleanup = guardFileDrops(window);
  const over = drag("dragover", ["Files"]);
  over.preventDefault();
  document.body.dispatchEvent(over);
  expect(over.dataTransfer?.dropEffect).toBe("copy");
});

test("guardFileDrops drag without files is left alone", () => {
  cleanup = guardFileDrops(window);
  const drop = drag("drop", ["text/plain"]);
  document.body.dispatchEvent(drop);
  expect(drop.defaultPrevented).toBe(false);
});

test("guardFileDrops cleanup stops refusing", () => {
  guardFileDrops(window)();
  const drop = drag("drop", ["Files"]);
  document.body.dispatchEvent(drop);
  expect(drop.defaultPrevented).toBe(false);
});
