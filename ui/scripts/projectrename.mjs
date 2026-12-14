// Rename… on a project's library in the Pages panel (card 1475; the owner, 2026-12-14, with a picture of the menu of
// a project's library, New page, New discussion, Remove…: "can we add a rename option here?"). The library's line is
// called by its project, and Rename… writes the project's name in the line itself, saved as `mw project rename` saves
// it: its id and its folder stay as they are.
//
//   DAEMON=../target/debug/factory node scripts/projectrename.mjs [out-dir]
//
// Ada has Shop, with its library (`std/docs`), and Till. At 1280, the Pages panel's ⋯ on Shop offers Rename… between
// New discussion and Remove…; choosing it puts a field in Shop's line, inside the line's box, its words selected.
// Escape leaves Shop as it was; Till, typed and Enter, is refused in a sentence and the field stays; Store and Enter
// renames it, and the Pages panel, Resources and the project's own page say Store at once, while its id is shop. A page
// told Ada holds no `projects:write` (as arranged-tree.mjs tells it) is offered no Rename…. Pictures are `projectrename-*.png`. The
// environment variables are those of walkthrough.mjs; several may run at once.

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
const own = `projectrename-${process.pid}`;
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
  for (const name of ['Shop', 'Till']) await cli('project', 'create', '--bare', name);
  await cli('apply', 'std/docs', '--project', 'shop');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const signedIn = async (lacking = false) => {
    const email = 'ada@example.com';
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    last = page;
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    if (lacking)
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        // What a member holds, but writing projects: the daemon says who somebody is, and the page goes by it.
        me.principal.scopes = ['projects:read', 'channels', 'inbox', 'themes', 'arranged', 'clock', 'board', 'records', 'columns', 'blueprints:read'];
        await route.fulfill({ response: answer, json: me });
      });
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await side(page, 'Pages');
    const panel = page.getByRole('navigation', { name: 'Pages', exact: true });
    await waited(panel.locator('.wikis > .topic-line[data-topic="shop-docs"]'), `${email} shown Shop's library in the Pages panel`);
    return { context, page, panel };
  };
  /** What the menu of a line offers, by its words, in order. */
  const offered = async (page, line, name) => {
    await line.hover();
    await line.getByRole('button', { name: `${name}: more`, exact: true }).click();
    const menu = page.getByRole('menu');
    await menu.waitFor();
    return (await menu.getByRole('menuitem').allInnerTexts()).map((one) => one.trim());
  };

  // ── Rename… on the library's menu, between New discussion and Remove… ──
  const { page, panel } = await signedIn();
  const shop = panel.locator('.wikis > .topic-line[data-topic="shop-docs"]');
  const items = await offered(page, shop, 'Shop');
  const at = items.indexOf('Rename…');
  expect(`Rename… after New discussion and before Remove… on Shop's menu, got ${items.join(', ')}`, at > 0 && items[at - 1] === 'New discussion' && items.slice(at + 1).some((one) => one.startsWith('Remove')));
  await page.screenshot({ path: `${out}/projectrename-1-menu.png` });
  await page.getByRole('menuitem', { name: 'Rename…', exact: true }).click();

  // ── Written in the line itself, its words selected; Escape leaves it as it was ──
  const field = shop.getByRole('textbox', { name: 'Project name', exact: true });
  await waited(field, "the project's name in a field in Shop's line");
  const row = await shop.locator('.nav-row').first().boundingBox();
  const box = await field.boundingBox();
  expect(`the field inside Shop's line, got ${JSON.stringify(box)} in ${JSON.stringify(row)}`, box.y >= row.y - 1 && box.y + box.height <= row.y + row.height + 1 && box.x >= row.x && box.x + box.width <= row.x + row.width + 1);
  await page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'Project name', null, { timeout: 5000 }).catch(async () => {
    throw new Error(`expected the field to have the keyboard, got ${await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 200))}`);
  });
  const selected = await field.evaluate((input) => [input.value, input.selectionStart, input.selectionEnd]);
  expect(`Shop in the field, selected whole, got ${JSON.stringify(selected)}`, selected[0] === 'Shop' && selected[1] === 0 && selected[2] === 4);
  await page.screenshot({ path: `${out}/projectrename-2-field.png` });
  await field.fill('Changed my mind');
  await field.press('Escape');
  await waited(field, 'the field put away by Escape', 'detached');
  expect(`Shop's line to read Shop after Escape, got ${await shop.locator('.nav-item .truncate').first().innerText()}`, (await shop.locator('.nav-item .truncate').first().innerText()).trim() === 'Shop');

  // ── Another project's name is refused in a sentence, and the field stays ──
  await offered(page, shop, 'Shop');
  await page.getByRole('menuitem', { name: 'Rename…', exact: true }).click();
  await waited(field, 'the field again');
  await field.fill('Till');
  await field.press('Enter');
  await waited(page.locator('.toast', { hasText: 'Another project is called Till' }), 'the name refused in a sentence: another project is called Till');
  expect('the field still there after a refused name', (await field.count()) === 1);
  await page.screenshot({ path: `${out}/projectrename-3-refused.png` });

  // ── Store, saved: the panel, Resources and the project's page say it at once; its id stays ──
  await field.fill('Store');
  await field.press('Enter');
  await waited(field, 'the field put away once saved', 'detached');
  await waited(shop.locator('.nav-item .truncate', { hasText: /^Store$/ }), "Shop's library line to read Store");
  const project = JSON.parse((await cli('api', 'GET', '/api/projects/shop')).stdout);
  expect(`the project shop called Store, its id and folder as they were, got ${JSON.stringify({ id: project.id, name: project.name, path: project.path })}`, project.id === 'shop' && project.name === 'Store' && project.path.endsWith('/shop'));
  await page.screenshot({ path: `${out}/projectrename-4-saved.png` });
  await page.goto(`${url}/#/project/shop`);
  await waited(page.locator('.view-head', { hasText: 'Store' }).first(), "the project's own page to say Store at its head");
  await side(page, 'Resources');
  await waited(page.getByRole('navigation', { name: 'Resources' }).locator('.nav-item', { hasText: /^Store$/ }).first(), 'Resources to call it Store');
  await page.screenshot({ path: `${out}/projectrename-5-elsewhere.png` });

  // ── Whoever may not rename a project is offered no Rename… ──
  const her = await signedIn(true);
  const hers = her.panel.locator('.wikis > .topic-line[data-topic="shop-docs"]');
  const herItems = await offered(her.page, hers, 'Store');
  expect(`no Rename… without projects:write, got ${herItems.join(', ')}`, !herItems.includes('Rename…'));
  await her.page.screenshot({ path: `${out}/projectrename-6-lacking.png` });
  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/projectrename-failed.png` }).catch(() => {});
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
console.log(`projectrename: all good; pictures in ${out}`);
