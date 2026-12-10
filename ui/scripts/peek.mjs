// A file waiting to go shows its name and opens to be looked at before it goes (`views/attaching.tsx`,
// `views/peek.tsx`, card 932); a file posted opens the same way (`views/attached.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/peek.mjs [out-dir]
//
// Ada attaches in #general's composer a CSV of 620 rows with a long name, and a text file. Each waits with its name
// under its square, on one line inside the strip, the CSV's cut short with its ending (`2026.csv`) kept and whole where
// pointed at; they are in the box, and the list stays at its newest message as the box grows by them (card 1128). The CSV's square
// pressed opens it in a dialog: its name and size, a table with its header and its first 500 rows (the first and the
// 500th read), "And 120 more rows.", nothing in it that can be typed in; Escape closes it, the keyboard back on the
// square. Enter on the text file's square opens its lines, numbered; Close closes it. Sent, the text file's line in the
// message opens the same, with Save a copy. Nothing is fetched but from the daemon. Pictures dark and light
// (`peek-*-<scheme>.png`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `peek-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const CSV_NAME = 'quarterly-report-for-the-board-2026.csv';
const CSV = ['region,quarter,revenue', ...Array.from({ length: 620 }, (_, nth) => `region ${nth + 1},Q${(nth % 4) + 1},${1000 + nth}`)].join('\n') + '\n';
const TEXT = ['Notes for the board', '', 'Revenue grew in every region.', 'The second quarter was the strongest.'].join('\n') + '\n';

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  pages.push(page);
  page.on('pageerror', (err) => problems.push(err.message));
  const asked = [];
  page.on('request', (request) => asked.push(request.url()));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.locator('.sidebar .nav-item', { hasText: 'general' }).first().click();
  await page.getByRole('heading', { name: '# general' }).waitFor();
  const composer = page.locator('.channel > .split .composer');
  const boxesOf = () =>
    page.evaluate(() =>
      Object.fromEntries(
        ['.channel > .split .composer-box', '.channel > .split .messages'].map((one) => {
          const box = document.querySelector(one).getBoundingClientRect();
          return [one, [box.left, box.top, box.width, box.height].map((figure) => Math.round(figure * 10) / 10)];
        }),
      ),
    );
  const still = await boxesOf();

  // ── Waiting: each by its name under its square ─────────────────────────
  await composer.getByLabel('Files to attach').setInputFiles([
    { name: CSV_NAME, mimeType: 'text/csv', buffer: Buffer.from(CSV) },
    { name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from(TEXT) },
  ]);
  const item = (name) => composer.locator('.attaching-item', { has: page.locator(`.attaching-name[title="${name}"]`) });
  await item('notes.txt').waitFor();
  await item(CSV_NAME).waitFor();
  const names = await composer.locator('.attaching-item').evaluateAll((all) =>
    all.map((one) => {
      const name = one.querySelector('.attaching-name');
      const start = name.querySelector('.attaching-name-start');
      const strip = one.closest('.attaching').getBoundingClientRect();
      const box = name.getBoundingClientRect();
      const tile = one.querySelector('.attaching-tile').getBoundingClientRect();
      return {
        whole: name.title,
        end: name.querySelector('.attaching-name-end')?.textContent ?? '',
        cut: start.scrollWidth > start.clientWidth + 0.5,
        oneLine: box.height < 20,
        under: box.top >= tile.bottom - 0.5,
        inside: box.left >= strip.left - 0.5 && box.right <= strip.right + 0.5 && box.bottom <= strip.bottom + 0.5,
      };
    }),
  );
  const csv = names.find((one) => one.whole === CSV_NAME);
  const text = names.find((one) => one.whole === 'notes.txt');
  expect(`both named under their squares, on one line inside the strip, got ${JSON.stringify(names)}`, names.length === 2 && names.every((one) => one.oneLine && one.under && one.inside));
  expect(`the long name cut with its ending kept, got ${JSON.stringify(csv)}`, csv.cut && csv.end === '2026.csv');
  expect(`the short name whole, got ${JSON.stringify(text)}`, !text.cut);
  const now = await boxesOf();
  // They are in the box, which grew by them (card 1128): the list stays at its newest message, ending where the box begins.
  const list = '.channel > .split .messages', box = '.channel > .split .composer-box';
  expect(`the list to end where the box begins as they came, got ${JSON.stringify(now)}`, Math.abs(now[list][1] + now[list][3] - now[box][1]) <= 1 && now[list][2] === still[list][2]);
  expect('the list to stay at its newest message', await page.locator(list).evaluate((one) => one.scrollHeight - one.scrollTop - one.clientHeight < 2));
  await page.screenshot({ path: `${out}/peek-1-waiting-${scheme}.png` });

  // ── The CSV looked at: a table of its first 500 rows ───────────────────
  const opener = (name) => item(name).locator('.attaching-open');
  await opener(CSV_NAME).click();
  const dialog = page.locator('.modal.peek[role="dialog"]');
  await dialog.locator('.peek-table tbody tr').first().waitFor();
  const table = await dialog.evaluate((one) => ({
    title: one.querySelector('.peek-head strong').textContent,
    size: one.querySelector('.peek-size').textContent,
    head: [...one.querySelectorAll('.peek-table thead th')].map((cell) => cell.textContent),
    rows: one.querySelectorAll('.peek-table tbody tr').length,
    first: [...one.querySelectorAll('.peek-table tbody tr:first-child td')].map((cell) => cell.textContent),
    last: [...one.querySelectorAll('.peek-table tbody tr:last-child td')].map((cell) => cell.textContent),
    more: one.querySelector('.peek-more')?.textContent,
    typed: one.querySelectorAll('input, textarea, select, [contenteditable="true"]').length,
  }));
  expect(`its name, kind and size at its head, got ${JSON.stringify(table)}`, table.title === CSV_NAME && table.size.startsWith('CSV ·'));
  expect(`the header and the first 500 rows, got ${JSON.stringify(table)}`, table.head.join() === 'region,quarter,revenue' && table.rows === 500 && table.first.join() === 'region 1,Q1,1000' && table.last.join() === 'region 500,Q4,1499');
  expect(`how many more rows said, got ${table.more}`, table.more === 'And 120 more rows.');
  expect(`nothing in it to change the file, got ${table.typed}`, table.typed === 0);
  await page.screenshot({ path: `${out}/peek-2-table-${scheme}.png` });
  await page.keyboard.press('Escape');
  await dialog.waitFor({ state: 'detached' });
  await page.waitForFunction(() => document.activeElement?.classList.contains('attaching-open'), null, { timeout: 5000 }).catch(() => {
    throw new Error('expected the keyboard back on the square once Escape closed it');
  });

  // ── The text file by Enter: its lines, numbered ────────────────────────
  await opener('notes.txt').focus();
  await page.keyboard.press('Enter');
  await dialog.locator('.peek-lines li').first().waitFor();
  const lines = await dialog.locator('.peek-lines li').allTextContents();
  expect(`the text's lines, got ${JSON.stringify(lines)}`, lines[0] === 'Notes for the board' && lines[2] === 'Revenue grew in every region.' && lines.length === 4);
  await page.screenshot({ path: `${out}/peek-3-text-${scheme}.png` });
  await dialog.getByRole('button', { name: 'Close' }).click();
  await dialog.waitFor({ state: 'detached' });
  expect('both still waiting once looked at', (await composer.locator('.attaching-item').count()) === 2);
  expect(`nothing over the composer moved as they were looked at`, JSON.stringify(now) === JSON.stringify(await boxesOf()));

  // ── Sent: the posted text file opens the same, with Save a copy ────────
  await composer.getByLabel('Message').fill('The figures for the board');
  await composer.getByRole('button', { name: 'Send' }).click();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.message.sending').waitFor({ state: 'detached', timeout: 10000 });
  const sent = page.locator('.channel > .split .message', { hasText: 'The figures for the board' });
  await sent.locator('.attached-file', { hasText: 'notes.txt' }).click();
  await dialog.locator('.peek-lines li').first().waitFor();
  expect('Save a copy offered for a file posted', (await dialog.locator('.peek-save').getAttribute('download')) === 'notes.txt');
  await page.screenshot({ path: `${out}/peek-4-posted-${scheme}.png` });
  await page.keyboard.press('Escape');
  await dialog.waitFor({ state: 'detached' });

  const elsewhere = asked.filter((one) => !one.startsWith(url) && !one.startsWith('data:') && !one.startsWith('blob:'));
  expect(`nothing fetched but from the daemon, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/peek-failed-${nth}.png` }).catch(() => undefined);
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
