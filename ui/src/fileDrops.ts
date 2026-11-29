// Drags from outside the page that no drop zone took: the app's windows leave them to the page
// (t-1846), whose default would navigate the window to a dropped file or link and unload the app
// (t-1862).

/** Where the browser's default inserts dropped text instead of navigating. */
const EDITABLE =
  'input, textarea, [contenteditable=""], [contenteditable="true"], [contenteditable="plaintext-only"]';

/** The element `target` is or lies in: a text node's parent. */
const elementOf = (target: EventTarget | null): Element | null =>
  target instanceof Element ? target : target instanceof Node ? target.parentElement : null;

/**
 * Refuses the drags the page did not take; returns the cleanup.
 *
 * Only a drop without files on an editable field keeps its default (the text is inserted): a file
 * is refused there too, since a field does not take files.
 */
export function guardFileDrops(target: Window): () => void {
  // Listening on the window, after the page's handlers: a drop zone has already taken its drop.
  const refuse = (e: DragEvent) => {
    if (e.defaultPrevented || !e.dataTransfer) return;
    const files = e.dataTransfer.types.includes("Files");
    if (!files && elementOf(e.target)?.closest(EDITABLE)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "none";
  };
  target.addEventListener("dragover", refuse);
  target.addEventListener("drop", refuse);
  return () => {
    target.removeEventListener("dragover", refuse);
    target.removeEventListener("drop", refuse);
  };
}
