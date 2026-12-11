// The notifications, a part of the inbox (the bell at the top right, until
// card 1255 took it away with the bar it stood in).
//
//   DAEMON=../target/debug/factory node scripts/bell.mjs [out-dir]
//
// Ada owns the factory; Nell, from a terminal of her own, names her in a
// channel and then in another, and a blueprint Ada applied tells her
// something, which waits on her in her inbox and is no notification. No
// bell anywhere, no Help and no Split. The inbox's place on the rail has no
// dot while nothing waits; named, an orange dot (the theme's `--unread`, no
// number) and its name say a notification waits, beside the box's count
// of what was told. At the head of the inbox, over Saved, Notifications
// has the same dot; pressed, the panel lists them in place of the box, and
// nothing else moves or opens. They list the latest mention first, each
// saying who and what happened, and nothing of what was told; the arrows,
// Home and End go between the lines; the command's keys (Alt, Shift and N)
// show them from anywhere and put the panel away where they show. A
// mention pressed opens its channel and is read; Mark all read reads the
// rest, and the dot goes; the other pressed opens its channel. Something
// said in a channel of another workspace puts a grey dot on the inbox's
// place and a line among the notifications that shows that workspace; the
// head leads back to the box. At a phone's width the same, the panel
// brought by its button. The environment variables are those of
// walkthrough.mjs.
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
  const tray = page.locator('.rail .rail-inbox');
  const box = page.getByRole('navigation', { name: 'Inbox', exact: true });
  const panel = page.getByRole('navigation', { name: 'Notifications', exact: true });
  const entry = box.locator('.notices-entry');
  const called = () => tray.getAttribute('aria-label');
  // Whether the orange dot says a notification waits unread: there is no number on it (card 760).
  const dot = async () => String(await tray.locator('.inbox-dot.rings').count());
  const focused = () => page.evaluate(() => document.activeElement?.closest('.notice-line')?.getAttribute('data-line') ?? document.activeElement?.className ?? '');
  const lineIds = () => panel.locator('.notice-line[data-line]').evaluateAll((all) => all.map((one) => one.getAttribute('data-line')));
  const said = async () => (await panel.locator('.notice-line[data-line] .notice-what').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim()).join(' | ');
  const drawn = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const shown = async () => {
    if (await panel.isVisible().catch(() => false)) return;
    if (!(await box.isVisible().catch(() => false))) await tray.click();
    await entry.click();
    await panel.waitFor();
  };

  // ---- nothing waiting: no bell, no Help, no Split, and no dot on the inbox's place
  await tray.waitFor();
  expect('no bell anywhere', (await page.locator('.bell, .bell-log, .tabs-tail').count()) === 0);
  expect('no Help and no Split', (await page.getByRole('button', { name: /^(Help|Split)/ }).count()) === 0);
  await listed(called, 'Inbox', 'the inbox to say nothing waits');
  expect('no dot on the inbox while nothing waits', (await tray.locator('.inbox-dot').count()) === 0);
  await page.screenshot({ path: `${out}/bell-0-corner.png` });

  // ---- named twice, and told something that waits on her: the orange dot says what names her waits, the count what was told
  await nell('channel', 'join', 'general').catch(() => undefined);
  await nell('post', 'general', '@ada', 'the', 'till', 'is', 'short');
  await listed(called, 'Inbox, notifications unread', 'the inbox to say a notification waits');
  await listed(dot, '1', 'the orange dot on the inbox');
  await cli('apply', 'tells', '--key', 'one', '--param', 'says=The night went well.');
  await listed(called, 'Inbox, 1 unread, notifications unread', 'what was told counted in the box, the notification still waiting');
  await nell('post', 'lobby', '@ada', 'the', 'night', 'went', 'well');
  const orange = await tray.locator('.inbox-dot.rings').evaluate((one) => {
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

  // ---- the inbox, and Notifications at its head: the dot there too, and pressed, listed in the box's place, nothing opened
  const address = page.url();
  await tray.click();
  await box.waitFor();
  await entry.locator('.inbox-dot.rings').waitFor();
  expect('Notifications over Saved at the inbox\'s head', await entry.evaluate((one) => one.nextElementSibling?.classList.contains('saved-entry') === true));
  await entry.click();
  await panel.waitFor();
  await listed(said, 'Nell named you in #lobby | Nell named you in #general', 'the latest mention first, and nothing of what was told');
  expect(`the lines to say what they say, got ${await panel.locator('.notice-words').allInnerTexts()}`, (await panel.locator('.notice-words').allInnerTexts()).join(' | ') === '@ada the night went well | @ada the till is short');
  expect('both to wait unread', (await panel.locator('.notice-line.unread').count()) === 2);
  expect(`nothing opened by showing them, at ${page.url()}`, page.url() === address && loads === 0);
  const crowded = await pageCrowded(page, 'nav.notices-side');
  expect(`nothing over anything else among them: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/bell-2-the-log.png` });

  // ---- by keys: the arrows, Home and End between its lines; the command's keys show them and put the panel away
  const ids = await lineIds();
  await panel.locator('.notice-line[data-line]').first().focus();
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
  await page.keyboard.press('Alt+Shift+N');
  await page.locator('.shell.side-closed').waitFor();
  await page.keyboard.press('Alt+Shift+N');
  await panel.waitFor();
  // The head leads back to the box.
  await panel.getByRole('button', { name: 'Back to the inbox', exact: true }).click();
  await box.locator('.inbox-lines').waitFor();
  await entry.click();
  await panel.waitFor();

  // ---- the mention pressed: its channel opens at the message, and the line is read
  await panel.locator('.notice-line', { hasText: 'the till is short' }).click();
  await page.locator('.message', { hasText: 'the till is short' }).first().waitFor();
  await listed(called, 'Inbox, 1 unread, notifications unread', 'the mention read, the other waiting');

  // ---- Mark all read
  await shown();
  expect('the mention listed as read', (await panel.locator('.notice-line.unread').count()) === 1);
  await panel.getByRole('button', { name: 'Mark all read', exact: true }).click();
  await listed(called, 'Inbox, 1 unread', 'everything read');
  await listed(async () => String(await panel.locator('.notice-line.unread').count()), '0', 'no line waiting');
  expect('Mark all read to have nothing more to do', await panel.getByRole('button', { name: 'Mark all read', exact: true }).isDisabled());
  await listed(dot, '0', 'no orange dot on the inbox');
  expect('no orange dot at the inbox\'s head', (await page.locator('.notices-entry .inbox-dot').count()) === 0);
  await page.screenshot({ path: `${out}/bell-3-all-read.png` });

  // ---- the other mention pressed, read: its channel
  await panel.locator('.notice-line', { hasText: 'the night went well' }).click();
  await page.locator('.message', { hasText: 'the night went well' }).first().waitFor();

  // ---- something said in a channel of another workspace: said on the inbox's place, and a line that shows it
  const bot = /`([^`]+)`/.exec((await cli('channel', 'speaker')).stdout)?.[1];
  expect('the factory\'s bot to say what it is called', !!bot);
  await cli('post', 'ops', `@${bot} help`);
  await listed(async () => String(/, \d+ unread in (a channel|channels) of another workspace$/.test((await called()) ?? '')), 'true', 'the inbox to say something waits in another workspace');
  await shown();
  const elsewhere = panel.locator('.notice-elsewhere');
  await listed(async () => (await elsewhere.innerText().catch(() => '')).replace(/\s+/g, ' ').trim().replace(/^\d+ unread in (a channel|channels)/, 'N unread in channels'), 'N unread in channels of Back office Show it', 'the notifications to say where it waits');
  await page.screenshot({ path: `${out}/bell-4-elsewhere.png` });
  await elsewhere.click();
  await listed(async () => (await page.locator('.space-foot .space-said strong').first().innerText()).trim(), 'Back office', 'the side panel to be of the workspace where it waits');

  // ---- told again, and at a phone's width
  await nell('post', 'general', '@ada', 'the till balanced in the morning, and the float was counted twice');
  await listed(dot, '1', 'the orange dot again');
  await page.setViewportSize({ width: 390, height: 844 });
  await drawn();
  const fold = page.getByRole('button', { name: 'Collapse the side panel', exact: true });
  if (await fold.first().isVisible().catch(() => false)) {
    await fold.first().click();
    await sideSettled(page);
  }
  // The panel away, and the rail with it: what brings them back says something waits.
  await page.locator('.tabs-side-waiting').waitFor();
  expect('no bell at a phone\'s width', (await page.locator('.bell').count()) === 0);
  await page.getByRole('button', { name: 'Expand the side panel', exact: true }).click();
  await sideSettled(page);
  await listed(dot, '1', 'the orange dot on the inbox at a phone\'s width');
  await shown();
  await sideSettled(page);
  await panel.locator('.notice-line.unread', { hasText: 'the float was counted twice' }).waitFor();
  const across = await panel.boundingBox();
  expect(`the notifications inside the screen at a phone's width, got ${JSON.stringify(across)}`, across.x >= 0 && across.x + across.width <= 390.5);
  await page.screenshot({ path: `${out}/bell-6-phone.png` });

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
console.log('the notifications: ok');
