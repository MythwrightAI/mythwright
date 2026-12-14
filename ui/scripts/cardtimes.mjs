// How long each card took, with nothing turned on (`cardtimes.ts`): on the card under its path in its Stages tab, and
// every card's on the board's Analytics.
//
//   DAEMON=../target/debug/factory node scripts/cardtimes.mjs [out-dir]
//
// Shop has a board and no fleet. One card is moved by hand to Doing, Review, back to Doing and to Done; another to
// Doing, where it stays. The board's Details offer no Card times switch. The done card's Stages tab says, under its
// path, when it was added and done and how long in all, that it was sent back once, who worked it (Ada, who moved it
// into Doing), and a line for each column it was in; the other says how long so far, with the column it is in marked
// as where it is. The board's Analytics has Card times as one table: a row a card, its columns' times, sent back,
// rounds and who worked it; filtered by how long in all as a length is written (`1d`, `2h 30m`) and by whether it is
// done, the filter kept with the view in this browser across the page read again; sorted by its column in the board's
// order; a card's name opens it in the drawer. Nothing of either lies over anything else or scrolls the page
// sideways, at a phone's width and in the light theme. The terminal says the same (`mw board activity --times`). The
// environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// how long each card took with nothing turned on, on a board with no fleet: no Card times switch in the board's
// Details; a card moved to Doing, Review, back and to Done says under its path when it was added and done, how long
// in all, sent back once, worked by Ada and a line for each column it was in; one in Doing says how long so far with
// Doing marked as where it is; the board's Analytics has Card times as one table (card 774), a row a card with a
// column of lengths each column of the board but the last, sent back, rounds, who worked it and labels; filtered by
// In all as a length is written (none longer than `1d`, every card at most `2h 30m`, the chip saying it) and by Done
// not empty, the filter there after the page is read again; sorted by its column in the board's order both ways; a
// card's name opening it in the drawer; `mw board activity --times` says the same; nothing over anything else nor
// sideways at a phone's width, in the drawer and on Analytics, and in the light theme (`cardtimes-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { closeTools, detailLines, openDetails } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'cardtimes-data');
const home = join(out, 'cardtimes-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Bake the bread');
  await cli('board', 'add', 'shop', 'Sell the loaves');
  for (const column of ['doing', 'review', 'doing', 'done']) await cli('board', 'move', 'shop-1', column);
  await cli('board', 'move', 'shop-2', 'doing');
  // A card whose name is long: on one line in Card times, cut short, never over the rows under it.
  await cli('board', 'add', 'shop', 'Report how many changes needed a rebuild of the whole workspace, and which crate each one touched first');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (how, scheme = process.env.SCHEME ?? 'dark') => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/shop/board`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.board .card').first().waitFor({ timeout: 20000 });
    return page;
  };
  const times = async (on, title, touch = false) => {
    const card = on.locator('.board .card', { hasText: title });
    await (touch ? card.tap() : card.click());
    const drawer = drawerAtRest(on);
    const tab = drawer.locator('[role="tab"][data-tab="@process"]');
    await (touch ? tab.tap() : tab.click());
    const part = drawer.locator('.card-times');
    await part.waitFor({ timeout: 20000 });
    return part;
  };
  const said = (part) => part.locator('.card-times-said').allTextContents();
  const rows = (part) => part.locator('.card-times-columns tr').evaluateAll((all) => all.map((one) => ({ column: one.dataset.column, here: one.classList.contains('here'), said: one.textContent })));
  const laid = async (on, within, what) => {
    const wrong = await pageCrowded(on, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };

  const page = await signedIn({ viewport: { width: 1280, height: 900 } });
  // ── No switch for it ──
  await openDetails(page);
  const offered = await detailLines(page);
  expect(`no Card times switch in the board's Details, got ${offered.join(' | ')}`, offered.length > 0 && !offered.some((one) => /Card times/.test(one)));
  await closeTools(page);

  // ── On the card ──
  const done = await times(page, 'Bake the bread');
  const doneSaid = await said(done);
  expect(`added, done and how long in all, sent back once, worked by Ada; got ${doneSaid.join(' / ')}`, /^Added .*, done .* · .* in all$/.test(doneSaid[0] ?? '') && (doneSaid[1] ?? '').startsWith('sent back once') && doneSaid[2] === 'Worked by Ada');
  const doneRows = await rows(done);
  expect(`a line for each column it was in, none for Done; got ${JSON.stringify(doneRows)}`, doneRows.some((one) => one.column === 'doing') && doneRows.every((one) => one.column !== 'done' && !one.here));
  await laid(page, '.drawer', 'in the drawer');
  await page.screenshot({ path: `${out}/cardtimes-1-done.png` });
  await page.keyboard.press('Escape');
  const going = await times(page, 'Sell the loaves');
  const goingSaid = await said(going);
  expect(`how long so far, never sent back; got ${goingSaid.join(' / ')}`, / so far$/.test(goingSaid[0] ?? '') && (goingSaid[1] ?? '').startsWith('never sent back'));
  const here = (await rows(going)).find((one) => one.here);
  expect(`the column it is in marked as where it is, so far; got ${JSON.stringify(await rows(going))}`, here?.column === 'doing' && here.said.endsWith('so far'));
  await page.screenshot({ path: `${out}/cardtimes-2-going.png` });
  await page.keyboard.press('Escape');

  // ── Every card's, on the board's Analytics ──
  await page.locator('.head-acts button.head-analytics').click();
  await page.locator('.analytics-page').getByRole('tab', { name: 'Card times', exact: true }).click();
  const section = page.locator('.analytics-page .analytics-times');
  await section.locator('tbody tr[data-row]').nth(2).waitFor({ timeout: 20000 });
  /** What the table shows: each row by its card, each cell by its column. */
  const cellsOf = (within) =>
    within.evaluate((at) => {
      const heads = [...at.querySelectorAll('table.grid thead tr:last-child th')].map((th) => th.dataset.column ?? '');
      return [...at.querySelectorAll('tbody tr[data-row]')].map((tr) => ({ card: tr.dataset.row, ...Object.fromEntries(heads.map((column, nth) => [column, tr.children[nth]?.textContent?.trim() ?? '']).filter(([column]) => column)) }));
    });
  const heads = await section.evaluate((at) => [...at.querySelectorAll('table.grid thead tr:last-child th[data-column]')].map((th) => th.dataset.column));
  expect(`a column for each of the board's but the last, after In all, got ${heads.join(' | ')}`, heads.slice(heads.indexOf('all') + 1, heads.indexOf('back')).join() === 'in-backlog,in-ready,in-doing,in-review' && heads.includes('worked') && heads.includes('labels'));
  expect('the times of a column marked as lengths', (await section.locator('th[data-column="in-doing"]').innerText()).includes('Doing'));
  const table = await cellsOf(section);
  expect(`a row a card, with what it was sent back and who worked it; got ${JSON.stringify(table)}`, table.map((one) => one.card).join() === 'shop-1,shop-2,shop-3' && table[0].back === '1' && table[0].worked === 'Ada' && table[1].back === '0' && table[0].status === 'Done' && table[1].done === '');
  const spilled = await section.locator('tbody tr[data-row]').evaluateAll((all) =>
    all
      .map((row) => ({ row: row.getBoundingClientRect(), name: row.querySelector('.cell-opens').getBoundingClientRect(), card: row.dataset.row }))
      .filter(({ row, name }) => name.top < row.top - 0.5 || name.bottom > row.bottom + 0.5)
      .map(({ card }) => card),
  );
  expect(`every card's name inside its own row, got ${spilled.join(', ') || 'none'} spilling over`, spilled.length === 0);
  await page.screenshot({ path: `${out}/cardtimes-3-analytics.png`, fullPage: true });

  // ── Filtered and sorted as a table's rows are: a length as people write it, a day, a number ──
  const dropdown = page.locator('.dropdown[role="dialog"]');
  const shown = async (what, wanted) => {
    const done = await page
      .waitForFunction((want) => [...document.querySelectorAll('.analytics-times tbody tr[data-row]')].map((tr) => tr.dataset.row).join() === want, wanted.join(), { timeout: 10_000 })
      .then(() => true, () => false);
    if (!done) throw new Error(`expected ${what}: ${wanted.join()}, got ${(await cellsOf(section)).map((one) => one.card).join()}`);
  };
  const addFilter = async (name) => {
    const more = section.locator('.view-chip-add');
    await ((await more.count()) > 0 ? more : section.locator('.view-filter-open')).click();
    await dropdown.locator('.tune-pick-box').fill(name);
    await page.keyboard.press('Enter');
    await dropdown.locator('.tune-editor').waitFor();
  };
  await addFilter('In all');
  expect('a length compared as a length', (await dropdown.locator('.tune-is').inputValue()) === 'gt' && (await dropdown.locator('input.tune-value').getAttribute('placeholder')).startsWith('A length'));
  await dropdown.locator('input.tune-value').fill('1d');
  await dropdown.locator('input.tune-value').press('Enter');
  await shown('none longer than a day in all', []);
  await dropdown.locator('.tune-is').selectOption('le');
  await dropdown.locator('input.tune-value').fill('2h 30m');
  await dropdown.locator('input.tune-value').press('Enter');
  await shown('every card at most two and a half hours', ['shop-1', 'shop-2', 'shop-3']);
  const lengthChip = await section.locator('.view-chip[data-chip="all"] .view-chip-said').getAttribute('aria-label');
  expect(`the chip says the length as written, got ${lengthChip}`, lengthChip === 'In all: is at most 2h 30m');
  await page.keyboard.press('Escape');
  await section.locator('.view-chip[data-chip="all"] .view-chip-out').click();
  await addFilter('Done');
  await dropdown.locator('.tune-is').selectOption('filled');
  await shown('the cards that are done', ['shop-1']);
  await page.keyboard.press('Escape');
  await page.screenshot({ path: `${out}/cardtimes-4-filtered.png` });
  // Kept with the view in this browser: there when the page is read again.
  await page.reload();
  await page.locator('.analytics-page').getByRole('tab', { name: 'Card times', exact: true }).waitFor({ timeout: 20000 });
  await page.locator('.analytics-page').getByRole('tab', { name: 'Card times', exact: true }).click();
  await shown('the done cards still, after the page was read again', ['shop-1']);
  await section.locator('.view-chip[data-chip="done"] .view-chip-out').click();
  await shown('every card again', ['shop-1', 'shop-2', 'shop-3']);
  await section.locator('.view-sort-open').click();
  await dropdown.locator('.tune-pick-box').fill('Column');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-sort').first().waitFor();
  await dropdown.locator('.tune-sort').first().locator('select').nth(1).selectOption('down');
  await shown("the board's order, the last column first", ['shop-1', 'shop-2', 'shop-3']);
  await dropdown.locator('.tune-sort').first().locator('select').nth(1).selectOption('up');
  await shown("the board's order, the first column first", ['shop-3', 'shop-2', 'shop-1']);
  await page.keyboard.press('Escape');
  await section.locator('tr[data-row="shop-2"] .cell-opens').click();
  await drawerAtRest(page).locator('.card-tabs').waitFor({ timeout: 10000 });
  const titled = await drawerAtRest(page).textContent();
  expect(`the card opened in the drawer, got ${titled.slice(0, 80)}`, titled.includes('shop-2'));
  await page.keyboard.press('Escape');
  const printed = (await cli('board', 'activity', 'shop', '--times')).stdout;
  expect(`the terminal to say the same, got ${printed}`, /shop-1 Bake the bread\s+done/.test(printed) && /shop-2 Sell the loaves\s+doing\s+.* so far/.test(printed));

  // ── At a phone's width, and in the light theme ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await times(phone, 'Bake the bread', true);
  expect('the times on a phone', (await rows(small)).length >= 2);
  await laid(phone, '.drawer', "in the drawer at a phone's width");
  await phone.screenshot({ path: `${out}/cardtimes-4-phone-card.png` });
  await phone.keyboard.press('Escape');
  await phone.locator('button.head-analytics').tap();
  await phone.locator('.analytics-page').getByRole('tab', { name: 'Card times', exact: true }).tap();
  await phone.locator('.analytics-page .analytics-times tbody tr[data-row]').nth(1).waitFor({ timeout: 20000 });
  await laid(phone, '.analytics-page', "on Analytics at a phone's width");
  await phone.screenshot({ path: `${out}/cardtimes-5-phone-analytics.png`, fullPage: true });
  const light = await signedIn({ viewport: { width: 1280, height: 900 } }, 'light');
  const lit = await times(light, 'Sell the loaves');
  const colours = await lit.locator('tr.here td.num').evaluate((one) => [getComputedStyle(one).color, getComputedStyle(one.closest('.drawer')).backgroundColor]);
  expect(`where it is marked apart from the drawer in the light theme, got ${colours}`, colours[0] !== colours[1]);
  await laid(light, '.drawer', 'in the light theme');
  await light.screenshot({ path: `${out}/cardtimes-6-light.png` });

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
