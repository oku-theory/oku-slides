// Tableau d'une liste au dock : une ligne par item, colonnes du schéma.
// Contrôlé : il émet un ListOp (ou un remplacement au collage) ; le cœur
// applique, et les lignes reviennent par `rows`. Rien n'est gardé localement
// hors du brouillon d'une cellule, du popover ouvert et des cellules signalées.
//
// TanStack Table v9 (`useTable` + `tableFeatures`), comme ChartDataGrid ; la
// poignée et « × » sont hors des colonnes du schéma. Une colonne `list` (liste
// imbriquée) ouvre sous le tableau un ListTable de détail (`listNested.ts`).
// A list bound to a data shows the data's header above it (`ListDataHeader`); over a query's
// data it is read-only: no handle, remove, add nor cell editor. The cells its field refuses are
// marked and explained (`listRefused`).

import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ClipboardEvent, type KeyboardEvent, type PointerEvent, type RefObject } from "react";
import { createColumnHelper, tableFeatures, useTable } from "@tanstack/react-table";
import type { Paragraph } from "../api";
import { newId, textToParagraphs } from "../deck";
import { t } from "../i18n";
import { Icon } from "../icons";
import { coerce, parseTsv, type ColumnKind } from "../table/cells";
import { formatNumber, parseNumber } from "../table/numbers";
import { useFieldHelp } from "../primitives";
import { useNumberLang } from "./numberLang";
import { RichTextField } from "./RichTextField";
import { lift, markdownOf, subMarkdown, subRows, type Change, type Row } from "./listNested";
import { ListDataHeader, type ListData } from "./ListDataHeader";
import { RefusedMore, RefusedNote, RefusedRich, useRefused } from "./listRefused";
import { popoverPlace } from "../popoverPlace";
import "./ListTable.css";

/** Une colonne du tableau (miroir de `ListColumn` côté Rust). */
export type ListColumn = {
  key: string;
  label: string;
  kind: ColumnKind;
  options: readonly { id: string; label: string }[];
  /** Colonne `list` : colonnes, bornes et libellé de la liste imbriquée (miroir de `SubList`). */
  list?: { columns: readonly ListColumn[]; min: number; max?: number | null; item_label?: string | null } | null;
};
export type ListRow = Row;
export type ListChange = Change;

export type ListTableProps = {
  label: string;
  /** A help line under the table, which describes it (`aria-describedby`). */
  help?: string;
  rows: ListRow[];
  columns: readonly ListColumn[];
  min: number;
  max: number | null;
  itemLabel: string | null;
  palette: string[];
  /** Markdown d'édition des cellules `rich`, par id d'item puis colonne. */
  markdown: Record<string, Record<string, string>>;
  /** Émet un changement ; rend `true` une fois accepté par la session, `false` si refusé. */
  onChange: (change: ListChange) => Promise<boolean>;
  /** The bound data's header; absent for a list held by the element, and for a nested one. */
  data?: ListData;
};

/** Ligne tirée par sa poignée : son fantôme suit le pointeur, en px dans le tableau. */
type Drag = {
  id: string;
  grabY: number;
  top: number;
  height: number;
  /** Largeurs des cellules de la ligne (poignée comprise), pour que le fantôme s'y aligne. */
  widths: number[];
  over: string | null;
  moved: boolean;
};

/** Bande près des bords haut et bas de la zone qui défile où un glisser la fait défiler (px). */
const EDGE = 32;
/** Vitesse maximale de ce défilement (px par image). */
const EDGE_SPEED = 14;

/**
 * Défilement automatique d'un glisser (px par image ; négatif : vers le haut) pour un pointeur en
 * `y` dans une zone qui défile de `top` à `bottom` : nul loin des bords, croissant vers le bord,
 * plafonné au-delà.
 */
export function edgeScroll(y: number, top: number, bottom: number): number {
  if (y < top + EDGE) return -EDGE_SPEED * Math.min(1, (top + EDGE - y) / EDGE);
  if (y > bottom - EDGE) return EDGE_SPEED * Math.min(1, (y - (bottom - EDGE)) / EDGE);
  return 0;
}

/** Coordonnées d'un pointeur dans la fenêtre. */
type Point = { clientX: number; clientY: number };

/** Largeurs rendues des cellules d'une ligne (poignée comprise). */
const cellWidths = (row: HTMLTableRowElement | null | undefined) => [...(row?.cells ?? [])].map((td) => td.getBoundingClientRect().width);

/** Durée du signalement d'une cellule refusée. */
const INVALID_MS = 2000;

const features = tableFeatures({});
const helper = createColumnHelper<typeof features, ListRow>();

/** Ce qu'une cellule reçoit de TanStack et lit ici. */
type CellContext = { row: { original: ListRow; index: number }; getValue: () => unknown };

/** Adresse d'une cellule : `id/colonne`. */
const at = (row: string, col: string) => `${row}/${col}`;

export function ListTable({ label, help, rows, columns, min, max, itemLabel, palette, markdown, onChange, data }: ListTableProps) {
  const readOnly = data?.readOnly ?? false;
  const fieldHelp = useFieldHelp(help);
  const lang = useNumberLang();
  const item = itemLabel ?? t("ui-list-item");
  const full = max !== null && rows.length >= max;
  const [invalid, flagged] = useInvalid();
  const refused = useRefused(data, columns, markdown);
  const [rich, setRich] = useState<string | null>(null);
  /** La liste imbriquée ouverte en détail : `ligne/colonne`. */
  const [sub, setSub] = useState<string | null>(null);
  const [drag, setDragState] = useState<Drag | null>(null);
  // Le geste est lu par les gestionnaires dans la ref : un geste vif précède le rendu.
  const dragging = useRef<Drag | null>(null);
  const setDrag = (d: Drag | null) => {
    dragging.current = d;
    setDragState(d);
  };
  const ghost = useRef<HTMLDivElement>(null);
  // La ligne tirée a disparu (retirée ailleurs, annulée) : le geste s'arrête.
  const gone = drag !== null && !rows.some((row) => row.id === drag.id);
  useEffect(() => {
    if (gone) setDrag(null);
  }, [gone]);

  const lt = useRef<HTMLDivElement>(null);
  /** La zone qui défile (`max-height`), et le dernier point du pointeur pendant un glisser. */
  const scroller = useRef<HTMLDivElement>(null);
  const pointerAt = useRef<Point | null>(null);
  /** La ligne tirée, saisie au début du geste : re-mesurée quand le dock change de taille. */
  const liftedRow = useRef<HTMLTableRowElement | null>(null);

  const add = () => {
    if (!full) void onChange({ op: "insert", id: newId("i") });
  };
  const move = (id: string, to: number) => {
    if (to >= 0 && to < rows.length && rows[to].id !== id) void onChange({ op: "move", item: id, to });
  };
  const set = (row: ListRow, c: ListColumn, value: unknown) => onChange({ op: "set_field", item: row.id, field: c.key, value });

  /** Bloc collé à partir de la ligne `r`, colonne `c` : lignes ajoutées jusqu'à `max`. */
  const pasteAt = (r: number, c: number, grid: string[][]) => {
    const items = rows.map((row) => ({ ...row }));
    const bad: string[] = [];
    grid.forEach((cells, dr) => {
      if (r + dr >= items.length) {
        if (max !== null && items.length >= max) return;
        items.push({ id: newId("i") });
      }
      const target = items[r + dr];
      cells.forEach((raw, dc) => {
        const column = columns[c + dc];
        if (!column) return;
        const v = cellValue(column, raw, lang);
        if (v.ok) target[column.key] = v.value;
        else bad.push(at(target.id, column.key));
      });
    });
    flagged(bad);
    void onChange({ op: "replace", items });
  };

  /** Le contenu d'une cellule ; lu par les colonnes, qui ne changent qu'avec le schéma. */
  const renderCell = (c: ListColumn, ci: number, ctx: CellContext) => {
    const row = ctx.row.original;
    const r = ctx.row.index;
    const value = ctx.getValue();
    const note = refused.note(row.id, r, ci);
    // A named control shows its reason in `title` too: the description wins, it is read once.
    const why = note ? refused.why(row.id, c) : undefined;
    const marked = note ? { "aria-invalid": true, "aria-describedby": note, title: why } : {};
    if (readOnly) {
      const reach = note ? { tabIndex: 0, "aria-describedby": note } : {};
      return <span className="lt-read" {...reach}>{cellText(c, value, lang)}</span>;
    }
    switch (c.kind) {
      case "flag":
        return (
          <input type="checkbox" className="lt-check" aria-label={c.label} checked={value === true} {...marked}
            onChange={(e) => void set(row, c, e.currentTarget.checked)} />
        );
      case "select": {
        const known = c.options.some((o) => o.id === value);
        return (
          <select className="lt-select" aria-label={c.label} value={known ? String(value) : ""} {...marked}
            onChange={(e) => void set(row, c, e.currentTarget.value)}>
            {!known && <option value="" disabled />}
            {c.options.map((o, i) => <option key={`${i}-${o.id}`} value={o.id}>{o.label}</option>)}
          </select>
        );
      }
      case "rich": {
        const paragraphs = Array.isArray(value) ? (value as Paragraph[]) : [];
        const where = at(row.id, c.key);
        if (note) {
          return (
            <RefusedRich where={where} label={c.label} note={note}
              text={markdownOf(markdown, row.id, c.key)} open={rich === where}
              onToggle={() => setRich(rich === where ? null : where)} />
          );
        }
        return (
          <button type="button" className="lt-rich" data-list-rich={where} aria-label={c.label} aria-expanded={rich === where}
            onClick={() => setRich(rich === where ? null : where)}>
            {paragraphs[0]?.runs.map((run) => run.t).join("") ?? ""}
          </button>
        );
      }
      case "asset": {
        const id = typeof value === "string" ? value : "";
        const reach = note ? { tabIndex: 0, "aria-describedby": note } : {};
        return <span className="lt-asset" title={id} {...reach}>{assetLabel(id)}</span>;
      }
      case "list": {
        const where = at(row.id, c.key);
        return (
          <button type="button" className="lt-sub" data-list-sub={where} aria-label={c.label} title={c.label}
            aria-expanded={sub === where} onClick={() => setSub(sub === where ? null : where)}>
            {subRows(row, c.key).length}
          </button>
        );
      }
      default:
        return (
          <CellText
            value={value}
            column={c}
            refusal={note && why ? { note, why } : undefined}
            onCommit={(v) => set(row, c, v)}
            onInvalid={() => flagged([at(row.id, c.key)])}
            onEnter={() => r === rows.length - 1 && add()}
            onPasteGrid={(grid) => pasteAt(r, ci, grid)}
          />
        );
    }
  };
  const renderRef = useRef(renderCell);
  renderRef.current = renderCell;
  // Colonnes stables, par contenu : une définition nouvelle remonterait les cellules (brouillon et focus perdus).
  const schemaKey = JSON.stringify(columns);
  const tableColumns = useMemo(
    () =>
      helper.columns(
        columns.map((c, ci) =>
          helper.accessor((row) => row[c.key], {
            id: c.key,
            header: () => c.label,
            cell: (ctx) => renderRef.current(c, ci, ctx),
          }),
        ),
      ),
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `columns` suit `schemaKey`.
    [schemaKey],
  );
  const table = useTable({ features, columns: tableColumns, data: rows });

  const onHandleKey = (e: KeyboardEvent<HTMLButtonElement>, id: string, r: number) => {
    if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
    e.preventDefault();
    e.stopPropagation();
    move(id, e.key === "ArrowUp" ? r - 1 : r + 1);
  };
  /** La ligne sous le pointeur. */
  const rowAt = (e: Point) =>
    document.elementFromPoint?.(e.clientX, e.clientY)?.closest("tr[data-row]")?.getAttribute("data-row") ?? null;
  /** Rang actuel de la ligne `id` ; -1 si elle n'est plus là. */
  const indexOf = (id: string) => rows.findIndex((row) => row.id === id);
  const startDrag = (e: PointerEvent<HTMLButtonElement>, id: string) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture?.(e.pointerId);
    pointerAt.current = { clientX: e.clientX, clientY: e.clientY };
    const row = e.currentTarget.closest("tr");
    liftedRow.current = row;
    const tr = row?.getBoundingClientRect();
    const box = lt.current?.getBoundingClientRect();
    const grabY = e.clientY - (tr?.top ?? e.clientY);
    const widths = cellWidths(row);
    setDrag({ id, grabY, top: e.clientY - grabY - (box?.top ?? 0), height: tr?.height ?? 0, widths, over: null, moved: false });
  };
  /**
   * Le fantôme suit le pointeur sans rendu React (style écrit par la ref), borné à la boîte
   * du tableau ; l'état ne change que quand la ligne visée change, ou au premier mouvement.
   */
  const dragTo = (e: PointerEvent) => {
    const d = dragging.current;
    if (!d) return;
    pointerAt.current = { clientX: e.clientX, clientY: e.clientY };
    const box = lt.current?.getBoundingClientRect();
    const scroll = scroller.current?.getBoundingClientRect();
    let top = e.clientY - d.grabY - (box?.top ?? 0);
    if (box && scroll) top = Math.min(Math.max(top, scroll.top - box.top), scroll.bottom - box.top - d.height);
    const over = rowAt(e);
    if (ghost.current) ghost.current.style.top = `${top}px`;
    if (over !== d.over || !d.moved) setDrag({ ...d, top, over, moved: true });
    else dragging.current = { ...d, top };
  };
  const endDrag = (e: PointerEvent) => {
    const d = dragging.current;
    setDrag(null);
    const target = d?.moved ? rowAt(e) : null;
    if (d && target && indexOf(d.id) >= 0) move(d.id, indexOf(target));
  };
  /** Où la ligne tirée tomberait par rapport à la ligne `r` : avant en remontant, après en descendant. */
  const dropAt = (id: string, r: number) => {
    const from = drag ? indexOf(drag.id) : -1;
    if (!drag?.moved || drag.over !== id || from < 0 || r === from) return undefined;
    return r < from ? "before" : "after";
  };
  const lifted = drag?.moved ? rows.find((row) => row.id === drag.id) : undefined;

  /**
   * Une image du glisser : le fantôme suit le défilement horizontal ; près du bord haut ou bas,
   * la zone défile, et le repère suit la ligne qui passe sous le pointeur immobile.
   */
  const follow = () => {
    const d = dragging.current;
    const p = pointerAt.current;
    const scroll = scroller.current;
    if (!d || !p || !scroll) return;
    if (ghost.current) ghost.current.scrollLeft = scroll.scrollLeft;
    if (!d.moved) return;
    const r = scroll.getBoundingClientRect();
    const step = edgeScroll(p.clientY, r.top, r.bottom);
    if (step === 0) return;
    const before = scroll.scrollTop;
    scroll.scrollTop += step;
    if (scroll.scrollTop === before) return;
    const over = rowAt(p);
    if (over !== d.over) setDrag({ ...d, over });
  };
  /** Le dock change de taille : largeurs et hauteur de la ligne tirée, re-mesurées pour le fantôme. */
  const remeasure = () => {
    const d = dragging.current;
    const row = liftedRow.current;
    if (!d || !row?.isConnected) return;
    const widths = cellWidths(row);
    const height = row.getBoundingClientRect().height;
    if (height !== d.height || widths.some((w, i) => w !== d.widths[i]) || widths.length !== d.widths.length) setDrag({ ...d, widths, height });
  };
  const gesture = useRef({ follow, remeasure });
  gesture.current = { follow, remeasure };
  // Pendant le geste seulement : une image par rafraîchissement, et l'œil sur la taille du tableau.
  const dragId = drag?.id ?? null;
  useEffect(() => {
    if (dragId === null) return;
    let frame = requestAnimationFrame(function step() {
      gesture.current.follow();
      frame = requestAnimationFrame(step);
    });
    const watch = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(() => gesture.current.remeasure());
    if (lt.current) watch?.observe(lt.current);
    return () => {
      cancelAnimationFrame(frame);
      watch?.disconnect();
      pointerAt.current = null;
    };
  }, [dragId]);
  // Le fantôme apparaît aligné sur le défilement horizontal du tableau.
  useLayoutEffect(() => {
    if (ghost.current && scroller.current) ghost.current.scrollLeft = scroller.current.scrollLeft;
  }, [lifted]);

  const open = rich ? openCell(rich, rows, columns) : null;
  const detail = sub ? openCell(sub, rows, columns) : null;

  return (
    <div ref={lt} className="lt note-field" data-dragging={lifted ? "" : undefined}>
      <span className="a2ui-hint">{label}</span>
      {data && <ListDataHeader data={data} />}
      <div ref={scroller} className="lt-scroll">
        <table className="lt-table" aria-describedby={fieldHelp.describedBy}>
          <thead>
            {table.getHeaderGroups().map((group) => (
              <tr key={group.id}>
                <th className="lt-gutter" />
                {group.headers.map((h) => (
                  <th key={h.id}>
                    <table.FlexRender header={h} />
                  </th>
                ))}
                <th className="lt-gutter" />
              </tr>
            ))}
          </thead>
          <tbody>
            {table.getRowModel().rows.map((row) => (
              <tr
                key={row.original.id}
                data-row={row.original.id}
                data-lifted={lifted?.id === row.original.id ? "" : undefined}
                data-drop={dropAt(row.original.id, row.index)}
              >
                <td className="lt-gutter">
                  {!readOnly && <button
                    type="button"
                    className="lt-handle"
                    data-list-handle
                    aria-label={t("ui-list-move", { item })}
                    title={t("ui-list-move", { item })}
                    onKeyDown={(e) => onHandleKey(e, row.original.id, row.index)}
                    onPointerDown={(e) => startDrag(e, row.original.id)}
                    onPointerMove={dragTo}
                    onPointerUp={endDrag}
                    onPointerCancel={() => setDrag(null)}
                  >
                    ⋮⋮
                  </button>}
                </td>
                {row.getAllCells().map((cell, ci) => {
                  const note = refused.note(row.original.id, row.index, ci);
                  const flaggedCell = invalid.has(at(row.original.id, cell.column.id));
                  return (
                    <td key={cell.id} data-col={cell.column.id} data-invalid={flaggedCell || note ? "" : undefined}>
                      <table.FlexRender cell={cell} />
                      {note && <RefusedNote id={note} message={refused.why(row.original.id, columns[ci])} />}
                    </td>
                  );
                })}
                <td className="lt-gutter">
                  {!readOnly && <button
                    type="button"
                    className="lt-remove"
                    data-list-remove
                    aria-label={t("ui-list-remove", { item })}
                    title={t("ui-list-remove", { item })}
                    disabled={rows.length <= min}
                    onClick={() => void onChange({ op: "remove", item: row.original.id })}
                  >
                    ×
                  </button>}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {lifted && drag && (
        <div ref={ghost} className="lt-ghost" aria-hidden style={{ top: drag.top, minHeight: drag.height }}>
          <span className="lt-handle" style={{ width: drag.widths[0] }}>⋮⋮</span>
          {columns.map((c, ci) => (
            <span key={c.key} className="lt-ghost-cell" style={{ width: drag.widths[ci + 1] }}>
              {cellText(c, lifted[c.key], lang)}
            </span>
          ))}
        </div>
      )}
      {detail?.column.list && (
        <div className="lt-detail" data-list-detail={sub ?? ""}>
          <ListTable
            label={`${detail.column.label} · ${rowName(detail.row, columns, rows)}`}
            rows={subRows(detail.row, detail.column.key)}
            columns={detail.column.list.columns}
            min={detail.column.list.min}
            max={detail.column.list.max ?? null}
            itemLabel={detail.column.list.item_label ?? null}
            palette={palette}
            markdown={subMarkdown(markdown, detail.row.id, detail.column.key)}
            onChange={(change) => {
              const up = lift(detail.row.id, detail.column.key, change);
              return up ? onChange(up) : Promise.resolve(false);
            }}
          />
        </div>
      )}
      {open && (
        <RichPopover
          key={rich}
          anchor={rich ?? ""}
          container={lt}
          label={open.column.label}
          value={markdownOf(markdown, open.row.id, open.column.key) ?? plainText(open.row[open.column.key])}
          help={refused.has(open.row.id, open.column.key) ? refused.why(open.row.id, open.column) : undefined}
          source={Array.isArray(open.row[open.column.key]) ? (open.row[open.column.key] as Paragraph[]) : []}
          palette={palette}
          onCommit={(paragraphs) => void set(open.row, open.column, paragraphs)}
          onClose={() => setRich(null)}
        />
      )}
      <RefusedMore data={data} />
      {!readOnly && <button
        type="button"
        className="token ghost lt-add"
        data-list-add
        disabled={full}
        aria-label={t("ui-list-add", { item })}
        title={full ? t("ui-list-full", { max: max ?? 0 }) : t("ui-list-add", { item })}
        onClick={add}
      >
        {Icon.addRow}
      </button>}
      {fieldHelp.node}
    </div>
  );
}

/** La valeur d'une cellule pour une saisie ou un collage : un nombre vide efface, un texte riche devient paragraphes. */
function cellValue(c: ListColumn, raw: string, lang: string): { ok: true; value: unknown } | { ok: false } {
  if (c.kind === "number") {
    if (raw.trim() === "") return { ok: true, value: null };
    const n = parseNumber(raw, lang);
    return typeof n === "number" ? { ok: true, value: n } : { ok: false };
  }
  const v = coerce(c.kind, raw, c.options.map((o) => o.id));
  if (v.ok && c.kind === "rich") return { ok: true, value: textToParagraphs(String(v.value)) };
  return v;
}

/** Cellules refusées, signalées `INVALID_MS` ; `flag` en ajoute. */
function useInvalid(): [Set<string>, (cells: string[]) => void] {
  const [invalid, setInvalid] = useState<Set<string>>(() => new Set());
  const timers = useRef(new Set<ReturnType<typeof setTimeout>>());
  useEffect(() => {
    const pending = timers.current;
    return () => pending.forEach(clearTimeout);
  }, []);
  const flag = (cells: string[]) => {
    if (cells.length === 0) return;
    setInvalid((prev) => new Set([...prev, ...cells]));
    const timer = setTimeout(() => {
      timers.current.delete(timer);
      setInvalid((prev) => new Set([...prev].filter((c) => !cells.includes(c))));
    }, INVALID_MS);
    timers.current.add(timer);
  };
  return [invalid, flag];
}

/** La cellule riche ouverte, si sa ligne et sa colonne existent encore. */
function openCell(where: string, rows: ListRow[], columns: readonly ListColumn[]) {
  const cut = where.indexOf("/");
  const row = rows.find((r) => r.id === where.slice(0, cut));
  const column = columns.find((c) => c.key === where.slice(cut + 1));
  return row && column ? { row, column } : null;
}

/** Le nom d'une ligne dans le titre de son détail : sa première cellule texte, sinon son rang. */
function rowName(row: ListRow, columns: readonly ListColumn[], rows: ListRow[]): string {
  const text = columns.find((c) => c.kind === "text" && typeof row[c.key] === "string" && row[c.key] !== "");
  return text ? String(row[text.key]) : String(rows.findIndex((r) => r.id === row.id) + 1);
}

/** Texte brut de paragraphes (repli sans markdown de la session). */
function plainText(v: unknown): string {
  return Array.isArray(v) ? (v as Paragraph[]).map((p) => p.runs.map((r) => r.t).join("")).join("\n") : "";
}

/** Ce qu'une cellule montre, en texte (fantôme d'une ligne tirée). */
function cellText(c: ListColumn, v: unknown, lang: string): string {
  switch (c.kind) {
    case "flag":
      return v === true ? "✓" : "";
    case "select":
      return c.options.find((o) => o.id === v)?.label ?? "";
    case "rich":
      return plainText(v).split("\n")[0];
    case "asset":
      return assetLabel(typeof v === "string" ? v : "");
    case "list":
      return String(Array.isArray(v) ? v.length : 0);
    case "text":
    case "number":
      return display(v, lang);
    default: {
      // Un nouveau type de colonne doit dire ici ce que montre son fantôme.
      const unknown: never = c.kind;
      return String(unknown);
    }
  }
}

/** Id d'un asset raccourci à 16 caractères, comme dans sa cellule. */
function assetLabel(id: string): string {
  return id.length > 16 ? `${id.slice(0, 15)}…` : id;
}

function display(v: unknown, lang: string): string {
  if (v === null || v === undefined) return "";
  if (typeof v === "number") return formatNumber(v, lang);
  return String(v);
}

type CellTextProps = {
  value: unknown;
  column: ListColumn;
  /** Why the field refuses this cell (`why`) and the id of its note; none if it does not. */
  refusal: { note: string; why: string } | undefined;
  /** Enregistre la valeur ; rend `false` si la session l'a refusée. */
  onCommit: (value: unknown) => Promise<boolean>;
  onInvalid: () => void;
  onEnter: () => void;
  onPasteGrid: (grid: string[][]) => void;
};

/**
 * Cellule texte ou nombre : validée à la sortie ou sur Entrée, Échap rétablit. Une saisie
 * refusée (invalide, ou par la session) revient à la valeur des lignes ; Entrée ne
 * passe à la suite (`onEnter`) qu'une fois la saisie enregistrée.
 */
function CellText({ value, column, refusal, onCommit, onInvalid, onEnter, onPasteGrid }: CellTextProps) {
  const lang = useNumberLang();
  const shown = display(value, lang);
  const number = column.kind === "number";
  // Entrée valide elle-même : la sortie qu'elle provoque ne revalide pas.
  const committing = useRef(false);
  const commit = (el: HTMLInputElement): Promise<boolean> => {
    const v = cellValue(column, el.value, lang);
    if (!v.ok) {
      el.value = shown;
      onInvalid();
      return Promise.resolve(false);
    }
    if (display(v.value, lang) === shown) return Promise.resolve(true);
    return onCommit(v.value).then((ok) => {
      // Refusé : les lignes n'ont pas changé, la clé non plus ; le brouillon est effacé ici.
      if (!ok) el.value = shown;
      return ok;
    });
  };
  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    // Les raccourcis de l'app ne doivent pas voir la saisie.
    e.stopPropagation();
    if (e.key === "Enter") {
      const el = e.currentTarget;
      const saved = commit(el);
      committing.current = true;
      el.blur();
      committing.current = false;
      void saved.then((ok) => ok && onEnter());
    } else if (e.key === "Escape") {
      e.currentTarget.value = shown;
      e.currentTarget.blur();
    }
  };
  const onPaste = (e: ClipboardEvent<HTMLInputElement>) => {
    const text = e.clipboardData.getData("text/plain");
    if (!/[\t\n]/.test(text.trim())) return;
    e.preventDefault();
    onPasteGrid(parseTsv(text));
  };
  return (
    <input
      // La clé réinitialise le brouillon quand la valeur change côté Rust.
      key={shown}
      defaultValue={shown}
      aria-label={column.label}
      aria-invalid={refusal ? true : undefined}
      aria-describedby={refusal?.note}
      title={refusal?.why}
      className={number ? "lt-input lt-number" : "lt-input"}
      inputMode={number ? "decimal" : "text"}
      onBlur={(e) => {
        if (!committing.current) void commit(e.currentTarget);
      }}
      onKeyDown={onKeyDown}
      onPaste={onPaste}
    />
  );
}

type RichPopoverProps = {
  /** Adresse de la cellule (`id/colonne`) sous laquelle il se place. */
  anchor: string;
  /** Le tableau, dont il ne déborde pas. */
  container: RefObject<HTMLDivElement | null>;
  label: string;
  /** Why the cell is refused, shown above the editor. */
  help?: string;
  value: string;
  source: Paragraph[];
  palette: string[];
  onCommit: (paragraphs: Paragraph[]) => void;
  onClose: () => void;
};

/**
 * Popover d'une cellule riche, sous sa cellule et dans le tableau ; un clic ailleurs le ferme
 * (le champ valide à sa sortie).
 */
function RichPopover({ anchor, container, label, help, value, source, palette, onCommit, onClose }: RichPopoverProps) {
  const ref = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState<{ left: number; top: number } | null>(null);
  // Placé sous la cellule, borné au tableau ; replacé quand le tableau défile.
  useLayoutEffect(() => {
    const box = container.current;
    const scroller = box?.querySelector(".lt-scroll");
    const update = () => {
      const cell = box?.querySelector(`[data-list-rich="${CSS.escape(anchor)}"]`)?.closest("td");
      if (!box || !cell || !ref.current) return;
      setPlace(popoverPlace(box.getBoundingClientRect(), cell.getBoundingClientRect(), ref.current.offsetWidth));
    };
    update();
    scroller?.addEventListener("scroll", update);
    return () => scroller?.removeEventListener("scroll", update);
  }, [anchor, container]);
  const close = useRef(onClose);
  close.current = onClose;
  useEffect(() => {
    const outside = (e: Event) => {
      const target = e.target as Element | null;
      if (ref.current?.contains(target) || target?.closest?.("[data-list-rich]")) return;
      close.current();
    };
    document.addEventListener("pointerdown", outside);
    return () => document.removeEventListener("pointerdown", outside);
  }, []);
  return (
    <div ref={ref} className="lt-popover" data-anchor={anchor} style={place ?? undefined}>
      <RichTextField label={label} help={help} value={value} source={source} palette={palette}
        onCommit={(_md, paragraphs) => onCommit(paragraphs)} />
    </div>
  );
}
