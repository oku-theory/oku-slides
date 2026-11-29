// Images dropped on the stage or pasted: each becomes an image element of the shown slide, its
// bytes sent along (`add_images`), in one undo step (t-1861).

import { useCallback, useEffect, useRef } from "react";
import { errorText, type Op, type SlideView, type Snapshot, type TabApi } from "./api";
import { assetId, isImageFile, limitMegabytes, sizeRefusal, toBase64 } from "./agent/attachments";
import { BASE } from "./builtinKinds";
import { newElementOps, newId, slot } from "./deck";
import { t, tPlain } from "./i18n";
import { newElement } from "./newElement";
import { canAdd } from "./slideTools";

/** A drop point on the slide, relative to its zone (pt). */
interface DropPoint {
  x: number;
  y: number;
}

/** Places image files on the shown slide; false when it leaves them (no file, a pasted text, …). */
export type PlaceImages = (files: File[], how: { at?: DropPoint; paste?: boolean }) => boolean;

/** The point of a drop at `client` (px) on a stage drawn at `rect` and `scale`, in zone pt. */
export function dropPoint(
  client: { x: number; y: number },
  rect: { left: number; top: number },
  scale: number,
  zone: { x: number; y: number } | null,
): DropPoint {
  return {
    x: (client.x - rect.left) / scale - (zone?.x ?? 0),
    y: (client.y - rect.top) / scale - (zone?.y ?? 0),
  };
}

/** The types the host places on a slide (its `[paste]` types). */
const SLIDE_TYPES = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/** True for a file the host may place: by its type, else (untyped) by its extension. */
const placeable = (f: File): boolean => (f.type ? SLIDE_TYPES.includes(f.type) : isImageFile(f));

/** What placing images needs from the tab. */
interface ImageDropsContext {
  api: TabApi;
  snap: Snapshot | null;
  view: SlideView | null;
  run: (p: Promise<Snapshot | null>) => Promise<Snapshot | null>;
  dropCut: () => void;
  setSelected: (id: string | null) => void;
  say: (text: string, error?: boolean) => void;
}

/**
 * Places dropped or pasted images on the shown slide, then selects the last one.
 *
 * A drop holding anything but images, or on a slide that takes no base image, is refused with a
 * message; a paste without images is left to the text paste. Files past `Snapshot.attach_limits`
 * (`slide_image_bytes` each, `slide_images_bytes` together) are refused before they are read,
 * and the host checks every image again. The first image goes at `at`, the others on the next
 * free cells of the slide shown once the files are read.
 */
export function useImageDrops(ctx: ImageDropsContext): PlaceImages {
  const { api, snap, view, run, dropCut, setSelected, say } = ctx;
  // Reading the files takes a while: the ops are built on the slide shown by then.
  const shown = useRef(view);
  useEffect(() => {
    shown.current = view;
  }, [view]);
  return useCallback<PlaceImages>((files, { at, paste }) => {
    if (!snap || !view || files.length === 0 || snap.history || snap.read_only) return false;
    const images = files.filter(placeable);
    if (paste && images.length === 0) return false;
    const widget = snap.add_packs.flatMap((p) => p.widgets).find((w) => w.name === BASE.image);
    const refusal = refusalOf(files, images, snap);
    if (refusal) {
      say(refusal, true);
      return true;
    }
    if (!widget || !canAdd(view.slide.kind, BASE.image, snap.free_slots)) {
      say(t("ui-image-drop-no-room"), true);
      return true;
    }
    const label = paste
      ? tPlain("ui-undo-paste")
      : tPlain("ui-undo-add-widget", { name: widget.label });
    const from = view.slide.id;
    void (async () => {
      const bufs = await Promise.all(images.map((f) => f.arrayBuffer()));
      const ids = await Promise.all(bufs.map(assetId));
      const now = shown.current;
      if (!now) return;
      let here: SlideView = now;
      const point = now.slide.id === from ? at : undefined;
      const ops: Op[] = [];
      let last = "";
      ids.forEach((id, i) => {
        if (id === null) throw new Error(t("ui-image-drop-insecure"));
        const element = newElement(BASE.image, newId("i"), widget.seed);
        element.params = { ...element.params, asset: id };
        const placed = newElementOps(here, element, i === 0 ? point : undefined);
        ops.push(...placed);
        here = withAdded(here, placed);
        last = element.id;
      });
      dropCut();
      const done = await run(api.addImages(label, bufs.map(toBase64), ops));
      if (done) setSelected(last);
    })().catch((err) => say(errorText(err), true));
    return true;
  }, [api, snap, view, run, dropCut, setSelected, say]);
}

/** Why `files` (of which `images`) are refused before they are read, or `null`. */
function refusalOf(files: File[], images: File[], snap: Snapshot): string | null {
  if (images.length < files.length) return t("ui-image-drop-not-image");
  const limits = snap.attach_limits;
  if (images.length > limits.draft_images) {
    return t("ui-attach-too-many-files", { max: limits.draft_images });
  }
  const each = images.map((f) => sizeRefusal(f, limits.slide_image_bytes)).find((r) => r !== null);
  if (each) return each;
  // As the host counts them: each image in whole base64 blocks, of 3 bytes decoded.
  const total = images.reduce((sum, f) => sum + 3 * Math.ceil(f.size / 3), 0);
  return total > limits.slide_images_bytes
    ? t("ui-image-drop-too-large", { mb: limitMegabytes(limits.slide_images_bytes) })
    : null;
}

/** `view` with the elements `ops` add, so the next image takes the next free cell. */
function withAdded(view: SlideView, ops: Op[]): SlideView {
  let params = view.slide.params;
  for (const op of ops) {
    if (op.op !== "add_element") continue;
    const name = op.slot.param;
    params = { ...params, [name]: [...slot({ ...view.slide, params }, name), op.element] };
  }
  return { ...view, slide: { ...view.slide, params } };
}
