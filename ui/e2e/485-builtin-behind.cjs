// A library behind its built-in (t-2162): its current `base` is an older shipped version, so the
// "Packs du deck" card says a newer built-in ships. "Garder la mienne" hides the note, also after a
// reload (`kept-builtin` names this release only); once `kept-builtin` names an older release, as
// after an app update, the note is back and "Prendre l'intégrée" makes the built-in current again.
// Runs on its own server, seeded before it starts.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } = require('node:fs');
const path = require('node:path');
const { ROOT, freePort, startServer } = require('./lib/ownServer.cjs');
const { until } = require('./lib/until.cjs');
const { openPacksPopover } = require('./lib/atelier.cjs');

const BASE = '3b1f6c2e-5a4d-4e8b-9c71-0d2e4f6a8b13';
/** The `base` shipped before the current built-in, with its files in `fixtures/packs`. */
const OLD = '100fe5ab1f9fe27d63919760b3030e15898388bc68b6d68f8083734f6276a7a9';
const PANEL = '[data-surface-id="host-packs"]';
/** The built-in `base`: the last line of its shipped history. */
const BUILTIN = readFileSync(path.join(ROOT, 'typst', 'oku-slides', 'packs', 'base', 'versions.txt'), 'utf8')
  .trim()
  .split('\n')
  .at(-1);

/** Seeds `<dir>/data` with the old `base` as the library's current version. */
const seed = (dir) => {
  const pack = path.join(dir, 'data', 'widgets', BASE);
  mkdirSync(path.join(pack, 'versions'), { recursive: true });
  cpSync(path.join(ROOT, 'fixtures', 'packs', 'base-100fe5ab'), path.join(pack, 'versions', OLD), {
    recursive: true,
    filter: (src) => path.basename(src) !== 'README.md',
  });
  writeFileSync(path.join(pack, 'current'), `sha256:${OLD}`);
};

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  p.on('pageerror', (e) => errors.push(e.message));
  let own;
  try {
    own = await startServer(p, await freePort(), seed);
    const pack = path.join(own.dir, 'data', 'widgets', BASE);
    const current = () => readFileSync(path.join(pack, 'current'), 'utf8').trim();
    const part = (id) => p.locator(`${PANEL} [data-component-id="${id}"]`);
    const note = part('widgets/base/builtin-newer');
    const openPanel = async () => {
      await p.goto(own.url);
      await openPacksPopover(p);
      await part('theme-pick').waitFor();
    };

    await openPanel();
    await note.waitFor();
    assert.equal(await part('widgets/base/use-mine').count(), 0, 'Utiliser la mienne proposé avant la réponse');
    await part('widgets/base/keep-mine').click();
    await note.waitFor({ state: 'detached' });
    assert.equal(readFileSync(path.join(pack, 'kept-builtin'), 'utf8').trim(), `sha256:${BUILTIN}`);
    assert.equal(current(), `sha256:${OLD}`);
    await openPanel();
    assert.equal(await note.count(), 0, 'la note revient après Garder la mienne');

    // The next release: the kept built-in is an older one.
    writeFileSync(path.join(pack, 'kept-builtin'), `sha256:${OLD}`);
    await openPanel();
    await note.waitFor();
    await part('widgets/base/follow-builtin').click();
    await note.waitFor({ state: 'detached' });
    await until(p, () => current() === `sha256:${BUILTIN}`, 'la bibliothèque ne suit pas la base intégrée');
    assert.ok(existsSync(path.join(pack, 'versions', OLD)), 'Prendre l\'intégrée a supprimé la version locale');
    assert.deepEqual(errors, []);
    console.log('485-builtin-behind : ok');
  } finally {
    own?.stop();
    await b.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
