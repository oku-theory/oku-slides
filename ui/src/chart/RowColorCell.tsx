// The color cell of a waterfall's data row: a button showing the bar's color, whose menu offers
// the theme's palette. Opened from the button; closed by a pick, Escape, a second click, the
// scroll of any pane or a resize of the window (the menu is placed once).

import { useEffect, useRef, useState } from "react";
import ContextMenu from "../ContextMenu";
import { t } from "../i18n";
import { ColorPalette } from "./ColorPalette";

/** One data row's color: its own, else the automatic one (absent when the palette has none). */
export type RowColorView = { row: string; color?: string; auto?: string };

/** The `td` of data row `number` (from 1) holding `entry`; no button for a row without one. */
export function RowColorCell({ entry, number, colors, onRowColor }: {
  entry: RowColorView | undefined;
  number: number;
  colors: readonly string[];
  /** The color picked for the row; `null` removes its own. */
  onRowColor: (row: string, color: string | null) => void;
}) {
  const [at, setAt] = useState<{ x: number; y: number } | null>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const shown = entry !== undefined && at !== null;
  // The menu goes when anything scrolls (scroll does not bubble: captured) or the window is resized.
  useEffect(() => {
    if (!shown) return;
    const close = () => setAt(null);
    window.addEventListener("scroll", close, true);
    window.addEventListener("resize", close);
    return () => {
      window.removeEventListener("scroll", close, true);
      window.removeEventListener("resize", close);
    };
  }, [shown]);
  // A row that loses its entry must not reopen the menu when it gets one again.
  useEffect(() => {
    if (entry === undefined) setAt(null);
  }, [entry]);

  const label = t("ui-chart-row-color-of", { row: number });
  const own = entry?.color;
  return (
    <td className="cdg-color" data-testid={entry ? `cdg-color-${entry.row}` : undefined}>
      {entry && (
        <>
          <button
            ref={trigger}
            className="cdg-color-button"
            aria-haspopup="menu"
            aria-expanded={shown}
            aria-label={label}
            title={label}
            // A pointer down on this open button must not reach the menu's "outside" listener, or the
            // click would close then reopen it; on any other trigger it must, to close this menu.
            onPointerDown={(e) => { if (shown) e.stopPropagation(); }}
            onClick={(e) => {
              if (shown) return setAt(null);
              // Safari does not focus a button on click: the menu gives focus back to this one.
              e.currentTarget.focus();
              const rect = e.currentTarget.getBoundingClientRect();
              setAt({ x: rect.left, y: rect.bottom });
            }}
          >
            <span className={`swatch${(own ?? entry.auto) ? "" : " none"}`} style={{ background: own ?? entry.auto }} />
          </button>
          {shown && (
            <ContextMenu x={at.x} y={at.y} above={false} label={label} onClose={() => setAt(null)}>
              <ColorPalette own={own} auto={entry.auto} colors={colors} variant="menu"
                onPick={(color) => {
                  setAt(null);
                  if (color !== (own ?? null)) onRowColor(entry.row, color);
                }} />
            </ContextMenu>
          )}
        </>
      )}
    </td>
  );
}
