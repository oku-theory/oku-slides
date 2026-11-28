// Tags in the side panel's Data tab (surface `deck-data`): the deck tagged from the tab, a cell
// edited since, a query reading the data `AT (VERSION => PREVIOUS)` shows the difference; the tag's
// removal, confirmed, is refused while the query reads it, then done once the query is gone. The
// history bar marks the tagged version. The data are removed at the end. Against
// `oku-slides serve fixtures/roadmap.json`. Run: just e2e (after 151-derived-data.cjs, before
// 160-widgets.cjs: the tab is still in deck mode).
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { post } = require('./lib/http.cjs');
const { until } = require('./lib/until.cjs');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';
const LIST = '.side-body [data-surface-id="deck-data"]';
const SHEET = '.data-pane [data-surface-id="data-sheet"]';
const INPUT = 'e2e_tagged';
const TAG = 'e2e-Q1';
const SQL = `SELECT n.a, n.b - o.b AS d FROM ${INPUT} AS n JOIN ${INPUT} AT (VERSION => PREVIOUS) AS o ON n.a = o.a WHERE n.b <> o.b`;

const api = (p, req) => post(p, '/api', { tab: 't-1', req });
/** The components of a surface the session answers for `req`. */
const components = async (p, req) => ((await api(p, req))?.messages ?? []).flatMap((m) => m.updateComponents?.components ?? []);
const listed = async (p) => components(p, { cmd: 'data_list' });
/** The deck's data rows and its tags, as the Data tab lists them. */
const dataRows = async (p) => (await listed(p)).find((c) => c.component === 'DataList')?.rows ?? [];
const tagRows = async (p) => (await listed(p)).find((c) => c.component === 'TagList')?.rows ?? [];
/** The `DataSheet` of data `id` from its first row. */
const sheetOf = async (p, id) => (await components(p, { cmd: 'data_sheet', data: id, offset: 0 })).find((c) => c.component === 'DataSheet');

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  const p = await b.newPage({ viewport: { width: 1600, height: 1000 } });
  const errors = [];
  p.on('pageerror', (e) => errors.push(e.message));
  await p.goto(URL);
  await post(p, '/api/workspace', { cmd: 'activate', tab: 't-1' });
  await p.waitForSelector('.stage img');

  // 1. A manual data: `a` text, `b` number.
  const added = await api(p, {
    cmd: 'apply', label: 'données', merge: null,
    ops: [{ op: 'add_data', name: INPUT, table: { generation: 'g1',
      columns: [{ id: 'c1', name: 'a', type: 'text' }, { id: 'c2', name: 'b', type: 'number' }],
      rows: [{ id: 'r0', cells: ['x', 1] }, { id: 'r1', cells: ['y', 2] }] } }],
  });
  assert.ok(!added.error, JSON.stringify(added));
  const input = (await dataRows(p)).find((r) => r.name === INPUT);
  assert.ok(input, 'the data is listed');

  // 2. The deck tagged from the Data tab: the tag is listed, and `PREVIOUS` reads it.
  await p.click('.side-rail .data-toggle');
  const list = p.locator(LIST);
  await list.locator('.tag-list-name').fill(TAG);
  await list.locator('.tag-list-add').click();
  const row = list.locator(`[data-testid="tag-row-${TAG}"]`);
  await row.waitFor({ timeout: 15000 });
  assert.equal(await list.locator('.tag-list-name').inputValue(), '', 'the field is emptied');
  const tag = (await tagRows(p)).find((t) => t.name === TAG);
  assert.ok(tag?.readable, JSON.stringify(tag));

  // 3. A cell edited since the tag, in the data's sheet: `y` from 2 to 7.
  await list.locator(`[data-testid="data-row-${INPUT}"] .data-row-name`).click();
  const sheet = p.locator(SHEET);
  const cell = sheet.locator('[data-testid="cdg-cell-2-1"]');
  await cell.waitFor({ timeout: 15000 });
  await cell.fill('7');
  await cell.press('Tab');
  await until(p, async () => (await sheetOf(p, input.id))?.source?.[2]?.[1] === 7, "la cellule n'est pas modifiée");

  // 4. A query over the data and its state at `PREVIOUS`: the edited row, by how much it changed.
  const before = (await dataRows(p)).map((r) => r.id);
  await list.getByRole('button', { name: 'Ajouter une requête', exact: true }).click();
  let query;
  await until(p, async () => (query = (await dataRows(p)).find((r) => !before.includes(r.id))), "aucune requête n'est ajoutée");
  await list.locator(`[data-testid="data-row-${query.name}"] .data-row-name`).click();
  await sheet.locator('.data-query-sql').fill(SQL);
  await sheet.locator('.data-query-apply').click();
  await until(p, async () => {
    const s = await sheetOf(p, query.id);
    return s?.query?.sql === SQL && s.query.state === 'ready' && s.total === 1;
  }, "la requête sur PREVIOUS n'est pas prête");
  const result = sheet.locator('.data-query-result tbody tr');
  await until(p, async () => (await result.count()) === 1, "le résultat ne s'affiche pas");
  assert.deepEqual(await result.first().locator('td').allInnerTexts(), ['y', '5'], 'PREVIOUS shows the difference');

  // 5. The history bar (opened, the page reloaded to show it) marks the tagged version.
  await p.locator('.data-pane').getByRole('button', { name: 'Fermer les données', exact: true }).click();
  await p.waitForSelector('.data-pane', { state: 'detached' });
  const opened = await api(p, { cmd: 'history_open' });
  assert.ok(!opened.error, JSON.stringify(opened));
  const versions = await api(p, { cmd: 'history_versions' });
  assert.ok(Array.isArray(versions) && versions.some((v) => v.tags?.includes(TAG)), 'a version carries the tag');
  await p.reload();
  await p.waitForSelector('.history-bar .history-mark.tag');
  await p.locator('.history-bar').getByRole('button', { name: "Fermer l'historique", exact: true }).click();
  await p.waitForSelector('.history-bar', { state: 'detached' });
  if (!(await list.isVisible())) await p.click('.side-rail .data-toggle');
  await list.waitFor();

  // 6. The tag's removal, confirmed: refused while the query reads it; the tag stays.
  await row.locator('.tag-row-remove').click();
  const dialog = p.locator('.confirm-dialog');
  assert.equal(await dialog.locator('.confirm-ok').innerText(), 'Supprimer', 'the danger button names its verb');
  await p.waitForSelector('.confirm-dialog[data-armed]'); // clicks are ignored until then
  await dialog.locator('.confirm-ok').click();
  const toast = p.locator('.toast.error');
  await toast.waitFor({ timeout: 15000 });
  assert.match(await toast.innerText(), new RegExp(TAG), 'the refusal names the tag');
  assert.ok((await tagRows(p)).some((t) => t.id === tag.id), 'the tag stays');

  // 7. The query removed, the tag can go.
  const gone = await api(p, { cmd: 'data_action', action: { action: 'remove', data: query.id } });
  assert.ok(!gone.error, JSON.stringify(gone));
  await row.locator('.tag-row-remove').click();
  await p.waitForSelector('.confirm-dialog[data-armed]');
  await dialog.locator('.confirm-ok').click();
  await row.waitFor({ state: 'detached', timeout: 15000 });
  assert.ok(!(await tagRows(p)).some((t) => t.id === tag.id), 'the tag is removed');

  // The data removed, the Data tab folded.
  const dropped = await api(p, { cmd: 'data_action', action: { action: 'remove', data: input.id } });
  assert.ok(!dropped.error, JSON.stringify(dropped));
  await until(p, async () => !(await dataRows(p)).some((r) => r.id === input.id), 'la donnée reste');
  await p.click('.side-rail .data-toggle');
  await p.waitForSelector(LIST, { state: 'detached' });

  assert.deepEqual(errors, []);
  console.log('tags : ok');
  await b.close();
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
