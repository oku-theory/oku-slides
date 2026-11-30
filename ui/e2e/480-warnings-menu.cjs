// The deck warnings menu in the header: a frise on its own slide, its list (at most 8 steps) bound
// to a ten-row data, is cut; the menu lists that warning, and choosing it while the first slide
// shows brings the frise's slide up with the frise selected. The slide and both datas are removed
// at the end, even when a step fails, so the suite keeps its slides.
// Against `oku-slides serve fixtures/roadmap.json`. Run: just e2e
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { post } = require('./lib/http.cjs');
const { until } = require('./lib/until.cjs');
const FRISE = fs.readFileSync(path.join(__dirname, '../../fixtures/widgets/frise-test.typ'), 'utf8');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';
const SLIDE = 's-alertes';
const ELEMENT = 'e-alertes';
const DATA = 'd-alertes';
const TRIGGER = '.warnings-menu .action-menu-trigger';

const api = (p, req) => post(p, '/api', { tab: 't-1', req });
const apply = async (p, label, ops) => {
  const done = await api(p, { cmd: 'apply', label, merge: null, ops });
  assert.ok(!done.error, JSON.stringify(done));
};
/** `s` without the isolation marks `t()` puts around its string arguments. */
const plain = (s) => (s ?? '').replace(/[⁨⁩]/g, '');

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  try {
    const p = await b.newPage({ viewport: { width: 1600, height: 1000 } });
    const errors = [];
    p.on('pageerror', (e) => errors.push(e.message));
    // What the spec added, removed in `finally`: the slide, then the datas no view shows any more.
    const added = { slide: false, data: [] };
    try {
      await steps(p, added);
    } finally {
      // The data removal runs even when the slide removal throws.
      try {
        if (added.slide) await apply(p, 'retrait', [{ op: 'remove_slide', slide: SLIDE }]);
      } finally {
        if (added.data.length > 0) await apply(p, 'données', added.data.map((data) => ({ op: 'remove_data', data })));
      }
    }
    assert.deepEqual(errors, []);
    console.log('warnings-menu : ok');
  } finally {
    await b.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});

/** The spec's steps; `added` records what they add as they go. */
async function steps(p, added) {
  await p.goto(URL);
  await post(p, '/api/workspace', { cmd: 'activate', tab: 't-1' });

  // A slide with a frise whose steps are bound to ten rows: the list shows 8 of them.
  const set = await api(p, { cmd: 'set_widget', name: 'frise', source: FRISE });
  assert.ok(!set?.error, JSON.stringify(set));
  await apply(p, 'slide', [{ op: 'add_slide', defaults: true, slide: { id: SLIDE, kind: 'essentiel/content', params: { title: 'Alertes' } } }]);
  added.slide = true;
  await apply(p, 'frise', [{
    op: 'add_element', slot: { owner: { slide: SLIDE }, param: 'blocks' }, defaults: true,
    element: { id: ELEMENT, kind: 'deck/frise' },
  }]);
  added.data.push((await api(p, { cmd: 'slide', id: SLIDE })).slide.params.blocks.find((e) => e.id === ELEMENT).params.etapes.data);
  const rows = Array.from({ length: 10 }, (_, i) => ({ id: `r${i}`, cells: [`${2000 + i}`, `Étape ${i}`] }));
  await apply(p, 'données', [{ op: 'add_data', id: DATA, name: 'alertes', table: {
    generation: 'g1', columns: [{ id: 'c0', name: 'date' }, { id: 'c1', name: 'texte' }], rows,
  } }]);
  added.data.push(DATA);
  await apply(p, 'liaison', [{ op: 'bind_data', target: { slide: SLIDE, element: ELEMENT }, param: 'etapes', data: DATA }]);
  let warning;
  await until(p, async () => {
    warning = (await api(p, { cmd: 'snapshot' })).warnings.find((w) => w.element === ELEMENT);
    return !!warning;
  }, 'the cut list raises a warning');
  assert.equal(warning.slide, SLIDE);

  // The first slide shows.
  await p.reload();
  await p.waitForSelector('.stage img');
  await p.click('.thumb >> nth=0');
  await until(p, async () => (await p.locator('.stage img').getAttribute('alt')) === 'Slide 1', 'the first slide shows');

  // The menu lists the warning; choosing it shows the frise's slide with the frise selected.
  const trigger = p.locator(TRIGGER);
  assert.match(await trigger.textContent(), /^\d+ avertissements?$/);
  await trigger.click();
  const entry = p.locator('.warnings-menu [role="menuitem"]').filter({ hasText: warning.text.slice(0, 20) });
  assert.equal(await entry.count(), 1, 'the menu lists the warning');
  assert.equal(plain(await entry.textContent()), `Alertes : ${warning.text}`);
  await entry.click();
  await p.waitForSelector('.warnings-menu [role="menu"]', { state: 'detached' });
  const page = (await api(p, { cmd: 'snapshot' })).slides.find((s) => s.id === SLIDE).page;
  await until(p, async () => (await p.locator('.stage img').getAttribute('alt')) === `Slide ${page}`, "the frise's slide shows");
  const targets = (await api(p, { cmd: 'slide', id: SLIDE })).targets;
  const at = targets.findIndex((t) => t.id === ELEMENT);
  assert.ok(at >= 0, 'the frise is a target of its slide');
  await p.locator('.overlay .target.selected').waitFor();
  assert.equal(await p.locator('.overlay .target').nth(at).getAttribute('aria-selected'), 'true', 'the frise is selected');
  assert.equal(await p.locator('.overlay .target.selected').count(), 1, 'one target selected');
}
