// The choices of a color picker: "Automatic" then the theme's palette. It only reports the pick
// (`null` = automatic); whoever shows it closes it.

import { t } from "../i18n";
import { Button } from "../primitives";

/** The "Automatic" swatch: the color it takes when known, else the palette's first colors in stripes. */
function autoStyle(auto: string | undefined, colors: readonly string[]) {
  if (auto) return { background: auto };
  if (colors.length === 0) return { background: "transparent" };
  return { background: `repeating-linear-gradient(135deg, ${colors.slice(0, 3).map((c, k) => `${c} ${4 * k}px ${4 * k + 4}px`).join(", ")})` };
}

/**
 * Swatches for one color. `inline` lays them in a group named `label` (buttons that are
 * `aria-pressed`); `menu` makes them the entries of a menu (`menuitem`, `aria-current`).
 */
export function ColorPalette({ own, auto, colors, onPick, label, variant }: {
  /** The color set; absent or `null`: the automatic one. */
  own?: string | null;
  /** The color shown while none is set, when known. */
  auto?: string;
  /** The theme's chart palette, as `#rrggbb`. */
  colors: readonly string[];
  /** The picked color; `null` for "Automatic". */
  onPick: (color: string | null) => void;
  /** The group's accessible name; for `inline` (a menu is named by its container). */
  label?: string;
  variant: "inline" | "menu";
}) {
  const menu = variant === "menu";
  const entry = (current: boolean) =>
    menu ? { role: "menuitem", "aria-current": current ? ("true" as const) : undefined } : { "aria-pressed": current };
  const isAuto = own == null;
  return (
    <div className="swatches" role={menu ? "none" : "group"} aria-label={menu ? undefined : label}>
      <Button
        className={`swatch${auto ? " auto-known" : ""}${isAuto ? " on" : ""}`}
        style={autoStyle(auto, colors)}
        title={t("ui-chart-color-auto")}
        aria-label={t("ui-chart-color-auto")}
        {...entry(isAuto)}
        onClick={() => onPick(null)}
      />
      {colors.map((c, n) => (
        <Button
          key={n}
          className={`swatch${own === c ? " on" : ""}`}
          style={{ background: c }}
          aria-label={t("ui-chart-color-pick", { n: n + 1 })}
          {...entry(own === c)}
          onClick={() => onPick(c)}
        />
      ))}
    </div>
  );
}
