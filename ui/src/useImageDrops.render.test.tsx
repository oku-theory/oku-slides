// Images dropped or pasted on the stage: one `add_images` request citing them by asset id.

import { afterEach, expect, test } from "bun:test";
import "./test/dom";
import type { Op, SlideView, Snapshot, TabApi } from "./api";
import type { ImageCodec } from "./shrinkImages";
import type { PlaceImages } from "./useImageDrops";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { dropPoint, useImageDrops } = await import("./useImageDrops");
const { assetId } = await import("./agent/attachments");
const { t, tPlain } = await import("./i18n");

const MIB = 1024 * 1024;

let mounted: { root: ReturnType<typeof createRoot>; host: HTMLElement } | null = null;
afterEach(async () => {
  const m = mounted;
  mounted = null;
  if (!m) return;
  await act(async () => m.root.unmount());
  m.host.remove();
});

const view = {
  slide: { id: "s", kind: "essentiel/content", params: { elements: [] } },
  page: 1, hash: "", width: 1920, height: 1080, targets: [], fields: [],
  zone: { page: 1, x: 0, y: 0, w: 1000, h: 600, grid: { columns: 4, rows: 3, gap: 0 } },
} as unknown as SlideView;

interface SnapOptions {
  imageBytes?: number;
  totalBytes?: number;
  freeSlots?: Record<string, string[] | null>;
}

const snap = ({ imageBytes = 6 * MIB, totalBytes = 6 * MIB, freeSlots }: SnapOptions = {}) => ({
  history: null, read_only: false, free_slots: freeSlots ?? { "essentiel/content": null },
  add_packs: [{ widgets: [{ name: "base/image", label: "Image", seed: { params: { fit: "contain" } } }] }],
  attach_limits: {
    image_bytes: 0, document_bytes: 0, draft_images: 2, draft_documents: 0,
    slide_image_bytes: imageBytes, slide_images_bytes: totalBytes,
  },
}) as unknown as Snapshot;

/** What the tab saw: the requests sent, the messages said and the element selected. */
interface Seen {
  sent: { label: string; images: string[]; ops: Op[] }[];
  said: string[];
  selected: string | null;
}

interface TabOptions {
  /** What `run` gives back: the snapshot by default, `null` for a refused request. */
  ran?: "snapshot" | "null";
  /** `addImages` rejects with this error. */
  fails?: Error;
  /** The bytes each shrunk image takes (JPEG); 1 GiB by default: none fits. */
  shrinksTo?: number;
}

/** A codec whose every encoding takes `size` bytes. */
const sizedCodec = (size: number): ImageCodec => ({
  decode: async () => ({
    width: 100,
    height: 100,
    draw: () => ({
      opaque: true,
      encode: async () => ({ size, type: "image/jpeg", arrayBuffer: async () => new ArrayBuffer(size) }) as Blob,
    }),
    close: () => {},
  }),
});

/** Mounts a tab placing images with `s`; its `PlaceImages` and what it saw. */
async function mountTab(s: Snapshot, opts: TabOptions = {}) {
  const seen: Seen = { sent: [], said: [], selected: null };
  const api = {
    addImages: async (label: string, images: string[], ops: Op[]) => {
      seen.sent.push({ label, images, ops });
      if (opts.fails) throw opts.fails;
      return s;
    },
  } as unknown as TabApi;
  const run = async (p: Promise<Snapshot | null>) => {
    const done = await p;
    return opts.ran === "null" ? null : done;
  };
  let place: PlaceImages = () => false;
  function Probe() {
    place = useImageDrops({
      api, snap: s, view, run, dropCut: () => {},
      setSelected: (id) => void (seen.selected = id), say: (m) => void seen.said.push(m),
      codec: sizedCodec(opts.shrinksTo ?? 1024 * MIB),
    });
    return null;
  }
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  mounted = { root, host };
  await act(async () => root.render(createElement(Probe)));
  return { place: (files: File[], how: Parameters<PlaceImages>[1]) => place(files, how), seen };
}

/** Waits (at most a second) until `done` holds, for the files read after the call returned. */
async function until(done: () => boolean): Promise<void> {
  for (let i = 0; i < 100 && !done(); i++) {
    await act(async () => new Promise((r) => setTimeout(r, 10)));
  }
  expect(done()).toBe(true);
}

/** Lets pending work run, to check that nothing was sent. */
async function settle(): Promise<void> {
  await act(async () => new Promise((r) => setTimeout(r, 30)));
}

const png = () => new File([new Uint8Array([0x89, 0x50, 0x4e, 0x47, 1, 2, 3])], "a.png", { type: "image/png" });
const pdf = () => new File(["x"], "a.pdf", { type: "application/pdf" });
const added = (op: Op | undefined) => op as Extract<Op, { op: "add_element" }>;

test("dropPoint stage pixels become zone points", () => {
  const at = dropPoint({ x: 260, y: 140 }, { left: 60, top: 40 }, 0.5, { x: 100, y: 50 });
  expect(at).toEqual({ x: 300, y: 150 });
});

test("dropPoint without a zone stays in slide points", () => {
  expect(dropPoint({ x: 30, y: 20 }, { left: 10, top: 0 }, 2, null)).toEqual({ x: 10, y: 10 });
});

test("useImageDrops dropped image is sent as one element citing its asset", async () => {
  const { place, seen } = await mountTab(snap());
  const file = png();
  const taken = place([file], { at: { x: 800, y: 450 } });
  await until(() => seen.selected !== null);
  const id = await assetId(await file.arrayBuffer());
  const op = added(seen.sent[0]?.ops[0]);
  expect([taken, seen.sent.length, seen.sent[0]?.images.length]).toEqual([true, 1, 1]);
  expect(seen.sent[0]?.label).toBe(tPlain("ui-undo-add-widget", { name: "Image" }));
  expect(op.element.params).toEqual({ fit: "contain", asset: id });
  expect(op.element.cell).toEqual({ col: 2, row: 2, cols: 2, rows: 1 });
  expect(seen.selected).toBe(op.element.id);
});

test("useImageDrops pasted image is labelled a paste", async () => {
  const { place, seen } = await mountTab(snap());
  place([png()], { paste: true });
  await until(() => seen.sent.length === 1);
  expect(seen.sent[0]?.label).toBe(tPlain("ui-undo-paste"));
});

test("useImageDrops two images take two cells", async () => {
  const { place, seen } = await mountTab(snap());
  place([png(), png()], {});
  await until(() => seen.sent.length === 1);
  const rows = seen.sent[0]?.ops.map((o) => added(o).element.cell?.row);
  expect(rows).toEqual([0, 1]);
});

test("useImageDrops image over the size limit is sent shrunk, under the hash of its new bytes", async () => {
  const { place, seen } = await mountTab(snap({ imageBytes: MIB }), { shrinksTo: 6 });
  place([new File([new Uint8Array(2 * MIB)], "b.png", { type: "image/png" })], {});
  await until(() => seen.selected !== null);
  const id = await assetId(new ArrayBuffer(6));
  expect([seen.sent[0]?.images, added(seen.sent[0]?.ops[0]).element.params.asset]).toEqual([["AAAAAAAA"], id]);
  expect(seen.said).toEqual([t("ui-image-drop-shrunk", { count: 1 })]);
});

test("useImageDrops image under the limits is sent as it is, with no notice", async () => {
  const { place, seen } = await mountTab(snap(), { shrinksTo: 6 });
  place([png()], {});
  await until(() => seen.selected !== null);
  expect([seen.sent[0]?.images, seen.said]).toEqual([["iVBORwECAw=="], []]);
});

test("useImageDrops image over the size limit no try shrinks enough is refused before sending", async () => {
  const { place, seen } = await mountTab(snap({ imageBytes: MIB }));
  const taken = place([new File([new Uint8Array(2 * MIB)], "b.png", { type: "image/png" })], {});
  await settle();
  const said = t("ui-attach-too-large", { name: "b.png", mb: 1 });
  expect([taken, seen.sent.length, seen.said]).toEqual([true, 0, [said]]);
});

test("useImageDrops animated image over the size limit is refused, never flattened", async () => {
  const gif = [0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 1, 0, 1, 0, 0x80, 0, 0, 0, 0, 0, 255, 255, 255];
  const frame = [0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 0x01, 0];
  const bytes = new Uint8Array([...gif, ...frame, ...frame, 0x3b]);
  const anim = new File([bytes, new Uint8Array(2 * MIB)], "a.gif", { type: "image/gif" });
  const { place, seen } = await mountTab(snap({ imageBytes: MIB }), { shrinksTo: 6 });
  place([anim], {});
  await settle();
  expect([seen.sent.length, seen.said]).toEqual([0, [t("ui-image-drop-animated", { name: "a.gif", mb: 1 })]]);
});

test("useImageDrops empty image is refused before it is read", async () => {
  const { place, seen } = await mountTab(snap());
  place([new File([], "e.png", { type: "image/png" })], {});
  await settle();
  expect([seen.sent.length, seen.said]).toEqual([0, [t("ui-attach-empty", { name: "e.png" })]]);
});

test("useImageDrops more images than allowed are refused before sending", async () => {
  const { place, seen } = await mountTab(snap());
  place([png(), png(), png()], {});
  await settle();
  expect([seen.sent.length, seen.said]).toEqual([0, [t("ui-attach-too-many-files", { max: 2 })]]);
});

test("useImageDrops images together over what one request carries, no try fitting, are refused", async () => {
  const two = () => new File([new Uint8Array(3 * MIB)], "b.png", { type: "image/png" });
  const { place, seen } = await mountTab(snap({ imageBytes: 4 * MIB, totalBytes: 5 * MIB }));
  place([two(), two()], {});
  await settle();
  expect([seen.sent.length, seen.said]).toEqual([0, [t("ui-image-drop-too-large", { mb: 5 })]]);
});

test("useImageDrops total limit is shown floored, never above the one enforced", async () => {
  // 5.99 MiB: rounding would claim 6 MB.
  const totalBytes = Math.floor(5.99 * MIB);
  const big = new File([new Uint8Array(totalBytes + 3)], "b.png", { type: "image/png" });
  const { place, seen } = await mountTab(snap({ imageBytes: 8 * MIB, totalBytes }));
  place([big], {});
  await settle();
  expect(seen.said).toEqual([t("ui-image-drop-too-large", { mb: 5.9 })]);
});

test("useImageDrops dropped non-image is refused with a message", async () => {
  const { place, seen } = await mountTab(snap());
  const taken = place([pdf()], {});
  await settle();
  expect([taken, seen.sent.length, seen.said]).toEqual([true, 0, [t("ui-image-drop-not-image")]]);
});

test("useImageDrops dropped image of a type the slide cannot show is refused", async () => {
  const { place, seen } = await mountTab(snap());
  place([new File(["<svg/>"], "a.svg", { type: "image/svg+xml" })], {});
  await settle();
  expect([seen.sent.length, seen.said]).toEqual([0, [t("ui-image-drop-not-image")]]);
});

test("useImageDrops image dropped with a non-image is refused whole", async () => {
  const { place, seen } = await mountTab(snap());
  place([png(), pdf()], {});
  await settle();
  expect([seen.sent.length, seen.said]).toEqual([0, [t("ui-image-drop-not-image")]]);
});

test("useImageDrops paste without an image is left to the text paste", async () => {
  const { place, seen } = await mountTab(snap());
  const taken = place([pdf()], { paste: true });
  expect([taken, seen.said]).toEqual([false, []]);
});

test("useImageDrops slide without room for an image says so", async () => {
  const { place, seen } = await mountTab(snap({ freeSlots: { "essentiel/content": ["base/text"] } }));
  const taken = place([png()], {});
  await settle();
  expect([taken, seen.sent.length, seen.said]).toEqual([true, 0, [t("ui-image-drop-no-room")]]);
});

test("useImageDrops refused request selects nothing", async () => {
  const { place, seen } = await mountTab(snap(), { ran: "null" });
  place([png()], {});
  await until(() => seen.sent.length === 1);
  await settle();
  expect(seen.selected).toBeNull();
});

test("useImageDrops failing request says its error", async () => {
  const { place, seen } = await mountTab(snap(), { fails: new Error("boom") });
  place([png()], {});
  await until(() => seen.said.length === 1);
  expect([seen.said, seen.selected]).toEqual([["boom"], null]);
});
