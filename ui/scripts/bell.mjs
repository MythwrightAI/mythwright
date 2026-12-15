// The inbox as the one place anybody is told anything (card 1307, the
// owner: "just ditch notifications, just make the inbox be the primary
// notification center essentially"): no bell (card 1255 took it from the top
// right), no notifications panel, no Show notifications and no Alt, Shift and
// N (card 1293 had left them only to those keys).
//
//   DAEMON=../target/debug/factory node scripts/bell.mjs [out-dir]
//
// Ada owns the factory; Nell, from a terminal of her own, names her in a
// channel and then in another, and a blueprint Ada applied tells her
// something. No bell anywhere, no Help and no Split. The inbox's place on the
// rail has no dot while nothing waits; then it counts all three as one count,
// with one grey dot and never an orange one. The head of the inbox has Saved
// under its box, no Notifications line, and a gear that shows System at What
// you are told. The palette offers no Show notifications, and Alt, Shift and N
// shows nothing. The box lists the latest first, the mentions with what was
// told; a mention pressed opens its channel and is read; Mark all as read
// reads the rest, and the head says nothing waits. Something said in a
// channel of another workspace puts a line at the head of the box that shows
// that workspace. At a phone's width the same, the box inside the screen. The
// environment variables are those of walkthrough.mjs.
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
import { waitsUnread } from './notified.mjs';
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
  const called = () => tray.getAttribute('aria-label');
  // Nothing on the rail is orange (card 1293), whatever waits.
  const noOrange = async (why) => expect(`no orange dot on the rail ${why}`, (await page.locator('.rail .inbox-dot.rings').count()) === 0);
  // What the box's head says waits unread.
  const headSaid = () => box.locator('.inbox-says').innerText();
  const said = async () => (await box.locator('.inbox-line[data-line] .inbox-words').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim()).join(' | ');
  const drawn = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const shown = async () => {
    if (await box.isVisible().catch(() => false)) return;
    await page.keyboard.press('Alt+4');
    await box.waitFor();
  };

  // ---- nothing waiting: no bell, no Help, no Split, and no dot on the inbox's place
  await tray.waitFor();
  expect('no bell anywhere', (await page.locator('.bell, .bell-log, .tabs-tail').count()) === 0);
  expect('no Help and no Split', (await page.getByRole('button', { name: /^(Help|Split)/ }).count()) === 0);
  await listed(called, 'Inbox', 'the inbox to say nothing waits');
  expect('no dot on the inbox while nothing waits', (await tray.locator('.inbox-dot').count()) === 0);
  await page.screenshot({ path: `${out}/bell-0-corner.png` });

  // ---- named twice, and told something: one count of all three, one grey dot
  await nell('channel', 'join', 'general').catch(() => undefined);
  await nell('post', 'general', '@ada', 'the', 'till', 'is', 'short');
  await waitsUnread(page, true, 'named');
  await listed(called, 'Inbox, 1 unread', 'the mention counted in the box');
  await noOrange('while a mention waits');
  await cli('apply', 'tells', '--key', 'one', '--param', 'says=The night went well.');
  await listed(called, 'Inbox, 2 unread', 'what was told counted with the mention');
  await nell('post', 'lobby', '@ada', 'the', 'night', 'went', 'well');
  await listed(called, 'Inbox, 3 unread', 'the second mention counted with the rest');
  const grey = await tray.locator('.inbox-dot').evaluateAll((all) => {
    const drawn = (colour) => {
      const probe = document.createElement('span');
      probe.style.color = colour;
      document.body.append(probe);
      const said = getComputedStyle(probe).color;
      probe.remove();
      return said;
    };
    return all.map((one) => ({ ground: getComputedStyle(one).backgroundColor, unread: drawn('var(--unread)'), words: one.textContent }));
  });
  expect(`one grey dot on the inbox, never orange: ${JSON.stringify(grey)}`, grey.length === 1 && grey[0].ground !== grey[0].unread && grey[0].words === '');
  await page.screenshot({ path: `${out}/bell-1-counted.png` });

  // ---- no way to notifications apart: none in the palette, and Alt, Shift and N shows nothing
  const address = page.url();
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('Show notifications');
  await drawn();
  expect('no Show notifications in the palette', (await page.locator('.commands-dialog .command-list', { hasText: 'Show notifications' }).count()) === 0);
  await page.keyboard.press('Escape');
  await page.locator('.commands-dialog').waitFor({ state: 'detached' });
  await page.keyboard.press('Alt+Shift+N');
  await drawn();
  expect('Alt, Shift and N to show nothing', (await page.getByRole('navigation', { name: 'Notifications' }).count()) === 0 && page.url() === address && loads === 0);

  // ---- the inbox: Saved under its box, no Notifications line, the gear; the mentions and what was told, the latest first
  await tray.click();
  await box.waitFor();
  expect('no Notifications line at the inbox\'s head', (await box.locator('.notices-entry').count()) === 0 && (await box.getByRole('button', { name: /^Notifications/ }).count()) === 0);
  expect('Saved directly under the inbox\'s box', await box.locator('.saved-entry').evaluate((one) => one.previousElementSibling?.classList.contains('panel-seek') === true));
  await listed(headSaid, '3 unread', 'the box\'s head to count all three');
  await listed(said, '@ada the night went well | The night went well. | @ada the till is short', 'the latest first, what names her with what was told');
  expect('all three to wait unread', (await box.locator('.inbox-line.unread').count()) === 3);
  const crowded = await pageCrowded(page, 'nav.inbox-side');
  expect(`nothing over anything else in the box: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/bell-2-the-box.png` });

  // ---- the gear shows System at What you are told
  await box.getByRole('button', { name: 'What you are told', exact: true }).click();
  await page.locator('.settings-shown[data-section="told"]').getByRole('heading', { name: 'What you are told', exact: true }).waitFor();
  await shown();

  // ---- the mention pressed: its channel opens at the message, and the line is read
  await box.locator('.inbox-line', { hasText: 'the till is short' }).locator('.inbox-open').click();
  await page.locator('.message', { hasText: 'the till is short' }).first().waitFor();
  await listed(called, 'Inbox, 2 unread', 'the mention read');

  // ---- Mark all as read
  await shown();
  await box.getByRole('button', { name: 'Mark all as read', exact: true }).click();
  await listed(called, 'Inbox', 'everything read');
  await listed(async () => String(await box.locator('.inbox-line.unread').count()), '0', 'no line waiting');
  await listed(headSaid, 'Nothing unread', 'the box\'s head to say nothing waits');
  await noOrange('once everything is read');
  await page.screenshot({ path: `${out}/bell-3-all-read.png` });

  // ---- something said in a channel of another workspace: said on the inbox's place, and a line at the box's head that shows it
  const bot = /`([^`]+)`/.exec((await cli('channel', 'speaker')).stdout)?.[1];
  expect('the factory\'s bot to say what it is called', !!bot);
  await cli('post', 'ops', `@${bot} help`);
  await listed(async () => String(/, \d+ unread in (a channel|channels) of another workspace$/.test((await called()) ?? '')), 'true', 'the inbox to say something waits in another workspace');
  await shown();
  const elsewhere = box.locator('.inbox-elsewhere');
  await listed(async () => (await elsewhere.locator('.inbox-elsewhere-count').innerText().catch(() => '')).replace(/\s+/g, ' ').trim().replace(/^\d+ unread in (a channel|channels)/, 'N unread in channels'), 'N unread in channels of Back office', 'the box to say where it waits');
  await page.screenshot({ path: `${out}/bell-4-elsewhere.png` });
  // The line says what pressing it does (card 1478).
  await elsewhere.getByRole('button', { name: 'Switch to Back office', exact: true }).click();
  await listed(async () => (await page.locator('.space-foot .space-said strong').first().innerText()).trim(), 'Back office', 'the side panel to be of the workspace where it waits');

  // ---- told again, and at a phone's width
  await nell('post', 'general', '@ada', 'the till balanced in the morning, and the float was counted twice');
  await waitsUnread(page, true, 'named');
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
  await noOrange('at a phone\'s width');
  await shown();
  await sideSettled(page);
  await box.locator('.inbox-line.unread', { hasText: 'the float was counted twice' }).waitFor();
  const across = await box.boundingBox();
  expect(`the box inside the screen at a phone's width, got ${JSON.stringify(across)}`, across.x >= 0 && across.x + across.width <= 390.5);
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
console.log('the inbox, the one place one is told: ok');
