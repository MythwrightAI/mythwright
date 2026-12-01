// How long each card took, with nothing turned on (`cardtimes.ts`): on the card under its path in its Stages tab, and
// every card's on the board's Analytics.
//
//   DAEMON=../target/debug/factory node scripts/cardtimes.mjs [out-dir]
//
// Shop has a board and no fleet. One card is moved by hand to Doing, Review, back to Doing and to Done; another to
// Doing, where it stays. The board's gear offers no Card times switch. The done card's Stages tab says, under its
// path, when it was added and done and how long in all, that it was sent back once, who worked it (Ada, who moved it
// into Doing), and a line for each column it was in; the other says how long so far, with the column it is in marked
// as where it is. The board's Analytics has Card times: a row a card, its columns' times, sent back, rounds and who
// worked it; a card's name opens it in the drawer. Nothing of either lies over anything else or scrolls the page
// sideways, at a phone's width and in the light theme. The terminal says the same (`mw board activity --times`). The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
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
  await page.getByRole('button', { name: 'More for this page' }).click();
  const offered = await page.locator('[role="menu"] [role^="menuitem"]').allTextContents();
  expect(`no Card times switch in the board's gear, got ${offered.join(' | ')}`, offered.length > 0 && !offered.some((one) => /Card times/.test(one)));
  await page.keyboard.press('Escape');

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
  await section.locator('tbody tr').nth(2).waitFor({ timeout: 20000 });
  const heads = await section.locator('thead th').allTextContents();
  expect(`a column for each of the board's but the last, got ${heads.join(' | ')}`, heads.slice(heads.indexOf('In all') + 1, heads.indexOf('Sent back')).join() === 'Backlog,Ready,Doing,Review' && heads.at(-1) === 'Worked by');
  const table = await section.locator('tbody tr').evaluateAll((all) => all.map((one) => ({ card: one.dataset.card, cells: [...one.querySelectorAll('td')].map((cell) => cell.textContent) })));
  expect(`a row a card, with what it was sent back and who worked it; got ${JSON.stringify(table)}`, table.map((one) => one.card).join() === 'shop-1,shop-2,shop-3' && table[0].cells.at(-3) === '1' && table[0].cells.at(-1) === 'Ada' && table[1].cells.at(-3) === '0');
  const spilled = await section.locator('tbody tr').evaluateAll((all) =>
    all
      .map((row) => ({ row: row.getBoundingClientRect(), name: row.querySelector('.analytics-times-card').getBoundingClientRect(), card: row.dataset.card }))
      .filter(({ row, name }) => name.top < row.top - 0.5 || name.bottom > row.bottom + 0.5)
      .map(({ card }) => card),
  );
  expect(`every card's name inside its own row, got ${spilled.join(', ') || 'none'} spilling over`, spilled.length === 0);
  const long = section.locator('tr[data-card="shop-3"] .analytics-times-card');
  expect('a long name cut short on one line, whole where it is pointed at', (await long.evaluate((one) => one.scrollWidth > one.clientWidth)) && (await long.getAttribute('title')).startsWith('Report how many changes'));
  await page.screenshot({ path: `${out}/cardtimes-3-analytics.png`, fullPage: true });
  await section.getByRole('button', { name: 'Sell the loaves' }).click();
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
  await phone.screenshot({ path: `${out}/cardtimes-4-phone.png` });
  await phone.keyboard.press('Escape');
  await phone.locator('button.head-analytics').tap();
  await phone.locator('.analytics-page').getByRole('tab', { name: 'Card times', exact: true }).tap();
  await phone.locator('.analytics-page .analytics-times tbody tr').nth(1).waitFor({ timeout: 20000 });
  await laid(phone, '.analytics-page', "on Analytics at a phone's width");
  await phone.screenshot({ path: `${out}/cardtimes-5-phone-analytics.png`, fullPage: true });
  const light = await signedIn({ viewport: { width: 1280, height: 900 } }, 'light');
  const lit = await times(light, 'Sell the loaves');
  const colours = await lit.locator('tr.here td').evaluate((one) => [getComputedStyle(one).color, getComputedStyle(one.closest('.drawer')).backgroundColor]);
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
