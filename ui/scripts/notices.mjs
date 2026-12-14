// Notices are lines of the inbox (card 1307: the inbox is the one place
// anybody is told anything; the notifications panel is gone).
//
//   DAEMON=../target/debug/factory node scripts/notices.mjs [out-dir]
//
// Ada owns the factory and works from a terminal; Nell is a member, who
// works in the Shop project (she is in one of its channels), on a page
// opened once and never read again. Her inbox, while empty, says news she
// chose waits there too; she turns on cards added and come to Review from
// her terminal (`mw inbox on`). Ada adds a card from her terminal: Nell's
// inbox counts it on the rail and lists one line, a notice, "Ada added
// “Write the README” to the Shop board", said of Shop; pressed, it opens the
// card on its board, in the drawer, and is read. Ada applies a blueprint
// that waits for somebody to let it go on: the approval is in the same
// inbox, beside the notice and no notice itself. The gear at the inbox's head opens
// System at What you are told, which lists what is told as it ships and
// then what else she may choose, where Nell turns "A card is added to a
// board" off: her terminal says so, the next card Ada adds tells her
// nothing, and a card moved to Review still does. At a phone's width the
// inbox, with its notices, lies inside the screen, and What you are told
// too, with nothing over anything else. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { inboxOf, showInbox, waitsUnread } from './notified.mjs';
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
    await page.locator('.rail-inbox').first().waitFor({ state: 'attached' });
    return page;
  };
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  let loads = 0;
  page.on('load', () => (loads += 1));

  const box = inboxOf(page);
  const notices = async (on = box) => (await on.locator('.inbox-line[data-kind="notice"] .inbox-words').allInnerTexts()).map((one) => one.trim()).join(' | ');
  const crowdedNot = async (on, within, what) => {
    const crowded = await pageCrowded(on, within);
    expect(`${what}: nothing over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  };
  const tray = page.locator('.rail .rail-inbox');

  // ---- nothing yet: the box says news she chose waits there too
  await waitsUnread(page, false);
  await showInbox(page);
  const none = ((await box.locator('.inbox-none').textContent()) ?? '').trim();
  expect(`the empty box to say news she chose waits there, got "${none}"`, none.startsWith('Nothing is here') && none.includes('news you chose to be told'));
  // Card moves are told only once chosen (card 760): she turns on cards added and come to Review.
  await nell('inbox', 'on', 'card.added');
  await nell('inbox', 'on', 'card.review');

  // ---- a card added from a terminal: one notice in the box, counted on the rail, which opens the card
  await cli('board', 'add', 'shop', 'Write', 'the', 'README');
  await waitsUnread(page, true, 'notice');
  await tray.and(page.getByRole('button', { name: 'Inbox, 1 unread', exact: true })).waitFor();
  await box.locator('.inbox-line.unread[data-kind="notice"]').first().waitFor();
  expect(`the line to say who added which card to which board, got "${await notices()}"`, (await notices()) === 'Ada added “Write the README” to the Shop board');
  const head = ((await box.locator('.inbox-line[data-kind="notice"] .inbox-open').first().innerText()) ?? '').replace(/\s+/g, ' ');
  expect(`the notice headed Notice and said of Shop, got "${head}"`, head.startsWith('Notice') && head.includes('Shop'));
  await crowdedNot(page, 'nav.inbox-side', 'the inbox with a notice');
  await page.screenshot({ path: `${out}/notices-1-card.png` });
  await box.locator('.inbox-line[data-kind="notice"]', { hasText: 'Write the README' }).locator('.inbox-open').click();
  await drawerAtRest(page).waitFor();
  expect('the card opened on its board, in its drawer', (await page.locator('.board .card', { hasText: 'Write the README' }).count()) === 1);
  await waitsUnread(page, false);
  await page.screenshot({ path: `${out}/notices-2-opened.png` });
  await page.keyboard.press('Escape');

  // ---- an approval: in the same inbox, beside the notice and no notice itself
  await cli('apply', 'ship', '--project', 'shop', '--no-wait');
  await tray.and(page.getByRole('button', { name: 'Inbox, 1 unread', exact: true })).waitFor();
  await showInbox(page);
  // The list holds still while the pointer is on it, where the notice was pressed: what came is listed once it leaves.
  await page.mouse.move(900, 500);
  const approval = box.locator('.inbox-line', { hasText: 'ready to go live' });
  await approval.waitFor();
  expect(`the approval to be no notice, got ${await approval.getAttribute('data-kind')}`, (await approval.getAttribute('data-kind')) !== 'notice');
  expect('the notice still listed, read, under the approval', (await box.locator('.inbox-line[data-kind="notice"]:not(.unread)', { hasText: 'Write the README' }).count()) === 1);
  await page.screenshot({ path: `${out}/notices-3-approval-in-the-inbox.png` });

  // ---- What you are told, from the inbox's gear: a kind turned off tells nothing more, and another still does
  await box.getByRole('button', { name: 'What you are told', exact: true }).click();
  const panel = page.locator('.notices-panel');
  await panel.waitFor();
  await page.locator('.settings-shown[data-section="told"]').waitFor();
  expect('System at What you are told', (await panel.getByRole('heading', { name: 'What you are told', exact: true }).count()) === 1);
  // The kinds are read once the panel shows: what it lists is there once a kind's line is.
  await panel.locator('.notice-kinds-on .notice-kind[data-kind="factory.upgraded"]').waitFor();
  const heads = (await panel.locator('.notice-kinds-head').allTextContents()).map((one) => one.trim());
  expect(`what is told as it ships, then what else she may choose, got ${heads.join(' | ')}`, heads.join(' | ') === 'Told unless you turn it off | Choose what else you are told');
  expect('card moves to be chosen', (await panel.locator('.notice-kinds-off .notice-kind[data-kind="card.added"]').count()) === 1 && (await panel.locator('.notice-kinds-off .notice-kind[data-kind="card.done"] input').isChecked()) === false);
  const added = panel.getByRole('checkbox', { name: 'A card is added to a board: told you', exact: true });
  expect('a card added to be told her as she chose', await added.isChecked());
  await added.click();
  await panel.locator('.notice-kind[data-kind="card.added"] .notice-kind-usual').waitFor();
  expect('the switch off', !(await added.isChecked()));
  const kinds = (await nell('inbox', 'kinds')).stdout;
  expect(`her terminal to say she chose it off, got ${kinds}`, /card\.added\s+off\s+.*\(you chose off\)/.test(kinds));
  await crowdedNot(page, '.notices-panel', 'System → What you are told');
  await page.screenshot({ path: `${out}/notices-4-settings.png` });
  await cli('board', 'add', 'shop', 'Oil', 'the', 'hinge');
  await cli('board', 'move', 'shop-1', 'review');
  await waitsUnread(page, true, 'notice');
  await showInbox(page);
  await page.mouse.move(900, 500);
  await box.locator('.inbox-line.unread[data-kind="notice"]').first().waitFor();
  expect(`the move told and the card added not, got "${await notices()}"`, (await notices()) === 'Ada moved “Write the README” to Review | Ada added “Write the README” to the Shop board');
  expect(`Nell's page never to have been read again, was ${loads} times`, loads === 0);

  // ---- a phone's width: the inbox with its notices inside the screen, and What you are told too
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await showInbox(phone);
  await small.locator('.inbox-line[data-kind="notice"]', { hasText: 'to Review' }).waitFor();
  const across = await small.boundingBox();
  expect(`the inbox inside the screen, got ${JSON.stringify(across)}`, across.x >= -0.5 && across.x + across.width <= 390.5);
  await crowdedNot(phone, 'nav.inbox-side', 'the inbox at a phone');
  await phone.screenshot({ path: `${out}/notices-5-phone.png` });
  await small.getByRole('button', { name: 'What you are told', exact: true }).tap();
  const smallPanel = phone.locator('.notices-panel');
  await smallPanel.waitFor();
  await smallPanel.locator('.notice-kind[data-kind="card.review"]').waitFor();
  const inside = await smallPanel.evaluate((one) => {
    const box = one.getBoundingClientRect();
    return { left: box.left, right: box.right, width: window.innerWidth, sideways: document.documentElement.scrollWidth - window.innerWidth };
  });
  expect(`What you are told inside the screen at a phone, got ${JSON.stringify(inside)}`, inside.left >= -0.5 && inside.right <= inside.width + 0.5 && inside.sideways <= 0);
  await crowdedNot(phone, '.notices-panel', 'System → What you are told at a phone');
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
