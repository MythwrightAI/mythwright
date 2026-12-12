// A pin that always opens the newest (card 1017): a daily note kept as a library of documents, one a day, each with
// its day (`examples/period-notes`), and the newest of them pinned once at the top of Resources from the library's
// Details, Pin the newest. The line is the newest day's title and opens it; a day added from a terminal moves the line to
// it at once, with nothing read again by the page but that one row and nothing written to what is pinned; a day with no
// date is never the newest. It stays so as the page is read again, and Unpin the newest takes it away. A library that
// is taken away takes its pin's line with it, as anything pinned that is gone. At 1280 and at a phone's 390 across.
//
//   DAEMON=../target/debug/factory node scripts/newestpin.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1017) a daily note's library (`examples/period-notes`) with its newest day pinned from its Details (Pin the
// newest): the line the newest day's title, a day with no date never it, pressed opening that day's note; a day added
// from a terminal the line at once, with one row read (`sort=day&down=1&limit=1`) and nothing kept again; the same
// after a reload, nothing asked while nothing changes; at 390 the line inside the screen; Unpin the newest; a library
// removed taking the line with it, the account's pin kept (`newestpin-*-1280.png`, `-390.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { detailGroups, openDetails, closeTools } from './gear.mjs';
import { saysWhere } from './where.ts';
import { sideSettled } from './drawer.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'newestpin-data');
const home = join(out, 'newestpin-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const day = (title, date) => cli('record', 'add', 'life', 'days', `title=${title}`, `path=${date ?? title.toLowerCase()}`, ...(date ? [`day=${date}`] : []));

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Life');
  await cli('blueprint', 'load', 'examples/period-notes/period-notes.js');
  await cli('apply', 'period-notes', '--project', 'life');
  await day('Friday', '2026-12-04');
  await day('Saturday', '2026-12-05');
  // Written after the others, and says no day: never the newest.
  await day('Someday');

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.on('pageerror', (err) => problems.push(err.message));
  // What the page asks of the days' rows: the pin reads one row, and nothing reads them over and over.
  const asked = [];
  page.on('request', (request) => request.url().includes('/api/collections/life/days/rows') && asked.push(new URL(request.url()).search));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const settled = () => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
  const resources = page.getByRole('navigation', { name: 'Resources' });
  const showResources = async () => {
    const button = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
    await resources.waitFor();
    await unfoldAll(page);
  };
  /** The Pinned section as it is listed: each line's words; `(not drawn)` where it is not. */
  const pinned = () =>
    resources.evaluate((nav) => {
      const head = [...nav.querySelectorAll('.nav > h3')].find((one) => one.textContent.trim() === 'Pinned');
      if (!head) return '(not drawn)';
      return [...head.nextElementSibling.querySelectorAll('.lately-line')].map((row) => row.querySelector('.truncate').textContent).join(' | ');
    });
  const listed = async (wanted, what) => {
    const until = Date.now() + 8000;
    let got = await pinned();
    while (got !== wanted && Date.now() < until) {
      await page.waitForTimeout(60);
      got = await pinned();
    }
    expect(`${what}: "${wanted}", got "${got}"`, got === wanted);
  };
  const things = () => page.evaluate(async () => (await (await fetch('/api/arranged', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json()).arrangement?.things ?? []);
  const pinLine = () => resources.locator('.lately-pinned .lately-line').first();

  // ---- the library's Details offer its newest, by its one date ----------------------------------------------------
  await page.goto(`${url}/life/days`);
  await page.locator('.view').getByText('Saturday', { exact: true }).first().waitFor();
  await openDetails(page);
  const pins = async () => (await detailGroups(page)).find((group) => group.heading === 'Pin')?.lines ?? [];
  await settled();
  await page.screenshot({ path: `${out}/newestpin-1-details-1280.png` });
  expect(`Pin the newest among the library's pins, got ${JSON.stringify(await pins())}`, (await pins())[0] === 'Pin the newest');
  await page.locator('.table-details .table-detail').filter({ has: page.locator('.truncate', { hasText: /^Pin the newest$/ }) }).click();
  await showResources();
  await listed('Saturday', 'the newest day pinned, drawn by its title');
  expect(`the pin kept as the library and its date, got ${JSON.stringify(await things())}`, JSON.stringify(await things()) === '["/newest/life/days/day"]');
  const said = await pinLine().locator('.nav-item').getAttribute('title');
  expect(`the line saying what it is the newest of, got ${said}`, said.includes('The newest of Days by day'));
  expect(`Unpin the newest offered once it is pinned, got ${JSON.stringify(await pins())}`, (await pins())[0] === 'Unpin the newest');
  await closeTools(page);
  await settled();
  await page.screenshot({ path: `${out}/newestpin-2-pinned-1280.png` });

  // ---- pressed, it opens that day's note ---------------------------------------------------------------------------
  await pinLine().locator('.nav-item').click();
  await page.waitForFunction(() => location.pathname === '/life/days/2026-12-05.md');
  await page.locator('.topic-page').first().waitFor();

  // ---- a day added from a terminal is the newest at once, with nothing kept again -----------------------------------
  const before = asked.length;
  await day('Sunday', '2026-12-06');
  await listed('Sunday', 'the day added the newest, as it was heard');
  expect(`the pin as it was, got ${JSON.stringify(await things())}`, JSON.stringify(await things()) === '["/newest/life/days/day"]');
  const since = asked.slice(before);
  expect(`one row read, latest first, as the day was heard (${JSON.stringify(since)})`, since.length >= 1 && since.length <= 3 && since.every((one) => one === '?sort=day&down=1&limit=1'));
  await pinLine().locator('.nav-item').click();
  await page.waitForFunction(() => location.pathname === '/life/days/2026-12-06.md');
  await page.locator('.topic-page .ProseMirror').first().waitFor();
  expect('the line marked as what shows', (await pinLine().locator('.nav-item').getAttribute('aria-current')) === 'true');
  await settled();
  await page.screenshot({ path: `${out}/newestpin-3-moved-1280.png` });

  // ---- read again, the same; and nothing asked while nothing happens ------------------------------------------------
  await page.reload();
  await showResources();
  await listed('Sunday', 'the newest after the page is read again');
  const quiet = asked.length;
  await page.waitForTimeout(1500);
  expect(`nothing asked of the rows while nothing changed (${asked.length - quiet} asked)`, asked.length === quiet);

  // ---- at a phone's width --------------------------------------------------------------------------------------------
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(`${url}/life/days`);
  await page.locator('.view').getByText('Sunday', { exact: true }).first().waitFor();
  await openDetails(page);
  await settled();
  await page.screenshot({ path: `${out}/newestpin-1-details-390.png` });
  expect(`Unpin the newest at a phone's width, got ${JSON.stringify(await pins())}`, (await pins())[0] === 'Unpin the newest');
  await closeTools(page);
  await page.getByRole('button', { name: 'Expand the side panel', exact: true }).click();
  await sideSettled(page);
  await showResources();
  await listed('Sunday', "the newest at a phone's width");
  const box = await pinLine().boundingBox();
  expect(`the line inside the screen (${JSON.stringify(box)})`, box && box.x >= 0 && box.x + box.width <= 390);
  await settled();
  await page.screenshot({ path: `${out}/newestpin-2-pinned-390.png` });
  await pinLine().locator('.nav-item').click();
  await page.waitForFunction(() => location.pathname === '/life/days/2026-12-06.md');
  await page.setViewportSize({ width: 1280, height: 860 });

  // ---- unpinned from the Details ----------------------------------------------------------------------------------
  await page.goto(`${url}/life/days`);
  await openDetails(page);
  await page.locator('.table-details .table-detail').filter({ has: page.locator('.truncate', { hasText: /^Unpin the newest$/ }) }).click();
  await showResources();
  await listed('(not drawn)', 'nothing pinned once it is unpinned');
  expect(`nothing kept, got ${JSON.stringify(await things())}`, JSON.stringify(await things()) === '[]');

  // ---- a library that is gone takes its pin's line with it ----------------------------------------------------------
  await openDetails(page);
  await page.locator('.table-details .table-detail').filter({ has: page.locator('.truncate', { hasText: /^Pin the newest$/ }) }).click();
  await listed('Sunday', 'pinned again');
  await cli('table', 'remove', 'life', 'days');
  await listed('(not drawn)', 'no line for the newest of a library that is gone');
  expect(`the account's pin kept, as a pin of anything gone is, got ${JSON.stringify(await things())}`, JSON.stringify(await things()) === '["/newest/life/days/day"]');

  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log("newestpin: the newest day pinned from the library's Details, drawn by its title and opening it, moved to the day added as it was heard with one row read and nothing kept again, the same read again, at 1280 and 390, unpinned, and passed over once the library is gone");
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
