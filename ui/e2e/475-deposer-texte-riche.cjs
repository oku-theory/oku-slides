// Rich content dragged from another app into a text field (t-1883): only its text/plain enters
// the markdown, never markup, a link or an image; a drag without text/plain, with files, or whose
// text/plain is empty inserts nothing; an image file dropped on a field open over the stage is
// the stage's, placed on the slide (undone here). Trusted Chromium drags (CDP
// `Input.dispatchDragEvent`), so the engine's own default runs; WebKit takes none, the guard's
// rule is in `fileDrops.test.ts`.
// Against `oku-slides serve` started by `just e2e`; each edit is cancelled.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { until } = require('./lib/until.cjs');
const { activeTab, post } = require('./lib/http.cjs');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';
const IMG =
  'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAADUlEQVR4nGNQaDgARAAIZwLByNQeHw' +
  'AAAABJRU5ErkJggg==';
const HTML =
  '<p>Collé <b>gras</b> <a href="https://exemple.test/">lien</a> ' +
  `<img src="data:image/png;base64,${IMG}"></p>`;
const PLAIN = 'Collé gras lien';

/** The open field's text (CodeMirror's view, as in 010-editor). */
const text = (p) =>
  p.locator('.editor .cm-content').evaluate((el) => el.cmTile.root.view.state.doc.toString());
/** What the field's DOM holds besides text: images (not CodeMirror's buffers), links, bold. */
const markup = (p) =>
  p
    .locator('.editor .cm-content')
    .evaluate((el) => el.querySelectorAll('img:not(.cm-widgetBuffer), a, b').length);

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'oku-e2e-475-'));
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  try {
    const png = path.join(dir, 'photo.png');
    fs.writeFileSync(png, Buffer.from(IMG, 'base64'));
    // A text file CodeMirror would read and insert if its drop were let through.
    const svg = path.join(dir, 'dessin.svg');
    fs.writeFileSync(svg, '<svg xmlns="http://www.w3.org/2000/svg"><text>fichier</text></svg>');
    const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
    const errors = [];
    p.on('pageerror', (e) => errors.push(e.message));
    p.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
    await p.goto(URL);
    await p.waitForSelector('.stage img');
    const cdp = await p.context().newCDPSession(p);
    const url = p.url();

    /** Opens the first field and drags `data` into it; its text before, and the field after. */
    const dropInField = async (data, inserts) => {
      await p.dblclick('.field >> nth=0');
      await p.waitForSelector('.editor .cm-editor.cm-focused');
      const before = await text(p);
      const box = await p.locator('.editor .cm-content').boundingBox();
      const at = { x: box.x + 4, y: box.y + box.height / 2 };
      for (const type of ['dragEnter', 'dragOver', 'drop']) {
        const drag = { dragOperationsMask: 1, ...data };
        await cdp.send('Input.dispatchDragEvent', { type, ...at, data: drag });
      }
      if (inserts) {
        await until(p, async () => (await text(p)) !== before, 'le dépôt devait insérer');
      } else {
        // A refused drop fires nothing to wait on; a file read by CodeMirror lands within this.
        await p.waitForTimeout(300);
      }
      const seen = { before, after: await text(p), markup: await markup(p) };
      await p.keyboard.press('Escape');
      await p.locator('.editor').waitFor({ state: 'detached' });
      return seen;
    };
    const html = { mimeType: 'text/html', data: HTML };
    const tab = await activeTab(p);
    const api = (req) => post(p, '/api', { tab, req });
    /** Every slide of the tab as the host shows it: what a drop placed changes it. */
    const deck = async () => {
      const { slides } = await api({ cmd: 'snapshot' });
      return JSON.stringify(await Promise.all(slides.map((x) => api({ cmd: 'slide', id: x.id }))));
    };

    // Rich HTML with its plain text: the plain text alone, at the drop point.
    const plain = { mimeType: 'text/plain', data: PLAIN };
    const rich = await dropInField({ items: [html, plain] }, true);
    assert.ok(rich.after.includes(PLAIN), `texte brut attendu : ${rich.after}`);
    assert.equal(rich.after.length, rich.before.length + PLAIN.length, 'rien que le texte brut');
    assert.equal(rich.markup, 0, 'ni balise, ni lien, ni image dans le champ');

    // Without text/plain, with an empty one, or with files: nothing enters the field. The stage
    // around it takes an image file (placed, then undone), and refuses any other file.
    const link = { mimeType: 'text/uri-list', data: 'https://exemple.test/' };
    for (const [what, data, places] of [
      ['html seul', { items: [html] }, false],
      ['html et texte vide', { items: [html, { mimeType: 'text/plain', data: '' }] }, false],
      ['lien seul', { items: [link] }, false],
      ['image', { items: [html], files: [png] }, true],
      ['fichier texte', { items: [{ mimeType: 'text/plain', data: 'x' }], files: [svg] }, false],
    ]) {
      const slides = await deck();
      const seen = await dropInField(data, false);
      assert.deepEqual([seen.after, seen.markup], [seen.before, 0], `${what} : rien n'entre`);
      if (places) {
        await until(p, async () => (await deck()) !== slides, `${what} : la scène la pose`);
        await api({ cmd: 'undo' });
      }
      assert.equal(await deck(), slides, `${what} : le deck revient tel quel`);
    }
    assert.equal(p.url(), url, 'la fenêtre ne doit pas naviguer');
    assert.deepEqual(errors, []);
    console.log('deposer-texte-riche : ok');
  } finally {
    await b.close();
    fs.rmSync(dir, { recursive: true, force: true });
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
