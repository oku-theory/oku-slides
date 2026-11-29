// Le presse-papiers d'un onglet : copier, couper et coller l'élément sélectionné (partagé par les fenêtres), et la coupe marquée.

import { useCallback, useEffect, useState } from "react";
import { errorText, type Element, type Op, type Paragraph, type SlideView, type Snapshot, type TabApi } from "./api";
import type { AddWidget } from "./packTypes";
import { BASE } from "./builtinKinds";
import { copyAfterRefusedMove, findElement, literalToParagraphs, moveOps, pasteOps } from "./deck";
import { t, tPlain } from "./i18n";
import { canAdd } from "./slideTools";
import type { FieldKey } from "./stageFields";
import { clipboardFiles } from "./agent/attachments";
import type { PlaceImages } from "./useImageDrops";
import { primaryFieldOf } from "./stageFields";

/** L'élément copié, son texte au presse-papiers, son onglet, et sa slide s'il est coupé. */
export type Clip = { element: Element; text: string; tab: string; cut?: { slide: string } };

/** L'élément copié, partagé par les fenêtres (`useSharedClip`) : il survit au changement d'onglet. */
export type ClipRef = { current: Clip | null };

/** Coller dans `tab` déplace l'élément s'il y a été coupé ; ailleurs, c'est une copie. */
export function movesHere(clip: Clip, tab: string): boolean {
  return clip.cut !== undefined && clip.tab === tab;
}

/** Sends `paste_element`: true if the host applied the ops. */
export type PasteElement = (from: string, to: string, label: string, ops: Op[]) => Promise<boolean>;

/**
 * Pastes a copy of `clip` on the slide of `view` in `tab`; the copy's id once applied.
 *
 * The host brings the assets and data its views name from the copy's tab, even this one
 * (t-1178, t-1690).
 */
export async function pasteCopy(clip: Clip, tab: string, view: SlideView, send: PasteElement): Promise<string | null> {
  const { id, ops } = pasteOps(view, clip.element);
  return (await send(clip.tab, tab, tPlain("ui-undo-paste"), ops)) ? id : null;
}

/** La coupe en cours, et de quoi l'abandonner. */
export interface Clipboard {
  clip: ClipRef;
  cutMark: { slide: string; element: string } | null;
  setCutMark: (mark: { slide: string; element: string } | null) => void;
  dropCut: () => void;
}

/**
 * L'élément copié (partagé par les fenêtres) et la coupe marquée de l'onglet.
 *
 * La coupe tombe quand son élément disparaît, quand l'onglet est quitté, ou quand une
 * copie arrive d'une autre fenêtre (`gen` croît alors).
 */
export function useClipboard(clip: ClipRef, gen: number, snap: Snapshot | null, view: SlideView | null): Clipboard {
  // Presse-papiers : ⌘C, ⌘X et ⌘V passent par les événements du navigateur.
  // L'élément copié reste ici ; le presse-papiers du système reçoit son texte,
  // qui dit au collage si l'élément est toujours la dernière chose copiée.
  // Couper, comme dans un tableur, ne retire rien : l'élément est marqué, et
  // le collage le déplace (`move_element`), ids et éditions des pairs gardés.
  // L'élément copié est partagé par les fenêtres ; la coupe, à l'onglet : le quitter en fait une copie,
  // sans quoi un retour dans l'onglet déplacerait l'élément sans coupe marquée. Au montage aucune
  // coupe n'est à cet onglet : le démontage du StrictMode ne retire rien qui compte.
  useEffect(() => () => {
    if (clip.current) clip.current.cut = undefined;
  }, [clip]);
  const [cutMark, setCutMark] = useState<{ slide: string; element: string } | null>(null);
  /** Abandonne la coupe : le presse-papiers redevient une simple copie. */
  const dropCut = useCallback(() => {
    if (clip.current) clip.current.cut = undefined;
    setCutMark(null);
  }, [clip]);
  // Copié dans une autre fenêtre (`gen`) : l'élément est remplacé, la coupe marquée tombe. Seulement
  // si l'élément n'a plus de coupe : une coupe faite ici depuis, avant ce rendu, reste. Au montage,
  // la marque est déjà nulle.
  useEffect(() => {
    if (!clip.current?.cut) setCutMark(null);
  }, [clip, gen]);
  // L'élément coupé (ou sa slide) a disparu : plus rien à déplacer.
  useEffect(() => {
    if (!cutMark) return;
    const gone = (snap && !snap.slides.some((s) => s.id === cutMark.slide))
      || (view?.slide.id === cutMark.slide && !findElement(view.slide, cutMark.element));
    if (gone) dropCut();
  }, [snap, view, cutMark, dropCut]);
  return { clip, cutMark, setCutMark, dropCut };
}

/** Ce dont les événements du presse-papiers ont besoin de l'onglet. */
interface ClipboardEventsContext extends Omit<Clipboard, "cutMark"> {
  tab: string;
  api: TabApi;
  snap: Snapshot | null;
  snapRef: { current: Snapshot | null };
  view: SlideView | null;
  selected: string | null;
  editing: FieldKey | null;
  dialogOpen: boolean;
  /** A pack tab: no stage, no element to copy or paste. */
  packTab: boolean;
  /** A theme tab: its specimens take no element, copied or pasted. */
  themeTab: boolean;
  apply: (label: string, ops: Op[]) => Promise<boolean>;
  /** Pastes a copied element through the workspace (`paste_element`). */
  pasteElement: PasteElement;
  addElement: (widget: AddWidget, override?: { text: Paragraph[]; label: string }) => void;
  /** Places pasted image files on the shown slide (`useImageDrops`). */
  placeImages: PlaceImages;
  setSelected: (id: string | null) => void;
  say: (text: string, error?: boolean) => void;
  /** Envoie l'élément copié aux autres fenêtres. */
  share: (clip: Clip) => void;
}

/** ⌘C, ⌘X et ⌘V, écoutés sur la fenêtre et réabonnés à chaque rendu. */
export function useClipboardEvents({
  tab, api, snap, snapRef, view, selected, editing, dialogOpen, packTab, themeTab, apply, pasteElement,
  addElement, placeImages, setSelected, say, share, clip, setCutMark, dropCut,
}: ClipboardEventsContext) {
  useEffect(() => {
    const skip = (e: ClipboardEvent) =>
      editing || dialogOpen || packTab || themeTab || !view || snap?.history || snap?.read_only
      || (e.target as HTMLElement).closest?.('input, textarea, select, [contenteditable="true"]');
    const copy = (e: ClipboardEvent) => {
      if (skip(e) || !view || !selected) return false;
      const element = findElement(view.slide, selected);
      if (!element) return false;
      const text = primaryFieldOf(view, selected)?.text || element.kind;
      e.preventDefault();
      e.clipboardData?.setData("text/plain", text);
      clip.current = { element, text, tab };
      share(clip.current);
      setCutMark(null);
      return true;
    };
    const cut = (e: ClipboardEvent) => {
      if (!view || !selected || !copy(e) || !clip.current) return;
      clip.current.cut = { slide: view.slide.id };
      setCutMark({ slide: view.slide.id, element: selected });
    };
    const paste = (e: ClipboardEvent) => {
      if (skip(e) || !view) return;
      // Images copied from elsewhere (a screenshot, a Finder copy) become image elements.
      if (placeImages(clipboardFiles(e.clipboardData), { paste: true })) {
        e.preventDefault();
        return;
      }
      const text = e.clipboardData?.getData("text/plain") ?? "";
      if (clip.current && text === clip.current.text) {
        e.preventDefault();
        const copied = clip.current;
        const { element, cut: from } = copied;
        // Le slot libre de la slide (canAdd le demande) doit accepter le kind de l'élément copié.
        if (!canAdd(view.slide.kind, element.kind, snap?.free_slots ?? {})) return;
        const here = view;
        // `pasteElement` says its own refusals.
        const copyHere = () => pasteCopy(copied, tab, here, pasteElement).then((id) => {
          if (id) setSelected(id);
        });
        // `!from` pour le typage : `movesHere` le vérifie aussi.
        if (!from || !movesHere(copied, tab)) {
          copyHere();
          return;
        }
        // Déplacer, une seule fois : ensuite, le presse-papiers colle des copies.
        dropCut();
        const { id, ops } = moveOps(here, element, from.slide);
        // Refusé : une copie seulement si l'élément n'est plus sur sa slide
        // (retiré entre-temps). Sinon l'erreur de l'hôte, déjà affichée, suffit.
        apply(t("ui-undo-move"), ops).then(async (ok) => {
          if (ok) setSelected(id);
          else if (
            await copyAfterRefusedMove(snapRef.current?.slides ?? [], from.slide, element.id, (s) => api.slide(s))
          ) copyHere();
        }).catch((err) => say(errorText(err), true));
      } else if (text.trim()) {
        // Du texte venu d'ailleurs devient un texte de base, parti de son départ dans la grille ;
        // son markdown reste littéral. Sans texte de base dans la grille, rien n'est collé.
        const widget = textWidget(snap);
        if (!widget || !canAdd(view.slide.kind, BASE.text, snap?.free_slots ?? {})) return;
        e.preventDefault();
        dropCut();
        addElement(widget, { text: literalToParagraphs(text), label: tPlain("ui-undo-paste") });
      }
    };
    window.addEventListener("copy", copy);
    window.addEventListener("cut", cut);
    window.addEventListener("paste", paste);
    return () => {
      window.removeEventListener("copy", copy);
      window.removeEventListener("cut", cut);
      window.removeEventListener("paste", paste);
    };
  });
}

/** Le texte de base de la grille d'ajout, ou `undefined` s'il n'y est pas. */
function textWidget(snap: Snapshot | null): AddWidget | undefined {
  return snap?.add_packs.flatMap((p) => p.widgets).find((w) => w.name === BASE.text);
}
