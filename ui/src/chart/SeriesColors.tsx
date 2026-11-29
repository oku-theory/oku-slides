// Color of each series of a chart (the kinds of a waterfall): one chip per series; a click
// offers the theme's palette (look) or "Automatic".

import { useState } from "react";
import { t } from "../i18n";
import { ColorPalette } from "./ColorPalette";
import type { SeriesSwatch } from "./ChartPanel";

/** The color chips of the series one can color. */
export function SeriesColors({ series, colors, onColor }: {
  series: readonly SeriesSwatch[];
  /** The theme's chart palette, as `#rrggbb` (validated by the session). */
  colors: readonly string[];
  /** The color picked for series `index`; `null` = the palette. */
  onColor: (index: number, color: string | null) => void;
}) {
  const [open, setOpen] = useState<number | null>(null);
  if (series.length === 0 || colors.length === 0) return null;
  const pick = (i: number, color: string | null) => {
    setOpen(null);
    if (color !== (series[i].color ?? null)) onColor(i, color);
  };
  return (
    <div className="series-colors" role="group" aria-label={t("ui-chart-colors")}>
      {series.map(({ name, color, auto }, i) => {
        const own = color ?? null;
        return (
          <div key={i} className="series-color">
            <button
              className={`series-chip${open === i ? " on" : ""}`}
              aria-expanded={open === i}
              aria-label={t("ui-chart-color-of", { name })}
              onClick={() => setOpen(open === i ? null : i)}
            >
              {/* Only non-waterfall series reach the palette fallback: the session sends them without `auto` (plan 2026-11-29-waterfall-colors, step 4 As built). */}
              <span className="swatch" style={{ background: own ?? auto ?? colors[i % colors.length] }} />
              {name}
            </button>
            {open === i && (
              <ColorPalette own={own} auto={auto} colors={colors} onPick={(c) => pick(i, c)}
                label={t("ui-chart-color-of", { name })} variant="inline" />
            )}
          </div>
        );
      })}
    </div>
  );
}
