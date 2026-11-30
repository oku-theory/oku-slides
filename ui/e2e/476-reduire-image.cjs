// Drop an image over the slide limit (t-1881): the page shrinks it in a canvas, places it with a
// notice, and the host takes the shrunk bytes under their own hash; an animated GIF over the limit
// is refused rather than flattened. Against `oku-slides serve` started by `just e2e`.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { post } = require('./lib/http.cjs');
const { until } = require('./lib/until.cjs');
const { show } = require('./lib/clipboard.cjs');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';

/**
 * Drops on the stage a file the page builds: `noise`, an opaque PNG of random pixels; `animated`,
 * a GIF of two frames padded past `pad` bytes. Returns the file's size.
 */
const dropBuilt = (p, kind, pad) =>
  p.locator('.stage').first().evaluate(async (el, { kind, pad }) => {
    let file;
    if (kind === 'noise') {
      const c = document.createElement('canvas');
      c.width = 2400;
      c.height = 1600;
      const g = c.getContext('2d');
      const img = g.createImageData(c.width, c.height);
      for (let i = 0; i < img.data.length; i += 4) {
        img.data[i] = Math.random() * 256;
        img.data[i + 1] = Math.random() * 256;
        img.data[i + 2] = Math.random() * 256;
        img.data[i + 3] = 255;
      }
      g.putImageData(img, 0, 0);
      const blob = await new Promise((done) => c.toBlob(done, 'image/png'));
      file = new File([blob], 'bruit.png', { type: 'image/png' });
    } else {
      const head = [0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 1, 0, 1, 0, 0x80, 0, 0, 0, 0, 0, 255, 255, 255];
      const frame = [0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 0x01, 0];
      const gif = new Uint8Array([...head, ...frame, ...frame, 0x3b]);
      file = new File([gif, new Uint8Array(pad)], 'anime.gif', { type: 'image/gif' });
    }
    const dt = new DataTransfer();
    dt.items.add(file);
    const r = el.getBoundingClientRect();
    const at = { clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 };
    for (const type of ['dragover', 'drop']) {
      el.dispatchEvent(new DragEvent(type, { dataTransfer: dt, bubbles: true, cancelable: true, ...at }));
    }
    return file.size;
  }, { kind, pad });

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  p.on('pageerror', (e) => errors.push(e.message));
  p.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  await p.goto(URL);
  await post(p, '/api/workspace', { cmd: 'activate', tab: 't-1' });
  await p.reload();
  await p.waitForSelector('.stage img');
  await show(p, 't-1', 's-libre');
  const snap = await post(p, '/api', { tab: 't-1', req: { cmd: 'snapshot' } });
  const limit = snap.attach_limits.slide_image_bytes;
  const slide = async () => JSON.stringify(await post(p, '/api', { tab: 't-1', req: { cmd: 'slide', id: 's-libre' } }));
  const ids = async () => new Set((await slide()).match(/sha256:[0-9a-f]{64}/g) ?? []);
  const before = await ids();

  // Over the limit: shrunk, placed, and a notice that is no error.
  const size = await dropBuilt(p, 'noise', 0);
  assert.ok(size > limit, `le bruit (${size} o) doit dépasser la limite (${limit} o)`);
  const fresh = async () => [...(await ids())].filter((id) => !before.has(id));
  await until(p, async () => (await fresh()).length === 1, "l'image réduite doit être posée sur s-libre", 30000);
  await p.waitForSelector('.toast[role=status]');
  assert.equal(await p.locator('.toast.error').count(), 0, 'aucun refus affiché');

  // Animated and over the limit: refused, nothing placed.
  await post(p, '/api', { tab: 't-1', req: { cmd: 'undo' } });
  await until(p, async () => (await fresh()).length === 0, "l'annulation doit retirer l'image", 15000);
  await dropBuilt(p, 'animated', limit + 1);
  await until(p, async () => /anime\.gif/.test((await p.locator('.toast.error').allTextContents()).join(' ')),
    'le refus doit nommer le GIF animé', 15000);
  await p.waitForTimeout(300);
  assert.equal((await fresh()).length, 0, "le GIF animé ne doit pas être posé");

  assert.deepEqual(errors, []);
  console.log('reduire-image : ok');
  await b.close();
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
