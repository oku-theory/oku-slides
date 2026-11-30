import { expect, test } from "bun:test";
import { t } from "./i18n";
import { fitImages, type ImageCodec, isAnimated, shrinkTo, UnreadableImage } from "./shrinkImages";

const MIB = 1024 * 1024;

interface FakeOptions {
  width?: number;
  height?: number;
  opaque?: boolean;
  /** The type the browser encodes when asked for WebP. */
  webp?: "image/webp" | "image/png";
  /** The bytes an encoding takes, by drawn size and quality. */
  bytes?: (width: number, height: number, quality: number) => number;
}

/** A codec drawing nothing, its encodings sized by `bytes`; what it was asked. */
function fakeCodec(o: FakeOptions = {}) {
  const { width = 1000, height = 500, opaque = true, webp = "image/webp" } = o;
  const bytes = o.bytes ?? (() => 10);
  const seen = { draws: [] as [number, number][], encodes: [] as [string, number][], closed: 0 };
  const codec: ImageCodec = {
    decode: async () => ({
      width,
      height,
      draw(w, h) {
        seen.draws.push([w, h]);
        return {
          opaque,
          encode: async (type, quality) => {
            seen.encodes.push([type, quality]);
            const out = type === "image/webp" ? webp : type;
            return new Blob([new Uint8Array(bytes(w, h, quality))], { type: out });
          },
        };
      },
      close: () => {
        seen.closed += 1;
      },
    }),
  };
  return { codec, seen };
}

/** A codec failing to decode with `err`. */
const failing = (err: Error): ImageCodec => ({ decode: () => Promise.reject(err) });

const file = (size: number, name = "a.png", head: number[] = [0x89, 0x50, 0x4e, 0x47]) =>
  new File([new Uint8Array(head), new Uint8Array(Math.max(0, size - head.length))], name, { type: "image/png" });

const limits = (each: number, total = 100 * MIB) => ({ slide_image_bytes: each, slide_images_bytes: total });

test("fitImages images under the limits are kept as they are", async () => {
  const { codec, seen } = fakeCodec();
  const a = file(50);
  const fitted = await fitImages([a], limits(100), codec);
  expect([fitted, seen.draws.length]).toEqual([{ images: [a], shrunk: 0 }, 0]);
});

test("fitImages image over its limit is shrunk under it", async () => {
  const { codec } = fakeCodec({ bytes: () => 80 });
  const fitted = await fitImages([file(500)], limits(100), codec);
  if ("refusal" in fitted) throw new Error(fitted.refusal);
  expect([fitted.images[0]?.size, fitted.shrunk]).toEqual([80, 1]);
});

test("fitImages batch over the total shrinks the largest and keeps the small", async () => {
  // 30 + 300 over 120: the small one keeps its 30, the large one gets the 90 left.
  const asked: number[] = [];
  const { codec } = fakeCodec({ bytes: (w) => (w >= 1000 ? 200 : 60) });
  const small = file(30, "small.png");
  const fitted = await fitImages([file(300, "large.png"), small], limits(1000, 120), {
    decode: (b) => {
      asked.push(b.size);
      return codec.decode(b);
    },
  });
  if ("refusal" in fitted) throw new Error(fitted.refusal);
  expect([fitted.images[1], fitted.images[0]?.size, fitted.shrunk, asked]).toEqual([small, 60, 1, [300]]);
});

test("fitImages image no try brings under its limit is refused as too large", async () => {
  const { codec } = fakeCodec({ bytes: () => 2 * MIB });
  const fitted = await fitImages([file(5 * MIB)], limits(MIB), codec);
  expect(fitted).toEqual({ refusal: t("ui-attach-too-large", { name: "a.png", mb: 1 }) });
});

test("fitImages image under its limit but over the total is refused with the total", async () => {
  const { codec } = fakeCodec({ bytes: () => 3 * MIB });
  const fitted = await fitImages([file(3 * MIB), file(3 * MIB)], limits(4 * MIB, 5 * MIB), codec);
  expect(fitted).toEqual({ refusal: t("ui-image-drop-too-large", { mb: 5 }) });
});

test("fitImages three images over the total shrink the two largest to an equal share", async () => {
  // 30 + 300 + 600 over 330: the small one keeps 30, the others share 300, 150 each.
  const { codec } = fakeCodec({ bytes: () => 140 });
  const small = file(30, "small.png");
  const fitted = await fitImages([file(600), small, file(300)], limits(1000, 330), codec);
  if ("refusal" in fitted) throw new Error(fitted.refusal);
  expect([fitted.images.map((b) => b.size), fitted.images[1], fitted.shrunk]).toEqual([[140, 30, 140], small, 2]);
});

test("fitImages image the browser cannot decode is refused as unreadable", async () => {
  const fitted = await fitImages([file(500)], limits(100), failing(new UnreadableImage("bad")));
  expect(fitted).toEqual({ refusal: t("ui-image-drop-unreadable", { name: "a.png" }) });
});

test("fitImages other codec failure is thrown, not shown as a refusal", async () => {
  const fitted = fitImages([file(500)], limits(100), failing(new Error("no canvas")));
  await expect(fitted).rejects.toThrow("no canvas");
});

test("fitImages image over the largest read is refused unread", async () => {
  const { codec, seen } = fakeCodec();
  const huge = file(4);
  Object.defineProperty(huge, "size", { value: 257 * MIB });
  Object.defineProperty(huge, "arrayBuffer", { value: () => Promise.reject(new Error("read")) });
  const fitted = await fitImages([huge], limits(MIB), codec);
  const refusal = t("ui-attach-too-large", { name: "a.png", mb: 1 });
  expect([fitted, seen.draws.length]).toEqual([{ refusal }, 0]);
});

test("fitImages animated image over its limit is refused, not flattened", async () => {
  const { codec, seen } = fakeCodec({ bytes: () => 10 });
  const fitted = await fitImages([file(2 * MIB, "a.gif", gif(2))], limits(MIB), codec);
  const refusal = t("ui-image-drop-animated", { name: "a.gif", mb: 1 });
  expect([fitted, seen.draws.length]).toEqual([{ refusal }, 0]);
});

test("fitImages animated image under its limit keeps its bytes while a still one is shrunk", async () => {
  // 60 animated + 300 still over 150: the GIF stays whole, the still one gets the 90 left.
  const { codec } = fakeCodec({ bytes: () => 80 });
  const anim = file(60, "a.gif", gif(2));
  const fitted = await fitImages([anim, file(300)], limits(1000, 150), codec);
  if ("refusal" in fitted) throw new Error(fitted.refusal);
  expect([fitted.images[0], fitted.images[1]?.size, fitted.shrunk]).toEqual([anim, 80, 1]);
});

test("fitImages animated images together over the total are refused with the total", async () => {
  const a = file(3 * MIB, "a.gif", gif(2));
  const fitted = await fitImages([a, file(3 * MIB, "b.gif", gif(2))], limits(4 * MIB, 5 * MIB), fakeCodec().codec);
  expect(fitted).toEqual({ refusal: t("ui-image-drop-animated", { name: "b.gif", mb: 5 }) });
});

test("fitImages animated image under its limit is kept", async () => {
  const { codec } = fakeCodec();
  const a = file(50, "a.gif", gif(2));
  expect(await fitImages([a], limits(100), codec)).toEqual({ images: [a], shrunk: 0 });
});

test("shrinkTo opaque image becomes a JPEG at quality 0.85", async () => {
  const { codec, seen } = fakeCodec();
  const out = await shrinkTo(file(500), 100, codec);
  expect([out?.type, seen.encodes, seen.closed]).toEqual(["image/jpeg", [["image/jpeg", 0.85]], 1]);
});

test("shrinkTo translucent image becomes a WebP", async () => {
  const { codec } = fakeCodec({ opaque: false });
  expect((await shrinkTo(file(500), 100, codec))?.type).toBe("image/webp");
});

test("shrinkTo translucent image becomes a PNG where the browser encodes no WebP", async () => {
  const { codec } = fakeCodec({ opaque: false, webp: "image/png" });
  expect((await shrinkTo(file(500), 100, codec))?.type).toBe("image/png");
});

test("shrinkTo long side is capped at 3840 px", async () => {
  const { codec, seen } = fakeCodec({ width: 7680, height: 3840 });
  await shrinkTo(file(500), 100, codec);
  expect(seen.draws).toEqual([[3840, 1920]]);
});

test("shrinkTo small image is never enlarged", async () => {
  const { codec, seen } = fakeCodec({ width: 300, height: 200 });
  await shrinkTo(file(500), 100, codec);
  expect(seen.draws).toEqual([[300, 200]]);
});

test("shrinkTo lowers the quality, then the size, six tries at most", async () => {
  const { codec, seen } = fakeCodec({ width: 1000, height: 1000, bytes: () => 1000 });
  const out = await shrinkTo(file(5000), 100, codec);
  const tries = seen.encodes.map(([, q]) => q);
  const sides = seen.draws.map(([w]) => w);
  expect([out, tries, sides]).toEqual([null, [0.85, 0.75, 0.6, 0.6, 0.6, 0.6], [1000, 750, 563, 422]]);
});

test("shrinkTo stops at the first try that fits", async () => {
  const { codec, seen } = fakeCodec({ bytes: (_, __, q) => (q < 0.8 ? 90 : 200) });
  const out = await shrinkTo(file(500), 100, codec);
  expect([out?.size, seen.encodes.length]).toEqual([90, 2]);
});

test("shrinkTo PNG skips the quality tries and only shrinks", async () => {
  const { codec, seen } = fakeCodec({ opaque: false, webp: "image/png", bytes: () => 1000 });
  await shrinkTo(file(5000), 100, codec);
  expect([seen.encodes.length, seen.draws.length]).toEqual([4, 4]);
});

// ---- Animation detection --------------------------------------------------------------

/** A GIF of `frames` 1-pixel frames, each after a graphic control extension. */
function gif(frames: number): number[] {
  const header = [..."GIF89a"].map((c) => c.charCodeAt(0));
  // Logical screen descriptor, then a global colour table of two colours.
  const screen = [1, 0, 1, 0, 0x80, 0, 0, 0, 0, 0, 255, 255, 255];
  const control = [0x21, 0xf9, 4, 0, 0, 0, 0, 0];
  // Image descriptor, LZW code size, one data block, terminator.
  const frame = [0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 0x01, 0];
  const body = Array.from({ length: frames }, () => [...control, ...frame]).flat();
  return [...header, ...screen, ...body, 0x3b];
}

const ascii = (s: string) => [...s].map((c) => c.charCodeAt(0));

/** A PNG chunk of `type` holding `data`, its CRC left at zero. */
function chunk(type: string, data: number[]): number[] {
  const n = data.length;
  return [n >>> 24, (n >>> 16) & 255, (n >>> 8) & 255, n & 255, ...ascii(type), ...data, 0, 0, 0, 0];
}

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const png = (...chunks: number[][]) => new Uint8Array([...PNG_SIGNATURE, ...chunks.flat()]);

/** A WebP RIFF holding `chunks` (FourCC, payload). */
function webp(...chunks: [string, number[]][]): Uint8Array {
  const body = chunks.flatMap(([cc, data]) => {
    const n = data.length;
    return [...ascii(cc), n & 255, (n >>> 8) & 255, 0, 0, ...data, ...(n % 2 ? [0] : [])];
  });
  const size = body.length + 4;
  return new Uint8Array([...ascii("RIFF"), size & 255, (size >>> 8) & 255, 0, 0, ...ascii("WEBP"), ...body]);
}

test("isAnimated GIF of one frame is still", () => {
  expect(isAnimated(new Uint8Array(gif(1)))).toBe(false);
});

test("isAnimated GIF of two frames is animated", () => {
  expect(isAnimated(new Uint8Array(gif(2)))).toBe(true);
});

test("isAnimated PNG with an animation control chunk is animated", () => {
  const apng = png(chunk("IHDR", Array(13).fill(0)), chunk("acTL", Array(8).fill(0)), chunk("IDAT", [0]));
  expect(isAnimated(apng)).toBe(true);
});

test("isAnimated PNG without an animation control chunk is still", () => {
  expect(isAnimated(png(chunk("IHDR", Array(13).fill(0)), chunk("IDAT", [0])))).toBe(false);
});

test("isAnimated PNG with an animation chunk after its image data is still", () => {
  const late = png(chunk("IHDR", Array(13).fill(0)), chunk("IDAT", [0]), chunk("acTL", Array(8).fill(0)));
  expect(isAnimated(late)).toBe(false);
});

test("isAnimated WebP with an animation chunk is animated", () => {
  expect(isAnimated(webp(["VP8X", Array(10).fill(0)], ["ANIM", Array(6).fill(0)]))).toBe(true);
});

test("isAnimated WebP without an animation chunk is still", () => {
  expect(isAnimated(webp(["VP8 ", Array(11).fill(0)]))).toBe(false);
});

test("isAnimated truncated bytes are still", () => {
  const cut = [gif(2).slice(0, 20), PNG_SIGNATURE.slice(0, 5), ascii("RIFF\0\0")];
  expect(cut.map((b) => isAnimated(new Uint8Array(b)))).toEqual([false, false, false]);
});
