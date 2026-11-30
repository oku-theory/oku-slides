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

test("guardFileDrops text dragged inside an editable block is left alone", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const inner = block.appendChild(document.createElement("span"));
  const over = drag("dragover", ["text/plain"]);
  inner.dispatchEvent(over);
  block.remove();
  expect([over.defaultPrevented, over.dataTransfer?.dropEffect]).toEqual([false, "copy"]);
});

test("guardFileDrops text dragged on a text node of an editable block is left alone", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const text = block.appendChild(document.createTextNode("hello"));
  const over = drag("dragover", ["text/plain"]);
  text.dispatchEvent(over);
  block.remove();
  expect(over.defaultPrevented).toBe(false);
});

test("guardFileDrops text drop no editor took in an editable block is refused", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const drop = drag("drop", ["text/html", "text/plain"]);
  block.dispatchEvent(drop);
  block.remove();
  expect(drop.defaultPrevented).toBe(true);
});

test("guardFileDrops text drop an editor took in an editable block is left to it", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const drop = drag("drop", ["text/plain"]);
  drop.preventDefault();
  block.dispatchEvent(drop);
  block.remove();
  expect([drop.defaultPrevented, drop.dataTransfer?.dropEffect]).toEqual([true, "copy"]);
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
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const drop = drag("drop", ["Files"]);
  const onBlock = drag("drop", ["Files"]);
  document.body.dispatchEvent(drop);
  block.dispatchEvent(onBlock);
  block.remove();
  expect([drop.defaultPrevented, onBlock.defaultPrevented]).toEqual([false, false]);
});

test("guardFileDrops rich html without plain text dragged in an editable block is refused", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const over = drag("dragover", ["text/html"]);
  block.dispatchEvent(over);
  block.remove();
  expect([over.defaultPrevented, over.dataTransfer?.dropEffect]).toEqual([true, "none"]);
});

test("guardFileDrops link without plain text dragged on a text field is refused", () => {
  cleanup = guardFileDrops(window);
  const field = document.body.appendChild(document.createElement("input"));
  const over = drag("dragover", ["text/uri-list"]);
  const drop = drag("drop", ["text/uri-list"]);
  field.dispatchEvent(over);
  field.dispatchEvent(drop);
  field.remove();
  expect([over.dataTransfer?.dropEffect, drop.defaultPrevented]).toEqual(["none", true]);
});

test("guardFileDrops rich html with plain text dragged in an editable block is left alone", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const over = drag("dragover", ["text/html", "text/plain"]);
  block.dispatchEvent(over);
  block.remove();
  expect(over.defaultPrevented).toBe(false);
});

test("guardFileDrops file with plain text dragged on an editable block is refused", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  const over = drag("dragover", ["Files", "text/plain"]);
  block.dispatchEvent(over);
  block.remove();
  expect([over.defaultPrevented, over.dataTransfer?.dropEffect]).toEqual([true, "none"]);
});

test("guardFileDrops file with plain text dropped on a text field is refused", () => {
  cleanup = guardFileDrops(window);
  const field = document.body.appendChild(document.createElement("textarea"));
  const drop = drag("drop", ["Files", "text/plain"]);
  field.dispatchEvent(drop);
  field.remove();
  expect(drop.defaultPrevented).toBe(true);
});

test("guardFileDrops file dropped on an editable block reaches its editor already refused", () => {
  cleanup = guardFileDrops(window);
  const block = document.body.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "true");
  let seen: boolean | null = null;
  block.addEventListener("drop", (e) => (seen = e.defaultPrevented));
  block.dispatchEvent(drag("drop", ["Files"]));
  block.remove();
  expect(seen).toBe(true);
});

test("guardFileDrops file dropped on a drop zone reaches it unrefused", () => {
  cleanup = guardFileDrops(window);
  const zone = document.body.appendChild(document.createElement("div"));
  let seen: boolean | null = null;
  zone.addEventListener("drop", (e) => (seen = e.defaultPrevented));
  zone.dispatchEvent(drag("drop", ["Files"]));
  zone.remove();
  expect(seen).toBe(false);
});

test("guardFileDrops file dropped on an editable block reaches the drop zone around it", () => {
  cleanup = guardFileDrops(window);
  const zone = document.body.appendChild(document.createElement("div"));
  const block = zone.appendChild(document.createElement("div"));
  block.setAttribute("contenteditable", "plaintext-only");
  let reached = false;
  zone.addEventListener("drop", () => (reached = true));
  const drop = drag("drop", ["Files"]);
  block.dispatchEvent(drop);
  zone.remove();
  expect([reached, drop.defaultPrevented]).toEqual([true, true]);
});

test("guardFileDrops rich html with plain text dropped on a text field is left alone", () => {
  cleanup = guardFileDrops(window);
  const field = document.body.appendChild(document.createElement("input"));
  const drop = drag("drop", ["text/html", "text/plain"]);
  field.dispatchEvent(drop);
  field.remove();
  expect(drop.defaultPrevented).toBe(false);
});
