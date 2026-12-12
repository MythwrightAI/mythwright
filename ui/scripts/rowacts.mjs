// A side panel row's buttons (`views/rowacts.tsx`, `rowacts.css`), as
// Notion's sidebar has them: at rest a row keeps no room for them, and
// its name runs as far as the panel allows; pointed at, or with the
// keyboard in it, they show at its end over the name, on a fade from the
// row's own ground; under a finger they are always shown, in the row's
// own room.
//
//   DAEMON=../target/debug/factory node scripts/rowacts.mjs [out-dir]
//
// Ada, who owns the factory, with a project, a channel and a wiki, each
// with a name longer than the panel is wide, and Nell, whom Ada names in
// a channel. The project is pinned from its row's menu. By the boxes, in
// the Resources panel (the pinned line and the project's row), the
// Channels panel and the Topics panel: at rest the name's text reaches
// near the row's end, cut there, and nothing takes room after the name;
// pointed at, the buttons are shown at the row's end, wholly inside it
// and pressed where they are drawn, and the fade begins after the name's
// start and ends where the buttons begin, so the name runs under it. The
// fade's colour is the row's ground as it is drawn, pointed at and
// chosen, laid over the panel's, in the dark and in the light. The ⋯ of
// the pinned line opens its menu, whose Unpin takes the line away. With
// the keyboard on a row's name its buttons show, and Tab goes on to its
// ⋯; a name pressed by the pointer shows none once the pointer has left. In Nell's inbox, a line's × is unseen at rest and shown pointed at,
// over the end of the line's first row and over nothing below it, and
// pressed it puts the line away. At a phone's width, touched, the buttons
// are shown at rest in the row's own room, after the name. Pictures in
// the dark and in the light. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';
import { sideSettled } from './drawer.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'rowacts-data');
const home = join(out, 'rowacts-home');
const hers = join(out, 'rowacts-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

const PROJECT = 'Northern warehouse expansion and quarterly planning';
const CHANNEL = 'northern-warehouse-expansion-and-quarterly-planning';
const WIKI = 'How the northern warehouse is run through the winter';

/**
 * What a row draws, by its boxes, run in the page: the row, its name's
 * text, the name's button, its buttons' holder (the fade and the buttons)
 * and each button, whether the holder is shown, the colours of its fade,
 * and what is drawn at each button's middle.
 */
function ROW_DRAWN(row) {
  const box = (one) => (one ? one.getBoundingClientRect().toJSON() : null);
  const acts = row.querySelector(':scope > .nav-acts');
  const buttons = acts ? [...acts.querySelectorAll(':scope > button')] : [];
  const text = row.querySelector(':scope > .nav-item .truncate');
  const ground = acts ? getComputedStyle(acts).backgroundImage : '';
  // The colour at the end of each gradient: the row's ground, and the panel's under it.
  const ends = [...ground.matchAll(/(rgba?\([^)]*\))\s+28px\)/g)].map((one) => one[1]);
  const panel = getComputedStyle(row.closest('.sidebar')).backgroundColor;
  return {
    row: box(row),
    item: box(row.querySelector(':scope > .nav-item')),
    text: box(text),
    cut: text ? text.scrollWidth > text.clientWidth : false,
    acts: box(acts),
    position: acts ? getComputedStyle(acts).position : null,
    shown: acts ? Number(getComputedStyle(acts).opacity) === 1 : false,
    buttons: buttons.map((one) => ({ box: box(one), label: one.getAttribute('aria-label'), atMiddle: (() => {
      const at = one.getBoundingClientRect();
      return document.elementFromPoint(at.left + at.width / 2, at.top + at.height / 2)?.closest('button') === one;
    })() })),
    ends,
    ground: getComputedStyle(row).backgroundColor,
    image: ground,
    panel,
  };
}

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await run(binary, ['register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code, '--url', url], { cwd: repo, env: as(hers) });
  await cli('project', 'create', PROJECT, '--bare');
  await cli('channel', 'create', CHANNEL);
  await cli('page', 'make', '--discussion', WIKI);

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
  const signedIn = async (email, how = { viewport: { width: 1280, height: 860 } }, scheme = 'dark') => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const toPanel = async (on, name, tap = false) => {
    // The inbox's place is called by how many wait in it (`Inbox, 1 unread`).
    const rail = name === 'Inbox' ? on.locator('.rail .rail-inbox') : on.locator('.rail').getByRole('button', { name, exact: true });
    await rail.waitFor();
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await (tap ? rail.tap() : rail.click());
    const nav = on.getByRole('navigation', { name, exact: true });
    await nav.waitFor();
    return nav;
  };
  const drawn = (row) => row.evaluate(ROW_DRAWN);
  const away = (on) => on.mouse.move(1100, 800);
  /** Waits until the row's buttons are shown (or not), and says what it draws. */
  const settled = async (row, shown, what) => {
    try {
      await row.page().waitForFunction(([one, shown]) => !!one.querySelector(':scope > .nav-acts') && (Number(getComputedStyle(one.querySelector(':scope > .nav-acts')).opacity) === 1) === shown, [await row.elementHandle(), shown], { timeout: 5000 });
    } catch {
      throw new Error(`expected ${what}: ${JSON.stringify(await drawn(row))}`);
    }
    return drawn(row);
  };
  /** At rest: the name's text reaches near the row's end, cut there, and nothing takes room after it. */
  const atRest = async (row, what) => {
    await away(row.page());
    const now = await settled(row, false, `${what}: its buttons unseen at rest`);
    expect(`${what}: the name's button to reach the row's end, got ${now.item.right} of ${now.row.right}`, Math.abs(now.item.right - now.row.right) <= 0.5);
    expect(`${what}: the name's text to reach near the row's end and be cut there, got ${now.text.right} of ${now.row.right}`, now.cut && now.text.right >= now.row.right - 12);
    return now;
  };
  /** Pointed at: the buttons at the row's end, wholly in it and pressed where drawn, and the fade between the name and them. */
  const pointedAt = async (row, what, count) => {
    await row.locator(':scope > .nav-item').hover();
    const now = await settled(row, true, `${what}: its buttons shown pointed at`);
    const [first, last] = [now.buttons[0], now.buttons.at(-1)];
    expect(`${what}: ${count} buttons, got ${now.buttons.map((one) => one.label).join(', ')}`, now.buttons.length === count);
    expect(`${what}: the last button at the row's end, got ${last.box.right} of ${now.row.right}`, last.box.right <= now.row.right + 0.5 && last.box.right >= now.row.right - 6);
    expect(`${what}: each button inside the row and pressed where it is drawn`, now.buttons.every((one) => one.atMiddle && one.box.top >= now.row.top - 0.5 && one.box.bottom <= now.row.bottom + 0.5));
    expect(`${what}: the fade after the name's start, ending where the buttons begin: ${JSON.stringify({ acts: now.acts, first: first.box, text: now.text })}`, now.acts.left > now.text.left && first.box.left - now.acts.left >= 24 && now.text.right > now.acts.left);
    expect(`${what}: the fade drawn from the row's ground, ${now.ground}, over the panel's, ${now.panel}: got ${now.ends.join(' and ')} of ${now.image}`, now.ends.length === 2 && now.ends[0] === now.ground && now.ends[1] === now.panel);
    return now;
  };

  // ── Resources: a project, pinned from its row's menu ─────────────────────
  const page = await signedIn('ada@example.com');
  await unfoldAll(page);
  const resources = await toPanel(page, 'Resources');
  const project = resources.locator('.nav > .tree > [data-project]').filter({ hasText: PROJECT }).first();
  const projectRow = project.locator(':scope > .nav-row');
  await projectRow.waitFor();
  await atRest(projectRow, "the project's row");
  await pointedAt(projectRow, "the project's row", 1);
  await projectRow.locator(':scope > .nav-acts > .row-more').click();
  await page.getByRole('menu').getByRole('menuitem', { name: 'Pin to the top', exact: true }).click();
  await page.getByRole('menu').waitFor({ state: 'detached' });
  await unfoldAll(page);
  const pinned = resources.locator('.lately-pinned .lately-thing .nav-row').first();
  await pinned.waitFor();
  await atRest(pinned, 'the pinned line');
  await page.screenshot({ path: `${out}/rowacts-01-rest-dark.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });
  await pointedAt(pinned, 'the pinned line', 1);
  await page.screenshot({ path: `${out}/rowacts-02-pointed-dark.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });

  // A chosen row's fade is its chosen ground over the panel's.
  await projectRow.locator(':scope > .nav-item').click();
  await page.locator('.nav-row.current').filter({ hasText: PROJECT }).first().waitFor();
  await pointedAt(projectRow, "the project's row chosen", 1);
  await page.screenshot({ path: `${out}/rowacts-03-chosen-dark.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });

  // A name pressed by the pointer keeps the keyboard, and its row shows nothing once the pointer has left it.
  await away(page);
  await settled(projectRow, false, "the project's row pressed by the pointer, once the pointer has left");

  // ── The keyboard: on the name, the buttons show, and Tab goes on to the ⋯ ──
  await projectRow.locator(':scope > .nav-item').focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await settled(projectRow, true, "the project's row with the keyboard on its name");
  await page.keyboard.press('Tab');
  expect('Tab to go on to the row\'s ⋯', await projectRow.locator(':scope > .nav-acts > .row-more').evaluate((one) => one === document.activeElement));
  await settled(projectRow, true, "the project's row with the keyboard on its ⋯");
  await page.screenshot({ path: `${out}/rowacts-04-keyboard-dark.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });
  await page.keyboard.press('Escape');

  // ── The pinned line's ⋯ opens its menu, and Unpin takes it away ─────────
  await pinned.locator(':scope > .nav-item').hover();
  await pinned.locator(':scope > .nav-acts > .row-more').click();
  const menu = page.getByRole('menu');
  await menu.waitFor();
  await page.screenshot({ path: `${out}/rowacts-05-menu-dark.png`, clip: { x: 0, y: 0, width: 520, height: 360 } });
  await menu.getByRole('menuitem', { name: 'Unpin', exact: true }).click();
  await resources.locator('.lately-pinned').waitFor({ state: 'detached' });

  // ── Channels ─────────────────────────────────────────────────────────────
  const channels = await toPanel(page, 'Channels');
  const channelRow = channels.locator('.nav-row').filter({ hasText: CHANNEL }).first();
  await channelRow.waitFor();
  await atRest(channelRow, "a channel's row");
  await pointedAt(channelRow, "a channel's row", 1);

  // ── Pages: a wiki's ⋯ alone, its menu making a page under it (no + beside it, the owner's word, 2026-12-01) ──
  const topics = await toPanel(page, 'Pages');
  const wikiRow = topics.locator('.topic-line').filter({ hasText: WIKI }).first().locator(':scope > .nav-row');
  await wikiRow.waitFor();
  await atRest(wikiRow, "a wiki's row");
  await pointedAt(wikiRow, "a wiki's row", 1);
  await page.screenshot({ path: `${out}/rowacts-06-topics-dark.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });

  // ── In the light ─────────────────────────────────────────────────────────
  const light = await signedIn('ada@example.com', { viewport: { width: 1280, height: 860 } }, 'light');
  await unfoldAll(light);
  const lit = await toPanel(light, 'Resources');
  const litRow = lit.locator('.nav > .tree > [data-project]').filter({ hasText: PROJECT }).first().locator(':scope > .nav-row');
  await litRow.waitFor();
  await atRest(litRow, "the project's row in the light");
  await light.screenshot({ path: `${out}/rowacts-07-rest-light.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });
  await pointedAt(litRow, "the project's row in the light", 1);
  await light.screenshot({ path: `${out}/rowacts-08-pointed-light.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });
  await litRow.locator(':scope > .nav-item').click();
  await light.locator('.nav-row.current').filter({ hasText: PROJECT }).first().waitFor();
  await pointedAt(litRow, "the project's row chosen in the light", 1);
  await light.screenshot({ path: `${out}/rowacts-09-chosen-light.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });

  // ── Nell's inbox: a line's × ─────────────────────────────────────────────
  // A line of her inbox: a conversation written to her (a channel's line naming her would be one too, card 1307).
  await cli('to', 'nell', '--subject', 'Warehouse', 'the', 'northern', 'warehouse', 'plan', 'is', 'ready', 'for', 'a', 'look', 'before', 'the', 'winter');
  const theirs = await signedIn('nell@example.com');
  const box = await toPanel(theirs, 'Inbox');
  const inboxLine = box.locator('.inbox-line').filter({ hasText: 'northern warehouse plan' }).first();
  await inboxLine.waitFor();
  await away(theirs);
  const inboxDrawn = () =>
    inboxLine.evaluate((one) => {
      const box = (selector) => one.querySelector(selector)?.getBoundingClientRect().toJSON() ?? null;
      const acts = one.querySelector(':scope > .nav-acts');
      return { line: one.getBoundingClientRect().toJSON(), acts: box(':scope > .nav-acts'), away: box('.inbox-away'), when: box('.inbox-when'), where: box('.inbox-where'), words: box('.inbox-words'), shown: Number(getComputedStyle(acts).opacity) === 1 };
    });
  await theirs.waitForFunction((one) => Number(getComputedStyle(one.querySelector(':scope > .nav-acts')).opacity) === 0, await inboxLine.elementHandle());
  await inboxLine.locator('.inbox-words').hover();
  await theirs.waitForFunction((one) => Number(getComputedStyle(one.querySelector(':scope > .nav-acts')).opacity) === 1, await inboxLine.elementHandle());
  const lineNow = await inboxDrawn();
  const over = (a, b) => a && b && Math.min(a.right, b.right) - Math.max(a.left, b.left) > 0.5 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 0.5;
  expect(`the × at the line's end, over its first row and nothing below it: ${JSON.stringify(lineNow)}`, lineNow.away.right <= lineNow.line.right && lineNow.away.right >= lineNow.line.right - 8 && !over(lineNow.acts, lineNow.where) && !over(lineNow.acts, lineNow.words));
  await theirs.screenshot({ path: `${out}/rowacts-10-inbox-dark.png`, clip: { x: 0, y: 0, width: 420, height: 320 } });
  await inboxLine.getByRole('button', { name: /^Put away/ }).click();
  await inboxLine.waitFor({ state: 'detached' });

  // ── At a phone's width, touched: the buttons shown at rest, in the row's own room ──
  const phone = await signedIn('ada@example.com', { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  if ((await phone.locator('nav.sidebar').count()) === 0) await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await sideSettled(phone);
  const small = await toPanel(phone, 'Resources', true);
  const smallRow = small.locator('.nav > .tree > [data-project]').filter({ hasText: PROJECT }).first().locator(':scope > .nav-row');
  await smallRow.waitFor();
  const touched = await drawn(smallRow);
  expect(`under a finger the buttons shown at rest, in the row's own room after the name: ${JSON.stringify(touched)}`, touched.shown && touched.position === 'static' && touched.item.right <= touched.buttons[0].box.left + 0.5 && touched.buttons[0].box.right <= touched.row.right + 0.5);
  await phone.screenshot({ path: `${out}/rowacts-11-phone.png` });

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
