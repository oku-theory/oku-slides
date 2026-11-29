// Drop an image file on the stage (t-1861): it becomes an image element of the shown slide
// (`s-libre`), selected; a file dropped elsewhere in the page is refused and never navigates
// the window away from the app (t-1862). Against `oku-slides serve` started by `just e2e`.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { post } = require('./lib/http.cjs');
const { until } = require('./lib/until.cjs');
const { show } = require('./lib/clipboard.cjs');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';
// A 2×1 PNG, unlike the one 260 pastes: a new asset.
const PNG = 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAADUlEQVR4nGNQaDgARAAIZwLByNQeHwAAAABJRU5ErkJggg==';
const ID = 'sha256:9b2645baaf109696c0d5ea1eba019f76ac5d93640d690c179c9b10da0e43ba7f';

/** Drags the PNG over `selector` and drops it at its centre; whether the page took the drop. */
const dropPng = (p, selector) =>
  p.locator(selector).first().evaluate((el, b64) => {
    const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
    const dt = new DataTransfer();
    dt.items.add(new File([bytes], 'photo.png', { type: 'image/png' }));
    const r = el.getBoundingClientRect();
    const at = { clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 };
    const fire = (type) => {
      const e = new DragEvent(type, { dataTransfer: dt, bubbles: true, cancelable: true, ...at });
      el.dispatchEvent(e);
      return e.defaultPrevented;
    };
    return { over: fire('dragover'), drop: fire('drop') };
  }, PNG);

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

  // Dropped on the stage: the image lands on s-libre and is selected.
  const slide = () => post(p, '/api', { tab: 't-1', req: { cmd: 'slide', id: 's-libre' } });
  assert.ok(!JSON.stringify(await slide()).includes(ID), 'image déjà sur s-libre');
  assert.deepEqual(await dropPng(p, '.stage'), { over: true, drop: true });
  await until(p, async () => JSON.stringify(await slide()).includes(ID), "l'image doit être posée sur s-libre", 15000);
  await p.waitForSelector('.target.selected');
  assert.equal(await p.locator('.toast.error').count(), 0, 'aucun refus affiché');

  // Dropped outside any drop zone: refused, the page stays the app.
  const url = p.url();
  assert.deepEqual(await dropPng(p, '.tabs'), { over: true, drop: true });
  await p.waitForTimeout(300);
  assert.equal(p.url(), url, 'la fenêtre ne doit pas naviguer');
  await p.locator('.stage img').first().waitFor();

  // Undo removes it in one step.
  await post(p, '/api', { tab: 't-1', req: { cmd: 'undo' } });
  assert.ok(!JSON.stringify(await slide()).includes(ID), "l'annulation doit retirer l'image");

  assert.deepEqual(errors, []);
  console.log('deposer-image : ok');
  await b.close();
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
