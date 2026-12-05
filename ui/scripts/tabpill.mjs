// A tab pointed at shows a pill, not a tab (card 868), by the boxes and the styles the page computes.
//
//   DAEMON=../target/debug/factory node scripts/tabpill.mjs [out-dir]
//
// In the window's row of tabs, a tab that is not the one shown, pointed at, has no ground of its own: a rounded pill
// is drawn inside it (its `::before`), inset from each of its edges, in a grey, behind its mark and its name, which
// stand where they stood. The tab shown is as it was: the page's ground, lifted, its feet flaring into the page, and
// so it stays when it is pointed at. A table's view tabs the same: the one not chosen, pointed at, a pill inside it and
// no ground; the chosen one its line under it and nothing behind it. A page's drawer's tabs (Details, Comments, History)
// draw nothing behind them as they are pointed at, no ground and no pill, their words only brightening. In the dark and
// in the light (SCHEME). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tabpill-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const NOTES = blueprint({
  name: 'notes',
  description: 'A table with two views.',
  holds: ['projects', 'records'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true } }, views: { rows: { kind: 'table' }, newest: { kind: 'list' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, NOTES);
  await cli('apply', 'notes', '--project', 'shop');
  await cli('record', 'add', 'shop', 'notes', 'title=First');
  await cli('page', 'make', '--discussion', 'Palette', '--body', 'A paragraph.', '--json');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/shop/notes`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.view .view-tabs-list [role="tab"]').nth(1).waitFor();

  /** A tab's own ground and its `::before` (the pill, where it is one), measured in place, once nothing is on its way. */
  const drawn = (tab) =>
    tab.evaluate((one) => {
      one.getAnimations({ subtree: true }).forEach((going) => going.finish());
      const own = getComputedStyle(one);
      const pill = getComputedStyle(one, '::before');
      const box = one.getBoundingClientRect();
      const px = (said) => parseFloat(said) || 0;
      const words = one.querySelector('.truncate, .tab-named') ?? one;
      const said = words.getBoundingClientRect();
      return {
        ground: own.backgroundColor,
        pill: pill.content !== 'none' && pill.content !== 'normal' ? pill.backgroundColor : null,
        inset: [px(pill.top), px(pill.right), px(pill.bottom), px(pill.left)],
        round: px(pill.borderTopLeftRadius) > 0 && px(pill.borderBottomRightRadius) > 0 && px(pill.borderBottomLeftRadius) > 0,
        box: [box.left, box.top, box.width, box.height],
        words: [said.left, said.top],
      };
    });
  const clear = 'rgba(0, 0, 0, 0)';
  const pilled = (seen, what) => {
    expect(`${what}: no ground of its own, got ${seen.ground}`, seen.ground === clear);
    expect(`${what}: a pill drawn, got ${seen.pill}`, seen.pill !== null && seen.pill !== clear);
    expect(`${what}: the pill inside the tab, inset from each edge, got ${seen.inset}`, seen.inset.every((one) => one > 0));
    expect(`${what}: the pill rounded at each corner`, seen.round);
  };

  // ── The window's row of tabs ───────────────────────────────────────────
  const tabs = page.locator('.tabs .tab');
  // A second tab, the Start screen, opened beside the table's by the row's + where there is none.
  if ((await tabs.count()) < 2) await page.locator('.tabs .tabs-new').first().click();
  await page.waitForFunction(() => document.querySelectorAll('.tabs .tab').length >= 2);
  const other = page.locator('.tabs .tab:not([aria-selected="true"])').first();
  const shown = page.locator('.tabs .tab[aria-selected="true"]').first();
  const before = await drawn(other);
  expect(`a tab not pointed at to show nothing, got ${JSON.stringify(before)}`, before.ground === clear && (before.pill === null || before.pill === clear));
  await other.hover();
  const pointed = await drawn(other);
  pilled(pointed, 'a tab of the row pointed at');
  expect(`its words where they stood, ${JSON.stringify([before.words, pointed.words])}`, Math.abs(before.words[0] - pointed.words[0]) < 0.5 && Math.abs(before.words[1] - pointed.words[1]) < 0.5);
  await page.screenshot({ path: `${out}/tabpill-1-row-${scheme}.png`, clip: { x: 300, y: 0, width: 700, height: 60 } });
  const lifted = await drawn(shown);
  await shown.hover();
  const liftedPointed = await drawn(shown);
  expect(`the tab shown as it was, pointed at or not, ${JSON.stringify([lifted, liftedPointed])}`, lifted.ground !== clear && lifted.ground === liftedPointed.ground && JSON.stringify(lifted.inset) === JSON.stringify(liftedPointed.inset));

  // ── A table's view tabs ────────────────────────────────────────────────
  const views = page.locator('.view .view-tabs-list [role="tab"]');
  await page.waitForFunction(() => document.querySelectorAll('.view .view-tabs-list [role="tab"]').length >= 2);
  const notChosen = page.locator('.view .view-tabs-list [role="tab"]:not([aria-selected="true"])').first();
  await notChosen.hover();
  pilled(await drawn(notChosen), "a table's view tab pointed at");
  const chosen = page.locator('.view .view-tabs-list [role="tab"][aria-selected="true"]').first();
  await chosen.hover();
  const chosenSeen = await drawn(chosen);
  expect(`the view chosen with nothing behind it, pointed at, got ${JSON.stringify(chosenSeen)}`, chosenSeen.ground === clear && (chosenSeen.pill === null || chosenSeen.pill === clear));
  await notChosen.hover();
  await page.screenshot({ path: `${out}/tabpill-2-views-${scheme}.png`, clip: { x: 300, y: 40, width: 700, height: 120 } });
  expect('views drawn', (await views.count()) >= 2);

  // ── A page's drawer: nothing behind a tab pointed at, its words brightening ──
  await page.goto(`${url}/topic/Palette`);
  await page.locator('.topic-post .ProseMirror p', { hasText: 'A paragraph.' }).waitFor();
  await page.locator('.topic-top .topic-drawer-open').click();
  const paneTab = drawerAtRest(page).locator('.topic-drawer [role="tab"]:not([aria-selected="true"])').first();
  await paneTab.waitFor();
  const words = (tab) => tab.evaluate((one) => getComputedStyle(one).color);
  await page.mouse.move(0, 0);
  const restingWords = await words(paneTab);
  await paneTab.hover();
  const paneSeen = await drawn(paneTab);
  const brightWords = await words(paneTab);
  expect(`a drawer's tab pointed at with nothing behind it, got ${JSON.stringify(paneSeen)}`, paneSeen.ground === clear && (paneSeen.pill === null || paneSeen.pill === clear));
  expect(`its words brighter as it is pointed at, got ${restingWords} then ${brightWords}`, restingWords !== brightWords);
  await page.screenshot({ path: `${out}/tabpill-3-drawer-${scheme}.png`, clip: { x: 880, y: 40, width: 400, height: 120 } });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/tabpill-failed-${scheme}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
