// The data canvas end to end, on a deck of its own (a new tab, closed at the end): a manual data
// shown in a table; the canvas opened from the deck tab's menu comes up as the tab right after the
// deck's, active; moved to a new window, shown by a page of its own (`?window=<label>`), it wears
// the deck's theme and is fitted on the data's node. A cell edited in the canvas
// changes the slide's table in the deck window and leaves the canvas viewport where it was. The
// data selected, "New derived data" adds a query node and its edge; a table inserted in the deck
// window shows the derived data, picked in "Which data?"; ⌘Z in the canvas removes the table, from
// the deck window's strip too, and keeps the derived node. A slide node clicked shows its slide in the deck window; the deck's
// history replaces the graph with a notice until it closes; closing the deck tab closes the
// canvas and its window. Against `oku-slides serve` started by `just e2e`.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { post } = require('./lib/http.cjs');
const { until, untilValue } = require('./lib/until.cjs');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';
const INPUT = 'ventes';
const SLIDE = 's-derivee';
const TABLE = 'e2e-canvas-table';

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  const watch = (page) => {
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  };
  watch(p);
  const asked = [];
  p.on('dialog', (d) => {
    asked.push(d.message());
    d.dismiss();
  });
  await p.goto(URL);
  await p.waitForSelector('.stage img');

  // A deck of its own, in a new tab of the page's window.
  const tabs = p.locator('.tab[role="tab"]');
  const before = await tabs.count();
  await p.locator('.tab-new').click();
  await until(p, async () => (await tabs.count()) === before + 1, 'the new deck tab opens');
  await p.waitForSelector('.stage img');
  const start = await post(p, '/api/workspace', { cmd: 'view' });
  const home = start.windows[0];
  const deck = home.active;
  const api = (req) => post(p, '/api', { tab: deck, req });
  const ok = (r) => assert.ok(!r?.error, JSON.stringify(r));

  // A manual data shown in a table on s-1, and an empty content slide for the derived data's table.
  ok(await api({
    cmd: 'apply', label: 'données', merge: null,
    ops: [{ op: 'add_data', name: INPUT, table: { generation: 'g1',
      columns: [{ id: 'c1', name: 'region', type: 'text' }, { id: 'c2', name: 'total', type: 'number' }],
      rows: [{ id: 'r0', cells: ['nord', 1] }, { id: 'r1', cells: ['sud', 2] }] } }],
  }));
  const graph = () => api({ cmd: 'data_graph' });
  const input = (await graph()).data.find((d) => d.name === INPUT);
  assert.equal(input?.kind, 'manual');
  ok(await api({
    cmd: 'apply', label: 'tableau', merge: null,
    ops: [
      { op: 'add_element', slot: { owner: { slide: 's-1' }, param: 'blocks' }, defaults: true,
        element: { id: TABLE, kind: 'base/table', params: { data: { data: input.id } } } },
      { op: 'add_slide', defaults: true, slide: { id: SLIDE, kind: 'essentiel/content', params: { title: 'Dérivée' } } },
    ],
  }));
  const hashOf = async (slide) => (await api({ cmd: 'snapshot' })).slides.find((s) => s.id === slide).hash;
  const elementsOf = async (slide) => (await api({ cmd: 'slide', id: slide })).slide.params.elements ?? [];
  await p.reload();
  await p.waitForSelector('.stage img');
  const order = (await api({ cmd: 'snapshot' })).slides.map((s) => s.id);
  const thumb = (slide) => p.locator('.slide-strip .thumb').nth(order.indexOf(slide));

  // 1. The canvas opened from the deck tab's menu: a tab right after the deck's, in its window, active.
  await tabs.nth(before).click({ button: 'right' });
  await p.getByRole('menuitem', { name: 'Canevas des données', exact: true }).click();
  const opened = await untilValue(p, () => post(p, '/api/workspace', { cmd: 'view' }),
    (v) => v.windows.some((w) => w.tabs.some((x) => x.document?.kind === 'data_canvas')), 'the canvas does not open');
  const here = opened.windows.find((w) => w.label === home.label);
  const at = here.tabs.findIndex((x) => x.id === deck);
  const canvasTab = here.tabs[at + 1]?.id;
  assert.equal(here.tabs[at + 1]?.document?.kind, 'data_canvas', `the canvas follows the deck tab: ${JSON.stringify(here.tabs)}`);
  assert.equal(opened.windows.length, start.windows.length, 'the canvas opens in no new window');
  assert.equal(here.active, canvasTab);
  await p.locator('.react-flow').waitFor({ timeout: 15000 });

  // Moved to a new window, which a page of its own shows, beside the deck's.
  const moved = await post(p, '/api/workspace', { cmd: 'move_tab', tab: canvasTab, window: null, index: null });
  const holder = moved.windows.find((w) => w.tabs.some((x) => x.id === canvasTab));
  assert.notEqual(holder.label, home.label, 'the canvas moved to a window of its own');
  // The deck page shows the deck again, its window now without the canvas.
  await p.reload();
  await tabs.nth(before).click();
  await p.waitForSelector('.slide-strip .thumb img');
  // Opened by the deck page, as the app does: the same browser context, so the pages' link works.
  const [c] = await Promise.all([
    p.context().waitForEvent('page'),
    p.evaluate((u) => void window.open(u, '_blank'), `${URL}?window=${encodeURIComponent(holder.label)}`),
  ]);
  watch(c);
  await c.setViewportSize({ width: 1440, height: 900 });
  // The deck's theme, though no deck shows on that page.
  const bg = (await api({ cmd: 'snapshot' })).appearance.slide.bg;
  await until(c, async () => (await c.evaluate(() => document.documentElement.style.getPropertyValue('--t-bg'))) === bg,
    'the canvas page does not wear the deck theme');

  // Fit view: the data's node and its slide's node, inside the canvas.
  const nodes = c.locator('.react-flow__node-data');
  const slideNodes = c.locator('.react-flow__node-slide');
  await nodes.first().waitFor({ timeout: 15000 });
  assert.equal(await nodes.count(), 1);
  assert.equal(await slideNodes.count(), 1);
  assert.equal(await nodes.locator('.data-node-name').textContent(), INPUT);
  const flow = await c.locator('.react-flow').boundingBox();
  const box = await nodes.first().boundingBox();
  assert.ok(box.x >= flow.x && box.y >= flow.y && box.x + box.width <= flow.x + flow.width && box.y + box.height <= flow.y + flow.height,
    `the node is in view: ${JSON.stringify({ flow, box })}`);

  // 2. A cell edited in the node's sheet: the slide's table changes in the deck window; the canvas
  // viewport stays where it was.
  const viewport = c.locator('.react-flow__viewport');
  const transform = await viewport.getAttribute('style');
  const drawn = await hashOf('s-1');
  const src = await thumb('s-1').locator('img').getAttribute('src');
  const cell = nodes.first().locator('.data-node-sheet [data-testid="cdg-cell-1-1"]');
  await cell.waitFor({ timeout: 15000 });
  await cell.fill('42');
  await cell.press('Tab');
  const sheetOf = async (id) => ((await api({ cmd: 'data_sheet', data: id, offset: 0 }))?.messages ?? [])
    .flatMap((m) => m.updateComponents?.components ?? []).find((x) => x.component === 'DataSheet');
  await until(c, async () => (await sheetOf(input.id))?.source[1]?.[1] === 42, 'the cell does not reach the data');
  await until(p, async () => (await hashOf('s-1')) !== drawn, "the slide's table does not change");
  await until(p, async () => (await thumb('s-1').locator('img').getAttribute('src')) !== src, 'the deck window does not redraw the slide');
  assert.equal(await viewport.getAttribute('style'), transform, 'the canvas viewport moved');

  // 3. The data selected, "New derived data": a query node and the edge reading the input.
  const edges = c.locator('.react-flow__edge');
  assert.equal(await edges.count(), 1, 'one edge: the data to its slide');
  await nodes.first().locator('.data-node-header').click();
  await until(c, async () => (await nodes.first().getAttribute('class')).includes('selected'), 'the node is not selected');
  await c.getByRole('button', { name: 'Nouvelle donnée dérivée', exact: true }).click();
  await until(c, async () => (await nodes.count()) === 2 && (await edges.count()) === 2, 'no derived node and edge');
  const derived = await untilValue(c, async () => (await graph()).data.find((d) => d.kind === 'query'), Boolean, 'no query in the graph');
  assert.deepEqual((await graph()).reads.map((r) => [r.from, r.to]), [[input.id, derived.id]]);
  const query = nodes.filter({ has: c.locator('.data-node-name', { hasText: new RegExp(`^${derived.name}$`) }) });
  await query.locator('.data-query-sql').waitFor({ timeout: 15000 });
  assert.match(await query.locator('.data-query-sql').inputValue(), new RegExp(`FROM ${INPUT}`));

  // 4. In the deck window, a table inserted on the empty slide, its data picked: the derived one.
  await thumb(SLIDE).click();
  await until(p, async () => (await thumb(SLIDE).getAttribute('aria-current')) === 'true', 'the slide is not shown');
  const add = p.getByRole('button', { name: 'Ajouter sur la slide' });
  await until(p, async () => add.isEnabled(), 'the add button stays disabled');
  await add.click();
  const picker = p.getByRole('dialog', { name: 'Ajouter sur la slide' });
  await picker.waitFor();
  await p.waitForSelector('.widget-picker[data-armed]');
  await picker.getByRole('option').filter({ has: p.locator('.card-name', { hasText: /^Tableau$/ }) }).click();
  const which = p.getByRole('dialog', { name: 'Quelles données ?' });
  await which.waitFor({ timeout: 15000 });
  const picks = which.locator('button.data-pick');
  assert.equal(await picks.first().textContent(), 'Nouvelles données', '"New data" comes first');
  assert.equal(await picks.count(), 3);
  await p.waitForSelector('.data-picker[data-armed]');
  const empty = await hashOf(SLIDE);
  const blank = await thumb(SLIDE).locator('img').getAttribute('src');
  await picks.filter({ has: p.locator('.data-pick-name', { hasText: new RegExp(`^${derived.name}$`) }) }).click();
  await which.waitFor({ state: 'detached' });
  const tableOf = async () => (await elementsOf(SLIDE)).find((e) => e.kind === 'base/table');
  const inserted = await untilValue(p, tableOf, Boolean, 'no table on the slide');
  assert.equal(inserted.params.data.data, derived.id, 'the table shows the derived data');
  await until(p, async () => (await hashOf(SLIDE)) !== empty, 'the slide is not drawn again with the table');
  await until(p, async () => (await thumb(SLIDE).locator('img').getAttribute('src')) !== blank, 'the deck window does not redraw the slide');
  assert.equal((await graph()).data.length, 2, 'the pick copies no data');
  await until(c, async () => (await slideNodes.count()) === 2, 'the canvas does not show the new slide');

  // 5. ⌘Z in the canvas, out of any editor: the table goes, the derived node stays, and the deck
  // window, another page, draws the slide without it again (its strip, not only the API).
  await c.locator('.react-flow__pane').click({ position: { x: 8, y: 8 } });
  await c.keyboard.press('ControlOrMeta+z');
  await until(p, async () => (await tableOf()) === undefined, 'the table stays after undo');
  await until(p, async () => (await thumb(SLIDE).locator('img').getAttribute('src')) === blank, 'the deck window keeps the table after undo');
  await until(c, async () => (await slideNodes.count()) === 1, 'the canvas keeps the removed view');
  assert.equal(await nodes.count(), 2, 'the derived node stays');

  // 6. The slide node clicked: the deck window shows that slide.
  await slideNodes.first().locator('.slide-node').click();
  await until(p, async () => (await thumb('s-1').getAttribute('aria-current')) === 'true', 'the deck window does not show the slide');

  // 7. History open on the deck: the canvas shows its notice; closed, the graph comes back.
  await p.getByRole('button', { name: "Afficher l'historique", exact: true }).click();
  await p.waitForSelector('.history-bar');
  const notice = c.getByRole('status').filter({ hasText: 'historique' });
  await notice.waitFor({ timeout: 15000 });
  assert.equal(await c.locator('.react-flow').count(), 0, 'the graph hides while the deck shows its history');
  await p.locator('.history-bar').getByRole('button', { name: "Fermer l'historique", exact: true }).click();
  await p.waitForSelector('.history-bar', { state: 'detached' });
  await notice.waitFor({ state: 'detached', timeout: 15000 });
  await until(c, async () => (await nodes.count()) === 2, 'the graph does not come back');

  // 8. The deck tab closed: the canvas tab and its window close with it, nothing asked.
  await tabs.nth(before).locator('.tab-close').click();
  await until(p, async () => (await tabs.count()) === before, 'the deck tab does not close');
  const after = await untilValue(p, () => post(p, '/api/workspace', { cmd: 'view' }),
    (v) => !v.windows.some((w) => w.label === holder.label), 'the canvas window stays');
  const left = after.windows.flatMap((w) => w.tabs).map((x) => x.id);
  assert.ok(!left.includes(deck) && !left.includes(canvasTab), `tabs left: ${left}`);
  await until(c, async () => (await c.locator('.react-flow').count()) === 0, 'the canvas page still shows the graph');
  assert.deepEqual(asked, []);

  assert.deepEqual(errors, []);
  console.log('data-canvas: ok');
  await b.close();
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
