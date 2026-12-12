// A board's Analytics, opened from its head and read as a page of its own.
//
//   DAEMON=../target/debug/factory node scripts/analysed.mjs [out-dir]
//
// Ada owns the factory; Nell came by an invitation; scout is an agent the
// factory does not start, joined from a home of its own. Ada adds three
// cards to the shop's board and carries the first to Done; Nell says
// something on the second; scout reads the board and the first card (an
// agent reading a card through the API looks at it) and says something on
// the third. Ada opens the board: Analytics stands in its head beside
// Follow and opens a tab of its own. Who looked lists Ada, Nell and scout
// (marked an agent), each with their views and face; the chart has today's views and
// viewers; Who did what counts Ada's three cards made and one finished, the
// factory's bot drawn by its face, as one table sorted by a column as any table is. Everything that happened is every card's
// history newest first; held to Nell, it is her line alone, and held to
// nobody again it is all of it. A card moved from the terminal while the
// page is open comes in at the top without the page being read again by
// hand, and a line opens its card in the drawer. Nothing of the page lies
// over anything else or scrolls sideways, on a desk and at a phone's
// width. Settings has Views, with Ada's own switch and the factory's.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a board's Analytics from Analytics beside Follow in its head, a tab of its own: who looked (people and an agent
// marked so, each with their views), today's views and viewers in the chart, who did what counted as one table (card
// 774), the factory's bot by its face, sorted by Commented from the view's Sort, everything that happened newest
// first, held to a person and to a kind and back, a move made from the terminal coming in at the top as it happens, a
// line opening its card in the drawer; nothing over anything else on a desk and at a phone's width; System's Views
// with one's own switch and the factory's.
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
const data = join(out, 'analysed-data');
const home = join(out, 'analysed-home');
const hers = join(out, 'analysed-home-nell');
const outside = join(out, 'analysed-home-scout');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers, outside]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers, outside]) await mkdir(dir, { recursive: true });
// The daemon and each command line are given a home of their own, so that nothing here reads or writes what a
// factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
/** A command of the agent's own home handed `said` on standard input. */
const handed = (said, ...args) =>
  new Promise((done) => {
    const child = spawn(binary, [...args, '--url', url], { cwd: repo, env: as(outside), stdio: ['pipe', 'pipe', 'pipe'] });
    let printed = '';
    for (const stream of [child.stdout, child.stderr]) stream.on('data', (chunk) => (printed += chunk));
    child.on('close', (code) => done({ ok: code === 0, said: printed }));
    child.stdin.end(`${said}\n`);
  });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', 'Shop');
  for (const title of ['Sell mugs', 'Sell tea', 'Sell cups']) await cli('board', 'add', 'shop', title);
  // Carried by hand, never to Ready: nothing is asked of the fleet's worker.
  await cli('board', 'move', 'shop-1', 'doing');
  await cli('board', 'move', 'shop-1', 'done');
  await nell('board', 'shop');
  await nell('record', 'comment', 'shop-2', 'Which', 'tea?');
  const invited = (await cli('agent', 'invite', 'scout', '--project', 'shop', '--template', 'helper')).stdout;
  const invitation = invited.split('\n').find((line) => line.trim().startsWith('enrol_'))?.trim();
  const joined = await handed(invitation, 'agent', 'join');
  if (!joined.ok) throw new Error(`expected the agent to join, got ${joined.said}`);
  const scout = (...args) => run(binary, ['--as', 'scout', ...args, '--url', url], { cwd: repo, env: as(outside) });
  await scout('board', 'shop');
  await scout('record', 'show', 'shop-1');
  await scout('record', 'comment', 'shop-3', 'Cups', 'come', 'in', 'threes.');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const shown = async (locator, what) => {
    await locator.first().waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const DESK = { viewport: { width: 1280, height: 900 } };
  const signedIn = async (to, how = DESK) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.analytics-page');
    expect(`nothing of the page over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => [document.documentElement, document.querySelector('.analytics-page')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };

  // ── Opened from the board's head ───────────────────────────────────────
  const page = await signedIn(`${url}/shop/board`);
  const opener = page.locator('.head-acts button.head-analytics');
  await shown(opener, 'Analytics in the board s head');
  const follow = page.locator('.head-acts button.head-follow');
  const [at, beside] = await Promise.all([opener.boundingBox(), follow.boundingBox()]);
  expect(`Analytics beside Follow, got ${JSON.stringify([at, beside])}`, at && beside && Math.abs(at.y - beside.y) < 6 && beside.x > at.x);
  await opener.click();
  const analytics = page.locator('.analytics-page');
  await shown(analytics, 'the Analytics page');
  // Its parts are tabs: Views first, then Members, Card times (a board's) and History.
  const tabTo = async (on, name) => {
    await on.locator('.analytics-page .analytics-tabs').getByRole('tab', { name, exact: true }).click();
    await on.locator(`.analytics-page [role="tabpanel"][aria-label="${name}"]`).waitFor({ timeout: 10000 });
  };
  const tabsSaid = await analytics.locator('.analytics-tabs').getByRole('tab').allInnerTexts();
  expect(`its parts as tabs, got ${tabsSaid.join(' | ')}`, tabsSaid.join(' | ') === 'Views | Members | Card times | History');
  await shown(page.locator('.tab', { hasText: 'Shop board analytics' }), 'a tab of its own, called after the board');

  // Who looked: Ada (this page), Nell and the agent, each with their views.
  const viewers = analytics.locator('.analytics-viewers tbody tr');
  await shown(viewers.nth(2), 'three who looked');
  const named = await viewers.locator('.analytics-name').allInnerTexts();
  expect(`Ada, Nell and scout among who looked, got ${named.join(', ')}`, ['Ada', 'Nell', 'scout'].every((who) => named.some((one) => one.startsWith(who))));
  expect('scout marked an agent', (await analytics.locator('.analytics-viewers tr[data-viewer="agent:scout"] .analytics-agent').count()) === 1);
  const scoutViews = Number(await analytics.locator('.analytics-viewers tr[data-viewer="agent:scout"] td.num').innerText());
  expect(`scout's board and card each a view, got ${scoutViews}`, scoutViews >= 2);
  // Today's views and viewers, as the chart has them.
  const today = analytics.locator('.analytics-chart g[data-views]:not([data-views="0"])').last();
  await shown(today, 'a day of views in the chart');
  const [views, viewersToday] = await Promise.all([today.getAttribute('data-views'), today.getAttribute('data-viewers')]);
  expect(`today's views and viewers, got ${views} and ${viewersToday}`, Number(views) >= 4 && Number(viewersToday) === 3);
  expect('a bar of today s views', (await today.locator('rect.views-bar').count()) === 1);

  // Who did what, counted, as one table, and sorted by a column as any table is.
  await tabTo(page, 'Members');
  const counts = analytics.locator('.analytics-counts');
  const ada = counts.locator('tbody tr[data-row]', { hasText: 'Ada' });
  await shown(ada, 'Ada in Who did what');
  const cellsOf = () =>
    counts.evaluate((at) => {
      const heads = [...at.querySelectorAll('table.grid thead tr:last-child th')].map((th) => th.dataset.column ?? '');
      return [...at.querySelectorAll('tbody tr[data-row]')].map((tr) => ({ row: tr.dataset.row, ...Object.fromEntries(heads.map((column, nth) => [column, tr.children[nth]?.textContent?.trim() ?? '']).filter(([column]) => column)) }));
    });
  const adaCells = (await cellsOf()).find((one) => one.who === 'Ada');
  expect(`Ada made three and finished one, got ${JSON.stringify(adaCells)}`, adaCells?.made === '3' && adaCells?.finished === '1');
  // The factory's bot, which said the card reached Done, by its own face.
  const bot = counts.locator('tbody tr[data-row^="bot:"] .cell-who');
  await shown(bot, 'the factory s bot in Who did what');
  expect('the bot drawn by its face', (await bot.locator('.avatar.face.bot').count()) === 1);
  const dropdown = page.locator('.dropdown[role="dialog"]');
  await counts.locator('.view-sort-open').click();
  await dropdown.locator('.tune-pick-box').fill('Commented');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-sort').first().waitFor();
  await dropdown.locator('.tune-sort').first().locator('select').nth(1).selectOption('down');
  await page.keyboard.press('Escape');
  await shown(counts.locator('th[data-column="commented"][aria-sort="descending"]'), 'Commented sorted most first');
  const first = (await cellsOf())[0]?.who;
  expect(`one who commented first, got ${first}`, first === 'Nell' || first === 'scout');

  // Everything that happened, newest first, and held to Nell.
  await tabTo(page, 'History');
  const lines = analytics.locator('.analytics-feed .analytics-line');
  await shown(lines.nth(5), 'every card s history');
  expect('the newest first: what scout said on shop-3', (await lines.first().innerText()).includes('Cups come in threes.'));
  await page.screenshot({ path: `${out}/analysed-01-page${looked}.png`, fullPage: true });
  await laid(page, 'on a desk');
  const all = await lines.count();
  await analytics.getByLabel('Who did it').selectOption({ label: 'Nell' });
  await page.waitForFunction(() => {
    const shown = [...document.querySelectorAll('.analytics-feed .analytics-line')];
    return shown.length === 1 && shown[0].textContent.includes('Which tea?');
  }, null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the feed held to Nell to be her line alone');
  });
  await page.screenshot({ path: `${out}/analysed-02-by-nell${looked}.png`, fullPage: true });
  await analytics.getByLabel('What kind of change').selectOption({ label: 'Commented' });
  await analytics.getByLabel('Who did it').selectOption({ label: 'Anybody' });
  await page.waitForFunction(() => document.querySelectorAll('.analytics-feed .analytics-line[data-kind="commented"]').length === 2 && document.querySelectorAll('.analytics-feed .analytics-line').length === 2, null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the feed held to what was said to be the two comments');
  });
  await analytics.getByLabel('What kind of change').selectOption({ label: 'Any change' });
  await page.waitForFunction((all) => document.querySelectorAll('.analytics-feed .analytics-line').length === all, all, { timeout: 10000 });

  // Followed as it happens: a card moved from the terminal comes in at the top.
  await cli('board', 'move', 'shop-2', 'doing');
  await page.waitForFunction(() => document.querySelector('.analytics-feed .analytics-line')?.textContent.includes('moved it from'), null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the move made from the terminal at the top of the feed');
  });
  expect('the move on shop-2', (await lines.first().innerText()).includes('shop-2'));

  // A line opens its card in the drawer.
  await lines.first().locator('.analytics-record').click();
  await shown(drawerAtRest(page), 'the card in the drawer');
  await page.waitForFunction(() => [...document.querySelectorAll('.drawer[data-rest] input, .drawer[data-rest] textarea')].some((one) => one.value === 'Sell tea'), null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the card the line is of, Sell tea, in the drawer');
  });
  await page.screenshot({ path: `${out}/analysed-03-card${looked}.png` });
  await page.keyboard.press('Escape');

  // ── At a phone's width ─────────────────────────────────────────────────
  const phone = await signedIn(`${url}/shop/board`, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await shown(phone.locator('button.head-analytics'), 'Analytics on a phone');
  await phone.locator('button.head-analytics').tap();
  await phone.locator('.analytics-page .analytics-tabs').getByRole('tab', { name: 'History', exact: true }).tap();
  await shown(phone.locator('.analytics-page .analytics-line').nth(3), 'the feed on a phone');
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/analysed-04-phone${looked}.png`, fullPage: true });

  // ── Settings: whether views are kept ───────────────────────────────────
  const settings = await signedIn(`${url}/settings/views`);
  const panel = settings.locator('.views-setting');
  await shown(panel, 'Views in Settings');
  expect('Ada s own views kept', await panel.getByLabel('Keep my views').isChecked());
  expect('the factory keeps views, Ada s to say', await panel.getByLabel('Keep views in this factory').isChecked());
  await panel.scrollIntoViewIfNeeded();
  await panel.screenshot({ path: `${out}/analysed-05-settings${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers, outside]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
