// Activity's History: everything's history in one place.
//
//   DAEMON=../target/debug/factory node scripts/everyhistory.mjs [out-dir]
//
// Ada owns the factory; Nell came by an invitation. Shop is in the usual
// workspace with more cards than a window holds; Mill is in another
// workspace, Back. Nell says something on Shop's first card. Ada opens
// Activity at History: it is the last tab, after Log. It is of the
// workspace the side panel is of (Shop's lines, none of Mill's) until the
// page's own choice says every workspace (Mill's too). Each line says
// who, what in the history's words, where (the project, the table and the
// record, each a button) and when. Scrolled to its foot, the next window
// is read. Held to Nell it is her line alone; held to Settings and a row
// of them opened from its line by the keyboard, the row's form is in the
// drawer; searched for words, only lines holding them. A card moved from
// the terminal while the page is open comes in at the top. Then at a
// phone's width, opened from the side panel's Activity line at History:
// nothing lies over anything else or scrolls sideways.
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
const data = join(out, 'everyhistory-data');
const home = join(out, 'everyhistory-home');
const hers = join(out, 'everyhistory-home-nell');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;
/** More cards than a window of the History holds, so that a second is read as the page scrolls. */
const CARDS = 56;

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
// The daemon and each command line are given a home of their own, so that nothing here reads or writes what a
// factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('workspace', 'create', 'Back');
  await cli('project', 'create', 'Shop');
  await cli('project', 'create', 'Mill', '--workspace', 'back');
  for (let at = 1; at <= CARDS; at += 1) await cli('board', 'add', 'shop', at === 1 ? 'Sell mugs' : `Sell thing ${at}`);
  await cli('board', 'add', 'mill', 'Grind corn');
  await nell('record', 'comment', 'shop-1', 'Which', 'tea?');
  // What the keeper of histories writes, it writes as it hears: the comment is the last thing said.
  for (let tries = 0; tries < 200; tries += 1) {
    if ((await cli('history', '--by', 'Nell', '--limit', '1')).stdout.includes('Which tea?')) break;
  }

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
  const until = async (page, test, arg, what) => {
    await page.waitForFunction(test, arg, { timeout: 10000 }).catch(() => {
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
    const wrong = await pageCrowded(on, '.history-panel');
    expect(`nothing of the History over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => [document.documentElement, document.querySelector('.history-panel')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };
  const LINE = '.history-panel .history-line';
  /** The records of the lines shown, newest first. */
  const records = (page) => page.locator(LINE).evaluateAll((all) => all.map((one) => one.getAttribute('data-record')));

  // ── Opened at History, the tab after Log ───────────────────────────────
  const page = await signedIn(`${url}/activity`);
  const tabs = page.locator('.activity-tabs').getByRole('tab');
  await shown(tabs.first(), 'Activity s tabs');
  const said = await tabs.allInnerTexts();
  expect(`History after Log, got ${said.join(' | ')}`, said.join(' | ') === 'Processes | Recent runs | Log | History | Agent requests');
  await page.locator('.activity-tabs').getByRole('tab', { name: 'History', exact: true }).click();
  const lines = page.locator(LINE);
  await shown(lines.nth(5), 'the History s lines');
  expect('a window at a time: fifty first', (await lines.count()) === 50);
  // Of the workspace the side panel is of: Shop's lines, and none of Mill's.
  expect('none of Mill s lines while the page is of Shop s workspace', (await page.locator(`${LINE}[data-project="mill"]`).count()) === 0);
  const comment = page.locator(LINE).first();
  expect('the newest first: what Nell said on shop-1', (await comment.getAttribute('data-record')) === 'shop-1' && (await comment.locator('.history-said').innerText()).includes('Which tea?'));
  // Who, what, where and when.
  expect('who said it', (await comment.locator('.history-who').innerText()).includes('Nell'));
  expect('when, as a time', (await comment.locator('time').getAttribute('datetime')) !== null);
  const where = await comment.locator('.history-where button').allInnerTexts();
  expect(`where: the project, the table and the card, got ${where.join(' | ')}`, where.length === 3 && where[0] === 'Shop' && where[1].includes('Board') && where[2].includes('shop-1') && where[2].includes('Sell mugs'));
  await page.screenshot({ path: `${out}/everyhistory-01-desk${looked}.png`, fullPage: true });
  await laid(page, 'on a desk');

  // Scrolled to its foot, the next window is read.
  await page.locator('.history-panel .history-foot').scrollIntoViewIfNeeded();
  await until(page, (selector) => document.querySelectorAll(selector).length > 50, LINE, 'the next window read as the foot came into sight');
  const read = await records(page);
  expect('each line once', new Set(read.map((one, at) => `${one}:${at}`)).size === read.length);
  expect('the oldest card s line among them', read.includes(`shop-${CARDS}`) && read.includes('shop-1'));

  // The page's own choice: every workspace, then Mill's lines too.
  const choice = page.getByLabel(/^What is shown of /);
  await choice.selectOption({ label: 'All workspaces' });
  await shown(page.locator(`${LINE}[data-project="mill"]`), 'Mill s lines once every workspace is shown');
  await page.screenshot({ path: `${out}/everyhistory-02-everywhere${looked}.png` });
  await choice.selectOption({ index: 0 });
  await until(page, (selector) => document.querySelectorAll(`${selector}[data-project="mill"]`).length === 0 && document.querySelectorAll(selector).length > 0, LINE, 'Mill s lines gone again with the workspace shown');

  // Held to Nell: her line alone.
  const panel = page.locator('.history-panel');
  await panel.getByLabel('Who did it').selectOption({ label: 'Nell' });
  await until(page, (selector) => {
    const all = [...document.querySelectorAll(selector)];
    return all.length === 1 && all[0].textContent.includes('Which tea?');
  }, LINE, 'the History held to Nell to be her line alone');
  await panel.getByLabel('Who did it').selectOption({ label: 'Anybody' });

  // Searched for words: only lines holding them.
  await panel.getByLabel('Words in what happened').fill('TEA');
  await until(page, (selector) => {
    const all = [...document.querySelectorAll(selector)];
    return all.length === 1 && all[0].getAttribute('data-record') === 'shop-1';
  }, LINE, 'only the line holding the words');
  await panel.getByRole('button', { name: 'Show everything' }).click();

  // Held to Settings, and a row opened from its line by the keyboard: its form in the drawer.
  await panel.getByLabel('What kind of thing').selectOption({ label: 'Settings' });
  await until(page, (selector) => {
    const all = [...document.querySelectorAll(selector)];
    return all.length > 0 && all.every((one) => one.getAttribute('data-thing') === 'settings');
  }, LINE, 'only settings lines');
  const kind = page.locator(`${LINE}[data-record="shop-kinds-1"] .history-record`);
  await shown(kind, 'the line of a kind of card, a row of the board s settings');
  await kind.focus();
  await page.keyboard.press('Enter');
  await shown(drawerAtRest(page), 'the row in the drawer');
  await until(page, () => [...document.querySelectorAll('.drawer[data-rest] .row-props [data-prop="title"] dd')].some((one) => one.textContent.trim() === 'Feature'), null, 'the row the line is of, Feature, in its properties (card 1131)');
  await page.screenshot({ path: `${out}/everyhistory-03-row${looked}.png` });
  await page.keyboard.press('Escape');
  await panel.getByLabel('What kind of thing').selectOption({ label: 'Everything' });
  await shown(page.locator(`${LINE}[data-thing="cards"]`), 'cards again');

  // Followed as it happens: a card moved from the terminal comes in at the top.
  await cli('board', 'move', 'shop-2', 'doing');
  await until(page, (selector) => {
    const top = document.querySelector(selector);
    return top?.getAttribute('data-record') === 'shop-2' && top.textContent.includes('moved it');
  }, LINE, 'the move made from the terminal at the top of the History');

  // A card's line opens the card in the drawer.
  await page.locator(LINE).first().locator('.history-record').click();
  await shown(drawerAtRest(page), 'the card in the drawer');
  await until(page, () => [...document.querySelectorAll('.drawer[data-rest] input, .drawer[data-rest] textarea')].some((one) => one.value === 'Sell thing 2'), null, 'the card the line is of in the drawer');
  await page.keyboard.press('Escape');

  // ── At a phone's width, from the side panel's Activity line ────────────
  const phone = await signedIn(`${url}/activity`, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await phone.locator('.activity-tabs').getByRole('tab', { name: 'History', exact: true }).tap();
  await shown(phone.locator(LINE).nth(3), 'the History on a phone');
  await laid(phone, "at a phone's width");
  const box = await phone.locator(LINE).first().boundingBox();
  expect(`a line within the window, got ${JSON.stringify(box)}`, box && box.x >= 0 && box.x + box.width <= 390);
  await phone.screenshot({ path: `${out}/everyhistory-04-phone${looked}.png`, fullPage: true });

  // The side panel's Activity line has History among its parts, which opens the page there.
  const desk = await signedIn(`${url}/`);
  const resources = desk.getByRole('navigation', { name: 'Resources' });
  const railed = desk.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  await shown(railed, 'the rail');
  if ((await railed.getAttribute('aria-pressed')) !== 'true') await railed.click();
  await shown(resources, 'the side panel');
  const part = resources.locator('.nav').getByText('History', { exact: true });
  if ((await part.count()) === 0) {
    const activity = resources.locator('.nav-row', { hasText: 'Activity' }).first();
    await activity.locator('[aria-expanded]').first().click();
  }
  await shown(part, 'History under Activity in the side panel');
  await part.first().click();
  await shown(desk.locator('.activity-tabs [role="tab"][aria-selected="true"]', { hasText: 'History' }), 'Activity opened at History');
  await shown(desk.locator(LINE), 'the History s lines');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
