// A query data in the side panel's Data tab (surface `deck-data`) and the data pane (`data-sheet`):
// a manual data added, a query added from the tab, its SQL written over that data and applied, its
// result shown read-only; a chart over the query, selected: its data pane (`host-data`) keeps its
// settings, a series color changed there, and shows the query's result and SQL read-only; a cell
// of the input edited in its own sheet, opened from that pane's input link: the query's result,
// the chart's pane and the chart change. The chart is then bound to the manual data and made a
// waterfall: a role color and a color on its last row are picked in the pane and read back on the
// bar rects, undone, and the chart made a bar chart again (no `waterfall` left). The data and the
// chart are removed at the end. Against `oku-slides serve fixtures/roadmap.json`. Run: just e2e
// (after 150-data-panel.cjs, before 160-widgets.cjs: the tab is still in deck mode).
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { post } = require('./lib/http.cjs');
const { until, untilValue } = require('./lib/until.cjs');
const { stageSvg } = require('./lib/stage.cjs');
const URL = process.env.E2E_URL ?? 'http://127.0.0.1:4870/';
const LIST = '.side-body [data-surface-id="deck-data"]';
const SHEET = '.data-pane [data-surface-id="data-sheet"]';
const DATA = '.data-pane [data-surface-id="host-data"]';
const CHART = 'e2e-query-chart';
const INPUT = 'e2e_ventes';
const SQL = `SELECT a, b FROM ${INPUT} WHERE b > 0`;

const api = (p, req) => post(p, '/api', { tab: 't-1', req });
/** The components of a surface the session answers for `req`. */
const components = async (p, req) => ((await api(p, req))?.messages ?? []).flatMap((m) => m.updateComponents?.components ?? []);
/** The deck's data rows, as the Data tab lists them. */
const dataRows = async (p) => (await components(p, { cmd: 'data_list' })).find((c) => c.component === 'DataList')?.rows ?? [];
/** The `DataSheet` of data `id` from its first row. */
const sheetOf = async (p, id) => (await components(p, { cmd: 'data_sheet', data: id, offset: 0 })).find((c) => c.component === 'DataSheet');
/** The `ChartData` of the chart's data pane. */
const paneData = async (p) => (await components(p, { cmd: 'data_panel', slide: 's-constat', element: CHART }))
  .find((c) => c.component === 'ChartData');
/** The page hash of slide s-constat: it changes when its chart's rows do. */
const hash = async (p) => (await api(p, { cmd: 'snapshot' })).slides.find((s) => s.id === 's-constat').hash;

/** The fills (lowercase `#rrggbb`) of the `rows` bar rects of the chart drawn on the stage, in row order:
 *  the slide may hold other charts, left by earlier specs; `[]` while none draws that many bars. */
const barFills = async (p, rows) => {
  const images = [...(await stageSvg(p)).matchAll(/href="data:image\/svg\+xml;base64,([^"]+)"/g)];
  const charts = images.map(([, base64]) => Buffer.from(base64, 'base64').toString());
  const fills = charts.map((c) => [...c.matchAll(/<rect\b[^>]*\sfill="(#[0-9a-fA-F]{6})"[^>]*\sdata-category=/g)].map((m) => m[1].toLowerCase()));
  return fills.find((f) => f.length === rows) ?? [];
};

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  const p = await b.newPage({ viewport: { width: 1600, height: 1000 } });
  const errors = [];
  p.on('pageerror', (e) => errors.push(e.message));
  await p.goto(URL);
  await post(p, '/api/workspace', { cmd: 'activate', tab: 't-1' });
  await p.waitForSelector('.stage img');

  // 1. A manual data: `a` text, `b` number; one row above zero.
  const added = await api(p, {
    cmd: 'apply', label: 'données', merge: null,
    ops: [{ op: 'add_data', name: INPUT, table: { generation: 'g1',
      columns: [{ id: 'c1', name: 'a', type: 'text' }, { id: 'c2', name: 'b', type: 'number' }],
      rows: [{ id: 'r0', cells: ['x', 1] }, { id: 'r1', cells: ['y', -1] }] } }],
  });
  assert.ok(!added.error, JSON.stringify(added));
  const input = (await dataRows(p)).find((r) => r.name === INPUT);
  assert.equal(input?.kind, 'manual');

  // 2. A query added from the Data tab: listed as a query, with its state.
  const before = (await dataRows(p)).map((r) => r.id);
  await p.click('.side-rail .data-toggle');
  await p.locator(LIST).getByRole('button', { name: 'Ajouter une requête', exact: true }).click();
  let query;
  await until(p, async () => (query = (await dataRows(p)).find((r) => !before.includes(r.id))), "aucune requête n'est ajoutée");
  assert.equal(query.kind, 'query');
  const row = p.locator(`${LIST} [data-testid="data-row-${query.name}"]`);
  await row.locator('.data-row-state').waitFor({ timeout: 15000 });

  // 3. Its sheet: the SQL written over the manual data and applied; its result, read-only.
  await row.locator('.data-row-name').click();
  const sheet = p.locator(SHEET);
  await sheet.locator('.data-query-sql').fill(SQL);
  await sheet.locator('.data-query-apply').click();
  await until(p, async () => {
    const s = await sheetOf(p, query.id);
    return s?.query?.sql === SQL && s.query.state === 'ready' && s.total === 1;
  }, "la requête n'est pas appliquée");
  await until(p, async () => (await sheet.locator('.data-query-result tbody tr').count()) === 1, "le résultat ne s'affiche pas");
  assert.equal(await sheet.locator('.data-query-result input, .data-query-result select').count(), 0, 'the result is read-only');
  assert.equal((await sheet.locator('.data-query-input').textContent()), INPUT, 'the query links its input');

  // 4. A chart over the query.
  const made = await api(p, {
    cmd: 'apply', label: 'graphique', merge: null,
    ops: [{
      op: 'add_element', slot: { owner: { slide: 's-constat' }, param: 'blocks' }, defaults: true,
      element: { id: CHART, kind: 'base/chart', params: { option: {
        data: query.id, xAxis: { type: 'category' }, series: [{ type: 'bar' }],
      } } },
    }],
  });
  assert.ok(!made.error, JSON.stringify(made));

  // 5. The chart selected (the page reloaded to show it), its data from the inspector: its
  // settings, and the query's result and SQL, read-only.
  await p.reload();
  await p.waitForSelector('.stage img');
  const order = (await api(p, { cmd: 'snapshot' })).slides.map((s) => s.id);
  await p.click(`.slide-strip .thumb >> nth=${order.indexOf('s-constat')}`);
  await until(p, async () => (await api(p, { cmd: 'slide', id: 's-constat' })).targets.some((t) => t.id === CHART), 'le graphique est une cible');
  const at = (await api(p, { cmd: 'slide', id: 's-constat' })).targets.findIndex((t) => t.id === CHART);
  await p.locator('.overlay .target').nth(at).click({ position: { x: 4, y: 4 } });
  await p.click('.side-rail .inspector-toggle');
  await p.locator('.inspector').getByRole('button', { name: 'Données', exact: true }).click();
  const pane = p.locator(DATA);
  await until(p, async () => (await pane.locator('.data-query-result tbody tr').count()) === 1, "le panneau du graphique ne montre pas le résultat");
  const result = pane.locator('.data-query-result, .data-query');
  assert.equal(await result.locator('input, select, .data-query-apply').count(), 0, 'the result is read-only');
  assert.equal(await pane.locator('.data-query-sql').inputValue(), SQL);
  assert.equal(await pane.locator('.data-query-sql').getAttribute('readonly'), '');
  assert.equal(await pane.locator('.data-pick').count(), 1, 'the pane keeps the view settings');

  // 6. A series color picked in the pane: a view setting, applied to the chart over the query.
  const palette = (await paneData(p)).palette;
  await pane.locator('.series-chip').first().click();
  await pane.locator('.swatches .swatch').nth(2).click();
  await until(p, async () => (await paneData(p))?.series[0]?.color === palette[1], "la couleur de la série ne s'applique pas");
  const drawn = await hash(p);

  // 7. The input opened from the pane's link, its cell (row 2, b) set above zero: the query's
  // result gains the row, the chart's pane shows it and the chart redraws.
  await pane.locator('.data-query-input').click();
  const cell = sheet.locator('[data-testid="cdg-cell-2-1"]');
  await cell.waitFor({ timeout: 15000 });
  await cell.fill('5');
  await cell.press('Tab');
  await until(p, async () => (await sheetOf(p, query.id))?.total === 2, "le résultat de la requête ne change pas");
  await until(p, async () => (await paneData(p))?.source.length === 3, 'le panneau du graphique ne change pas');
  await until(p, async () => (await hash(p)) !== drawn, 'le graphique sur la requête ne change pas');

  // 8. The chart bound to the manual data and made a waterfall: its role colors and its rows' colors.
  // The input's sheet replaced the chart's pane: closed, the pane is opened again from the inspector.
  await p.locator('.data-pane').getByRole('button', { name: 'Fermer les données', exact: true }).click();
  await p.waitForSelector('.data-pane', { state: 'detached' });
  await p.locator('.inspector').getByRole('button', { name: 'Données', exact: true }).click();
  await pane.locator('.data-pick select').selectOption(input.id);
  await until(p, async () => (await paneData(p))?.query === undefined && (await paneData(p))?.data.id === input.id, "le graphique n'est pas lié aux données manuelles");
  await pane.getByRole('button', { name: 'Cascade', exact: true }).click();
  let waterfall;
  await until(p, async () => (waterfall = await paneData(p))?.kind === 'waterfall', "le graphique n'est pas une cascade");
  assert.deepEqual(waterfall.series.map((s) => s.name), ['Hausses', 'Baisses', 'Totaux']);
  assert.equal(waterfall.row_colors.length, waterfall.row_ids.length);
  assert.ok(waterfall.palette.length >= 3, 'the theme palette holds three colors');
  const last = waterfall.row_ids.at(-1);
  const rows = waterfall.row_ids.length;
  // The first and last rows are rises (a positive value, not a total): the "Hausses" color applies to them.
  for (const row of [waterfall.source[1], waterfall.source.at(-1)]) assert.ok(row[1] > 0 && row[2] === false, `a rise expected: ${JSON.stringify(row)}`);
  // The bars before any pick: the automatic colors, once the waterfall is drawn (not the bar chart before it).
  const automatic = waterfall.row_colors.map((c) => c.auto.toLowerCase());
  const original = await untilValue(p, () => barFills(p, rows), (f) => f.join() === automatic.join(), 'les barres ne prennent pas les couleurs automatiques');

  // A role color, the first of the palette that is not the bars' own: its bars take it.
  // Swatch and menu entry `k + 1` is palette color `k`: entry 0 is Automatic.
  const roleAt = waterfall.palette.findIndex((c) => c !== original[0]);
  const role = waterfall.palette[roleAt];
  await pane.getByRole('button', { name: /^Couleur de \W*Hausses\W*$/ }).click();
  await pane.locator('.swatches .swatch').nth(roleAt + 1).click();
  await untilValue(p, () => barFills(p, rows), (f) => f[0] === role, 'la couleur des hausses ne change pas la barre');
  assert.equal((await paneData(p)).series[0].color, role);

  // A row color on the last row: the menu lies in the viewport and the bar takes the pick.
  const swatch = pane.getByTestId(`cdg-color-${last}`).getByRole('button');
  await swatch.scrollIntoViewIfNeeded();
  await swatch.click();
  const menu = p.getByRole('menu');
  await menu.waitFor();
  const box = await menu.boundingBox();
  const view = p.viewportSize();
  assert.ok(box.x >= 0 && box.y >= 0 && box.x + box.width <= view.width && box.y + box.height <= view.height, `the color menu leaves the window: ${JSON.stringify(box)}`);
  // The row's pick differs from its fill before (the role's) and from the original.
  const pickAt = waterfall.palette.findIndex((c) => c !== role && c !== original.at(-1));
  const pick = waterfall.palette[pickAt];
  assert.equal(await menu.getByRole('menuitem').count(), waterfall.palette.length + 1);
  // A second click on the open button closes the menu, which is opened again.
  await swatch.click();
  await menu.waitFor({ state: 'detached' });
  await swatch.click();
  await menu.waitFor();
  await menu.getByRole('menuitem').nth(pickAt + 1).click();
  await menu.waitFor({ state: 'detached' });
  await untilValue(p, () => barFills(p, rows), (f) => f.at(-1) === pick, 'la couleur de la ligne ne change pas la barre');
  assert.equal((await paneData(p)).row_colors.at(-1).color, pick);

  // Undone one gesture at a time, from the toolbar: the row's color, then the role's.
  const undo = p.locator('[aria-label^="Annuler"]');
  assert.match(await undo.getAttribute('aria-label'), /Colorer une barre/);
  await undo.click();
  await untilValue(p, () => barFills(p, rows), (f) => f.at(-1) === role, 'la couleur de la ligne reste après annulation');
  await undo.click();
  assert.deepEqual(await untilValue(p, () => barFills(p, rows), (f) => f.at(-1) === original.at(-1), 'la couleur du rôle reste après annulation'), original);

  // Back to a bar chart: no waterfall left.
  await pane.getByRole('button', { name: 'Barres', exact: true }).click();
  await until(p, async () => (await paneData(p))?.kind === 'bar' && (await paneData(p)).row_colors === undefined, 'le graphique reste une cascade');

  // The pane and the inspector closed, the chart and both data removed, the Data tab folded.
  await p.locator('.data-pane').getByRole('button', { name: 'Fermer les données', exact: true }).click();
  await p.waitForSelector('.data-pane', { state: 'detached' });
  await p.click('.side-rail .inspector-toggle');
  await p.waitForSelector('.inspector', { state: 'detached' });
  const removed = await api(p, { cmd: 'apply', label: 'retrait', merge: null, ops: [{ op: 'remove_element', slide: 's-constat', element: CHART }] });
  assert.ok(!removed.error, JSON.stringify(removed));
  for (const data of [query.id, input.id]) {
    const gone = await api(p, { cmd: 'data_action', action: { action: 'remove', data } });
    assert.ok(!gone.error, JSON.stringify(gone));
  }
  await until(p, async () => !(await dataRows(p)).some((r) => r.id === query.id || r.id === input.id), 'les données restent');
  await p.click('.side-rail .data-toggle');
  await p.waitForSelector(LIST, { state: 'detached' });

  assert.deepEqual(errors, []);
  console.log('derived-data : ok');
  await b.close();
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
