// When a data node holds its sheet. Below the collapse zoom a node shows its header only, and
// fetches nothing; from it on, a node on screen shows its sheet, and keeps it once shown (until
// the zoom drops below it), so its surface and an open cell editor survive leaving the screen.
// Expanded, it shows it at any zoom.

/** The zoom under which a node collapses to its header. */
export const COLLAPSE_ZOOM = 0.5;

export function nodeMode(zoom: number, visible: boolean, expanded: boolean, everShown: boolean): "header" | "sheet" {
  if (expanded) return "sheet";
  return zoom >= COLLAPSE_ZOOM && (visible || everShown) ? "sheet" : "header";
}
