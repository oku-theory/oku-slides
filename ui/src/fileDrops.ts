// OS file drops outside a drop zone: the app's windows leave them to the page (t-1846), whose
// default would navigate the window to the dropped file and unload the app.

/** Refuses file drops the page did not take; returns the cleanup. */
export function guardFileDrops(target: Window): () => void {
  // Listening on the window, after the page's handlers: a drop zone has already taken its drop.
  const refuse = (e: DragEvent) => {
    if (e.defaultPrevented || !e.dataTransfer?.types.includes("Files")) return;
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
