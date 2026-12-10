// The bots among the members: the Members page's Bots tab, the Members
// line in the side panel unfolded to the bots, and the factory's bot on a
// card it moved.
//
//   DAEMON=../target/debug/factory node scripts/bots.mjs [out-dir]
//
// Ada owns the factory. A bot of `std/bot` called uptime is applied in
// #general, and a blueprint of hers adds a card to Shop's board, moves it
// to ready and says something in #general as the factory's bot, and in
// Shop's #counter, where the factory's bot is Shop's conductor (`Shop
// conductor`, `conductor:shop`). The Members page has People, Agents, Agent requests and
// Bots; Bots shows the factory's bot first, its face and name
// (conductor), what it may ask by area and what it did lately; then,
// under Conductors and before every other bot, the factory's conductor
// and then Shop conductor, said to be Shop's conductor in #counter,
// answering to @shop-conductor and saying how much it looks after; then
// uptime with #general, @uptime, Running and its blueprint. Renamed there
// (foreman), its name changes on the page and in what the daemon says,
// Shop's conductor is called Shop foreman, and what it said as conductor
// is still among what it did lately. Pressing uptime opens its settings
// in the drawer, the form the channel's Running here opens. The Members
// line in the Resources panel, unfolded, lists the people, then foreman
// (the factory's bot), Shop foreman (conductor · #counter) and uptime
// (bot · #general); pressing uptime there opens the same settings. In
// #counter, what Shop's conductor said is said as Shop conductor, the
// name it had then, drawn as a bot is and marked conductor, never as a
// person; pointed at, it is the factory's own voice there, written to by
// its name now, @shop-foreman. The card's Members, in its
// Details, have foreman, marked a bot that moved it, with no Settings. Nothing on the
// tab lies over anything else at the desk's width and a phone's. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { membersLine, membersTab } from './apart.mjs';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'bots-data');
const home = join(out, 'bots-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const MOVES = blueprint({
  name: 'moves',
  holds: ['board', 'channels'],
  steps: [
    { key: 'card', do: 'board.add', with: { project: 'shop', title: 'Ledger' } },
    { key: 'moved', do: 'board.move', with: ({ out }) => ({ id: out.card.id, to: 'ready' }) },
    { key: 'said', do: 'channel.post', with: { channel: 'general', body: 'The ledger is ready.' } },
    { key: 'there', do: 'channel.post', with: { channel: 'counter', body: 'The till is open.' } },
  ],
});

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('channel', 'create', 'general');
  await cli('channel', 'create', 'counter', '--project', 'shop');
  await cli('apply', 'std/bot', '--key', 'bot-uptime', '--param', 'channel=general', '--param', 'name=uptime', '--param', 'run=');
  await loaded(cli, home, MOVES);
  await cli('apply', 'moves', '--project', 'shop');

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
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  // The Resources panel, with Factory unfolded, as a person would find it.
  const resources = async (page, press = 'click') => {
    if (!(await page.locator('.rail').isVisible())) await page.getByRole('button', { name: 'Expand the side panel', exact: true })[press]();
    await sideSettled(page);
    const railed = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await railed.getAttribute('aria-pressed')) !== 'true') await railed[press]();
    const factory = page.getByRole('navigation', { name: 'Resources' }).getByRole('button', { name: 'Unfold Factory', exact: true });
    if ((await factory.count()) > 0) await factory[press]();
  };
  // The Members page's Bots tab, from the Members line's name.
  const botsTab = async (page, press = 'click') => {
    await resources(page, press);
    await membersLine(page)[press]();
    await page.getByRole('heading', { name: 'Members', level: 1 }).waitFor();
    await membersTab(page, 'Bots')[press]();
    await page.locator('.bots-page .bots-own').waitFor();
    return page.locator('.bots-page');
  };
  const crowded = async (page, what) => {
    const wrong = await pageCrowded(page, '.bots-page');
    expect(`nothing of the Bots tab over anything else ${what}, got ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };

  // ── The Bots tab: the factory's own first, then uptime ──────────────────────
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  const tab = await botsTab(page);
  const tabs = await page.locator('.members-tabs [role="tab"]').evaluateAll((all) => all.map((one) => (one.getAttribute('aria-selected') === 'true' ? '*' : '') + one.textContent.trim()).join(' '));
  expect(`People, Agents, Agent requests and Bots, Bots showing, got "${tabs}"`, tabs === 'People Agents Agent requests *Bots');
  expect(`the address to say the Bots tab, got ${page.url()}`, page.url().endsWith('/#/members/bots'));
  const own = tab.locator('.bots-own');
  expect('the factory bot named with its face', (await own.locator('.bots-own-name').innerText()).trim() === 'conductor' && (await own.locator('.avatar.bot').count()) === 1);
  await own.locator('.holds-table').waitFor();
  await own.locator('.bot-done .bot-done-line', { hasText: 'moved shop-1 from backlog to ready' }).waitFor();
  // Shop's conductor first among the bots of channels, in a panel of its own over every other bot, said to be Shop's.
  const conductors = tab.locator('.bots-conductors');
  const shop = conductors.locator('.bot-line[data-actor="conductor:shop"]');
  await shop.waitFor();
  const shopSaid = (await shop.innerText()).replace(/\s+/g, ' ').trim();
  for (const part of ['Shop conductor', "Shop's conductor · #counter", '@shop-conductor']) expect(`"${part}" on Shop's conductor's line, got "${shopSaid}"`, shopSaid.includes(part));
  expect('the conductor drawn as a bot is', (await shop.locator('.avatar.conductor').count()) === 1);
  expect('the conductors headed so', (await conductors.getByRole('heading', { name: 'Conductors' }).count()) === 1);
  // The factory's own conductor before it, which no channel has (`GET /api/conductors`), and no other.
  await conductors.locator('.bot-line[data-actor="conductor:@"]').waitFor();
  const actors = await conductors.locator('.bot-line').evaluateAll((all) => all.map((one) => one.getAttribute('data-actor')));
  expect(`the factory's conductor, then Shop's, among the conductors, got ${actors.join(', ')}`, actors.join(', ') === 'conductor:@, conductor:shop');
  expect(`each conductor to say how much it looks after, got "${shopSaid}"`, /looks after \d+/.test((await shop.innerText()).replace(/\s+/g, ' ')));
  const uptime = tab.locator('.bots-others .bot-line[data-actor="bot:uptime"]');
  await uptime.waitFor();
  const said = (await uptime.innerText()).replace(/\s+/g, ' ').trim();
  for (const part of ['uptime', '#general', '@uptime', 'Running', 'std/bot@4']) expect(`"${part}" on uptime's line, got "${said}"`, said.includes(part));
  expect('no bot but uptime among those of channels', (await tab.locator('.bots-others .bot-line').count()) === 1);
  const [above, below] = await Promise.all([conductors.boundingBox(), tab.locator('.bots-others').boundingBox()]);
  expect(`the conductors over the bots of channels, got ${above?.y} and ${below?.y}`, above && below && above.y + above.height <= below.y);
  await crowded(page, 'at the desk');
  await page.screenshot({ path: `${out}/bots-1-tab.png` });
  await tab.locator('.bots-conductors').scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/bots-1-tab-channels.png` });

  // ── Renamed there ────────────────────────────────────────────────────────────
  await own.getByRole('button', { name: 'Rename…' }).click();
  const box = own.getByLabel("What the factory's bot is called");
  await box.fill('foreman');
  await page.screenshot({ path: `${out}/bots-2-renaming.png` });
  await own.getByRole('button', { name: 'Rename', exact: true }).click();
  await own.locator('.bots-own-name', { hasText: /^foreman$/ }).waitFor();
  expect('the daemon to call it foreman', (await cli('channel', 'speaker')).stdout.includes('foreman'));
  expect('the Rename… button back', await own.getByRole('button', { name: 'Rename…' }).isVisible());
  // What it said as conductor is still among what it did lately, under its new name; Shop's conductor is named after it.
  await own.locator('.bot-done .bot-done-line', { hasText: 'said in #general: The ledger is ready.' }).waitFor();
  await conductors.locator('.bot-line[data-actor="conductor:shop"] .bot-name', { hasText: /^Shop foreman$/ }).waitFor();
  await own.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/bots-3-renamed.png` });

  // ── A channel's bot pressed: its settings ───────────────────────────────────
  await uptime.locator('.bot-open').click();
  const drawer = drawerAtRest(page);
  await drawer.waitFor();
  const title = await drawer.locator('.drawer-head, h2').first().innerText();
  expect(`its settings in the drawer, got "${title}"`, title.includes('Settings of std/bot') && title.includes('#general'));
  await page.screenshot({ path: `${out}/bots-4-settings.png` });
  await drawer.getByRole('button', { name: 'Not now' }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ── The side panel's Members unfolded: the people, then the bots ────────────
  const part = page.getByRole('navigation', { name: 'Resources' }).locator('.members-part');
  const twist = part.locator(':scope > div > .nav-row > button.nav-twist');
  if ((await twist.getAttribute('aria-expanded')) !== 'true') await twist.click();
  await part.locator('.member-bot[data-actor="bot:uptime"]').waitFor();
  const lines = await part.locator('.member-line').evaluateAll((all) => all.map((line) => `${line.querySelector('.truncate').textContent.trim()} (${line.querySelector('.member-said')?.textContent.trim() ?? ''})`).join(' | '));
  expect(`Ada, then the factory's bot, Shop's conductor and uptime, got "${lines}"`, lines === "Ada (you) | foreman (the factory's bot) | Shop foreman (conductor · #counter) | uptime (bot · #general)");
  await page.screenshot({ path: `${out}/bots-5-panel.png` });
  await part.locator('.member-bot[data-actor="bot:uptime"]').click();
  await drawer.waitFor();
  expect('the same settings from the panel', (await drawer.locator('.drawer-head, h2').first().innerText()).includes('Settings of std/bot'));
  await drawer.getByRole('button', { name: 'Not now' }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ── In Shop's channel: what its conductor said, as a bot's, and pointed at, the factory's own voice ──
  await page.locator('.rail').getByRole('button', { name: 'Channels', exact: true }).click();
  await sideSettled(page);
  const listed = page.getByRole('navigation', { name: 'Channels' });
  const unfold = listed.getByRole('button', { name: 'Unfold Shop', exact: true });
  if ((await unfold.count()) > 0) await unfold.click();
  await listed.locator('.nav-item .truncate', { hasText: /^counter$/ }).first().click();
  const till = page.locator('.message', { hasText: 'The till is open.' });
  await till.waitFor();
  const head = (await till.locator('.who').first().innerText()).trim();
  expect(`what it said to be Shop's conductor's, under the name it had then, got "${head}"`, head === 'Shop conductor');
  expect('its face drawn as a bot is, and marked conductor', (await till.locator('.avatar.conductor').count()) === 1 && (await till.locator('.when', { hasText: /^conductor$/ }).count()) === 1);
  await till.locator('.avatar').first().hover();
  const card = page.locator('.who-card');
  await card.waitFor();
  const cardSaid = (await card.innerText()).replace(/\s+/g, ' ');
  expect(`pointed at, the factory's own voice there, written to by its name, got "${cardSaid}"`, cardSaid.includes('conductor') && cardSaid.includes("The factory's own voice in this project's channels") && cardSaid.includes('Write @shop-foreman'));
  await page.screenshot({ path: `${out}/bots-6-conductor.png` });

  // ── The card it moved: the bot among its Members, in its Details ────────────
  await page.evaluate(() => (location.hash = '#/board/shop'));
  await page.locator('.board .card', { hasText: 'Ledger' }).click();
  const drawn = drawerAtRest(page);
  await drawn.locator('.card-tabs [role="tablist"]').first().getByRole('tab', { name: 'Details', exact: true }).click();
  // In a project, the factory's bot that moved the card is the project's conductor.
  const bot = drawn.locator('section.card-members-field .card-member[data-actor="conductor:shop"]');
  await bot.waitFor();
  await bot.scrollIntoViewIfNeeded();
  const kind = (await bot.locator('.card-member-kind').innerText()).trim();
  expect(`the project's conductor marked as one that moved the card, got "${kind}"`, kind === 'conductor · Moved it');
  expect('no Settings for the bot', (await bot.locator('.card-member-open').count()) === 0);
  await page.screenshot({ path: `${out}/bots-7-card.png` });

  // ── A phone's width, by touch ───────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await botsTab(phone, 'tap');
  await small.locator('.bot-line[data-actor="bot:uptime"]').waitFor();
  await small.locator('.bot-done .bot-done-line').first().waitFor();
  await sideSettled(phone);
  await crowded(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/bots-8-phone.png` });
  await small.locator('.bots-conductors').scrollIntoViewIfNeeded();
  await phone.screenshot({ path: `${out}/bots-9-phone-channels.png` });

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
