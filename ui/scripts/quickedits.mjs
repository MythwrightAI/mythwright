// Quick edits to one row of a table, and the grid showing what was saved
// last (`views/windowed.tsx`, `rowsread.ts`, `rowsheld.ts`). Editing the
// same row twice within about a second saved both, and the grid went on
// showing the first value (card 678).
//
// A cell changed in the grid is saved, the daemon says the row changed,
// and the grid asks how the row now is a moment later and draws that.
// Until then the row was drawn as it was read before the change: the cell
// went back to what it said, a second change of the same cell began from
// that and lost the first, and a reading asked before a save and answered
// after a later one drew the row as the first save left it. Now each
// change is drawn over the row as read until what is read has caught up
// with it.
//
// The check makes each order rather than racing for it: the grid's
// readings of the rows it is told of (`ids=`) are held with `page.route`
// while the edits are made. In a table read a window at a time:
//
//   - by the pointer, one row's Note, then its Shelf, then its Note again,
//     each cell showing what was written as soon as it is saved, with
//     every reading held;
//   - by the keys, F2 and End and a few more words in Note, in Shelf and
//     in Note again: the daemon holds both of Note's, the second written
//     after the first;
//   - by the pointer, the reading asked after the first save answered by
//     the daemon at once and handed to the page only after the other two
//     saves were answered: the grid still shows the last;
//   - by the pointer, the reading of the row asked once its last save was
//     answered dropped on its way, as a browser drops what is in flight
//     when the network changes.
//
// Each time the grid then shows exactly what the daemon holds, and again
// after a reload; a row nobody edited is as it was.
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
  for (const title of ['Shelving', 'Ladders', 'Hooks', 'Nails', 'Screws']) await cli('record', 'add', 'shop', 'stock', `title=${title}`, 'note=as it came', 'shelf=none');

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
  // Each save sent, and how many were answered.
  const saves = [];
  let answers = 0;
  page.on('request', (request) => request.method() === 'PATCH' && request.url().includes('/api/records/') && saves.push(request.postData()));
  page.on('requestfinished', (request) => request.method() === 'PATCH' && request.url().includes('/api/records/') && (answers += 1));
  // The grid's readings of the rows it is told of (`ids=`), as a pass says: let through (`pass`); held until let go
  // (`hold`); the first of a row answered by the daemon at once and kept from the page until let go, and those after it
  // held (`stale`); or the first asked once the pass's last save was sent dropped on its way (`drop`).
  const readings = { mode: 'pass', row: '', held: [], stale: null, dropped: 0, after: Infinity, fetched: null, again: null, reasked: false };
  await page.route(/\/rows\?.*ids=/, async (route) => {
    const of = decodeURIComponent(route.request().url()).includes(readings.row);
    if (readings.mode === 'hold' || (readings.mode === 'stale' && readings.stale)) return void readings.held.push(route);
    if (readings.mode === 'stale' && of) {
      readings.stale = { route, response: null };
      readings.stale.response = await route.fetch();
      return readings.fetched?.();
    }
    if (readings.mode === 'drop' && of && saves.length >= readings.after && readings.dropped === 0) {
      readings.dropped += 1;
      return route.abort('internetdisconnected');
    }
    // The row asked about again once its reading was dropped: answered, the pass goes on.
    if (readings.mode === 'drop' && of && readings.dropped === 1) {
      const asked = route.request();
      void page.waitForEvent('requestfinished', (request) => request === asked).then(() => {
        readings.reasked = true;
        readings.again?.();
      }, () => {});
      return route.continue();
    }
    return route.continue();
  });
  /** Every reading held let through, and those asked from now on. */
  const letGo = async () => {
    readings.mode = 'pass';
    if (readings.stale) {
      const { route, response } = readings.stale;
      readings.stale = null;
      await route.fulfill({ response });
    }
    for (const route of readings.held.splice(0)) await route.continue();
  };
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
  /** Until the page has drawn what it was last handed: two frames. */
  const frames = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
  /** The cell shows `words`, as soon as it is saved: it waits for nothing the daemon says. */
  const showsAtOnce = async (id, title, column, words, why) => {
    await page.waitForFunction(({ id, at, words }) => document.querySelector(`table.grid tbody tr[data-row="${id}"]`)?.querySelector(`button[aria-label="${at}"]`)?.textContent.trim() === words, { id, at: `${column} of ${title}`, words }, { timeout: 5000 }).catch(async () => {
      throw new Error(`expected ${column} of ${title} to show ${JSON.stringify(words)} as soon as it was saved ${why}, got ${JSON.stringify((await cell(id, title, column).textContent()).trim())}`);
    });
  };
  /** The grid shows exactly what the daemon holds of the row, once every reading has come. */
  const likeDaemon = async (id, title, why) => {
    const kept = await held(id);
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
    const shown = await drawn(id, title);
    expect(`the grid to show what the daemon holds of ${title} ${why}, ${JSON.stringify(kept)}, got ${JSON.stringify(shown)}`, shown[0] === kept[0] && shown[1] === kept[1]);
    return kept;
  };
  /** A cell written by the pointer: pressed, filled and Enter. */
  const byPointer = async (id, title, column, words) => {
    await cell(id, title, column).click();
    await editor(id).fill(words);
    await editor(id).press('Enter');
  };
  /** A cell written by the keys: F2, End, more words and Enter, as `keysgrid.mjs` writes one. */
  const byKeys = async (id, title, column, more) => {
    await cell(id, title, column).focus();
    await page.keyboard.press('F2');
    // Written into once it has the keyboard, which it takes as it is drawn.
    await page.waitForFunction(() => document.activeElement?.matches('td.editing input'));
    await page.keyboard.press('End');
    await page.keyboard.type(more);
    await page.keyboard.press('Enter');
  };
  /** Three saves sent for the row since `first`. */
  const threeSaves = (first, how) => {
    const sent = saves.length - first;
    console.log(`${how}: ${sent} saves`);
    expect(`three saves ${how}, got ${sent}`, sent === 3);
  };

  // ---- by the pointer, every reading held: each cell shows what was written as it is saved -----------------------
  const one = ['shop-stock-1', 'Shelving'];
  await line(one[0]).waitFor();
  let first = saves.length;
  Object.assign(readings, { mode: 'hold', row: one[0] });
  for (const [column, words] of [['Note', 'pointer, the first'], ['Shelf', 'pointer, the shelf'], ['Note', 'pointer, the second']]) {
    await byPointer(...one, column, words);
    await showsAtOnce(...one, column, words, 'by the pointer, every reading held');
  }
  threeSaves(first, 'by the pointer');
  await answered();
  expect('the daemon to hold both edits and the last of Note', JSON.stringify(await held(one[0])) === JSON.stringify(['pointer, the second', 'pointer, the shelf']));
  await frames();
  await showsAtOnce(...one, 'Note', 'pointer, the second', 'once every save was answered and before it was read again');
  await showsAtOnce(...one, 'Shelf', 'pointer, the shelf', 'once every save was answered and before it was read again');
  await letGo();
  const kept1 = await likeDaemon(...one, 'by the pointer');

  // ---- by the keys, every reading held: the second words in Note written after the first -------------------------
  const two = ['shop-stock-2', 'Ladders'];
  first = saves.length;
  Object.assign(readings, { mode: 'hold', row: two[0] });
  await byKeys(...two, 'Note', ', one');
  await showsAtOnce(...two, 'Note', 'as it came, one', 'by the keys');
  await byKeys(...two, 'Shelf', ', up');
  await byKeys(...two, 'Note', ', two');
  await showsAtOnce(...two, 'Note', 'as it came, one, two', 'by the keys, written into twice');
  threeSaves(first, 'by the keys');
  await answered();
  const keys = await held(two[0]);
  expect(`the daemon to hold both of Note's words, the second written after the first, by the keys, got ${JSON.stringify(keys)}`, keys[0] === 'as it came, one, two' && keys[1] === 'none, up');
  await letGo();
  const kept2 = await likeDaemon(...two, 'by the keys');

  // ---- by the pointer, the reading after the first save handed to the page after the others were answered ---------
  const three = ['shop-stock-3', 'Hooks'];
  first = saves.length;
  const fetched = new Promise((done) => (readings.fetched = done));
  Object.assign(readings, { mode: 'stale', row: three[0] });
  await byPointer(...three, 'Note', 'pointer, the first');
  // Asked a moment after the daemon said the row changed, and answered then: as the first save left it.
  await fetched;
  await byPointer(...three, 'Shelf', 'pointer, the shelf');
  await byPointer(...three, 'Note', 'pointer, the second');
  threeSaves(first, 'by the pointer, a reading handed over late');
  await answered();
  const stale = JSON.parse(await readings.stale.response.text()).rows?.find((seen) => seen.id === three[0])?.row?.data;
  expect(`the reading held to be of the row as the first save left it, got ${JSON.stringify(stale)}`, stale?.note === 'pointer, the first' && stale?.shelf === 'none');
  {
    const { route, response } = readings.stale;
    readings.stale = null;
    const handed = page.waitForEvent('requestfinished', (request) => request === route.request());
    await route.fulfill({ response });
    await handed;
    await frames();
    const shown = await drawn(...three);
    expect(`the grid to show the last saves of Hooks once a reading from before them was drawn, got ${JSON.stringify(shown)}`, shown[0] === 'pointer, the second' && shown[1] === 'pointer, the shelf');
  }
  await letGo();
  const kept3 = await likeDaemon(...three, 'once the reading from before the last saves came');

  // ---- by the pointer, the reading asked after the last save dropped on its way ------------------------------------
  const four = ['shop-stock-4', 'Nails'];
  first = saves.length;
  Object.assign(readings, { mode: 'drop', row: four[0], dropped: 0, after: first + 3 });
  for (const [column, words] of [['Note', 'pointer, the first'], ['Shelf', 'pointer, the shelf'], ['Note', 'pointer, the second']]) await byPointer(...four, column, words);
  threeSaves(first, 'by the pointer, a reading dropped');
  await answered();
  // Until the reading after the last save was dropped and the row asked about again: drawn over by the saves meanwhile,
  // the grid already shows them, and what is checked is that it still does once the row is read.
  if (!readings.reasked) await new Promise((done, failed) => {
    const late = setTimeout(() => failed(new Error(`expected the row asked about again once a reading of it was dropped; dropped ${readings.dropped}`)), 15_000);
    readings.again = () => {
      clearTimeout(late);
      done();
    };
  });
  await frames();
  const kept4 = await likeDaemon(...four, 'with a reading of it dropped');
  expect('a reading of the row dropped on its way', readings.dropped === 1);
  readings.mode = 'pass';
  await page.screenshot({ path: `${out}/quickedits-1-saved.png` });

  // ---- after a reload, the same ------------------------------------------------------------------------------------
  await page.reload();
  await line('shop-stock-2').waitFor();
  for (const [id, title, kept] of [[...one, kept1], [...two, kept2], [...three, kept3], [...four, kept4]]) {
    const shown = await drawn(id, title);
    expect(`after a reload, the grid to show what was saved last of ${title}, ${JSON.stringify(kept)}, got ${JSON.stringify(shown)}`, shown[0] === kept[0] && shown[1] === kept[1]);
  }
  const untouched = await drawn('shop-stock-5', 'Screws');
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
console.log(`quickedits: quick edits to a row, by the pointer and by the keys, readings held, handed over late and dropped, shown as saved last at once and after a reload; pictures in ${out}`);
