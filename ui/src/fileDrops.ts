// Drags from outside the page that no drop zone took: the app's windows leave them to the page
// (t-1846), whose default would navigate the window to a dropped file or link and unload the app
// (t-1862). A field takes only plain text (t-1883): a drag without text/plain (rich HTML or a link
// alone) or with files is refused. In an editable block (the CodeMirror editors) the engine's own
// drop would insert markup and images, so a drop there is CodeMirror's: it inserts the drop's
// plain text itself, and whatever it leaves (no text to insert, no position) is refused. CodeMirror
// would also insert a dropped file's text, which a drop zone around it (the stage) lets through:
// a file drop on a block is prevented before it, so it ignores it and the zone still takes it
// (an image dropped on a field open over the stage lands on the slide, as anywhere on it).

/** Fields whose default drop inserts plain text only. */
const FIELD = "input, textarea";
/** Editable blocks: their drops are CodeMirror's, never the engine's. */
const BLOCK = '[contenteditable=""], [contenteditable="true"], [contenteditable="plaintext-only"]';
/** Where a drag of plain text may go on: the fields, and the blocks to CodeMirror. */
const EDITABLE = `${FIELD}, ${BLOCK}`;

/** The element `target` is or lies in: a text node's parent. */
const elementOf = (target: EventTarget | null): Element | null =>
  target instanceof Element ? target : target instanceof Node ? target.parentElement : null;

/**
 * Refuses the drags the page did not take; returns the cleanup.
 *
 * A drag of plain text without files goes on over an editable target; its drop keeps its default
 * (the text is inserted) only on a field. Files are refused everywhere, a field taking none.
 */
export function guardFileDrops(target: Window): () => void {
  // Listening on the window, after the page's handlers: a drop zone has already taken its drop.
  const refuse = (e: DragEvent) => {
    if (e.defaultPrevented || !e.dataTransfer) return;
    const { types } = e.dataTransfer;
    const plainText = types.includes("text/plain") && !types.includes("Files");
    const goesOn = e.type === "dragover" ? EDITABLE : FIELD;
    if (plainText && elementOf(e.target)?.closest(goesOn)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "none";
  };
  // Capturing, before CodeMirror, which skips a drop already prevented.
  const keepFilesOut = (e: DragEvent) => {
    if (e.dataTransfer?.types.includes("Files") && elementOf(e.target)?.closest(BLOCK)) {
      e.preventDefault();
    }
  };
  target.addEventListener("drop", keepFilesOut, true);
  target.addEventListener("dragover", refuse);
  target.addEventListener("drop", refuse);
  return () => {
    target.removeEventListener("drop", keepFilesOut, true);
    target.removeEventListener("dragover", refuse);
    target.removeEventListener("drop", refuse);
  };
}
