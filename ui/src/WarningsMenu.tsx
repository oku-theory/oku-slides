// The deck's warnings (views, queries…), counted in the header; an anchored one shows its slide
// and selects its element.

import { useLayoutEffect, useMemo, useRef } from "react";
import { ActionMenu, type MenuEntry } from "./ActionMenu";
import type { SlideSummary, SnapshotWarning } from "./api";
import { t } from "./i18n";
import { showWarning } from "./showWarning";

/** How many warnings the menu lists; the rest is one "more" line. */
export const WARNINGS_SHOWN = 50;

export function WarningsMenu({ warnings, total, slides, locked, onShow }: {
  /** The snapshot's kept warnings, anchored ones first. */
  warnings: SnapshotWarning[];
  /** How many warnings the deck has, the kept ones included. */
  total: number;
  slides: SlideSummary[];
  /** No slide can be shown: every entry is disabled. */
  locked: boolean;
  onShow: (slide: string, element: string | null) => void;
}) {
  const bySlide = useMemo(() => new Map(slides.map((s) => [s.id, s])), [slides]);
  // The latest `onShow`, so a new callback does not rebuild the entries.
  const show = useRef(onShow);
  useLayoutEffect(() => {
    show.current = onShow;
  });

  // Built once per snapshot: the open menu refocuses when its entries change.
  const entries = useMemo(() => {
    const list: MenuEntry[] = warnings.slice(0, WARNINGS_SHOWN).map((w, i) => {
      const key = `${w.slide}/${w.element}/${i}`;
      // A warning and its slides come from one snapshot; a slide gone all the same disables it.
      const at = showWarning(bySlide, w);
      if (!at) return { key, label: t("ui-warnings-entry-deck", { text: w.text }), disabled: true };
      const label = t("ui-warnings-entry", { slide: at.slide.title || t("ui-slide-alt", { n: at.slide.page }), text: w.text });
      if (locked) return { key, label, disabled: true };
      return { key, label, onSelect: () => show.current(at.slide.id, at.element) };
    });
    // Past the snapshot's cap, `total` also counts warnings it left out, some maybe on slides
    // since gone.
    const rest = total - list.length;
    if (rest > 0) list.push({ key: "more", label: t("ui-warnings-more", { count: rest }), disabled: true });
    return list;
  }, [warnings, total, bySlide, locked]);
  if (total <= 0) return null;

  const label = t("ui-warnings-count", { count: total });
  return <ActionMenu className="warnings-menu" label={label} trigger={label} triggerClass="token ghost" entries={entries} />;
}
