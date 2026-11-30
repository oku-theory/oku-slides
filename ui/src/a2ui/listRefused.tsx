// The cells of a bound list that their field refuses, as the session lists them in the data
// header (`ListData.invalid`, capped, and `invalidCount`): the slide leaves them out, the table
// marks them and says why. A cell is found by its row id and column key, kept apart in a JSON
// key (a row id may hold `/`). The refused raw text is the deck's: shown as text, never HTML.

import { useId, useMemo } from "react";
import { t } from "../i18n";
import type { ListData } from "./ListDataHeader";
import { markdownOf } from "./listNested";
import type { ListColumn } from "./ListTable";

/** The key of the cell of `row` in column `column`. */
const refusedKey = (row: string, column: string) => JSON.stringify([row, column]);

/** What a table knows of its refused cells. */
export type Refused = {
  /** Whether the cell of `row` in column `column` is listed. */
  has: (row: string, column: string) => boolean;
  /** The id of the note of the listed cell of `row` (rank `r`) in column `ci`; none if not listed. */
  note: (row: string, r: number, ci: number) => string | undefined;
  /** Why the listed cell of `row` in `c` is refused. */
  why: (row: string, c: ListColumn) => string;
};

/**
 * The refused cells `data` lists, over `columns`. The query decides a read-only list's cells;
 * a rich cell whose text the session did not send (`markdown`, over its budget) cannot be
 * shown; an asset cell has no editor here; any other can be edited.
 */
export function useRefused(
  data: ListData | undefined,
  columns: readonly ListColumn[],
  markdown: Record<string, Record<string, string>>,
): Refused {
  const uid = useId();
  const invalid = data?.invalid;
  const cells = useMemo(() => new Set((invalid ?? []).map((c) => refusedKey(c.row, c.column))), [invalid]);
  const has = (row: string, column: string) => cells.has(refusedKey(row, column));
  return {
    has,
    note: (row, r, ci) => (has(row, columns[ci].key) ? `${uid}-refused-${r}-${ci}` : undefined),
    why: (row, c) => {
      if (data?.readOnly) return t("ui-list-cell-refused-query");
      if (c.kind === "asset") return t("ui-list-cell-refused-asset");
      const unread = c.kind === "rich" && markdownOf(markdown, row, c.key) === undefined;
      return unread ? t("ui-list-cell-refused-unread") : t("ui-list-cell-refused");
    },
  };
}

/** The message of a listed cell, read by its control's `aria-describedby`, hidden on screen. */
export function RefusedNote({ id, message }: { id: string; message: string }) {
  return <span id={id} className="lt-refused-note">{message}</span>;
}

/**
 * A listed rich cell, named by its column, its reason in the note `note`. With raw text, its
 * first line (whole in `title`) opens the editor (`onToggle`); without, there is nothing to edit:
 * it is a placeholder reachable by the keyboard, as a read-only or asset cell is.
 */
export function RefusedRich({ where, label, note, text, open, onToggle }: {
  where: string;
  label: string;
  note: string;
  text: string | undefined;
  open: boolean;
  onToggle: () => void;
}) {
  if (text === undefined) {
    return (
      <span className="lt-refused-empty" tabIndex={0} aria-describedby={note}>
        {t("ui-list-cell-refused-empty")}
      </span>
    );
  }
  return (
    <button type="button" className="lt-rich" data-list-rich={where} title={text} aria-label={label}
      aria-invalid aria-describedby={note} aria-expanded={open} onClick={onToggle}>
      {text.split("\n", 1)[0]}
    </button>
  );
}

/** The count of refused cells past those listed, under the table; nothing when all are listed. */
export function RefusedMore({ data }: { data: ListData | undefined }) {
  const more = data ? data.invalidCount - data.invalid.length : 0;
  if (more <= 0) return null;
  return <p className="a2ui-hint lt-refused-more">{t("ui-list-cells-refused-more", { count: more })}</p>;
}
