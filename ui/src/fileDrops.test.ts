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

test("guardFileDrops link dropped outside a drop zone is refused", () => {
  cleanup = guardFileDrops(window);
  const over = drag("dragover", ["text/uri-list", "text/plain"]);
  const drop = drag("drop", ["text/uri-list", "text/plain"]);
  document.body.dispatchEvent(over);
  document.body.dispatchEvent(drop);
  expect([over.defaultPrevented, drop.defaultPrevented]).toEqual([true, true]);
});

test("guardFileDrops text dropped on a text field is left alone", () => {
  cleanup = guardFileDrops(window);
  const field = document.body.appendChild(document.createElement("textarea"));
  const drop = drag("drop", ["text/plain"]);
  field.dispatchEvent(drop);
  field.remove();
  expect(drop.defaultPrevented).toBe(false);
});

test("guardFileDrops text dragged over a text field is left alone", () => {
  cleanup = guardFileDrops(window);
  const field = document.body.appendChild(document.createElement("input"));
  const over = drag("dragover", ["text/plain"]);
  field.dispatchEvent(over);
  field.remove();
  expect([over.defaultPrevented, over.dataTransfer?.dropEffect]).toEqual([false, "copy"]);
});

test("guardFileDrops text dropped inside an editable block is left alone", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const inner = block.appendChild(document.createElement("span"));
  const drop = drag("drop", ["text/plain"]);
  inner.dispatchEvent(drop);
  block.remove();
  expect(drop.defaultPrevented).toBe(false);
});

test("guardFileDrops text dropped on a text node of an editable block is left alone", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const text = block.appendChild(document.createTextNode("hello"));
  const drop = drag("drop", ["text/plain"]);
  text.dispatchEvent(drop);
  block.remove();
  expect(drop.defaultPrevented).toBe(false);
});

test("guardFileDrops text dropped on a read-only block is refused", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "false");
  const drop = drag("drop", ["text/plain"]);
  block.dispatchEvent(drop);
  block.remove();
  expect(drop.defaultPrevented).toBe(true);
});

test("guardFileDrops file dropped on a text field is refused", () => {
  cleanup = guardFileDrops(window);
  const field = document.body.appendChild(document.createElement("textarea"));
  const drop = drag("drop", ["Files"]);
  field.dispatchEvent(drop);
  field.remove();
  expect(drop.defaultPrevented).toBe(true);
});

test("guardFileDrops cleanup stops refusing", () => {
  guardFileDrops(window)();
  const drop = drag("drop", ["Files"]);
  document.body.dispatchEvent(drop);
  expect(drop.defaultPrevented).toBe(false);
});
