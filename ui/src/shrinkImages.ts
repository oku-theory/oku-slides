// Images placed on a slide over `slide_image_bytes` each or `slide_images_bytes` together: shrunk
// in a canvas rather than refused (t-1881). The bytes sent are the shrunk ones, so the asset id is
// their hash. An animated image is refused: a canvas keeps only its first frame.

import { boundedName, limitMegabytes } from "./agent/attachments";
import { t } from "./i18n";

/** The longest side a shrunk image keeps (px); a smaller one is never enlarged. */
const MAX_SIDE = 3840;

/** The tries, in order: a scale of the capped size and an encoding quality. */
const TRIES: readonly (readonly [number, number])[] = [
  [1, 0.85],
  [1, 0.75],
  [1, 0.6],
  [0.75, 0.6],
  [0.75 ** 2, 0.6],
  [0.75 ** 3, 0.6],
];

/** An image drawn at its new size. */
export interface Drawn {
  /** True when no pixel is translucent. */
  opaque: boolean;
  /** Encodes it as `type` at `quality`; the blob's type is what the browser encoded. */
  encode(type: string, quality: number): Promise<Blob>;
}

/** A decoded image. */
export interface Decoded {
  width: number;
  height: number;
  /** Draws it at `width` by `height` px. */
  draw(width: number, height: number): Drawn;
  close(): void;
}

/** Decodes images and draws them again; the browser's canvas outside tests. */
export interface ImageCodec {
  /** Decodes `bytes`; rejects with `UnreadableImage` for bytes that are no image it reads. */
  decode(bytes: Blob): Promise<Decoded>;
}

/** The images to place, shrunk where they had to be, or why they are refused. */
export type Fitted = { images: Blob[]; shrunk: number } | { refusal: string };

/** Slide image limits: `slide_image_bytes` each, `slide_images_bytes` together. */
interface Limits {
  slide_image_bytes: number;
  slide_images_bytes: number;
}

/** The largest file read to shrink it (256 MiB): a larger one is refused unread. */
const MAX_SHRINK_INPUT = 256 * 1024 * 1024;

/** Thrown by an `ImageCodec` for bytes it cannot decode as an image. */
export class UnreadableImage extends Error {}

/** The bytes a request counts for `size` bytes: whole base64 blocks, of 3 bytes decoded. */
const counted = (size: number): number => 3 * Math.ceil(size / 3);

/**
 * Fits `files` under `limits`, shrinking only images over their fair share.
 *
 * An animated image is placed whole or refused: a canvas keeps only its first frame. The still
 * ones share what the animated ones leave: taken from the smallest, each gets an equal share of
 * what is left (at most `slide_image_bytes`); those under it stay as they are, the largest are
 * shrunk to it.
 */
export async function fitImages(files: File[], limits: Limits, codec: ImageCodec): Promise<Fitted> {
  const sum = files.reduce((n, f) => n + counted(f.size), 0);
  const fit = files.every((f) => f.size <= limits.slide_image_bytes);
  if (fit && sum <= limits.slide_images_bytes) return { images: [...files], shrunk: 0 };
  const huge = files.find((f) => f.size > MAX_SHRINK_INPUT);
  if (huge) return { refusal: tooLarge(huge, limits) };
  const animated = await Promise.all(
    files.map(async (f) => isAnimated(new Uint8Array(await f.arrayBuffer()))),
  );
  let budget = limits.slide_images_bytes;
  for (const [i, file] of files.entries()) {
    if (!animated[i]) continue;
    const over = file.size > limits.slide_image_bytes;
    budget -= counted(file.size);
    if (over || budget < 0) {
      const mb = limitMegabytes(over ? limits.slide_image_bytes : limits.slide_images_bytes);
      return { refusal: t("ui-image-drop-animated", { name: boundedName(file.name), mb }) };
    }
  }
  const images: Blob[] = [...files];
  const order = files
    .map((_, i) => i)
    .filter((i) => !animated[i])
    .sort((a, b) => files[a]!.size - files[b]!.size);
  let shrunk = 0;
  for (const [n, i] of order.entries()) {
    const file = files[i]!;
    const share = Math.floor(budget / (order.length - n));
    // The largest size whose counted bytes fit the share.
    const max = Math.min(limits.slide_image_bytes, 3 * Math.floor(share / 3));
    if (file.size > max) {
      let small: Blob | null;
      try {
        small = await shrinkTo(file, max, codec);
      } catch (err) {
        if (!(err instanceof UnreadableImage)) throw err;
        return { refusal: t("ui-image-drop-unreadable", { name: boundedName(file.name) }) };
      }
      if (!small) return { refusal: tooLarge(file, limits) };
      images[i] = small;
      shrunk += 1;
    }
    budget -= counted(images[i]!.size);
  }
  return { images, shrunk };
}

/** The refusal of `file`, which no try brought under its limit. */
function tooLarge(file: File, limits: Limits): string {
  if (file.size > limits.slide_image_bytes) {
    const mb = limitMegabytes(limits.slide_image_bytes);
    return t("ui-attach-too-large", { name: boundedName(file.name), mb });
  }
  return t("ui-image-drop-too-large", { mb: limitMegabytes(limits.slide_images_bytes) });
}

/**
 * `bytes` encoded again in at most `max` bytes, or `null` when no try fits.
 *
 * Its long side capped at `MAX_SIDE`: an opaque image becomes a JPEG, another a WebP where the
 * browser encodes it, else a PNG. Each try lowers the quality, then the size.
 */
export async function shrinkTo(bytes: Blob, max: number, codec: ImageCodec): Promise<Blob | null> {
  const decoded = await codec.decode(bytes);
  try {
    const cap = Math.min(1, MAX_SIDE / Math.max(decoded.width, decoded.height));
    let drawn: Drawn | null = null;
    let drawnAt = 0;
    let lossless = false;
    for (const [scale, quality] of TRIES) {
      // A PNG ignores the quality: once a try came out as one, only a smaller size changes it.
      if (scale === drawnAt && lossless) continue;
      if (!drawn || scale !== drawnAt) {
        const side = (n: number) => Math.max(1, Math.round(n * cap * scale));
        drawn = decoded.draw(side(decoded.width), side(decoded.height));
        drawnAt = scale;
      }
      const blob = await drawn.encode(drawn.opaque ? "image/jpeg" : "image/webp", quality);
      lossless = blob.type === "image/png";
      if (blob.size <= max) return blob;
    }
    return null;
  } finally {
    decoded.close();
  }
}

/** The browser's codec: `createImageBitmap` and an `OffscreenCanvas`. */
export const canvasCodec: ImageCodec = {
  async decode(bytes) {
    const bitmap = await createImageBitmap(bytes).catch((err: unknown) => {
      throw new UnreadableImage(String(err));
    });
    // Translucency is the image's: scanned on its first drawing only.
    let opaque: boolean | null = null;
    return {
      width: bitmap.width,
      height: bitmap.height,
      draw(width, height) {
        const canvas = new OffscreenCanvas(width, height);
        const g = canvas.getContext("2d");
        if (!g) throw new Error("no 2d canvas");
        g.imageSmoothingQuality = "high";
        g.drawImage(bitmap, 0, 0, width, height);
        opaque ??= isOpaque(g.getImageData(0, 0, width, height).data);
        return { opaque, encode: (type, quality) => canvas.convertToBlob({ type, quality }) };
      },
      close: () => bitmap.close(),
    };
  },
};

/** True when no pixel of the RGBA `pixels` is translucent. */
function isOpaque(pixels: Uint8ClampedArray): boolean {
  for (let a = 3; a < pixels.length; a += 4) {
    if (pixels[a] !== 255) return false;
  }
  return true;
}

/** True for a GIF of several frames, an APNG or an animated WebP. */
export function isAnimated(b: Uint8Array): boolean {
  return gifFrames(b) > 1 || isApng(b) || isAnimatedWebp(b);
}

/** The `n` bytes of `b` from `at`, as Latin-1 text. */
const ascii = (b: Uint8Array, at: number, n: number): string =>
  String.fromCharCode(...b.subarray(at, at + n));

/** The frames of a GIF, counted up to two; 0 for other bytes. */
function gifFrames(b: Uint8Array): number {
  if (!ascii(b, 0, 3).startsWith("GIF")) return 0;
  const table = (flags: number) => ((flags & 0x80) !== 0 ? 3 * 2 ** ((flags & 0x07) + 1) : 0);
  // Header and logical screen descriptor, then the global colour table.
  let at = 13 + table(b[10] ?? 0);
  const skipBlocks = () => {
    while (at < b.length && b[at] !== 0) at += (b[at] ?? 0) + 1;
    at += 1;
  };
  let frames = 0;
  while (at < b.length && frames < 2) {
    const kind = b[at];
    if (kind === 0x21) {
      at += 2;
      skipBlocks();
    } else if (kind === 0x2c) {
      frames += 1;
      // Image descriptor, local colour table, LZW code size, then the data blocks.
      at += 10 + table(b[at + 9] ?? 0) + 1;
      skipBlocks();
    } else {
      break;
    }
  }
  return frames;
}

/** True for a PNG with an animation control chunk before its image data. */
function isApng(b: Uint8Array): boolean {
  if (ascii(b, 1, 3) !== "PNG") return false;
  const view = new DataView(b.buffer, b.byteOffset, b.byteLength);
  for (let at = 8; at + 8 <= b.length; ) {
    const type = ascii(b, at + 4, 4);
    if (type === "acTL") return true;
    if (type === "IDAT") return false;
    at += 12 + view.getUint32(at);
  }
  return false;
}

/** True for a WebP holding an animation chunk. */
function isAnimatedWebp(b: Uint8Array): boolean {
  if (ascii(b, 0, 4) !== "RIFF" || ascii(b, 8, 4) !== "WEBP") return false;
  const view = new DataView(b.buffer, b.byteOffset, b.byteLength);
  for (let at = 12; at + 8 <= b.length; ) {
    if (ascii(b, at, 4) === "ANIM") return true;
    const size = view.getUint32(at + 4, true);
    at += 8 + size + (size % 2);
  }
  return false;
}
