// A theme library behind its built-in (t-2170): its current Papier is an older shipped version, so
// the theme section of "Packs du deck" says a newer built-in ships, and hides "Utiliser la mienne".
// "Garder la mienne" hides the note, also after a reload; once `kept-builtin` names an older
// release, as after an app update, the note is back and "Prendre l'intégrée" makes the built-in
// current again. Runs on its own server, seeded before it starts.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } = require('node:fs');
const path = require('node:path');
const { ROOT, freePort, startServer } = require('./lib/ownServer.cjs');
const { until } = require('./lib/until.cjs');
const { openPacksPopover } = require('./lib/atelier.cjs');

const PAPIER = '2a7d4c91-5e3b-4f08-b6a1-8c9e0d1f2a31';
/** The Papier shipped before the current built-in, kept in `fixtures/themes`. */
const OLD = 'e4c6fb6b9cec4827f5a20ecc92f8ee41f6ef5571acee41bf4204f861c78ab8b9';
const PANEL = '[data-surface-id="host-packs"]';
/** The built-in Papier: the last `papier` line of the shipped history. */
const BUILTIN = readFileSync(path.join(ROOT, 'typst', 'oku-slides', 'themes', 'versions.txt'), 'utf8')
  .trim()
  .split('\n')
  .filter((l) => l.startsWith('papier '))
  .at(-1)
  .slice('papier '.length);

/** Seeds `<dir>/data` with the old Papier as the theme library's current version. */
const seed = (dir) => {
  const theme = path.join(dir, 'data', 'themes', PAPIER);
  const version = path.join(theme, 'versions', OLD);
  mkdirSync(version, { recursive: true });
  cpSync(path.join(ROOT, 'fixtures', 'themes', 'papier-e4c6fb6b.json'), path.join(version, 'theme.json'));
  writeFileSync(path.join(theme, 'current'), `sha256:${OLD}`);
};

(async () => {
  const b = await chromium.launch({ channel: process.env.E2E_CHANNEL });
  const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  p.on('pageerror', (e) => errors.push(e.message));
  let own;
  try {
    own = await startServer(p, await freePort(), seed);
    const theme = path.join(own.dir, 'data', 'themes', PAPIER);
    const current = () => readFileSync(path.join(theme, 'current'), 'utf8').trim();
    const part = (id) => p.locator(`${PANEL} [data-component-id="${id}"]`);
    const note = part('theme-builtin-newer');
    const openPanel = async () => {
      await p.goto(own.url);
      await openPacksPopover(p);
      await part('theme-pick').waitFor();
    };

    await openPanel();
    await note.waitFor();
    assert.equal(await part('theme-update').count(), 0, 'Utiliser la mienne proposé avant la réponse');
    await part('theme-keep-mine').click();
    await note.waitFor({ state: 'detached' });
    assert.equal(readFileSync(path.join(theme, 'kept-builtin'), 'utf8').trim(), `sha256:${BUILTIN}`);
    assert.equal(current(), `sha256:${OLD}`);
    await openPanel();
    assert.equal(await note.count(), 0, 'la note revient après Garder la mienne');

    // The next release: the kept built-in is an older one.
    writeFileSync(path.join(theme, 'kept-builtin'), `sha256:${OLD}`);
    await openPanel();
    await note.waitFor();
    await part('theme-follow-builtin').click();
    await note.waitFor({ state: 'detached' });
    await until(p, () => current() === `sha256:${BUILTIN}`, 'la bibliothèque ne suit pas le Papier intégré');
    assert.ok(existsSync(path.join(theme, 'versions', OLD)), 'Prendre l\'intégrée a supprimé la version locale');
    assert.deepEqual(errors, []);
    console.log('486-theme-builtin-behind : ok');
  } finally {
    own?.stop();
    await b.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
