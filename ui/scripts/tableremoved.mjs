// A table and a library removed into the Trash whole, from the side panel,
// a table's settings and the Pages panel (card 825: `src/views/tableremoved.tsx`
// over `src/tableremoved.ts`; `DELETE /api/collections/{project}/{name}`).
//
//   DAEMON=../target/debug/factory node scripts/tableremoved.mjs [out-dir]
//
// Shop has a board, a library (docs/plan.md), a table of notes with a row,
// and suppliers named by a column of parts. On Ada's page: Notes's menu in
// the side panel ends with Remove…, which asks first, saying what goes into
// the Trash with it and how it comes back; Cancel and Escape change nothing;
// Remove takes the line away on her page and on a second one never read
// again, and says Moved to Trash with Undo, which gives it back whole, its
// row with it. Suppliers is refused by the daemon in its own sentence (parts
// names it), and the question stays. A table's settings end with Remove
// table…, which closes its tab. The library's menu in the Pages panel's
// Resource group documents ends with Remove…, which says its files leave the
// project's folder: they do, and come back with Undo. Somebody who may not
// change a table's columns is offered none of it. The question by its boxes
// at three widths and a phone's. The environment variables are those of
// walkthrough.mjs; `LOOK` is worn as every check wears it.
import { execFile, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { detailLine } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'tableremoved-data');
const home = join(out, 'tableremoved-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const SUPPLIES = blueprint({
  name: 'shop-supplies',
  holds: ['projects'],
  steps: [
    { key: 'suppliers', do: 'collection.ensure', with: { name: 'suppliers', fields: { title: { type: 'text', required: true } } } },
    { key: 'parts', do: 'collection.ensure', with: { name: 'parts', fields: { title: { type: 'text', required: true }, supplier: { type: 'record', of: 'suppliers' } } } },
  ],
});
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env: as(home),
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('apply', 'std/docs', '--project', 'shop');
  await cli('apply', 'std/table', '--project', 'shop', '--key', 'table-notes', '--param', 'name=notes');
  await cli('record', 'add', 'shop', 'notes', 'title=Kept');
  await loaded(cli, home, SUPPLIES);
  await cli('apply', 'shop-supplies', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'writer', '--scope', 'projects', '--scope', 'records', '--json')).stdout).token;
  const api = (method, path, body) =>
    fetch(`${url}/api${path}`, { method, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: body && JSON.stringify(body) }).then((one) => one.json());
  await api('PUT', '/projects/shop/file', { path: 'docs/plan.md', content: '# Plan\n' });
  const listedProjects = await api('GET', '/projects');
  const shopFolder = (Array.isArray(listedProjects) ? listedProjects : listedProjects.projects ?? []).find((one) => one.id === 'shop')?.path;
  expect(`Shop's folder to be said, got ${JSON.stringify(listedProjects).slice(0, 300)}`, typeof shopFolder === 'string');
  const plan = join(shopFolder, 'docs', 'plan.md');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const touching = (page) => !!page.context()._options?.hasTouch;
  const press = (page, locator) => (touching(page) ? locator.tap() : locator.click());

  /** A page signed in as Ada, with the Resources panel showing and everything of it unfolded; `lacking` is told she holds no `columns`. */
  const signedIn = async ({ how = { viewport: { width: 1280, height: 860 } }, lacking = false } = {}) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (lacking) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        // What a member holds, but changing a table's columns: the daemon says who somebody is, and the page goes by it.
        me.principal.scopes = ['projects', 'channels', 'inbox', 'themes', 'arranged', 'clock', 'board', 'records', 'blueprints'];
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    if (how.isMobile) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    await unfoldAll(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(page, resources);
    await resourcesOf(page).waitFor();
    await shopLine(page, 'Notes').waitFor();
    return page;
  };
  const shop = (page) => resourcesOf(page).locator('[data-project="shop"] > .tree');
  /** The line of Shop's tree called `name`. */
  const shopLine = (page, name) => shop(page).locator('.nav-item').filter({ has: page.locator('.truncate', { hasText: new RegExp(`^${name}$`) }) });
  const rowMenu = (page) => page.locator('.row-menu:not(.row-beside)');
  const menuLines = async (page) => (await rowMenu(page).locator(':scope > button .truncate').allTextContents()).map((one) => one.trim());
  /** Opens the menu called `label` in `within`, and hands back its lines. */
  const menuOf = async (page, within, label) => {
    const more = within.getByRole('button', { name: label, exact: true });
    await more.waitFor();
    await press(page, more);
    await rowMenu(page).waitFor();
    return menuLines(page);
  };
  const asked = (page) => page.locator('.modal .table-remove-asked');
  const settled = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const crowded = async (page, what) => {
    const wrong = await pageCrowded(page, '.modal');
    expect(`${what}: nothing over anything else or past its sides, got ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`${what}: nothing to scroll sideways, got ${sideways}px`, sideways <= 0);
  };
  /** Remove… on Notes's menu in the side panel, and the question it asks. */
  const askNotes = async (page) => {
    const lines = await menuOf(page, resourcesOf(page), 'Notes: more');
    expect(`Notes's menu to end with Remove…, got ${lines.join(', ')}`, lines.at(-1) === 'Remove…');
    await press(page, rowMenu(page).getByRole('menuitem', { name: 'Remove…', exact: true }));
    await asked(page).waitFor();
    // Its question is answered once how long the Trash keeps it is read.
    await asked(page).getByRole('button', { name: 'Remove', exact: true }).and(page.locator(':not([disabled])')).waitFor();
  };
  const gone = (page, name) => shopLine(page, name).waitFor({ state: 'detached' });

  // ── Remove… on a table's menu in the side panel ─────────────────────────
  const page = await signedIn();
  const second = await signedIn();
  await askNotes(page);
  const says = (await asked(page).innerText()).replace(/\s+/g, ' ');
  expect(`the question to say what goes and how it comes back, got "${says}"`, says.includes('Remove Notes?') && says.includes('Notes goes to the Trash with its rows, the history of each') && says.includes('no other table of Shop is called notes') && says.includes('Restore in the Trash gives it back whole, where it was, for 30 days.'));
  for (const width of [1280, 1000, 800]) {
    await page.setViewportSize({ width, height: 860 });
    await settled(page);
    await crowded(page, `the question at ${width} wide`);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.screenshot({ path: `${out}/tableremoved-a-asked.png` });
  await asked(page).getByRole('button', { name: 'Cancel', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  await askNotes(page);
  await page.keyboard.press('Escape');
  await asked(page).waitFor({ state: 'detached' });
  expect('Notes to be there still after Cancel and Escape', (await shopLine(page, 'Notes').count()) === 1);

  await askNotes(page);
  await asked(page).getByRole('button', { name: 'Remove', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  const moved = page.locator('.toast', { hasText: 'Notes: Moved to Trash, kept 30 days.' });
  await moved.waitFor();
  await gone(page, 'Notes');
  await gone(second, 'Notes');
  const listed = (await cli('trash')).stdout;
  expect(`the Trash to list it, got ${listed}`, listed.includes('notes') || listed.includes('Notes'));
  await page.screenshot({ path: `${out}/tableremoved-b-moved.png` });
  await moved.getByRole('button', { name: 'Undo', exact: true }).click();
  await page.locator('.toast', { hasText: 'Notes is back.' }).waitFor();
  await shopLine(page, 'Notes').waitFor();
  await shopLine(second, 'Notes').waitFor();
  const rows = (await cli('record', 'list', 'shop', 'notes')).stdout;
  expect(`its row given back with it, got ${rows}`, rows.includes('Kept'));

  // ── Refused by the daemon, in its sentence, the question staying ───────
  await menuOf(page, resourcesOf(page), 'Suppliers: more');
  await press(page, rowMenu(page).getByRole('menuitem', { name: 'Remove…', exact: true }));
  await asked(page).getByRole('button', { name: 'Remove', exact: true }).and(page.locator(':not([disabled])')).waitFor();
  await asked(page).getByRole('button', { name: 'Remove', exact: true }).click();
  const refused = asked(page).locator('[role="alert"]');
  await refused.waitFor();
  const words = (await refused.textContent()).trim();
  expect(`the daemon's refusal said in its sentence, got ${words}`, words.startsWith("the table parts's column supplier names rows of suppliers"));
  await crowded(page, 'the question with what the daemon refused');
  await page.screenshot({ path: `${out}/tableremoved-c-refused.png` });
  await asked(page).getByRole('button', { name: 'Cancel', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  expect('Suppliers to be there still', (await shopLine(page, 'Suppliers').count()) === 1);

  // ── Remove table… in its settings, its tab closed ──────────────────────
  await shopLine(page, 'Notes').click();
  await page.locator('.view-head h1', { hasText: 'Notes' }).waitFor();
  await detailLine(page, 'Remove table…');
  await asked(page).getByRole('button', { name: 'Remove', exact: true }).and(page.locator(':not([disabled])')).waitFor();
  await asked(page).getByRole('button', { name: 'Remove', exact: true }).click();
  await gone(page, 'Notes');
  await page.locator('.tab', { hasText: 'Notes' }).waitFor({ state: 'detached' });
  await page.locator('.toast', { hasText: 'Notes: Moved to Trash' }).last().getByRole('button', { name: 'Undo', exact: true }).click();
  await shopLine(page, 'Notes').waitFor();

  // ── A library's menu in the Pages panel ──────────────────────────────────
  await page.locator('.rail').getByRole('button', { name: 'Pages', exact: true }).click();
  const pages = page.getByRole('navigation', { name: 'Pages', exact: true });
  await pages.locator('.nav-item[aria-expanded="false"]', { hasText: 'Resource group documents' }).click();
  const lines = await menuOf(page, pages, 'Shop: more');
  expect(`the library's menu to offer New page and New discussion and end with Remove…, got ${lines.join(', ')}`, lines[0] === 'New page' && lines[1] === 'New discussion' && lines.at(-1) === 'Remove…');
  await press(page, rowMenu(page).getByRole('menuitem', { name: 'Remove…', exact: true }));
  await asked(page).getByRole('button', { name: 'Remove', exact: true }).and(page.locator(':not([disabled])')).waitFor();
  const library = (await asked(page).innerText()).replace(/\s+/g, ' ');
  expect(`the question to say its documents leave the project's folder, got "${library}"`, library.includes('Remove Docs?') && library.includes("Its files leave Shop's folder (docs) with it."));
  await crowded(page, "the library's question");
  await page.screenshot({ path: `${out}/tableremoved-d-library.png` });
  await asked(page).getByRole('button', { name: 'Remove', exact: true }).click();
  const libraryMoved = page.locator('.toast', { hasText: 'Docs: Moved to Trash, kept 30 days.' });
  await libraryMoved.waitFor();
  await pages.getByRole('button', { name: 'Shop: more', exact: true }).waitFor({ state: 'detached' });
  expect(`its documents out of the project's folder, ${plan}`, !existsSync(plan));
  await libraryMoved.getByRole('button', { name: 'Undo', exact: true }).click();
  await pages.getByRole('button', { name: 'Shop: more', exact: true }).waitFor();
  expect(`its documents back where they were, ${plan}`, existsSync(plan));

  // ── Somebody who may not change a table's columns is offered none of it ──
  const lacking = await signedIn({ lacking: true });
  const theirs = await menuOf(lacking, resourcesOf(lacking), 'Notes: more');
  expect(`no Remove… for somebody who may not change its columns, got ${theirs.join(', ')}`, !theirs.includes('Remove…'));

  // ── At a phone's width ───────────────────────────────────────────────────
  const phone = await signedIn({ how: { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 } });
  await askNotes(phone);
  await crowded(phone, "the question at a phone's width");
  await phone.screenshot({ path: `${out}/tableremoved-e-phone.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
