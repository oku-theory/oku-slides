// Where a deck warning points: its slide, if still in the deck, and its element.

import type { SlideSummary, SnapshotWarning } from "./api";

/** The slide (of `slides`, by id) and element `warning` points at; `null` when unanchored or its slide is gone. */
export function showWarning(
  slides: ReadonlyMap<string, SlideSummary>,
  warning: SnapshotWarning,
): { slide: SlideSummary; element: string | null } | null {
  const slide = warning.slide === null ? undefined : slides.get(warning.slide);
  return slide ? { slide, element: warning.element } : null;
}
