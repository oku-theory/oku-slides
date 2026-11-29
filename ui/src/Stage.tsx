// The stage: the SVG Typst rendered, under the elements layer (selection, drag) and the
// fields layer (in-place editing).
// As a preview (a pack tab's selected widget item): the widget's image at its example values,
// its fields and lists, with no elements, drag or grid; a field bound to the deck stays read-only.

import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState } from "react";
import type { ReactNode } from "react";
import type { FieldView, Frame, ObjectTarget, Op, SlideView } from "./api";
import { editorBackground } from "./color";
import type { GridPlacement } from "./deck";
import { fieldChanged, fieldDraft, fieldOps, findElement, gridPlacement, isBlock, placeOnGridOps } from "./deck";
import { editorGeometry, placeholderStyle } from "./editorGeometry";
import type { Cell } from "./grid";
import { cellRect, moveCell, resizeCell, sameCell } from "./grid";
import GridLayer from "./GridLayer";
import { t } from "./i18n";
import type { PxZone } from "./agent/quick";
import { sheetPlacement } from "./agent/quick";
import type { TextEditorHandle } from "./TextEditor";
import TextEditor from "./TextEditor";
import type { FieldKey } from "./stageFields";
import { anchorBox, elementTag, fieldHitBox, fieldKey, fieldLabel, findField, kindLabel, nextField, primaryFieldOf } from "./stageFields";
import type { StagePreviewStore } from "./a2ui/stagePreview";
import { useStagePreview } from "./a2ui/stagePreview";
import { DragGhost, DragOrigin } from "./DragGhost";
import GhostLayer from "./GhostLayer";
import { randomId } from "./randomId";
import type { OnListOp } from "./stageItems";
import { findItem, groupAxis, moveItemTo, stageListOp } from "./stageItems";
import type { PlaceImages } from "./useImageDrops";
import { dropPoint } from "./useImageDrops";

type Mode = "move" | "nw" | "ne" | "sw" | "se";

interface Drag {
  id: string;
  mode: Mode;
  startX: number;
  startY: number;
  frame: Frame;
  dx: number;
  dy: number;
  /** Sur la grille : la place au départ ; l'élément saute de case en case. */
  place?: GridPlacement;
}

/** Cellule visée par un glisser sur la grille. */
function draggedCell(d: Drag): Cell | null {
  if (!d.place) return null;
  const { zone, grid, cell } = d.place;
  return d.mode === "move" ? moveCell(zone, grid, cell, d.dx, d.dy) : resizeCell(zone, grid, cell, d.mode, d.dx, d.dy);
}

/** Le pointeur a bougé au-delà d'un clic (en pt) : le glisser a vraiment commencé. */
function hasMoved(d: Drag): boolean {
  return Math.abs(d.dx) > 2 || Math.abs(d.dy) > 2;
}

/** Ce que l'application peut demander à la scène. */
export interface StageHandle {
  /** Enregistre la saisie ouverte (dans sa session) et ferme l'éditeur ; avant de quitter la slide. */
  commitEditing(): void;
}

/** Ce que partagent la scène du deck et celle d'un aperçu de widget. */
interface CommonProps {
  /** Poignée de l'application : valider la saisie avant de changer de slide. */
  ref?: React.Ref<StageHandle>;
  view: SlideView;
  svgUrl: string | null;
  /** Champ en édition. */
  editing: FieldKey | null;
  onEdit: (key: FieldKey | null) => void;
  /** Texte dicté à insérer au curseur de l'éditeur ouvert. */
  dictated?: { seq: number; text: string } | null;
  /** Couleurs des pastilles dans l'éditeur (palette des graphiques du thème). */
  palette: string[];
  /** Message pour l'utilisateur (le champ en édition a disparu). */
  onNotice?: (msg: string) => void;
}

/** La scène du deck : objets, sélection, glisser, grille. */
interface DeckProps extends CommonProps {
  mode?: "deck";
  selected: string | null;
  /** Élément coupé (⌘X), à déplacer au prochain collage : il reste visible, marqué. */
  cut?: string | null;
  onSelect: (id: string | null) => void;
  /**
   * `merge` : clé de la session de saisie ; ses applications font une seule étape d'annulation.
   * Rend éventuellement une promesse : `false` si l'hôte a refusé les ops.
   */
  onApply: (label: string, ops: Op[], merge?: string) => void | Promise<boolean>;
  /** Posé sous l'ancre (fiche d'une question de l'agent) : l'élément `owner` ou son champ `field`, s'il est sur la slide. */
  overlay?: { anchor: { owner: string; field?: string }; node: ReactNode };
  /** Lecture seule (historique) : pas de couche des champs. */
  readOnly?: boolean;
  /** Fantômes : zone, objets et champs annotés ; placeholders de tous les champs vides. */
  showGhosts?: boolean;
  /** Widgets du pack, en genres qualifiés : leur étiquette ouvre le widget. */
  packWidgets?: ReadonlySet<string>;
  /** Reçoit le genre qualifié (`espace/nom`) du widget à ouvrir. */
  onOpenWidget?: (kind: string) => void;
  /** Miniature survolée (variante, thème), montrée selon `PreviewLayer` ; absent : aucun aperçu. */
  hoverPreview?: StagePreviewStore;
  /** Places image files dropped on the slide; absent: the stage takes no file drop. */
  onDropImages?: PlaceImages;
}

/**
 * L'aperçu d'un widget : `view` dans le repère de l'image (recadrée), ses
 * champs seulement. Jamais plus grande que l'image elle-même (1 pt = 4/3 px).
 */
interface PreviewProps extends CommonProps {
  mode: "preview";
  /** Écrit le brouillon d'un champ modifié (valeur d'exemple du widget). */
  onField: (f: FieldView, text: string) => void;
  /** Change une liste des valeurs d'exemple du widget (Cmd/Ctrl+Alt+flèche sur un item) ; sans elle, rien. */
  onListOp?: OnListOp;
}

type Props = DeckProps | PreviewProps;

/** Échelle d'une image SVG à sa taille naturelle : 1 pt = 4/3 px CSS. */
const NATURAL_SCALE = 4 / 3;
/** Ne fait rien : la scène en aperçu n'a ni sélection ni ops. */
const ignore = () => {};

/** Cadre de l'élément après un glisser (en pt). Sur la grille, il saute de nœud en nœud. */
function dragged(d: Drag): Frame {
  const cell = draggedCell(d);
  if (cell && d.place) return cellRect(d.place.zone, d.place.grid, cell);
  const f = { ...d.frame };
  const min = 20;
  switch (d.mode) {
    case "move":
      f.x += d.dx;
      f.y += d.dy;
      break;
    case "se":
      f.w = Math.max(min, f.w + d.dx);
      f.h = Math.max(min, f.h + d.dy);
      break;
    case "sw":
      f.x += Math.min(d.dx, f.w - min);
      f.w = Math.max(min, f.w - d.dx);
      f.h = Math.max(min, f.h + d.dy);
      break;
    case "ne":
      f.y += Math.min(d.dy, f.h - min);
      f.w = Math.max(min, f.w + d.dx);
      f.h = Math.max(min, f.h - d.dy);
      break;
    case "nw":
      f.x += Math.min(d.dx, f.w - min);
      f.y += Math.min(d.dy, f.h - min);
      f.w = Math.max(min, f.w - d.dx);
      f.h = Math.max(min, f.h - d.dy);
      break;
  }
  return { x: Math.round(f.x), y: Math.round(f.y), w: Math.round(f.w), h: Math.round(f.h) };
}

/**
 * A drag carries a file that may be an image: its type says so, or it has none yet (some
 * browsers type a file only on drop). The drop itself keeps the images only.
 */
function draggingImage(dt: DataTransfer): boolean {
  return [...dt.items].some((i) => i.kind === "file" && (i.type === "" || i.type.startsWith("image/")));
}

export default function Stage(props: Props) {
  const { ref, view, svgUrl, editing, onEdit, dictated, palette, onNotice } = props;
  const deck = props.mode === "preview" ? null : props;
  const preview = deck === null;
  const {
    selected = null, cut = null, onSelect = ignore, onApply = ignore, overlay, readOnly = false,
    showGhosts = false, packWidgets, onOpenWidget, hoverPreview, onDropImages,
  } = deck ?? ({} as Partial<DeckProps>);
  // En aperçu, un champ lié au deck se montre mais ne s'édite pas : ni Tab ni double-clic n'y mènent.
  const editable = preview ? { ...view, fields: view.fields.filter((f) => !f.bound) } : view;
  const wrap = useRef<HTMLDivElement>(null);
  const editor = useRef<TextEditorHandle>(null);
  const [scale, setScale] = useState(0.5);
  const [drag, setDrag] = useState<Drag | null>(null);
  const [draft, setDraft] = useState("");
  // Une police qui finit de charger change les métriques de l'éditeur (mesurées
  // jusque-là sur la police de repli) : la scène se redessine.
  const [, setFontsLoaded] = useState(0);
  useEffect(() => {
    const fonts = typeof document === "undefined" ? undefined : document.fonts;
    if (!fonts?.addEventListener) return;
    const relayout = () => setFontsLoaded((n) => n + 1);
    fonts.addEventListener("loadingdone", relayout);
    return () => fonts.removeEventListener("loadingdone", relayout);
  }, []);
  // Clé de la session de saisie : de l'entrée en édition à la sortie, d'un champ à l'autre.
  const session = useRef<string | null>(null);
  // Valeur du champ dont part le texte de l'éditeur ; `null` : inconnue (après un
  // enregistrement en gardant l'éditeur ouvert, l'écho de l'hôte la redonne).
  const opened = useRef<string | null>(null);

  useLayoutEffect(() => {
    const el = wrap.current;
    if (!el) return;
    const fit = () => {
      const s = Math.min(el.clientWidth / view.width, el.clientHeight / view.height, preview ? NATURAL_SCALE : Infinity);
      setScale(Math.max(0.1, s));
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    return () => ro.disconnect();
  }, [view.width, view.height, preview]);

  // Relu à chaque vue : quand le rendu arrive, l'éditeur se recale sur le champ.
  const editField = readOnly ? null : findField(editable, editing);
  // Brouillon à l'ouverture, avant l'affichage : il ne sert qu'à la largeur d'un champ.
  // Il suit ensuite CodeMirror, source de vérité (une écriture adoptée y passe aussi).
  useLayoutEffect(() => {
    setDraft(editField?.text ?? "");
    opened.current = editField?.text ?? null;
    if (editing === null) session.current = null;
    else session.current ??= randomId("edit");
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [editing]);

  // Avant de quitter la slide (focus de l'agent, vignette…), l'éditeur valide
  // sa saisie : sinon la nouvelle vue n'a plus le champ, et la saisie se perd.
  useImperativeHandle(ref, () => ({ commitEditing: () => editor.current?.commit() }), []);

  // Le champ en édition n'est plus dans la vue de la même slide (objet ou
  // paramètre supprimé) : la saisie ne peut plus s'écrire nulle part.
  const gone = editing !== null && editField === null && !readOnly;
  useEffect(() => {
    if (!gone) return;
    onNotice?.(t("ui-toast-field-gone"));
    onEdit(null);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [gone]);

  // Le champ ouvert change sous l'éditeur (l'agent l'écrit) : sans saisie locale,
  // l'éditeur montre la nouvelle valeur ; sinon la saisie reste, et sa validation
  // remplacera l'autre écriture en le disant (voir `save`).
  const fieldText = editField?.text;
  useEffect(() => {
    const ed = editor.current;
    if (!editField || fieldText === undefined || fieldText === opened.current || !ed) return;
    const base = opened.current;
    const shown = ed.text();
    if (base !== null && !fieldChanged({ kind: editField.kind, text: base }, shown)) {
      ed.replace(fieldDraft(editField));
      opened.current = fieldText;
    } else if (base === null || !fieldChanged(editField, shown)) {
      opened.current = fieldText;
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps -- seule la valeur du champ compte
  }, [fieldText]);

  // La dictée s'insère au curseur de l'éditeur ouvert.
  useEffect(() => {
    if (dictated) editor.current?.insertAtCursor(dictated.text);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dictated?.seq]);

  const startDrag = (e: React.PointerEvent, t: ObjectTarget, mode: Mode) => {
    e.stopPropagation();
    onSelect(t.id);
    if (editing) return;
    // Sur une slide à grille, un bloc (depuis sa place à l'écran) ou un
    // élément libre se déplace de case en case : l'accrochage est automatique.
    const place = gridPlacement(view, t.id);
    const frame = place?.frame ?? (t.free ? findElement(view.slide, t.id)?.frame : undefined);
    if (!frame) return;
    (e.target as Element).setPointerCapture(e.pointerId);
    setDrag({ id: t.id, mode, startX: e.clientX, startY: e.clientY, frame, dx: 0, dy: 0, place: place ?? undefined });
  };

  const moveDrag = (e: React.PointerEvent) => {
    if (!drag) return;
    setDrag({ ...drag, dx: (e.clientX - drag.startX) / scale, dy: (e.clientY - drag.startY) / scale });
  };

  const endDrag = () => {
    if (!drag) return;
    const cell = draggedCell(drag);
    const place = drag.place;
    if (cell && place) {
      setDrag(null);
      // Un élément qui n'est pas encore sur une case s'y accroche dès qu'il bouge.
      if (!sameCell(cell, place.cell) || (hasMoved(drag) && !place.onCell)) {
        const label = t(place.block
          ? drag.mode === "move" ? "ui-undo-place-on-grid" : "ui-undo-resize-on-grid"
          : drag.mode === "move" ? "ui-undo-move-on-grid" : "ui-undo-change-anchor");
        onApply(label, placeOnGridOps(view, drag.id, cell));
      }
      return;
    }
    const f = dragged(drag);
    const o = drag.frame;
    setDrag(null);
    if (f.x !== o.x || f.y !== o.y || f.w !== o.w || f.h !== o.h) {
      const label = t(drag.mode === "move" ? "ui-undo-move" : "ui-undo-resize");
      onApply(label, [{ op: "set_frame", slide: view.slide.id, element: drag.id, frame: f }]);
    }
  };

  /** Écrit le brouillon d'un champ s'il a changé, dans la session de saisie. */
  const save = (f: FieldView, text: string) => {
    if (!fieldChanged(f, text)) return;
    // Le champ a changé pendant la saisie : elle remplace l'autre écriture, dans une
    // étape d'annulation à part qui la rétablit seule ; l'utilisateur le sait.
    if (opened.current !== null && f.text !== opened.current) {
      session.current = randomId("edit");
      onNotice?.(t("ui-toast-edit-replaced"));
    }
    if (deck) onApply(t("ui-undo-edit-slide"), fieldOps(view, f, text), session.current ?? undefined);
    else if (props.mode === "preview") props.onField(f, text);
  };
  const commit = (text: string) => {
    if (editField) save(editField, text);
    onEdit(null);
  };
  /** Passe au champ `f` ; la sélection suit s'il est d'un autre élément. */
  const editNext = (f: FieldView | null) => {
    if (deck && f?.owner_kind === "element" && f.owner !== selected) onSelect(f.owner);
    onEdit(f ? fieldKey(f) : null);
  };
  const next = (text: string, dir: 1 | -1) => {
    if (!editField || editing === null) return onEdit(null);
    save(editField, text);
    editNext(nextField(editable, editing, dir));
  };
  /** En édition, un clic sur un autre champ valide le courant et y passe. */
  const switchTo = (f: FieldView) => {
    const text = editor.current?.text();
    if (editField && text !== undefined) save(editField, text);
    editNext(f);
  };

  // Changements de liste : en ops sur la scène du deck ; en aperçu, dans les valeurs d'exemple du widget.
  const listOp = stageListOp(view, props.mode === "preview"
    ? { mode: "preview", onListOp: props.onListOp }
    : { mode: "deck", readOnly, onApply });

  // Champ d'un item de liste : Cmd/Ctrl+Alt+flèche le long de la liste déplace l'item (même chemin que le ⋮⋮ du tableau), éditeur ouvert.
  const editItem = listOp && editField?.list && editField.item ? findItem(view, editField.owner, editField.list, editField.item) : null;
  const moveItem = (text: string, dir: 1 | -1) => {
    if (!editField || !editItem || !listOp) return;
    save(editField, text);
    opened.current = null;
    const { it } = editItem;
    moveItemTo(listOp, it, Math.max(0, Math.min(it.len - 1, it.index + dir)));
  };

  const box = (t: ObjectTarget) => {
    let { x, y, w, h } = t;
    if (drag && drag.id === t.id) {
      const f = dragged(drag);
      x += f.x - drag.frame.x;
      y += f.y - drag.frame.y;
      w += f.w - drag.frame.w;
      h += f.h - drag.frame.h;
    }
    return { left: x * scale, top: y * scale, width: Math.max(w * scale, 8), height: Math.max(h * scale, 8) };
  };

  // The grid shows only once a drag on it moved, to see where the element lands (t-1283).
  const zone = view.zone;
  const grid = zone?.grid ?? null;
  const liveCell = drag ? draggedCell(drag) : null;
  const tagFor = (t: ObjectTarget) => {
    const cell = drag?.id === t.id && liveCell ? liveCell : findElement(view.slide, t.id)?.cell;
    return elementTag(t.kind, grid ? cell : null);
  };

  const size = { width: Math.floor(view.width * scale), height: Math.floor(view.height * scale) };
  // Un déplacement emporte le contenu rendu de l'élément ; un redimensionnement ou un clic, rien.
  const carried = drag?.mode === "move" && hasMoved(drag) && svgUrl ? view.targets.find((x) => x.id === drag.id) : undefined;
  return (
    // La slide garde ses coordonnées de gauche à droite, même dans une interface en arabe.
    <div className={`stage-wrap${preview ? " stage-preview" : ""}`} dir="ltr" ref={wrap} onPointerDown={() => editing || onSelect(null)}>
      {/* Cadre de la scène : même origine que la slide, sans rogner (la fiche de l'agent déborde). */}
      <div className="stage-frame" style={size}>
        <div
          className="stage"
          style={size}
          onPointerMove={moveDrag}
          onPointerUp={endDrag}
          onPointerCancel={() => setDrag(null)}
          onDragOver={(e) => {
            if (!onDropImages || !draggingImage(e.dataTransfer)) return;
            e.preventDefault();
            e.dataTransfer.dropEffect = "copy";
          }}
          onDrop={(e) => {
            if (!onDropImages) return;
            const r = e.currentTarget.getBoundingClientRect();
            const at = dropPoint({ x: e.clientX, y: e.clientY }, r, scale, zone ?? null);
            if (onDropImages([...e.dataTransfer.files], { at })) e.preventDefault();
          }}
        >
          {svgUrl && <img src={svgUrl} alt={preview ? t("ui-widgets-preview") : t("ui-slide-alt", { n: view.page })} draggable={false} />}
          {liveCell && drag && hasMoved(drag) && zone && grid && <GridLayer zone={zone} grid={grid} scale={scale} target={liveCell} />}
          {showGhosts && <GhostLayer view={view} scale={scale} hidden={drag?.id ?? null} />}
          {deck && <div className="overlay" role="group" aria-label={t("ui-stage-elements")}>
            {carried && <DragOrigin target={carried} scale={scale} />}
            {view.targets.map((tg) => {
              const sel = tg.id === selected;
              const label = kindLabel(tg.kind);
              const movable = tg.free || (!!grid && isBlock(view, tg.id));
              return (
                <div
                  key={tg.id}
                  className={`target${movable ? " free" : ""}${sel ? " selected" : ""}${tg.id === cut ? " cut" : ""}${editField?.owner === tg.id ? " editing" : ""}${tg === carried ? " dragging" : ""}`}
                  style={box(tg)}
                  aria-label={label}
                  aria-selected={sel}
                  onPointerDown={(e) => startDrag(e, tg, "move")}
                  onDoubleClick={() => {
                    const f = primaryFieldOf(view, tg.id);
                    if (f) onEdit(fieldKey(f));
                  }}
                >
                  {tg === carried && svgUrl && <DragGhost svgUrl={svgUrl} target={tg} scale={scale} size={size} />}
                  {sel && !editing && (packWidgets?.has(tg.kind) && onOpenWidget ? (
                    <button
                      className="tag tag-open"
                      aria-label={t("ui-widgets-open", { name: label })}
                      title={t("ui-widgets-open", { name: label })}
                      onPointerDown={(e) => e.stopPropagation()}
                      onDoubleClick={(e) => e.stopPropagation()}
                      // Entrée / Espace ouvrent le widget (clic du bouton) : jamais l'édition du champ par la fenêtre.
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ") e.stopPropagation();
                      }}
                      onClick={() => onOpenWidget(tg.kind)}
                    >
                      {tagFor(tg)}
                    </button>
                  ) : (
                    <span className="tag">{tagFor(tg)}</span>
                  ))}
                  {sel && movable && !editing &&
                    (["nw", "ne", "sw", "se"] as Mode[]).map((m) => (
                      <span key={m} className={`handle ${m}`} onPointerDown={(e) => startDrag(e, tg, m)} />
                    ))}
                </div>
              );
            })}
          </div>}
          {!readOnly && (
            <div className="fields" role="group" aria-label={t("ui-stage-fields")}>
              {view.fields.map((f) => {
                const key = fieldKey(f);
                const bound = preview && f.bound;
                // Writable fields: the selected or edited element's; all of them with ghosts or in a
                // preview (except a field bound to the deck).
                const hot = !bound && (preview || showGhosts || f.owner === selected || editField?.owner === f.owner);
                const ghost = f.empty && key !== editing && hot;
                return (
                  <div
                    key={key}
                    className={`field${f.empty ? " empty" : ""}${hot ? " hot" : ""}${bound ? " bound" : ""}`}
                    style={fieldHitBox(f, scale, view.fields)}
                    aria-label={fieldLabel(f)}
                    title={bound ? t("ui-widgets-field-bound") : undefined}
                    onPointerDown={(e) => {
                      if (editing) {
                        e.stopPropagation();
                        if (key !== editing && !bound) switchTo(f);
                        return;
                      }
                      // Hors édition, un clic sélectionne l'objet (un champ de slide : rien).
                      const owner = f.owner_kind === "element" ? view.targets.find((x) => x.id === f.owner) : undefined;
                      if (deck && owner) startDrag(e, owner, "move");
                    }}
                    // En édition, le clic ne prend pas le focus : l'éditeur qui s'ouvre le garde.
                    onMouseDown={(e) => editing && e.preventDefault()}
                    onDoubleClick={() => bound || onEdit(key)}
                  >
                    {/* Un champ vide qui garde un texte (surtitre sans titre) le montre grisé. */}
                    {ghost && <span className="field-placeholder" style={placeholderStyle(f, scale)}>{f.text || fieldLabel(f)}</span>}
                  </div>
                );
              })}
            </div>
          )}
          {editField && (() => {
            const hit = fieldHitBox(editField, scale, view.fields);
            return (
              <>
                {/* Cache le texte rendu dessous : seul le brouillon se voit. */}
                <span
                  className="editor-mask"
                  style={{ left: hit.left - 2, top: hit.top - 2, width: hit.width + 4, height: hit.height + 4, background: editorBackground(editField.style?.fill ?? null, editField.style?.bg ?? null) }}
                />
                <TextEditor
                  key={fieldKey(editField)}
                  ref={editor}
                  initial={editField.text}
                  plain={editField.kind === "plain"}
                  palette={palette}
                  label={t("ui-stage-edit-text")}
                  style={editorGeometry(editField, draft, scale, view.fields)}
                  onChange={setDraft}
                  onCommit={commit}
                  onNext={next}
                  onCancel={() => onEdit(null)}
                  moveAxis={editItem && editItem.it.len > 1 ? groupAxis(view, editItem.group) : undefined}
                  onMove={moveItem}
                />
                <span className="editor-hint">
                  {t(editField.kind === "plain" ? "ui-stage-hint-plain" : "ui-stage-hint-rich")}
                </span>
              </>
            );
          })()}
          {hoverPreview && (
            <PreviewLayer store={hoverPreview} slide={view.slide.id} hold={editing !== null || readOnly} />
          )}
        </div>
        {overlay && <SheetOverlay view={view} scale={scale} overlay={overlay} />}
      </div>
    </div>
  );
}

/**
 * L'aperçu posé sur la scène ; seul ce composant suit le survol. Celui d'une slide (thème) ne
 * se montre que sur elle et pas pendant `hold` (édition, lecture seule, mode pack).
 */
function PreviewLayer({ store, slide, hold }: { store: StagePreviewStore; slide: string; hold: boolean }) {
  const preview = useStagePreview(store);
  if (!preview || (preview.slide !== undefined && (preview.slide !== slide || hold))) return null;
  // Décorative : la miniature survolée ou au focus porte déjà le nom.
  return <img className="stage-hover-preview" src={preview.url} alt="" draggable={false} />;
}

type SheetMeasure = { sheet: { width: number; height: number }; zone: PxZone };

/**
 * La fiche de l'agent, posée sous son élément, au-dessus quand la place manque en dessous,
 * recadrée dans la zone de la feuille ; rien si l'élément n'est pas sur la slide.
 * Mesurée après mise en page (avant affichage), puis suivie par un seul observateur : la fiche
 * (son contenu change), la zone et le cadre de la scène (une autre échelle le déplace dans la zone).
 */
function SheetOverlay({ view, scale, overlay }: { view: SlideView; scale: number; overlay: NonNullable<DeckProps["overlay"]> }) {
  const ref = useRef<HTMLDivElement>(null);
  const [measure, setMeasure] = useState<SheetMeasure | null>(null);
  const anchor = anchorBox(view, overlay.anchor);
  // La fiche n'est montée qu'avec son élément : l'observateur naît et meurt avec elle.
  const shown = anchor !== null;
  useLayoutEffect(() => {
    const el = ref.current;
    const frame = el?.parentElement;
    const area = el?.closest(".stage-wrap");
    if (!el || !frame || !area) return;
    const update = () => {
      const f = frame.getBoundingClientRect();
      const a = area.getBoundingClientRect();
      const s = el.getBoundingClientRect();
      // Zone en coordonnées du cadre de la scène, où la fiche est posée.
      const next: SheetMeasure = {
        sheet: { width: s.width, height: s.height },
        zone: { left: a.left - f.left, top: a.top - f.top, right: a.right - f.left, bottom: a.bottom - f.top },
      };
      setMeasure((m) => (m && JSON.stringify(m) === JSON.stringify(next) ? m : next));
    };
    update();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(update);
    ro.observe(el);
    ro.observe(frame);
    ro.observe(area);
    return () => ro.disconnect();
  }, [shown]);
  if (!anchor) return null;
  // L'interface peut être en arabe même si la slide reste de gauche à droite.
  const rtl = document.documentElement.dir === "rtl";
  const box = { left: anchor.x * scale, top: anchor.y * scale, width: anchor.w * scale, height: anchor.h * scale };
  const pos = sheetPlacement(box, measure?.sheet ?? null, measure?.zone ?? null, rtl);
  return (
    <div
      ref={ref}
      className={`agent-sheet${rtl ? " rtl" : ""}${pos.above ? " above" : ""}`}
      dir={rtl ? "rtl" : "ltr"}
      // Avant la première mesure, la fiche n'est pas montrée : sa place n'est pas encore connue.
      style={{ left: pos.left, top: pos.top, visibility: measure ? undefined : "hidden" }}
    >
      {overlay.node}
    </div>
  );
}
