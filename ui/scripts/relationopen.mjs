// A relation's items open at their own Details, with the arrow other links
// have (card 1096): the insights example's Merge trains filled by a train
// that brought one card, and one that brought two. Held here:
//
//   - in the table, the Cards cell of the train of one card has the arrow
//     (`Go to Hang the sign`) where it is pointed at, and the cell of two
//     none, each of its cards pressed on;
//   - a card pressed in a cell opens on its board in the table's place, its
//     drawer at its Details, the table's tab gone and the board's there;
//   - the train opened, its Details say Cards as links, each with the
//     arrow, and one pressed opens that card on its board at its Details,
//     though its Comments were last showing there;
//   - and the page at 1280 and a phone's 390 (`relationopen-*.png`).
//
//   DAEMON=../target/debug/factory node scripts/relationopen.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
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
const data = join(out, 'relationopen-data');
const home = join(out, 'relationopen-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
let key = '';
const said = (topic, body) => run(binary, ['emit', topic, '--from', 'gate.sh', '--data', JSON.stringify(body), '--token', key, '--url', url], { cwd: repo, env });

let failed = null;
let last = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  for (const title of ['Hang the sign', 'Paint the door', 'Sweep the floor']) await cli('board', 'add', 'shop', title);
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/merge-trains.toml');
  key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:train.landed', '--json')).stdout).token;
  await said('train.landed', { release: 'aaaaaaa1', landed: '2026-12-07T09:05:00+01:00', cards: ['shop-1'] });
  await said('train.landed', { release: 'bbbbbbb2', landed: '2026-12-07T18:17:00+01:00', cards: ['shop-2', 'shop-3'] });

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'en-US', timezoneId: 'Europe/Zagreb' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  last = page;
  const trains = async () => {
    await page.evaluate(() => (location.hash = '/table/shop/merge-trains'));
    await page.locator('table.grid tbody tr[data-row]').nth(1).waitFor();
  };
  await page.goto(`${url}/#/table/shop/merge-trains`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('table.grid tbody tr[data-row]').nth(1).waitFor();
  // The window's tabs, each closed by its ✕: not the tabs of a view or of the drawer.
  /** At a phone's width the side panel has the screen as it is narrowed: put away, so the page is what shows. */
  const phoneShows = async () => {
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    const pressed = page.locator('.rail button[aria-pressed="true"]');
    if (await pressed.count()) await pressed.first().click();
    await page.getByPlaceholder('Search these channels').waitFor({ state: 'hidden' });
    await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'));
    await page.locator('.drawer .field-read[data-field="cards"]').waitFor();
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  };
  const tabs = () => page.locator('[role="tablist"] [role="tab"]').evaluateAll((all) => all.map((one) => one.textContent.trim()).filter((one) => one.endsWith('✕')));
  const cardsCell = (release) => page.locator('table.grid tbody tr[data-row]', { has: page.locator('td', { hasText: release }) }).locator('td').filter({ has: page.locator('.cell-names') });
  /** The card open in the drawer (its head says its id), at which of its tabs. */
  const drawn = async (card) => {
    const head = page.locator('.drawer').getByText(card, { exact: true }).first();
    await head.waitFor();
    const at = page.locator('.drawer [role="tab"][aria-selected="true"]').first();
    await at.waitFor();
    return (await at.textContent()).trim();
  };

  // ── In the table: the arrow on a cell of one card, none on a cell of two ──
  const one = cardsCell('aaaaaaa1');
  await one.hover();
  const arrow = one.getByRole('button', { name: 'Go to Hang the sign' });
  await arrow.waitFor();
  expect('no arrow on a cell of two cards', (await cardsCell('bbbbbbb2').locator('.grid-open-named').count()) === 0);
  await page.screenshot({ path: `${out}/relationopen-1-arrow-1280.png` });

  // ── A card pressed in a cell of two opens on its board in the table's place, at its Details ──
  const before = await tabs();
  await cardsCell('bbbbbbb2').locator('.cell-names', { hasText: 'Sweep the floor' }).click();
  expect(`the card to open at its Details, at ${await drawn('shop-3')}`, (await drawn('shop-3')) === 'Details');
  await page.getByRole('tab', { name: /Shop board/ }).first().waitFor();
  const after = await tabs();
  expect(`the board in the table's place, the tabs ${JSON.stringify(before)} then ${JSON.stringify(after)}`, after.length === before.length && !after.some((one) => one.includes('Merge trains')));
  await page.screenshot({ path: `${out}/relationopen-2-card-1280.png` });
  // Its Comments shown, for the next opening to go back to its Details all the same.
  await page.locator('.drawer [role="tab"]', { hasText: 'Comments' }).first().click();

  // ── The arrow pressed opens its card ──
  await trains();
  await cardsCell('aaaaaaa1').hover();
  await cardsCell('aaaaaaa1').getByRole('button', { name: 'Go to Hang the sign' }).click();
  expect('the arrow to open its card at its Details', (await drawn('shop-1')) === 'Details');

  // ── The train's Details: Cards as links with the arrow, one pressed opens its card at its Details ──
  await trains();
  const train = page.locator('table.grid tbody tr[data-row]', { has: page.locator('td', { hasText: 'bbbbbbb2' }) });
  await train.locator('td').first().hover();
  await train.locator('button.grid-open').click();
  const cards = page.locator('.drawer .field-read[data-field="cards"]');
  await cards.waitFor();
  const links = cards.locator('.relation-link');
  expect(`two links, each with its arrow, got ${await links.count()}`, (await links.count()) === 2 && (await cards.locator('.relation-link .relation-link-arrow svg').count()) === 2);
  await page.screenshot({ path: `${out}/relationopen-3-details-1280.png` });
  await page.setViewportSize({ width: 390, height: 844 });
  await phoneShows();
  await page.screenshot({ path: `${out}/relationopen-3-details-390.png` });
  const past = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(`nothing to scroll the page sideways at a phone's width, and it went past by ${past}`, past <= 1);
  await page.setViewportSize({ width: 1280, height: 800 });
  await cards.getByRole('button', { name: 'Open Sweep the floor' }).click();
  expect('a link of Details to open its card at its Details, though its Comments were showing last', (await drawn('shop-3')) === 'Details');
  await page.screenshot({ path: `${out}/relationopen-4-from-details-1280.png` });
  expect(`no error on the page, and there were: ${problems.join('; ')}`, problems.length === 0);
  console.log('relationopen: a relation opens each item at its Details, in the table\'s place, the arrow beside it');
} catch (error) {
  failed = error;
  if (last) await last.screenshot({ path: `${out}/relationopen-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
