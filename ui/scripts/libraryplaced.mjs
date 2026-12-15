// A project's library linked from a page and placed among the Pages panel's pages (card 1474; the owner, 2026-12-14,
// tidying the Pages panel: "can we make it so project libraries are linkable in the pages section though?").
//
//   DAEMON=../target/debug/factory node scripts/libraryplaced.mjs [out-dir]
//
// Ada has Shop, with its library (`std/docs`), and the pages Knowledge (Notes under it) and Reading, which links the
// library as `[the shop's library](library:shop)`. At 1280:
// - Reading, read by a page told Ada may not write records, draws the link with the library's mark, and pressing it
//   opens Shop's library; Ada's own page, written in the editor, opens it from the link too.
// - Move to… on Shop's line at the panel's foot offers Knowledge; chosen, the library is a line under Knowledge, after
//   Notes, with the library's mark, and no longer at the foot; pressed there, it opens the library.
// - Shop renamed Store and its folder moved from a terminal, the line stays under Knowledge and the link leads there.
// - Carried by the pointer to the top, it is back at the foot; carried onto Notes's line, it is under Notes.
// Pictures are `libraryplaced-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { side } from './sidefolds.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `libraryplaced-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const json = async (...args) => JSON.parse((await cli(...args, '--json')).stdout);
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const waited = (locator, what, state = 'visible') =>
  locator.waitFor({ state, timeout: 10000 }).catch(() => {
    throw new Error(`expected ${what}`);
  });

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/docs', '--project', 'shop');
  await cli('record', 'add', 'shop', 'docs', 'title=Installing it', 'path=guides/install', 'body=Run it.');
  const knowledge = (await json('page', 'make', 'Knowledge')).id;
  const notes = (await json('page', 'make', 'Notes', '--under', knowledge)).id;
  await cli('page', 'make', 'Reading', '--body', "Read [the shop's library](library:shop) before anything.");

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const signedIn = async (reader = false) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    last = page;
    page.on('pageerror', (err) => problems.push(err.message));
    if (reader)
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        // Whoever reads pages and writes none: the page is drawn, not written in.
        me.principal.scopes = ['projects:read', 'channels', 'inbox', 'themes', 'arranged', 'clock', 'board:read', 'records:read', 'blueprints:read'];
        await route.fulfill({ response: answer, json: me });
      });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await side(page, 'Pages');
    const panel = page.getByRole('navigation', { name: 'Pages', exact: true });
    await waited(panel.locator('.topic-line[data-topic="shop-docs"]'), "Shop's library in the Pages panel");
    return { context, page, panel };
  };
  /** Whether the library's tab is open: its address is the library's. */
  const libraryOpen = (page, what) => page.waitForFunction(() => location.pathname.endsWith('/shop/docs'), null, { timeout: 10000 }).catch(() => page.evaluate(() => location.pathname).then((at) => Promise.reject(new Error(`expected ${what}, at ${at}`))));
  const lineIn = (panel, words) => panel.locator('.topic-line', { has: panel.page().locator(':scope > .nav-row .nav-item .truncate', { hasText: new RegExp(`^${words}$`) }) }).first();

  // ── A reader's page draws the link with the library's mark, and it opens the library ──
  const reader = await signedIn(true);
  await lineIn(reader.panel, 'Reading').locator('.nav-item').first().click();
  const link = reader.page.locator('a.library-link[data-library="shop-docs"]');
  await waited(link, 'the link drawn as a link to the library');
  expect(`the link to say its words with the library's mark, got ${await link.innerText()}`, (await link.innerText()).includes("the shop's library") && (await link.locator('svg').count()) === 1);
  await reader.page.screenshot({ path: `${out}/libraryplaced-1-link.png` });
  await link.click();
  await libraryOpen(reader.page, 'the link to open the library');
  await reader.context.close();

  // ── Ada's own page is written in the editor, and the link there opens the library too ──
  const { page, panel } = await signedIn();
  last = page;
  await lineIn(panel, 'Reading').locator('.nav-item').first().click();
  const written = page.locator('.ProseMirror a[href="library:shop"]');
  await waited(written, 'the link in the editor');
  await written.click();
  await libraryOpen(page, "the editor's link to open the library");

  // ── Move to… on the library at the foot places it under Knowledge ──
  const foot = panel.locator('.wikis > .topic-line[data-topic="shop-docs"]');
  await foot.hover();
  await foot.getByRole('button', { name: 'Shop: more', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Move to…', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await waited(dialog.getByRole('button', { name: 'With the libraries' }), 'With the libraries offered, here now');
  await dialog.getByRole('button', { name: /^Knowledge/ }).click();
  await waited(dialog, 'the dialog put away once moved', 'detached');
  const placed = panel.locator(`.topic-line[data-topic="${knowledge}"] .tree > .topic-line[data-topic="shop-docs"]`);
  await waited(placed, 'the library under Knowledge');
  await waited(foot, 'the library no longer at the foot', 'detached');
  const order = await panel.locator(`.topic-line[data-topic="${knowledge}"] > .tree > .topic-line`).evaluateAll((all) => all.map((one) => one.dataset.topic));
  expect(`Notes then the library under Knowledge, got ${order.join(', ')}`, order.join(',') === `${notes},shop-docs`);
  expect('the placed line drawn with the library mark', (await placed.locator(':scope > .nav-row svg').count()) >= 1);
  await page.screenshot({ path: `${out}/libraryplaced-2-placed.png` });
  await page.getByRole('tab').first().click().catch(() => {});
  await placed.locator(':scope > .nav-row .nav-item').first().click();
  await libraryOpen(page, 'the placed line to open the library');

  // ── Renamed and its folder moved from a terminal, it stays where it is, and the link leads there ──
  await cli('project', 'rename', 'shop', 'Store');
  await cli('project', 'move', 'shop', join(out, `${own}-store`));
  await waited(placed.locator('.nav-item .truncate', { hasText: /^Store Docs$/ }), 'the placed line called Store Docs, under Knowledge still');
  const pages = await json('page', 'list');
  const line = (Array.isArray(pages) ? pages : pages.pages).find((one) => one.id === 'shop-docs');
  expect(`the daemon to list it under Knowledge, got ${JSON.stringify(line?.data?.parent)}`, line?.data?.parent === knowledge);
  await page.screenshot({ path: `${out}/libraryplaced-3-renamed.png` });

  // ── Carried by the pointer onto Notes's line, it is under Notes; to the top, back at the foot ──
  const carry = async (from, to) => {
    const a = await from.boundingBox();
    const b = await to.boundingBox();
    await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
    await page.mouse.down();
    await page.mouse.move(a.x + a.width / 2 + 2, a.y + a.height / 2 + 9, { steps: 4 });
    await page.locator('.outline-carried').waitFor();
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 6 });
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    await page.mouse.up();
  };
  const notesRow = panel.locator(`.topic-line[data-topic="${notes}"] > .nav-row`);
  await carry(placed.locator(':scope > .nav-row .nav-item').first(), notesRow);
  // Landed in a page that held nothing, it is unfolded to be seen.
  const fold = panel.locator(`.topic-line[data-topic="${notes}"] > .nav-row`).getByRole('button', { name: 'Unfold Notes', exact: true });
  await waited(fold, 'Notes holding a line now, folded');
  await fold.click();
  await waited(panel.locator(`.topic-line[data-topic="${notes}"] .tree > .topic-line[data-topic="shop-docs"]`), 'the library carried under Notes');
  await page.screenshot({ path: `${out}/libraryplaced-4-carried.png` });
  await page.screenshot({ path: `${out}/card-1474-placed.png` });
  const under = panel.locator(`.topic-line[data-topic="${notes}"] .tree > .topic-line[data-topic="shop-docs"] > .nav-row .nav-item`).first();
  const top = await panel.locator('.wikis').boundingBox();
  const a = await under.boundingBox();
  await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
  await page.mouse.down();
  await page.mouse.move(a.x + a.width / 2 + 2, a.y + a.height / 2 + 9, { steps: 4 });
  await page.locator('.outline-carried').waitFor();
  // Above the first wiki's line, at the top.
  await page.mouse.move(top.x + 40, top.y + 2, { steps: 6 });
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await page.mouse.up();
  await waited(panel.locator('.wikis > .topic-line[data-topic="shop-docs"]'), 'the library back at the foot');
  expect('it under no page once back', (await panel.locator('.tree > .topic-line[data-topic="shop-docs"]').count()) === 0);
  await page.screenshot({ path: `${out}/libraryplaced-5-back.png` });
  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/libraryplaced-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, join(out, `${own}-store`)]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`libraryplaced: all good; pictures in ${out}`);
