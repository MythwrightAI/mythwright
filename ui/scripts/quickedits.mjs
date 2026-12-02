// Two quick edits to one row of a table, and the grid showing what was
// saved last (`views/windowed.tsx`, `rowsread.ts`). Editing the same row
// twice within about a second saved both, and the grid went on showing the
// first value.
//
// In a table read a window at a time, one cell of a row is edited, then the
// same row's other cell, then the first cell again, each saved within
// 200 ms of the one before: by the pointer on one row, and by the keys on
// another; and on a third with the reading of the row asked once its last
// save was answered dropped on its way, as a browser drops every request
// in flight when the system says the network changed. Then the daemon is
// asked what it holds, and the grid has to show that, every cell; and
// again after a reload. The grid is told of each change and asks how the
// row is now (`rowsread.ts`, `see`): an asking that was never answered
// took what it had heard with it, and the row stayed as the change before
// left it until it changed again. Now what it heard is asked again.
//
//   DAEMON=../target/debug/factory node scripts/quickedits.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'quickedits-data');
const home = join(out, 'quickedits-home');

const TABLES = blueprint({
  name: 'stock',
  description: 'A table of a few rows whose cells are written in the grid.',
  holds: ['projects'],
  steps: [{ key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, note: { type: 'text' }, shelf: { type: 'text' } } } }],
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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'stock', '--project', 'shop');
  for (const title of ['Shelving', 'Ladders', 'Hooks', 'Nails']) await cli('record', 'add', 'shop', 'stock', `title=${title}`, 'note=as it came', 'shelf=none');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  // When each save was sent and answered.
  const saves = [];
  let answers = 0;
  page.on('request', (request) => request.method() === 'PATCH' && request.url().includes('/api/records/') && saves.push({ sent: Date.now(), body: request.postData() }));
  // Where a pass says so, the first reading of the row asked once its last save was answered is dropped on its way,
  // as a browser drops every request in flight when the system says the network changed (`client.md`).
  const dropping = { after: Infinity, dropped: 0 };
  page.on('requestfinished', (request) => request.method() === 'PATCH' && request.url().includes('/api/records/') && (answers += 1));
  await page.route(/\/rows\?.*ids=/, async (route) => {
    if (answers >= dropping.after && dropping.dropped === 0) {
      dropping.dropped += 1;
      return route.abort('internetdisconnected');
    }
    return route.continue();
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Stock', exact: true }).first().click();
  await page.getByRole('heading', { name: 'Shop stock', level: 1 }).waitFor();

  const line = (id) => page.locator(`table.grid tbody tr[data-row="${id}"]`);
  const cell = (id, title, column) => line(id).getByRole('button', { name: `${column} of ${title}`, exact: true });
  const editor = (id) => line(id).locator('td.editing input');
  /** What the grid shows in a row's Note and Shelf. */
  const drawn = (id, title) => Promise.all(['Note', 'Shelf'].map(async (column) => (await cell(id, title, column).textContent()).trim()));
  /** What the daemon holds of a row. */
  const held = async (id) => {
    const record = JSON.parse((await cli('record', 'show', id, '--json')).stdout);
    const fields = record.data ?? record.record?.data ?? record;
    return [fields.note, fields.shelf];
  };
  /** Until every save sent has been answered. */
  const answered = async () => {
    while (answers < saves.length) await page.waitForEvent('requestfinished');
  };

  /** Three edits to the row: Note, then Shelf, then Note again, each `by` the pointer or the keys, as quickly as they go. */
  const edits = async (id, title, by, drop = false) => {
    await line(id).waitFor();
    const first = saves.length;
    Object.assign(dropping, { after: drop ? first + 3 : Infinity, dropped: 0 });
    const write = async (column, words) => {
      if (by === 'pointer') {
        await cell(id, title, column).click();
        await editor(id).fill(words);
        await editor(id).press('Enter');
      } else {
        await cell(id, title, column).focus();
        await page.keyboard.press('Enter');
        // Written into once it has the keyboard, which it takes as it is drawn.
        await page.waitForFunction(() => document.activeElement?.matches('td.editing input'));
        await page.keyboard.press('Control+A');
        await page.keyboard.type(words);
        await page.keyboard.press('Enter');
      }
    };
    await write('Note', `${by}, the first`);
    await write('Shelf', `${by}, the shelf`);
    await write('Note', `${by}, the second`);
    const sent = saves.slice(first);
    const apart = sent.slice(1).map((one, nth) => one.sent - sent[nth].sent);
    console.log(`by the ${by}: ${sent.length} saves, ${apart.join(' and ')} ms apart`);
    expect(`three saves by the ${by}, got ${sent.length}`, sent.length === 3);
    expect(`each save within 200 ms of the one before by the ${by}, got ${apart.join(', ')} ms`, apart.every((ms) => ms <= 200));
    await answered();
    const kept = await held(id);
    expect(`the daemon to hold both edits and the last of the first cell's, by the ${by}, got ${JSON.stringify(kept)}`, kept[0] === `${by}, the second` && kept[1] === `${by}, the shelf`);
    // The grid comes to show what was saved last, and stays so.
    await page
      .waitForFunction(
        ({ id, kept }) => {
          const cells = [...document.querySelectorAll(`table.grid tbody tr[data-row="${id}"] td`)].map((one) => one.textContent);
          return kept.every((words) => cells.some((one) => one.includes(words)));
        },
        { id, kept },
        { timeout: 10_000 },
      )
      .catch(() => {});
    if (drop) expect('a reading of the row dropped on its way', dropping.dropped === 1);
    const shown = await drawn(id, title);
    expect(`the grid to show what was saved last by the ${by}${drop ? ', a reading of it dropped' : ''}, ${JSON.stringify(kept)}, got ${JSON.stringify(shown)}`, shown[0] === kept[0] && shown[1] === kept[1]);
    return kept;
  };

  const byPointer = await edits('shop-stock-1', 'Shelving', 'pointer');
  const byKeys = await edits('shop-stock-2', 'Ladders', 'keys');
  const dropped = await edits('shop-stock-3', 'Hooks', 'pointer', true);
  await page.screenshot({ path: `${out}/quickedits-1-saved.png` });

  // ---- after a reload, the same ------------------------------------------------------------------------------------
  await page.reload();
  await line('shop-stock-2').waitFor();
  for (const [id, title, kept] of [['shop-stock-1', 'Shelving', byPointer], ['shop-stock-2', 'Ladders', byKeys], ['shop-stock-3', 'Hooks', dropped]]) {
    const shown = await drawn(id, title);
    expect(`after a reload, the grid to show what was saved last of ${title}, ${JSON.stringify(kept)}, got ${JSON.stringify(shown)}`, shown[0] === kept[0] && shown[1] === kept[1]);
  }
  const untouched = await drawn('shop-stock-4', 'Nails');
  expect(`the row nobody edited as it was, got ${JSON.stringify(untouched)}`, untouched[0] === 'as it came' && untouched[1] === 'none');
  await page.screenshot({ path: `${out}/quickedits-2-reloaded.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
console.log(`quickedits: two quick edits to a row, by the pointer and by the keys, shown as saved last, and after a reload; pictures in ${out}`);
