// The canvas window's undo keys: ⌘Z (Ctrl+Z elsewhere) undoes on the owner deck and ⇧⌘Z redoes,
// unless a component took the key, it repeats, an IME composes, or an editor has the focus (a
// sheet cell, the SQL field or CodeMirror: their own undo).

/** Where a key belongs to its editor. */
const EDITORS = ".cm-editor, input, textarea, [contenteditable]";

export function canvasKey(e: KeyboardEvent): "undo" | "redo" | null {
  if (e.defaultPrevented || e.repeat || e.isComposing) return null;
  if (!(e.metaKey || e.ctrlKey) || e.altKey || e.key.toLowerCase() !== "z") return null;
  if ((e.target as Element | null)?.closest?.(EDITORS)) return null;
  return e.shiftKey ? "redo" : "undo";
}
