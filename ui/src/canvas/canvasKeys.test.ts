// The canvas window's undo keys: ⌘Z and ⇧⌘Z go to the owner deck, unless an editor has the focus
// (its own undo), the key repeats, an IME composes or a component took the key.

import { describe, expect, test } from "bun:test";
import { canvasKey } from "./canvasKeys";

/** A key event as the handler reads it; `inside`: the selector the target sits in, if any. */
function key(over: Partial<KeyboardEvent> & { inside?: string } = {}): KeyboardEvent {
  const { inside, ...rest } = over;
  const target = { closest: (sel: string) => (inside !== undefined && sel.split(",").some((s) => s.trim() === inside) ? {} : null) };
  return {
    key: "z", metaKey: true, ctrlKey: false, shiftKey: false, altKey: false,
    repeat: false, isComposing: false, defaultPrevented: false, target, ...rest,
  } as unknown as KeyboardEvent;
}

describe("canvasKey", () => {
  test("canvasKey_cmd_z_undo", () => {
    expect(canvasKey(key())).toBe("undo");
    expect(canvasKey(key({ metaKey: false, ctrlKey: true }))).toBe("undo");
    expect(canvasKey(key({ metaKey: false }))).toBeNull();
    expect(canvasKey(key({ key: "y" }))).toBeNull();
  });

  test("canvasKey_shift_redo", () => {
    expect(canvasKey(key({ key: "Z", shiftKey: true }))).toBe("redo");
  });

  test("canvasKey_in_editor_null", () => {
    expect(canvasKey(key({ inside: ".cm-editor" }))).toBeNull();
    expect(canvasKey(key({ inside: "input" }))).toBeNull();
    expect(canvasKey(key({ inside: "textarea" }))).toBeNull();
    expect(canvasKey(key({ defaultPrevented: true }))).toBeNull();
  });

  test("canvasKey_repeat_or_composing_null", () => {
    expect(canvasKey(key({ repeat: true }))).toBeNull();
    expect(canvasKey(key({ isComposing: true }))).toBeNull();
  });
});
