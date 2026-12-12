// A message saved and a message pinned (card 707).
//
//   DAEMON=../target/debug/factory node scripts/savedpinned.mjs [out-dir]
//
// Two people, each on a page of their own: Ada, who owns the factory and
// made `general` (so manages it), and Nell, whom Ada added to it. Nell
// saves a message from its hover actions (its bookmark is then filled) and
// another by keys (Tab comes to the newest message, k goes up, s saves),
// and a reply in a thread from her terminal. Saved at the head of her inbox
// lists the three, the latest first; the reply opens in its thread from
// there; back in the inbox and in Saved again (no bell, nor a Saved line
// of its own since card 1255), she takes one off it. She has no Pin. Ada pins a message from its hover and
// another by keys (p): Pinned at the channel's head says two and drops the
// list down (Escape puts it away and gives the button the keyboard back),
// the Tools panel has a Pinned tab listing them with Unpin, and the message
// says Pinned by Ada over its words. Nell sees both there with no Unpin;
// Ada unpins one from the list and Nell's head says one. At a phone's
// width a touch brings a message's actions up inside the screen, and Save
// is pressed there. The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a message saved and pinned (card 707): Nell saves one from its hover actions
// (the bookmark filled) and another by keys (Tab to the newest, k, s), finds
// both under Saved at the head of her inbox (no bell's Saved line since card
// 1255), opens one in its thread from there, and unsaves one; Ada, who manages
// the channel, pins one from its hover and one by p, sees Pinned at the
// channel's head (dropped down, Escape) and in the Tools panel's Pinned tab,
// and the mark over the message; Nell sees both there, has no Pin and no Unpin;
// Ada unpins one from the list; at a phone's width, the actions brought up by a
// touch. Crowded with `crowd-ui.sh`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'savedpinned-data');
const home = join(out, 'savedpinned-home');
const hers = join(out, 'savedpinned-home-nell');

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
/** Says something in `general` from a terminal: the message's id. */
const said = async (who, ...words) => JSON.parse((await who('post', 'general', ...words, '--json')).stdout).id;

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  const quince = await said(nell, 'the quince ledger');
  const reply = await said(cli, 'under the ledger', '--thread', quince);
  await said(cli, 'the medlar count');
  await said(cli, 'the greengage figures');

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
  /** Waits until `got` comes to `wanted`, saying what it came to where it does not. */
  const until = async (what, got, wanted) => {
    const ends = Date.now() + 10_000;
    let now = await got();
    while (now !== wanted && Date.now() < ends) {
      await new Promise((later) => setTimeout(later, 50));
      now = await got();
    }
    expect(`${what} to be "${wanted}", got "${now}"`, now === wanted);
  };
  const row = (one, called) =>
    one.getByRole('navigation', { name: 'Channels' }).locator('.grouped-channel', { has: one.locator('.nav-item .truncate', { hasText: new RegExp(`^${called}$`) }) });
  const panel = (one) => one.locator('.context');
  /** A message of the channel itself (not of a thread beside it), by its words. */
  const message = (one, words) => one.locator('.split > .messages > .message', { hasText: words });
  const pressed = (one, words, act) => message(one, words).locator(`[data-act="${act}"]`).getAttribute('aria-pressed');
  /** Where the keyboard is: the words of the message it is on, or what else has it. */
  const onNow = (one) => one.evaluate(() => document.activeElement?.closest('.message')?.querySelector('.body')?.textContent?.trim() ?? document.activeElement?.className ?? '');
  // Somebody's page, signed in, with `general` open and its Tools panel showing.
  const opened = async (email, how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const one = await context.newPage();
    pages.push(one);
    one.setDefaultTimeout(20_000);
    one.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await one.goto(url);
    await one.getByLabel('Email').fill(email);
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await one.locator('.rail').waitFor();
    const rail = one.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    await unfoldChannels(one);
    await row(one, 'general').locator('.nav-item').first().click();
    await one.getByRole('heading', { name: '# general' }).waitFor();
    await message(one, 'the greengage figures').waitFor();
    if ((await panel(one).count()) === 0) await one.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(one).waitFor();
    return one;
  };
  /** Takes the keyboard from the composer back to the newest message by Shift and Tab, as somebody would. */
  const toNewest = async (one) => {
    await one.getByRole('textbox', { name: 'Message' }).focus();
    for (let step = 0; step < 8 && !(await onNow(one)).startsWith('the greengage'); step += 1) await one.keyboard.press('Shift+Tab');
    expect(`Shift and Tab from the composer to come to the newest message, got "${await onNow(one)}"`, (await onNow(one)).startsWith('the greengage figures'));
  };
  const headPinned = (one) => one.locator('.view-head .pinned-head');

  // ── Nell saves one from its hover, and one by keys ─────────────────────────────────────
  const theirs = await opened('nell@example.com');
  await message(theirs, 'the quince ledger').hover();
  await message(theirs, 'the quince ledger').getByRole('button', { name: 'Save for later' }).click();
  await until('the quince ledger saved, its bookmark pressed', () => pressed(theirs, 'the quince ledger', 'save'), 'true');
  expect('no Pin for Nell, who manages nothing', (await message(theirs, 'the quince ledger').locator('[data-act="pin"]').count()) === 0);
  await toNewest(theirs);
  await theirs.keyboard.press('k');
  await until('k to go to the message above', () => onNow(theirs), 'the medlar count');
  await theirs.keyboard.press('s');
  await until('s to save the medlar count', () => pressed(theirs, 'the medlar count', 'save'), 'true');
  await theirs.keyboard.press('j');
  await until('j to go back down', () => onNow(theirs), 'the greengage figures');
  await theirs.screenshot({ path: `${out}/savedpinned-1-saved.png` });
  // And the reply under the ledger, from her terminal.
  const fromTerminal = (await nell('save', reply)).stdout;
  expect(`the terminal to say it saved the reply, got ${fromTerminal}`, fromTerminal.startsWith(`saved ${reply}`));

  // ── Saved at the head of her inbox: the three, the latest first; the reply opens in its thread ─────────
  await theirs.locator('.rail .rail-inbox').click();
  const entry = theirs.locator('.inbox-side .saved-entry');
  await until('the Saved line to count three', () => entry.getAttribute('aria-label'), 'Saved: 3 items');
  await entry.click();
  const list = theirs.getByRole('navigation', { name: 'Saved' });
  const words = () => list.locator('.saved-line .inbox-words').allInnerTexts().then((all) => all.join(' | '));
  await until('the Saved list', words, 'under the ledger | the medlar count | the quince ledger');
  expect('the reply said to be in a thread', (await list.locator('.saved-line', { hasText: 'under the ledger' }).locator('.inbox-where').innerText()).includes('in a thread'));
  await theirs.screenshot({ path: `${out}/savedpinned-2-list.png` });
  await list.locator('.saved-line', { hasText: 'under the ledger' }).locator('.inbox-open').click();
  await panel(theirs).locator('.thread .message', { hasText: 'under the ledger' }).waitFor();
  expect('the Thread tab in front', (await panel(theirs).getByRole('tab', { name: /Thread/ }).getAttribute('aria-selected')) === 'true');
  // Back to the box, and back again from its head (the bell's log had a Saved line too until card 1255).
  await list.getByRole('button', { name: 'Back to the inbox' }).click();
  await theirs.getByRole('navigation', { name: 'Inbox' }).waitFor();
  expect('no bell, and no Saved line of its own', (await theirs.locator('.bell, .bell-saved').count()) === 0);
  await entry.click();
  await list.waitFor();
  // Taken off from the list.
  await list.getByRole('button', { name: /^Remove from saved: Nell in #general: the quince ledger/ }).click();
  await until('the Saved list after one is taken off', words, 'under the ledger | the medlar count');
  await until('the ledger\'s bookmark no longer pressed', () => pressed(theirs, 'the quince ledger', 'save'), 'false');

  // ── Ada pins one from its hover and one by keys ─────────────────────────────────────
  const page = await opened('ada@example.com');
  await message(page, 'the greengage figures').hover();
  await message(page, 'the greengage figures').getByRole('button', { name: 'Pin to #general' }).click();
  await until('the head to say one is pinned', () => headPinned(page).getAttribute('aria-label'), 'Pinned: 1 message');
  await toNewest(page);
  await page.keyboard.press('k');
  await until('k to go up on Ada\'s page', () => onNow(page), 'the medlar count');
  await page.keyboard.press('p');
  await until('p to pin the medlar count', () => headPinned(page).getAttribute('aria-label'), 'Pinned: 2 messages');
  await until('the pinned message marked over its words', () => message(page, 'the greengage figures').locator('.pinned-mark').innerText().then((text) => text.trim()), 'Pinned by Ada');
  // Dropped down from the head, put away by Escape, which gives the button the keyboard back.
  await headPinned(page).click();
  const drop = page.getByRole('dialog', { name: 'Pinned in #general' });
  await until('the list dropped down', () => drop.locator('.pinned-words').allInnerTexts().then((all) => all.join(' | ')), 'the greengage figures | the medlar count');
  const box = await drop.boundingBox();
  expect('the list inside the window', box.x >= 0 && box.x + box.width <= 1280);
  await page.screenshot({ path: `${out}/savedpinned-3-head.png` });
  await page.keyboard.press('Escape');
  await drop.waitFor({ state: 'detached' });
  expect('the head\'s button given the keyboard back', await headPinned(page).evaluate((button) => button === document.activeElement));
  // In the Tools panel, with Unpin for her.
  await panel(page).getByRole('tab', { name: /Pinned/ }).click();
  const pinnedHere = (one) => panel(one).locator('.pinned-list .pinned-line');
  await until('the Pinned tab\'s list', () => pinnedHere(page).count(), 2);
  expect('Unpin for Ada', (await panel(page).locator('.pinned-unpin').count()) === 2);
  await page.screenshot({ path: `${out}/savedpinned-4-tools.png` });

  // ── Nell sees both, and cannot unpin ─────────────────────────────────────────────────
  await until('Nell\'s head to say two', () => headPinned(theirs).getAttribute('aria-label'), 'Pinned: 2 messages');
  await panel(theirs).getByRole('tab', { name: /Pinned/ }).click();
  await until('Nell\'s Pinned tab', () => pinnedHere(theirs).count(), 2);
  expect('no Unpin for Nell', (await panel(theirs).locator('.pinned-unpin').count()) === 0);
  // Ada unpins one from the list; Nell's head follows.
  await pinnedHere(page).filter({ hasText: 'the medlar count' }).getByRole('button', { name: 'Unpin' }).click();
  await until('Nell\'s head to say one', () => headPinned(theirs).getAttribute('aria-label'), 'Pinned: 1 message');
  await until('Ada\'s Pinned tab after one is unpinned', () => pinnedHere(page).count(), 1);

  // ── At a phone's width, a touch brings a message's actions up ─────────────────────────────
  const phone = await (async () => {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
    const one = await context.newPage();
    pages.push(one);
    one.setDefaultTimeout(20_000);
    one.on('pageerror', (err) => problems.push(`phone: ${err.message}`));
    await one.goto(url);
    await one.getByLabel('Email').fill('nell@example.com');
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().tap();
    // On a phone the side panel starts put away, and the rail comes with it.
    await one.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
    await sideSettled(one);
    const rail = one.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.tap();
    await unfoldChannels(one);
    await row(one, 'general').locator('.nav-item').first().tap();
    await one.getByRole('heading', { name: '# general' }).waitFor();
    return one;
  })();
  await message(phone, 'the greengage figures').waitFor();
  await message(phone, 'the greengage figures').locator('.body').tap();
  const acts = message(phone, 'the greengage figures').locator('.message-actions');
  await acts.waitFor({ state: 'visible' });
  const actsBox = await acts.boundingBox();
  expect(`the actions inside the screen (${actsBox.x}..${actsBox.x + actsBox.width} of 390)`, actsBox.x >= 0 && actsBox.x + actsBox.width <= 390.5);
  const save = acts.getByRole('button', { name: 'Save for later' });
  const saveBox = await save.boundingBox();
  expect(`Save a finger's size (${saveBox.width}x${saveBox.height})`, saveBox.width >= 40 && saveBox.height >= 30);
  await save.tap();
  await until('saved at a phone\'s width', () => pressed(phone, 'the greengage figures', 'save'), 'true');
  const headBox = await headPinned(phone).boundingBox();
  expect('Pinned at the head inside the screen', headBox && headBox.x >= 0 && headBox.x + headBox.width <= 390.5);
  await phone.screenshot({ path: `${out}/savedpinned-5-phone.png` });

  console.log('savedpinned: messages saved from their hover, by keys and from a terminal, listed under Saved from the inbox and opened in their thread; pinned by the channel\'s manager, listed at its head and in its Tools panel, seen by a member who cannot unpin; at a phone\'s width');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/savedpinned-failed-${index}.png` }).catch(() => {});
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
