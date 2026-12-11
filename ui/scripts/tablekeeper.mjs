// A table's head: its name, how many rows it has and who keeps them (card 1291; the owner, 2026-12-10, of the head of
// Bugs found: "this title / description looks weird": the name wrapped onto two lines with room beside it, `373
// founds` under it, and `written by what keeps it`, which says nothing a person can use).
//
//   DAEMON=../target/debug/factory node scripts/tablekeeper.mjs [out-dir]
//
// Shop has a table a pipeline fills from `bug.found` (Bugs the nightly runs of the shop have found, thirty rows), a
// table its blueprint keeps and says what it is for (notes), a table people write (builds) and its board. Held here,
// at 1280, 900 and 390:
//
//   - the kept table's name is one line: whole where there is room (1280 and 900), cut with an ellipsis at 390, never
//     wrapped word by word, its whole name said where it is pointed at;
//   - its rows are counted as rows (`30 rows`), never as a plural made of a word of its name (`30 founds`);
//   - its head names what keeps it, `Kept by the pipeline` and the pipeline's name, which opens the pipeline;
//   - the blueprint's table says what it is for first and then the blueprint that keeps it, counted in its own words;
//   - the table people write says nothing of a keeper, counted in its words (`2 builds`);
//   - the board's head is one line too;
//   - and nothing on a page throws.
//
// Screenshots `tablekeeper-<table>-<width>.png`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tablekeeper-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
// Long enough to be cut at a phone's width, and ending as the owner's Bugs found does, in a word that is no noun.
const BUGS = 'Bugs the nightly runs of the shop have found';
const ROWS = 30;

const TABLES = blueprint({
  name: 'shop-tables',
  holds: ['projects'],
  steps: [
    { key: 'builds', do: 'collection.ensure', with: { name: 'builds', fields: { title: { type: 'text', required: true } }, views: { all: { kind: 'table' } } } },
    { key: 'notes', do: 'collection.ensure', with: { name: 'notes', by_hand: false, description: 'What the nightly runs noticed, one note a run.', fields: { title: { type: 'text', required: true } }, views: { all: { kind: 'table' } } } },
  ],
});
const CONTRACT = `name = "${BUGS}"
fills = "bugs-found"

[source]
kind = "event"
topic = "bug.found"

[sync]
when = "each"
key = "card"

[[fields]]
from = "title"
to = "title"
kind = "text"

[[fields]]
from = "card"
to = "card"
kind = "text"
`;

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
  await cli('project', 'create', 'Shop', '--bare');
  await cli('apply', 'std/board', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'shop-tables', '--project', 'shop');
  for (const name of ['Cart', 'Checkout']) await cli('record', 'add', 'shop', 'builds', `title=${name}`);
  for (const name of ['Slow cart', 'Lost basket']) await cli('record', 'add', 'shop', 'notes', `title=${name}`, '--override');
  await cli('board', 'add', 'shop', 'Lay the floor');
  const contract = join(out, `${own}-bugs.toml`);
  await writeFile(contract, CONTRACT);
  await cli('pipeline', 'set', 'shop', contract);
  const key = JSON.parse((await cli('key', 'nightly', '--scope', 'emit:bug.found', '--json')).stdout).token;
  for (let nth = 1; nth <= ROWS; nth += 1) {
    const body = { project: 'shop', title: `Bug ${nth} of the nightly run`, card: `shop-${100 + nth}` };
    await run(binary, ['emit', 'bug.found', '--from', 'nightly.sh', '--data', JSON.stringify(body), '--token', key, '--url', url], { cwd: repo, env });
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const misses = [];
  const expect = (what, ok) => {
    if (!ok) misses.push(what);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes').waitFor();
  const head = page.locator('.view:not([data-away]) .split .view-head').first();
  // How many lines an element's words are drawn on: as many as its box is tall, a line at a time.
  const linesIn = (locator) => locator.evaluate((element) => Math.round(element.getBoundingClientRect().height / (parseFloat(getComputedStyle(element).lineHeight) || parseFloat(getComputedStyle(element).fontSize) * 1.25)));
  const said = (locator) => locator.evaluate((one) => one.textContent.replace(/\s+/g, ' ').trim());
  // How many lines the name's words are drawn on, whether they are cut, and what is said where it is pointed at.
  const named = async () => {
    return head.locator('h1').evaluate((h1) => {
      const words = h1.querySelector('.table-title-name') ?? h1;
      // As many lines as its words' box is tall, a line at a time.
      const tops = { size: Math.round(words.getBoundingClientRect().height / (parseFloat(getComputedStyle(words).lineHeight) || parseFloat(getComputedStyle(words).fontSize) * 1.25)) };
      const cutting = words.querySelector('.table-title-words') ?? words;
      return { lines: tops.size, cut: cutting.scrollWidth > cutting.clientWidth + 1, ellipsis: getComputedStyle(cutting).textOverflow === 'ellipsis', title: (words.getAttribute('title') ?? '') + ' ' + (h1.getAttribute('title') ?? ''), text: h1.textContent.trim() };
    });
  };
  const opened = async (name, rows = true) => {
    await page.goto(`${url}/shop/${name}`);
    if (rows) await page.locator('.view:not([data-away]) .split table.grid tbody tr[data-row]').first().waitFor();
    await head.locator('h1').waitFor();
  };
  const shot = async (name, width) => {
    const box = await head.boundingBox();
    await page.screenshot({ path: `${out}/tablekeeper-${name}-${width}.png`, clip: { x: 0, y: 0, width, height: Math.min(page.viewportSize().height, (box?.y ?? 0) + (box?.height ?? 0) + 160) } });
  };

  for (const width of [1280, 900, 390]) {
    await page.setViewportSize({ width, height: 800 });
    // ── The kept table: one line, counted as rows, its keeper named and a way to it ──
    await opened('bugs-found');
    await page.waitForFunction((rows) => document.querySelector('.view:not([data-away]) .split .view-head h1 + .muted')?.textContent.replace(/\s+/g, ' ').trim().startsWith(`${rows} `), ROWS);
    await head.locator('.table-kept').waitFor();
    await head.locator('.table-kept a, .table-kept [data-placed]').first().waitFor({ timeout: 5_000 }).catch(() => undefined);
    const bugs = await named();
    expect(`at ${width} the kept table's name on one line, got ${bugs.lines} (${bugs.text})`, bugs.lines === 1);
    if (width === 390) expect(`at 390 its name cut with an ellipsis, got ${JSON.stringify(bugs)}`, bugs.cut && bugs.ellipsis);
    else expect(`at ${width} its name whole, got ${JSON.stringify(bugs)}`, !bugs.cut);
    expect(`at ${width} its whole name said where it is pointed at, got "${bugs.title}"`, bugs.title.includes(BUGS));
    const counting = await said(head.locator('h1 + .muted'));
    expect(`at ${width} its rows counted as rows, "${ROWS} rows", got "${counting}"`, counting === `${ROWS} rows`);
    const keeper = await said(head.locator('.table-kept'));
    expect(`at ${width} its head to say "Kept by the pipeline ${BUGS}", got "${keeper}"`, keeper === `Kept by the pipeline ${BUGS}`);
    const way = head.locator('.table-kept').getByRole('link', { name: BUGS, exact: true });
    expect(`at ${width} the pipeline's name a link`, (await way.count()) === 1);
    const why = (await head.locator('.table-kept').getAttribute('title')) ?? '';
    expect(`at ${width} its words to say plainly that nobody adds a row by hand, got "${why}"`, /nobody can add/i.test(why) && why.includes(BUGS));
    await shot('kept', width);
    if (width === 1280 && (await way.count()) === 1) {
      await way.click();
      const went = await page.waitForFunction((name) => [...document.querySelectorAll('.view:not([data-away]) h1, .view:not([data-away]) h2')].some((one) => one.textContent.includes(name)) && !location.pathname.endsWith('/bugs-found'), BUGS, { timeout: 10_000 }).then(() => true, () => false);
      expect(`the pipeline's name to open the pipeline, at ${page.url()}`, went);
    }

    // ── The blueprint's table: what it is for, then what keeps it ──
    await opened('notes');
    await head.locator('.table-kept').waitFor();
    const notes = await named();
    expect(`at ${width} the notes' name on one line, got ${notes.lines}`, notes.lines === 1);
    const noted = await said(head.locator('h1 + .muted'));
    expect(`at ${width} the notes counted as notes, got "${noted}"`, noted === '2 notes');
    await page.waitForFunction(() => /Kept by/.test(document.querySelector('.view:not([data-away]) .split .view-head .table-kept')?.textContent ?? ''), null, { timeout: 10_000 }).catch(() => undefined);
    const about = await said(head.locator('.head-title'));
    expect(`at ${width} the notes' head to say what it is for and then what keeps it, got "${about}"`, /What the nightly runs noticed, one note a run\..*Kept by shop-tables/.test(about));
    await shot('described', width);

    // ── The table people write: its words, no keeper ──
    await opened('builds');
    const builds = await said(head.locator('h1 + .muted'));
    expect(`at ${width} the builds counted as builds, got "${builds}"`, builds === '2 builds');
    expect(`at ${width} no keeper named over a table people write`, (await head.locator('.table-kept').count()) === 0);
    expect(`at ${width} the builds' name on one line`, (await named()).lines === 1);
    await shot('written', width);

    // ── The board ──
    await page.goto(`${url}/shop/board`);
    const board = page.locator('.view:not([data-away]) .view-head h1').first();
    await board.waitFor();
    const lines = await linesIn(board);
    expect(`at ${width} the board's name on one line, got ${lines}`, lines === 1);
    const box = await page.locator('.view:not([data-away]) .view-head').first().boundingBox();
    await page.screenshot({ path: `${out}/tablekeeper-board-${width}.png`, clip: { x: 0, y: 0, width, height: Math.min(800, (box?.y ?? 0) + (box?.height ?? 0) + 160) } });
  }
  expect(`nothing to throw, got ${problems.join(' | ')}`, problems.length === 0);
  if (misses.length) throw new Error(`expected:\n  - ${misses.join('\n  - ')}`);
  console.log('tablekeeper: the name on one line, rows counted as rows, the keeper named and linked, at 1280, 900 and 390');
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((done) => daemon.once('exit', done));
  if (!failed) for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
