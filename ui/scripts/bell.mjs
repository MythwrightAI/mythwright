// The bell at the top right, and Help beside it.
//
//   DAEMON=../target/debug/factory node scripts/bell.mjs [out-dir]
//
// Ada owns the factory; Nell, from a terminal of her own, names her in a
// channel and then in another, and a blueprint Ada applied tells her
// something, which waits on her in her inbox and is no news on the bell.
// At the end of the row of tabs that reaches the window's right stand Help
// and then the bell, in that order, with no Split button anywhere and
// nothing of either at the side panel's foot. The bell says nothing while
// nothing rings; named, an orange dot (the theme's `--unread`, no number)
// and its name say something waits, and what was told counts on the
// inbox's place on the rail alone.
// Pressed, it drops a log down under itself, inside the window, its right
// edge at the bell's, and takes her nowhere: the tabs and what is shown
// are as they were. The log lists the latest mention first, each saying
// who and what happened, and nothing of what was told; it takes the
// keyboard as it opens, the arrows, Home and End go between its lines,
// Escape puts it away and gives the keyboard back to the bell, a press
// outside puts it away, and the command's keys (Alt, Shift and N) drop it
// down too. A mention pressed opens its channel and is read; Mark all read
// reads the rest, and the dot goes; the other pressed opens its channel.
// Something said in a channel of another workspace puts a dot on the bell
// (nothing waiting in the inbox) and a line in the log that shows that
// workspace; Open the inbox at the log's foot shows the box in the side
// panel. Help's menu opens downward inside the window, its right edge at
// Help's. At a phone's width both are a finger's size at the top right,
// and the log is as wide as the screen less its gutters. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'bell-data');
const home = join(out, 'bell-home');
const hers = join(out, 'bell-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config') });
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

// Tells whoever applied it what it is handed.
const TELLS = blueprint({
  name: 'tells',
  holds: ['inbox'],
  takes: [{ name: 'says', kind: 'text', sentence: 'What it tells.' }],
  steps: [{ key: 'tell', do: 'inbox.tell', with: ({ about }) => ({ to: 'applier', says: about.says, why: 'built' }) }],
});

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
  await cli('channel', 'create', 'lobby');
  // A second workspace with a channel of its own: the panel is of the first, the usual one.
  await cli('workspace', 'create', 'Back', 'office');
  await cli('channel', 'create', 'ops', '--workspace', 'back-office');
  await loaded(cli, home, TELLS);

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  let loads = 0;
  page.on('load', () => (loads += 1));

  const listed = async (read, wanted, what) => {
    const until = Date.now() + 10000;
    let got = await read();
    while (got !== wanted && Date.now() < until) {
      await page.waitForTimeout(60);
      got = await read();
    }
    expect(`${what}: "${wanted}", got "${got}"`, got === wanted);
  };
  const tail = page.locator('.tabs-tail');
  const bell = tail.locator('.bell');
  const help = tail.getByRole('button', { name: /^Help/ });
  const log = page.getByRole('dialog', { name: 'Notifications', exact: true });
  const called = () => bell.getAttribute('aria-label');
  // Whether the orange dot says something waits unread on the bell: there is no number on it (card 760).
  const dot = async () => String(await bell.locator('.bell-unread').count());
  const tabs = async () => (await page.locator('.tabs .tab').allInnerTexts()).map((one) => one.trim()).join(' | ');
  const showing = async () => ((await page.locator('.tab[aria-selected="true"] .truncate').first().textContent().catch(() => '')) ?? '').trim();
  const focused = () => page.evaluate(() => document.activeElement?.closest('.bell-line')?.getAttribute('data-line') ?? document.activeElement?.className ?? '');
  const lineIds = () => log.locator('.bell-line[data-line]').evaluateAll((all) => all.map((one) => one.getAttribute('data-line')));
  const said = async () => (await log.locator('.bell-line[data-line] .bell-what').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim()).join(' | ');
  const drawn = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));

  /** Help and the bell by their boxes: at the top right, Help first, the bell last, each large enough to press, inside the window. */
  const cornered = async (what, least) => {
    const got = await page.evaluate(() => {
      const box = (one) => {
        const at = one?.getBoundingClientRect();
        return at ? { left: at.left, right: at.right, top: at.top, bottom: at.bottom } : null;
      };
      const end = document.querySelector('.tabs-tail');
      return {
        width: window.innerWidth,
        row: box(end?.closest('.tabs, .placebar')),
        parts: [...(end?.children ?? [])].map((one) => one.className),
        help: box(end?.querySelector('.tabs-help')),
        bell: box(end?.querySelector('.bell')),
        tails: document.querySelectorAll('.tabs-tail').length,
        split: document.querySelectorAll('.tabs-split').length,
        foot: document.querySelectorAll('.space-foot .tabs-help, .space-foot .foot-help, .space-foot .space-out-press, .space-foot .bell').length,
      };
    });
    const told = JSON.stringify(got);
    // The program's mark before them where the rail does not hold it (card 1020; on a phone the rail does).
    expect(`${what}: the mark, Help and then the bell at the row's end, one such end, no Split and nothing of them at the foot: ${told}`, got.tails === 1 && got.parts.filter((one) => !one.includes('tabs-about')).join() === 'ghost icon tabs-help,ghost icon bell' && (got.parts.length === 2 || got.parts[0].includes('tabs-about')) && got.split === 0 && got.foot === 0);
    expect(`${what}: the row to reach the window's right, the bell last in it and Help just before it: ${told}`, Math.abs(got.row.right - got.width) <= 1 && Math.abs(got.bell.right - got.row.right) <= 1.5 && Math.abs(got.help.right - got.bell.left) <= 1 && got.row.top <= 1);
    for (const one of ['help', 'bell']) expect(`${what}: ${one} to be large enough to press (${least} across): ${told}`, got[one].right - got[one].left >= least && got[one].bottom - got[one].top >= 30);
  };
  /** The log by its box: under the bell, its right edge at the bell's or kept inside the window with a gutter, and on the screen. */
  const dropped = async (what) => {
    await log.waitFor();
    await drawn();
    const [over, from, screen] = [await log.boundingBox(), await bell.boundingBox(), page.viewportSize()];
    const told = JSON.stringify({ over, from, screen });
    expect(`${what}: the log under the bell: ${told}`, over.y >= from.y + from.height - 0.5);
    expect(`${what}: the log's right edge at the bell's, or kept inside the window: ${told}`, Math.abs(over.x + over.width - (from.x + from.width)) <= 1.5 || Math.abs(over.x + over.width - (screen.width - 8)) <= 1.5);
    expect(`${what}: the log on the screen with room at its sides: ${told}`, over.x >= 7.5 && over.x + over.width <= screen.width - 7.5 && over.y + over.height <= screen.height + 0.5);
    const crowded = await pageCrowded(page, '.bell-log');
    expect(`${what}: nothing of the log over anything else of it: ${crowded.join('; ')}`, crowded.length === 0);
  };

  // ---- the corner, with nothing waiting
  await bell.waitFor();
  await cornered('at the usual width', 30);
  await listed(called, 'Notifications', 'the bell to say nothing waits');
  expect('no dot on the bell while nothing waits', (await dot()) === '0');
  await page.screenshot({ path: `${out}/bell-0-corner.png` });

  // ---- named twice, and told something that waits on her: the bell's dot says what names her waits, and nothing of what was told
  await nell('channel', 'join', 'general').catch(() => undefined);
  await nell('post', 'general', '@ada', 'the', 'till', 'is', 'short');
  await listed(called, 'Notifications, unread', 'the bell to say the mention waits');
  await listed(dot, '1', 'the orange dot on the bell');
  await cli('apply', 'tells', '--key', 'one', '--param', 'says=The night went well.');
  await page.locator('.rail .rail-inbox').and(page.getByRole('button', { name: 'Inbox, 1 unread', exact: true })).waitFor();
  expect(`the bell not to say what was told, which waits in the inbox, got "${await called()}"`, (await called()) === 'Notifications, unread');
  await nell('post', 'lobby', '@ada', 'the', 'night', 'went', 'well');
  const orange = await bell.locator('.bell-unread').evaluate((one) => {
    const drawn = (colour) => {
      const probe = document.createElement('span');
      probe.style.color = colour;
      document.body.append(probe);
      const said = getComputedStyle(probe).color;
      probe.remove();
      return said;
    };
    const token = (name) => drawn(getComputedStyle(document.documentElement).getPropertyValue(name).trim());
    const box = one.getBoundingClientRect();
    return { ground: getComputedStyle(one).backgroundColor, unread: token('--unread'), accent: token('--accent'), words: one.textContent, width: box.width, height: box.height };
  });
  expect(`the dot drawn in the theme's own orange for it, with no number: ${JSON.stringify(orange)}`, orange.ground === orange.unread && orange.ground !== orange.accent && orange.words === '' && orange.width <= 14 && orange.height <= 14);
  await page.screenshot({ path: `${out}/bell-1-counted.png` });

  // ---- pressed: the log drops down, and nothing else moves or opens
  const [before, shown, address] = [await tabs(), await showing(), page.url()];
  await bell.click();
  await dropped('at the usual width');
  expect('the bell to say its log is down', (await bell.getAttribute('aria-expanded')) === 'true');
  await listed(said, 'Nell named you in #lobby | Nell named you in #general', 'the latest mention first, and nothing of what was told');
  expect(`the lines to say what they say, got ${await log.locator('.bell-words').allInnerTexts()}`, (await log.locator('.bell-words').allInnerTexts()).join(' | ') === '@ada the night went well | @ada the till is short');
  expect('both to wait unread', (await log.locator('.bell-line.unread').count()) === 2);
  expect(`nothing opened by the bell: tabs "${await tabs()}" showing "${await showing()}"`, (await tabs()) === before && (await showing()) === shown && page.url() === address && loads === 0);
  expect(`the log to have the keyboard on its first line, got ${await focused()}`, (await focused()) === (await lineIds())[0]);
  await page.screenshot({ path: `${out}/bell-2-the-log.png` });

  // ---- by keys: the arrows, Home and End between its lines, Escape puts it away and gives the bell the keyboard
  const ids = await lineIds();
  await page.keyboard.press('ArrowDown');
  expect(`Down to go to the next line, got ${await focused()}`, (await focused()) === ids[1]);
  await page.keyboard.press('ArrowDown');
  expect(`Down at the last line to stay there, got ${await focused()}`, (await focused()) === ids[1]);
  await page.keyboard.press('Home');
  expect(`Home to go to the first, got ${await focused()}`, (await focused()) === ids[0]);
  await page.keyboard.press('End');
  expect(`End to go to the last, got ${await focused()}`, (await focused()) === ids[1]);
  await page.keyboard.press('ArrowUp');
  expect(`Up to go back, got ${await focused()}`, (await focused()) === ids[0]);
  await page.keyboard.press('Escape');
  await log.waitFor({ state: 'detached' });
  expect(`the bell to have the keyboard again, got ${await focused()}`, (await focused()).includes('bell'));
  expect('the bell to say its log is put away', (await bell.getAttribute('aria-expanded')) === 'false');
  // Enter on the bell drops it down again; a press outside puts it away, and goes on to what it was on.
  await page.keyboard.press('Enter');
  await log.waitFor();
  await page.mouse.click(640, 500);
  await log.waitFor({ state: 'detached' });
  // The command's keys, from anywhere.
  await page.keyboard.press('Alt+Shift+N');
  await log.waitFor();
  await page.keyboard.press('Alt+Shift+N');
  await log.waitFor({ state: 'detached' });

  // ---- the mention pressed: its channel opens at the message, the line is read, and the log is put away
  await bell.click();
  await log.waitFor();
  await log.locator('.bell-line', { hasText: 'the till is short' }).click();
  await log.waitFor({ state: 'detached' });
  await listed(showing, 'general', 'the channel where she was named to be showing');
  await listed(called, 'Notifications, unread', 'the mention read, the other waiting');
  await page.locator('.message', { hasText: 'the till is short' }).first().waitFor();

  // ---- Mark all read
  await bell.click();
  await log.waitFor();
  expect('the mention listed as read', (await log.locator('.bell-line.unread').count()) === 1);
  await log.getByRole('button', { name: 'Mark all read', exact: true }).click();
  await listed(called, 'Notifications', 'everything read');
  await listed(async () => String(await log.locator('.bell-line.unread').count()), '0', 'no line waiting in the log');
  expect('Mark all read to have nothing more to do', await log.getByRole('button', { name: 'Mark all read', exact: true }).isDisabled());
  await listed(dot, '0', 'no dot on the bell');
  await page.screenshot({ path: `${out}/bell-3-all-read.png` });

  // ---- the other mention pressed, read: its channel
  await log.locator('.bell-line', { hasText: 'the night went well' }).click();
  await log.waitFor({ state: 'detached' });
  await listed(showing, 'lobby', 'the channel of the other mention to be showing');

  // ---- something said in a channel of another workspace: a dot on the bell, and a line in the log that shows it
  const bot = /`([^`]+)`/.exec((await cli('channel', 'speaker')).stdout)?.[1];
  expect('the factory\'s bot to say what it is called', !!bot);
  await cli('post', 'ops', `@${bot} help`);
  await listed(async () => String(/, and \d+ unread in (a channel|channels) of another workspace$/.test((await called()) ?? '')), 'true', 'the bell to say something waits in another workspace');
  await bell.locator('.bell-dot').waitFor();
  await bell.click();
  await log.waitFor();
  const elsewhere = log.locator('.bell-elsewhere');
  await listed(async () => (await elsewhere.innerText().catch(() => '')).replace(/\s+/g, ' ').trim().replace(/^\d+ unread in (a channel|channels)/, 'N unread in channels'), 'N unread in channels of Back office Show it', 'the log to say where it waits');
  await page.screenshot({ path: `${out}/bell-4-elsewhere.png` });
  await elsewhere.click();
  await log.waitFor({ state: 'detached' });
  await listed(async () => (await page.locator('.space-foot .space-said strong').first().innerText()).trim(), 'Back office', 'the side panel to be of the workspace where it waits');

  // ---- Open the inbox, at the log's foot: the whole box in the side panel
  await bell.click();
  await log.waitFor();
  await log.getByRole('button', { name: 'Open the inbox', exact: true }).click();
  await log.waitFor({ state: 'detached' });
  await page.getByRole('navigation', { name: 'Inbox' }).waitFor();

  // ---- Help, beside the bell: its menu opens downward inside the window, its right edge at Help's
  const helpMenu = page.getByRole('menu', { name: 'Help', exact: true });
  const helpDown = async (what) => {
    await help.click();
    await helpMenu.waitFor();
    await drawn();
    const [over, from, screen] = [await helpMenu.boundingBox(), await help.boundingBox(), page.viewportSize()];
    const told = JSON.stringify({ over, from, screen });
    expect(`${what}: Help's menu to open downward: ${told}`, over.y >= from.y + from.height - 0.5);
    expect(`${what}: Help's menu inside the window: ${told}`, over.x >= -0.5 && over.x + over.width <= screen.width + 0.5 && over.y + over.height <= screen.height + 0.5);
    expect(`${what}: Help's menu with its right edge at Help's, or kept inside the window: ${told}`, Math.abs(over.x + over.width - (from.x + from.width)) <= 8 || over.x <= 4.5);
    await page.screenshot({ path: `${out}/bell-5-help-${screen.width}.png` });
    await page.keyboard.press('Escape');
    await helpMenu.waitFor({ state: 'detached' });
  };
  await helpDown('at the usual width');

  // ---- told again, and at a phone's width
  await nell('post', 'general', '@ada', 'the till balanced in the morning, and the float was counted twice');
  await listed(dot, '1', 'the bell\'s dot again');
  await page.setViewportSize({ width: 390, height: 844 });
  await drawn();
  // On a phone the side panel has the screen when it shows; put away, what is shown is under the row with the corner at its right.
  const fold = page.getByRole('button', { name: 'Collapse the side panel', exact: true });
  if (await fold.first().isVisible().catch(() => false)) {
    await fold.first().click();
    await sideSettled(page);
  }
  await cornered("at a phone's width", 40);
  await bell.click();
  await dropped("at a phone's width");
  const across = (await log.boundingBox()).width;
  expect(`the log as wide as the screen less its gutters at a phone's width, got ${across}`, Math.abs(across - (390 - 16)) <= 1);
  await page.screenshot({ path: `${out}/bell-6-phone.png` });
  await page.keyboard.press('Escape');
  await log.waitFor({ state: 'detached' });
  await helpDown("at a phone's width");

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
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
console.log('the bell: ok');
