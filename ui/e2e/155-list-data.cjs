// A frise's list is a view on a deck data (fixtures/widgets/frise-test.typ, set by 140-lists.cjs).
// A date edited on the canvas changes the data's row in the Data tab; in the inspector, the list
// under its data header gets a step moved and one added; a second frise bound to the same data
// from that header, a step edited in one shows in both. Both frises are removed at the end.
// Against `oku-slides serve fixtures/roadmap.json`. Run: just e2e (after 150-data-panel.cjs, before
// 160-widgets.cjs: the tab is still in deck mode).
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { post } = require('./lib/http.cjs');
const { until } = require('./lib/until.cjs');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';
const LIST = '.side-body [data-surface-id="deck-data"]';
const SHEET = '.data-pane [data-surface-id="data-sheet"]';
const PANEL = '.inspector [data-surface-id="host-element"]';
const FIRST = 'e2e-frise';
const SECOND = 'e2e-frise-2';

const api = (p, req) => post(p, '/api', { tab: 't-1', req });
const view = (p) => api(p, { cmd: 'slide', id: 's-constat' });
/** The data frise `id` is bound to. */
const dataOf = async (p, id) => (await view(p)).slide.params.blocks.find((e) => e.id === id)?.params.etapes?.data;
/** The components of a surface the session answers for `req`. */
const components = async (p, req) => ((await api(p, req))?.messages ?? []).flatMap((m) => m.updateComponents?.components ?? []);
const dataRows = async (p) => (await components(p, { cmd: 'data_list' })).find((c) => c.component === 'DataList')?.rows ?? [];
/** The first page of data `id`, as the data pane reads it. */
const sheetOf = async (p, id) => (await components(p, { cmd: 'data_sheet', data: id, offset: 0 })).find((c) => c.component === 'DataSheet');
/** Frise `id`'s steps on the canvas: their item ids, in order. */
const steps = async (p, id) => (await view(p)).items.filter((i) => i.owner === id).map((i) => i.item);
/** Frise `id`'s canvas texts of column `column`, in step order. */
const texts = async (p, id, column) =>
  (await view(p)).fields.filter((f) => f.owner === id && f.field.endsWith(`/${column}`)).map((f) => f.text);
const addFrise = async (p, id) => {
  const made = await api(p, {
    cmd: 'apply', label: 'frise', merge: null,
    ops: [{ op: 'add_element', slot: { owner: { slide: 's-constat' }, param: 'blocks' }, element: { id, kind: 'deck/frise' }, defaults: true }],
  });
  assert.ok(!made.error, JSON.stringify(made));
};
/** Selects element `id` of the shown slide on the stage. */
const select = async (p, id) => {
  await until(p, async () => (await view(p)).targets.some((t) => t.id === id), `${id} est une cible`);
  const at = (await view(p)).targets.findIndex((t) => t.id === id);
  await p.locator('.overlay .target').nth(at).click({ position: { x: 4, y: 4 } });
};

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  const p = await b.newPage({ viewport: { width: 2600, height: 1500 } });
  const errors = [];
  p.on('pageerror', (e) => errors.push(e.message));
  await p.goto(URL);
  await post(p, '/api/workspace', { cmd: 'activate', tab: 't-1' });
  await addFrise(p, FIRST);
  const data = await dataOf(p, FIRST);
  assert.equal(typeof data, 'string', 'the frise is bound to a deck data');
  const name = (await dataRows(p)).find((r) => r.id === data).name;
  await p.reload();
  await p.waitForSelector('.stage img');
  const order = (await api(p, { cmd: 'snapshot' })).slides.map((s) => s.id);
  await p.click(`.slide-strip .thumb >> nth=${order.indexOf('s-constat')}`);
  await until(p, async () => (await steps(p, FIRST)).length === 4, 'les quatre étapes par défaut');

  // 1. The first step's date edited on the canvas: the data's row holds it.
  const first = (await steps(p, FIRST))[0];
  const at = (await view(p)).fields.findIndex((f) => f.owner === FIRST && f.field === `etapes/${first}/date`);
  assert.ok(at >= 0, 'the date is a canvas field');
  await p.locator('.fields .field').nth(at).dblclick();
  await p.waitForSelector('.editor .cm-editor.cm-focused');
  await p.keyboard.press('ControlOrMeta+a');
  await p.keyboard.type('1999');
  await p.keyboard.press('ControlOrMeta+Enter');
  await p.waitForSelector('.editor', { state: 'detached' });
  await until(p, async () => (await sheetOf(p, data))?.source.some((r) => r.includes('1999')), "la date n'atteint pas la donnée");

  // 2. The Data tab: the data, one view; opened in the pane, its row shows the date.
  await p.click('.side-rail .data-toggle');
  const row = p.locator(`${LIST} [data-testid="data-row-${name}"]`);
  await row.waitFor({ timeout: 15000 });
  assert.equal(await row.locator('[data-testid="data-row-views"]').textContent(), '1 vue');
  await row.locator('.data-row-name').click();
  const sheet = p.locator(SHEET);
  await until(p, async () => (await sheet.locator('input').evaluateAll((els) => els.map((e) => e.value))).includes('1999'),
    'la feuille ne montre pas 1999');
  await p.locator('.data-pane').getByRole('button', { name: 'Fermer les données', exact: true }).click();
  await p.waitForSelector('.data-pane', { state: 'detached' });
  await p.click('.side-rail .data-toggle');
  await p.waitForSelector(LIST, { state: 'detached' });

  // 3. The inspector: the list under its data header; a step moved down, then one added.
  await select(p, FIRST);
  await p.click('.side-rail .inspector-toggle');
  const panel = p.locator(PANEL);
  await panel.locator('[data-list-data]').waitFor({ timeout: 15000 });
  assert.equal(await panel.locator('[data-list-data-name]').textContent(), name);
  assert.equal(await panel.locator('[data-list-shared]').count(), 0, 'one view: no shared line');
  const before = await steps(p, FIRST);
  await panel.locator('[data-list-handle]').first().focus();
  await p.keyboard.press('Alt+ArrowDown');
  await until(p, async () => (await steps(p, FIRST))[1] === before[0], "l'étape ne descend pas d'un rang");
  await panel.locator('[data-list-add]').click();
  await until(p, async () => (await steps(p, FIRST)).length === 5, "l'étape n'est pas ajoutée");
  await until(p, async () => (await sheetOf(p, data))?.total === 5, "la donnée n'a pas cinq lignes");

  // 4. A second frise, its own data at first, bound to the first's from its data header.
  await addFrise(p, SECOND);
  const own = await dataOf(p, SECOND);
  assert.notEqual(own, data, 'the second frise brings a data of its own');
  await select(p, SECOND);
  await until(p, async () => (await panel.locator('[data-list-data-name]').textContent()) !== name, "l'inspecteur ne montre pas la seconde frise");
  await panel.locator('[data-list-bind] select').selectOption(data);
  await until(p, async () => (await dataOf(p, SECOND)) === data, "la seconde frise n'est pas liée");
  await until(p, async () => (await panel.locator('[data-list-shared]').count()) === 1, 'deux vues : la ligne partagée');
  assert.ok((await panel.locator('[data-list-shared]').textContent()).includes('2 vues'));

  // 5. A step's text edited in the second frise's table: both frises show it.
  const cell = panel.locator('tbody tr').first().locator('[data-col="texte"] input');
  await cell.fill('Partagée');
  await cell.press('Tab');
  await until(p, async () => (await texts(p, FIRST, 'texte'))[0] === 'Partagée', "la première frise ne montre pas l'étape");
  await until(p, async () => (await texts(p, SECOND, 'texte'))[0] === 'Partagée', "la seconde frise ne montre pas l'étape");

  await p.click('.side-rail .inspector-toggle');
  await p.waitForSelector('.inspector', { state: 'detached' });
  const cleared = await api(p, {
    cmd: 'apply', label: 'retrait', merge: null,
    ops: [FIRST, SECOND].map((element) => ({ op: 'remove_element', slide: 's-constat', element })),
  });
  assert.ok(!cleared.error, JSON.stringify(cleared));

  assert.deepEqual(errors, []);
  console.log('list-data : ok');
  await b.close();
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
