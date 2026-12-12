// Tabs pinned to a channel's Tools panel, for oneself and for everybody in
// the channel.
//
//   DAEMON=../target/debug/factory node scripts/pinned.mjs [out-dir]
//
// Two people, each on a page of their own: Ada, who owns the factory and
// made `general`, and Nell, whom Ada added to it, who reads in the light
// theme. The + at the end of the panel's tabs is there while every one of
// its own tabs is. Ada reaches it by the keyboard, types to narrow what it
// offers and pins Activity for herself: it is a tab of her panel, drawn
// there, and on a second page of hers too, since it is kept with her
// account. She pins the shop's board for everyone in the channel: its tab
// is marked quietly as the channel's, says who pinned it, and shows the
// board's columns. Nell, who manages nothing, is offered no For everyone;
// she has the board and not Ada's Activity, hides the board for herself,
// finds it under Hidden from you in the +, brings it back and hides it
// again. Ada unpins it for everybody, and it is gone from Ada's page and
// nothing comes back on Nell's. At a phone's width the + and what it opens
// stay inside the screen. The environment variables are those of
// walkthrough.mjs, and `LOOK`.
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
const data = join(out, 'pinned-data');
const home = join(out, 'pinned-home');
const hers = join(out, 'pinned-home-nell');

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
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', 'Shop');
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  await cli('post', 'general', 'the quince ledger');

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
  const row = (one, called) =>
    one.getByRole('navigation', { name: 'Channels' }).locator('.grouped-channel', { has: one.locator('.nav-item .truncate', { hasText: new RegExp(`^${called}$`) }) });
  const panel = (one) => one.locator('.context');
  const tabsOf = (one) => panel(one).getByRole('tablist', { name: 'Tools' }).getByRole('tab');
  // A tab by its name alone: its own words, without a pinned page's mark before them, the channel's mark and the × after them.
  const named = (one) =>
    tabsOf(one).evaluateAll((all) => all.map((tab) => [...tab.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE).map((node) => node.textContent).join('').trim()));
  /** Waits until the panel's tabs are these, by name. */
  const tabsAre = async (one, wanted, whose) => {
    const said = wanted.join('|');
    await one
      .waitForFunction(
        (want) =>
          [...document.querySelectorAll('.context [role="tablist"][aria-label="Tools"] [role="tab"]')]
            .map((tab) => [...tab.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE).map((node) => node.textContent).join('').trim())
            .join('|') === want,
        said,
        { timeout: 10_000 },
      )
      .catch(async () => {
        throw new Error(`expected ${whose} panel's tabs to be ${said}, got ${(await named(one)).join('|')}`);
      });
  };
  // Somebody's page, signed in, with `general` open and its Tools panel showing.
  const opened = async (email, scheme, how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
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
    if ((await panel(one).count()) === 0) await one.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(one).waitFor();
    return one;
  };
  const plus = (one) => panel(one).getByRole('button', { name: 'Add a tab', exact: true });
  const picker = (one) => panel(one).getByRole('dialog', { name: 'Add a tab' });
  /** Nothing of the panel's row and what the + opens leaves the window. */
  const inside = async (one, what) => {
    const width = one.viewportSize().width;
    for (const part of [plus(one), picker(one)]) {
      if ((await part.count()) === 0) continue;
      const box = await part.boundingBox();
      expect(`${what}: ${await part.getAttribute('aria-label')} inside the window (${box.x}..${box.x + box.width} of ${width})`, box.x >= -0.5 && box.x + box.width <= width + 0.5);
    }
  };

  const page = await opened('ada@example.com', process.env.SCHEME ?? 'dark');
  // ── The + is there while every tab of the panel's own is ───────────────────────────────
  await tabsAre(page, ['Docs', 'Channel', 'Board'], "Ada's");
  expect('the + while every one of its own tabs shows', (await plus(page).count()) === 1);

  // ── Ada pins Activity for herself, by the keyboard ─────────────────────────────────────
  await plus(page).focus();
  await page.keyboard.press('Enter');
  const find = picker(page).getByRole('combobox', { name: 'Find a tab to add' });
  await find.waitFor();
  expect('the box to have the keyboard as it opens', await find.evaluate((box) => document.activeElement === box));
  const choices = picker(page).getByRole('radiogroup', { name: 'Pin a page' });
  expect('who a page is pinned for to be offered to one who manages the channel', (await choices.count()) === 1);
  expect('For me to be chosen', (await choices.getByRole('radio', { name: 'For me' }).getAttribute('aria-checked')) === 'true');
  await page.screenshot({ path: `${out}/pinned-1-picker.png` });
  await page.keyboard.type('activ');
  const first = picker(page).getByRole('option').first();
  await first.filter({ hasText: 'Activity' }).waitFor();
  expect('the first offer, chosen, to be Activity', (await first.getAttribute('aria-selected')) === 'true');
  await page.keyboard.press('Enter');
  await tabsAre(page, ['Docs', 'Channel', 'Board', 'Activity'], "Ada's");
  expect('the + to have the keyboard back', await plus(page).evaluate((button) => document.activeElement === button));
  const activity = tabsOf(page).filter({ hasText: 'Activity' });
  expect('Activity to be showing', (await activity.getAttribute('aria-selected')) === 'true');
  expect('her own to have no mark of the channel', (await activity.locator('.context-everyone').count()) === 0);
  // Its page is a part of the client fetched as it is first drawn (card 1321), which draws nothing until it is in:
  // what is waited for is the page itself, its title and its tabs, inside the panel.
  const drawnThere = panel(page).locator('.context-pinned-page .activity-page');
  await drawnThere.getByRole('heading', { name: 'Activity', exact: true }).waitFor();
  expect('Activity drawn in the panel, its tabs with it', (await drawnThere.getByRole('tablist', { name: 'Activity' }).getByRole('tab').count()) > 0);
  await page.screenshot({ path: `${out}/pinned-2-activity.png` });

  // Kept with her account: a page of hers in another browser has it.
  const again = await opened('ada@example.com', process.env.SCHEME ?? 'dark');
  await tabsAre(again, ['Docs', 'Channel', 'Board', 'Activity'], "Ada's second");
  await again.context().close();

  // ── Ada pins the shop's board for everybody in the channel ───────────────────────────
  await plus(page).click();
  await picker(page).getByRole('radio', { name: 'For everyone in #general' }).click();
  await picker(page).getByRole('combobox').fill('shop board');
  await picker(page).getByRole('option').filter({ hasText: /^.*Shop board/ }).first().click();
  await tabsAre(page, ['Docs', 'Channel', 'Board', 'Shop board', 'Activity'], "Ada's");
  const shared = tabsOf(page).filter({ hasText: 'Shop board' });
  const mark = shared.locator('.context-everyone');
  expect('the channel\'s to be marked as the channel\'s', (await mark.count()) === 1);
  expect(`its mark to say who pinned it, got "${await mark.getAttribute('title')}"`, (await mark.getAttribute('title')) === 'Pinned for everyone in #general by Ada');
  await panel(page).locator('.context-pinned-board .plan-column').first().waitFor();
  await panel(page).getByText('Pinned for everyone in #general by Ada.').waitFor();
  await page.screenshot({ path: `${out}/pinned-3-everyone.png` });

  // ── Nell has the channel's, not Ada's own; she hides it for herself and brings it back ───────
  const theirs = await opened('nell@example.com', 'light');
  await tabsAre(theirs, ['Docs', 'Channel', 'Board', 'Shop board'], "Nell's");
  await tabsOf(theirs).filter({ hasText: 'Shop board' }).click();
  await panel(theirs).locator('.context-pinned-board .plan-column').first().waitFor();
  expect('no Unpin for everyone for one who manages nothing', (await panel(theirs).getByRole('button', { name: 'Unpin for everyone' }).count()) === 0);
  await theirs.screenshot({ path: `${out}/pinned-4-nell-light.png` });
  await plus(theirs).click();
  expect('no For everyone for one who manages nothing', (await picker(theirs).getByRole('radiogroup').count()) === 0);
  await theirs.keyboard.press('Escape');
  await picker(theirs).waitFor({ state: 'detached' });
  await panel(theirs).getByRole('button', { name: 'Hide the Shop board tab' }).click();
  await tabsAre(theirs, ['Docs', 'Channel', 'Board'], "Nell's");
  await plus(theirs).click();
  await picker(theirs).getByText('Hidden from you', { exact: true }).waitFor();
  const hidden = picker(theirs).getByRole('option').filter({ hasText: 'hidden from you' });
  expect('the board to be offered back', (await hidden.count()) === 1);
  await theirs.screenshot({ path: `${out}/pinned-5-hidden.png` });
  await hidden.click();
  await tabsAre(theirs, ['Docs', 'Channel', 'Board', 'Shop board'], "Nell's");
  await panel(theirs).getByRole('button', { name: 'Hide the Shop board tab' }).click();
  await tabsAre(theirs, ['Docs', 'Channel', 'Board'], "Nell's");
  // Hidden for her alone: Ada still has it.
  await tabsAre(page, ['Docs', 'Channel', 'Board', 'Shop board', 'Activity'], "Ada's");

  // ── Ada unpins it for everybody ───────────────────────────────────────────────────────
  await shared.click();
  await panel(page).getByRole('button', { name: 'Unpin for everyone' }).click();
  await tabsAre(page, ['Docs', 'Channel', 'Board', 'Activity'], "Ada's");
  await plus(theirs).click();
  expect('nothing hidden left to bring back once it is unpinned', await picker(theirs).getByText('Hidden from you', { exact: true }).waitFor({ state: 'detached', timeout: 5000 }).then(() => true, () => false));
  await theirs.keyboard.press('Escape');

  // ── At a phone's width ──────────────────────────────────────────────────────────────
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(page);
  await page.setViewportSize({ width: 390, height: 844 });
  if ((await panel(page).count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await toolsAtRest(page).waitFor();
  await plus(page).scrollIntoViewIfNeeded();
  await inside(page, "at a phone's width");
  await plus(page).tap().catch(() => plus(page).click());
  await picker(page).waitFor();
  await inside(page, "at a phone's width, open");
  await page.screenshot({ path: `${out}/pinned-6-phone.png` });

  console.log("pinned: a page pinned to a channel's Tools panel for oneself and for everybody in it, hidden and brought back, unpinned, at a phone's width");
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/pinned-failed-${index}.png` }).catch(() => {});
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
