// A workspace's tree in the side panel (card 865, G3; `views/treeview.tsx`), by what the page shows and by element
// boxes.
//
//   DAEMON=../target/debug/factory node scripts/tree.mjs [out-dir]
//
// Ada has Shop and Mill in her workspace, Mill with a table of notes and one of days kept to `private:journal`. Before
// anything is arranged, Resources' Projects draws Shop and Mill as it always did. New folder from its heading, Making,
// Create: the folder is drawn; Shop dragged onto it is in it, unfolded under the folder's row and in from its left. Mill's notes and its
// days, linked from a terminal (`mw tree`), are drawn as links by their own names and marks, and the notes' link
// pressed opens the table. Nell, invited, who holds no `private:journal`, sees the folder and the notes' link and not
// the days'. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tree-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const second = join(out, `${own}-nell`);
const scheme = process.env.SCHEME ?? 'dark';
const TABLES = blueprint({
  name: 'treed',
  description: 'A table of notes, and one of days kept private.',
  holds: ['projects', 'records'],
  steps: [
    { key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true } } } },
    { key: 'days', do: 'collection.ensure', with: { name: 'days', reads: 'private:journal', fields: { title: { type: 'text', required: true } } } },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home, second]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, second]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(second) });

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', '--bare', 'Shop');
  await cli('project', 'create', '--bare', 'Mill');
  await loaded(cli, home, TABLES);
  await cli('apply', 'treed', '--project', 'mill');
  const workspace = JSON.parse((await cli('workspace', 'list', '--json')).stdout).workspaces[0].id;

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
  const signedIn = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    return page;
  };
  const box = (locator) => locator.evaluate((one) => one.getBoundingClientRect().toJSON());

  // ── As it always was, then a folder, and Shop dragged into it ──────────
  const page = await signedIn('ada@example.com');
  const nav = page.getByRole('navigation', { name: 'Resources' });
  await nav.locator('.nav-item', { hasText: /^Mill$/ }).waitFor();
  const before = await nav.locator('.nav-item', { hasText: /^(Mill|Shop)$/ }).allInnerTexts();
  expect(`Shop and Mill drawn as they always were, as they were made, got ${before}`, before.join() === 'Shop,Mill');
  await nav.getByRole('button', { name: 'New folder', exact: true }).click();
  await page.getByLabel('Name of the new folder').fill('Making');
  await page.getByRole('button', { name: 'Create', exact: true }).click();
  const folder = nav.locator('.tree-folder[data-tree-folder="w1"]');
  await folder.waitFor();
  await nav.locator('.tree-node[data-tree-node="project:shop"]').dragTo(folder.locator('.tree-folder-name'));
  await folder.getByRole('button', { name: 'Unfold Making' }).click();
  const shop = folder.locator('.tree-node[data-tree-node="project:shop"]');
  await shop.waitFor({ timeout: 10000 }).catch(() => {
    throw new Error('expected Shop in Making once dragged onto it');
  });
  const [row, inside] = [await box(folder.locator(":scope > .nav-row")), await box(shop)];
  expect(`Shop under the folder's row and in from its left, got ${JSON.stringify([row, inside])}`, inside.top >= row.bottom - 0.5 && inside.left > row.left);
  await page.screenshot({ path: `${out}/tree-1-folder-${scheme}.png` });

  // ── Links from a terminal: drawn by their own names, and opened ────────
  await cli('tree', workspace, 'link', 'table:mill/notes', '--in', 'w1');
  await cli('tree', workspace, 'link', 'table:mill/days', '--in', 'w1');
  const notes = folder.locator('.tree-line[data-tree-link="table:mill/notes"]');
  await notes.waitFor({ timeout: 10000 });
  await folder.locator('.tree-line[data-tree-link="table:mill/days"]').waitFor();
  expect(`the notes' link by its name and mark, got ${await notes.innerText()}`, (await notes.innerText()).replace(/\s+/g, ' ').trim() === 'notes' && (await notes.locator('.glyph svg[data-sign="table"]').count()) === 1);
  await page.screenshot({ path: `${out}/tree-2-links-${scheme}.png` });
  await notes.locator('.nav-item').click();
  await page.locator('.tab[aria-selected="true"]', { hasText: /notes/i }).first().waitFor({ timeout: 10000 });

  // ── Nell: the folder and what she may read, and not the days ───────────
  const theirs = await signedIn('nell@example.com');
  const theirFolder = theirs.getByRole('navigation', { name: 'Resources' }).locator('.tree-folder[data-tree-folder="w1"]');
  await theirFolder.waitFor();
  await theirFolder.getByRole('button', { name: 'Unfold Making' }).click();
  await theirFolder.locator('.tree-line[data-tree-link="table:mill/notes"]').waitFor();
  expect("no link to the days for Nell", (await theirFolder.locator('[data-tree-link="table:mill/days"]').count()) === 0);
  await theirs.screenshot({ path: `${out}/tree-3-nell-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/tree-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, second]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
