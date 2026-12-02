// The bell lists notices, the inbox what waits on whoever reads it.
//
//   DAEMON=../target/debug/factory node scripts/notices.mjs [out-dir]
//
// Ada owns the factory and works from a terminal; Nell is a member, who
// works in the Shop project (she is in one of its channels), on a page
// opened once and never read again. Her bell's log says, while empty, what
// rings and that card moves ring once chosen; she turns on cards added and
// come to Review from her terminal. Ada adds a card from her terminal:
// Nell's bell wears its orange dot and its log lists one line, "Ada added
// “Write the README” to the Shop board"; pressed, it opens the card on its
// board, in the drawer, and is read. Ada applies a blueprint that waits for
// somebody to let it go on: the approval is in Nell's inbox, counted on the
// rail, and nothing of it is on the bell. From the log's foot, Choose what
// rings opens Settings at Notifications, which lists what rings as it
// ships and then what else she may choose, where Nell turns "A card is added
// to a board" off: her terminal says so, the next card Ada adds rings
// nothing, and a card moved to Review still does. At a phone's width the
// log is as wide as the screen less its gutters, and Settings'
// Notifications lies inside the screen with nothing over anything else.
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'notices-data');
const home = join(out, 'notices-home');
const hers = join(out, 'notices-home-nell');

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

// Builds, then waits for somebody to let it go on: an approval, which waits on whoever may give it.
const SHIP = blueprint({
  name: 'ship',
  steps: [{ key: 'approve', do: 'approval.ask', with: { says: 'The build of the shop is ready to go live' } }],
});

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  // Nell works in the shop: she is in one of its channels.
  await nell('channel', 'create', 'shop-talk', '--project', 'shop');
  await loaded(cli, home, SHIP);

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('nell@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('button.bell').first().waitFor();
    return page;
  };
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  let loads = 0;
  page.on('load', () => (loads += 1));

  const bell = page.locator('.tabs-tail .bell');
  const log = page.getByRole('dialog', { name: 'Notifications', exact: true });
  const rings = (called) => page.locator(`.tabs-tail .bell[aria-label="${called}"]`).waitFor();
  const said = async () => (await log.locator('.bell-line[data-line] .bell-said').allInnerTexts()).map((one) => one.trim()).join(' | ');
  const crowdedNot = async (on, within, what) => {
    const crowded = await pageCrowded(on, within);
    expect(`${what}: nothing over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  };

  // ---- nothing yet: the log says what rings as it ships and that the work's news rings once chosen
  await rings('Notifications');
  await bell.click();
  await log.waitFor();
  const none = ((await log.locator('.bell-none').textContent()) ?? '').trim();
  expect(`the empty log to say what rings, and what once chosen, got "${none}"`, none.startsWith('You’re all caught up') && none.includes('once you choose them'));
  await page.keyboard.press('Escape');
  await log.waitFor({ state: 'detached' });
  // Card moves ring only once chosen (card 760): she turns on cards added and come to Review.
  await nell('notices', 'on', 'card.added');
  await nell('notices', 'on', 'card.review');

  // ---- a card added from a terminal: one short line on the bell, which opens the card
  await cli('board', 'add', 'shop', 'Write', 'the', 'README');
  await rings('Notifications, unread');
  await bell.click();
  await log.waitFor();
  await log.locator('.bell-line.unread').first().waitFor();
  expect(`the line to say who added which card to which board, got "${await said()}"`, (await said()) === 'Ada added “Write the README” to the Shop board');
  await crowdedNot(page, '.bell-log', 'the log with a notice');
  await page.screenshot({ path: `${out}/notices-1-card.png` });
  await log.locator('.bell-line', { hasText: 'Write the README' }).click();
  await log.waitFor({ state: 'detached' });
  await drawerAtRest(page).waitFor();
  expect('the card opened on its board, in its drawer', (await page.locator('.board .card', { hasText: 'Write the README' }).count()) === 1);
  await rings('Notifications');
  await page.screenshot({ path: `${out}/notices-2-opened.png` });
  await page.keyboard.press('Escape');

  // ---- an approval: in the inbox, counted on the rail, and nothing of it on the bell
  await cli('apply', 'ship', '--project', 'shop', '--no-wait');
  await page.locator('.rail .rail-inbox[aria-label="Inbox, 1 unread"]').waitFor();
  await page.locator('.rail .rail-inbox').click();
  const box = page.getByRole('navigation', { name: 'Inbox' });
  await box.locator('.inbox-line', { hasText: 'ready to go live' }).waitFor();
  expect('the bell not to count the approval', (await bell.getAttribute('aria-label')) === 'Notifications');
  await bell.click();
  await log.waitFor();
  expect('nothing of the approval in the log', (await log.locator('.bell-line', { hasText: 'ready to go live' }).count()) === 0);
  await page.screenshot({ path: `${out}/notices-3-approval-in-the-inbox.png` });

  // ---- Settings: a kind turned off rings nothing more, and another still rings
  await log.getByRole('button', { name: 'Choose what rings', exact: true }).click();
  const panel = page.locator('.notices-panel');
  await panel.waitFor();
  // The kinds are read once the panel shows: what it lists is there once a kind's line is.
  await panel.locator('.notice-kinds-on .notice-kind[data-kind="factory.upgraded"]').waitFor();
  const heads = (await panel.locator('.notice-kinds-head').allTextContents()).map((one) => one.trim());
  expect(`what rings as it ships, then what else she may choose, got ${heads.join(' | ')}`, heads.join(' | ') === 'Rings unless you turn it off | Choose what else rings');
  expect('the factory’s own news on as it ships', (await panel.locator('.notice-kinds-on .notice-kind[data-kind="factory.upgraded"]').count()) === 1);
  expect('card moves to be chosen', (await panel.locator('.notice-kinds-off .notice-kind[data-kind="card.added"]').count()) === 1 && (await panel.locator('.notice-kinds-off .notice-kind[data-kind="card.done"] input').isChecked()) === false);
  const added = panel.getByRole('checkbox', { name: 'A card is added to a board: rings for you', exact: true });
  expect('a card added to ring as she chose', await added.isChecked());
  await added.click();
  await panel.locator('.notice-kind[data-kind="card.added"] .notice-kind-usual').waitFor();
  expect('the switch off', !(await added.isChecked()));
  const kinds = (await nell('notices', 'kinds')).stdout;
  expect(`her terminal to say she chose it off, got ${kinds}`, /card\.added\s+off\s+.*\(you chose off\)/.test(kinds));
  await crowdedNot(page, '.notices-panel', 'Settings → Notifications');
  await page.screenshot({ path: `${out}/notices-4-settings.png` });
  await cli('board', 'add', 'shop', 'Oil', 'the', 'hinge');
  await cli('board', 'move', 'shop-1', 'review');
  await rings('Notifications, unread');
  await bell.click();
  await log.waitFor();
  expect(`the move to ring and the card added not to, got "${await said()}"`, (await said()) === 'Ada moved “Write the README” to Review | Ada added “Write the README” to the Shop board');
  await page.keyboard.press('Escape');
  await log.waitFor({ state: 'detached' });
  expect(`Nell's page never to have been read again, was ${loads} times`, loads === 0);

  // ---- a phone's width: the log as wide as the screen less its gutters, and Settings inside the screen
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = phone.locator('.tabs-tail .bell, button.bell').first();
  await small.waitFor();
  await small.tap();
  const smallLog = phone.getByRole('dialog', { name: 'Notifications', exact: true });
  await smallLog.waitFor();
  await smallLog.locator('.bell-line', { hasText: 'to Review' }).waitFor();
  const across = (await smallLog.boundingBox()).width;
  expect(`the log as wide as the screen less its gutters, got ${across}`, Math.abs(across - (390 - 16)) <= 1);
  await crowdedNot(phone, '.bell-log', 'the log at a phone');
  await phone.screenshot({ path: `${out}/notices-5-phone.png` });
  await smallLog.getByRole('button', { name: 'Choose what rings', exact: true }).tap();
  const smallPanel = phone.locator('.notices-panel');
  await smallPanel.waitFor();
  await smallPanel.locator('.notice-kind[data-kind="card.review"]').waitFor();
  const inside = await smallPanel.evaluate((one) => {
    const box = one.getBoundingClientRect();
    return { left: box.left, right: box.right, width: window.innerWidth, sideways: document.documentElement.scrollWidth - window.innerWidth };
  });
  expect(`Notifications inside the screen at a phone, got ${JSON.stringify(inside)}`, inside.left >= -0.5 && inside.right <= inside.width + 0.5 && inside.sideways <= 0);
  await crowdedNot(phone, '.notices-panel', 'Settings → Notifications at a phone');
  await phone.screenshot({ path: `${out}/notices-6-phone-settings.png` });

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
console.log('notices: ok');
