// Pin to another channel's picker (card 1107; the owner, 2026-12-07: a list of every channel twice, For me and For
// everyone, alphabetical with no search, "I cant really seem to select any channels I want"), by what the page shows
// and element boxes.
//
//   DAEMON=../target/debug/factory node scripts/pinpicker.mjs [out-dir]
//
// Ada's factory has the shop in her own workspace, with channels of its own beside the fleet's, and Studio, a
// workspace with the atlas project and their channels. From the shop's board, Settings › Pin offers its first channel
// by name and Pin to another channel…, which opens a picker over the page with the keyboard in its box: each
// channel of the shop's workspace once, by name, each with For me and For everyone on its line, and none of Studio's
// (a project's page is pinned among its own). Typed into, it narrows by name; Right chooses For everyone, Enter pins
// it and says so, and the keyboard is back on the line that opened it. A choice pressed pins too, and Escape puts it
// away pinning nothing. The Activity page's tab, of no project, lists the side panel's workspace's channels first and
// Studio's after a rule, each saying its workspace. On a phone the picker is inside the screen, every line whole, and
// a choice tapped pins. Pictures at 1280 and 390. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { closeTools, detailLine } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `pinpicker-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  for (const name of ['yard', 'orders', 'design-review', 'zeta-notes']) await cli('channel', 'create', name, '--project', 'shop');
  await cli('workspace', 'create', 'Studio');
  await cli('project', 'create', '--bare', 'atlas', '--workspace', 'Studio');
  for (const name of ['atlas-talk', 'drafts']) await cli('channel', 'create', name, '--project', 'atlas');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const problems = [];
  const signIn = async (page, at) => {
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/#/${at}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.view:not([hidden]) .view-head').first().waitFor();
  };
  const picker = (page) => page.getByRole('dialog', { name: 'Pin to another channel' });
  /** Each line of the picker: the channel's name, what it says of its workspace, and its choices; with whether a rule is over the line. */
  const linesOf = (page) =>
    picker(page)
      .locator('.pin-picker-list > *')
      .evaluateAll((all) => {
        const lines = [];
        let ruled = false;
        for (const one of all) {
          if (one.classList.contains('pin-picker-rule')) ruled = true;
          if (!one.matches('[role="group"]')) continue;
          lines.push({ name: one.getAttribute('aria-label'), where: one.querySelector('.pin-pick-where')?.textContent ?? '', choices: [...one.querySelectorAll('[role="option"]')].map((choice) => choice.textContent), ruled });
        }
        return lines;
      });
  const toast = (page, words) => page.locator('.toast', { hasText: words }).waitFor();
  const openPicker = async (page, how = 'click') => {
    // By its words with or without the dots: before the picker it opened a menu of every channel twice, under itself.
    await detailLine(page, /^Pin to another channel…?$/, how);
    await picker(page).waitFor();
  };

  // ── 1280 across: the board's Settings, then its Pin to another channel… ──
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  await signIn(page, 'board/shop');
  await openPicker(page);
  expect('the keyboard in the picker\'s box', await picker(page).getByRole('combobox', { name: 'Find a channel' }).evaluate((one) => one === document.activeElement));
  const lines = await linesOf(page);
  const names = lines.map((one) => one.name);
  expect(`each channel of the shop's workspace once, by name, and none of Studio's, got ${JSON.stringify(lines)}`, names.join(' ') === '#design-review #orders #shop #yard #zeta-notes' && !lines.some((one) => one.ruled));
  expect(`For me and For everyone on each line, got ${JSON.stringify(lines)}`, lines.every((one) => one.choices.join(' | ') === 'For me | For everyone'));
  await page.screenshot({ path: `${out}/pinpicker-1-opened-${scheme}.png` });

  // Typed into, it narrows; Right and Enter pin for everyone; the keyboard is back on the line that opened it.
  await page.keyboard.type('ya');
  await page.waitForFunction(() => [...document.querySelectorAll('.pin-picker [role="group"]')].map((one) => one.getAttribute('aria-label')).join() === '#yard');
  await page.keyboard.press('ArrowRight');
  expect('For everyone chosen on #yard', (await picker(page).getByRole('option', { name: '#yard, for everyone in it' }).getAttribute('aria-selected')) === 'true');
  await page.screenshot({ path: `${out}/pinpicker-2-found-${scheme}.png` });
  await page.keyboard.press('Enter');
  await toast(page, 'Pinned to #yard for everyone in it.');
  await picker(page).waitFor({ state: 'detached' });
  await page.waitForFunction(() => document.activeElement?.textContent?.includes('Pin to another channel…'));

  // A choice pressed pins; Escape pins nothing.
  await openPicker(page);
  await picker(page).getByRole('option', { name: '#orders, for me' }).click();
  await toast(page, 'Pinned to #orders for you.');
  await picker(page).waitFor({ state: 'detached' });
  await openPicker(page);
  await page.keyboard.press('ArrowDown');
  expect('the keyboard a line down, on #orders for me', (await picker(page).getByRole('option', { name: '#orders, for me' }).getAttribute('aria-selected')) === 'true');
  await page.keyboard.press('Escape');
  await picker(page).waitFor({ state: 'detached' });
  expect('nothing more pinned to #orders', (await page.locator('.toast', { hasText: '#orders' }).count()) <= 1);
  await closeTools(page);

  // The Activity page is of no project: the side panel's workspace's channels first, Studio's after a rule.
  await page.goto(`${url}/activity`);
  await page.locator('.view:not([hidden]) .view-head').first().waitFor();
  // From its tab's own menu, as a tab of anything pinnable offers it.
  await page.locator('.tab', { hasText: 'Activity' }).first().click({ button: 'right' });
  await page.locator('.row-menu').getByRole('menuitem', { name: 'Pin to another channel…' }).click();
  await picker(page).waitFor();
  const every = await linesOf(page);
  const ours = every.filter((one) => !one.ruled);
  const theirs = every.filter((one) => one.ruled);
  expect(`the shop's workspace's channels first, with no workspace said, got ${JSON.stringify(every)}`, ours.length >= 4 && ours.every((one) => one.where === '') && ours.map((one) => one.name).join() === [...ours.map((one) => one.name)].sort().join());
  expect(`Studio's after a rule, saying so, got ${JSON.stringify(theirs)}`, theirs.map((one) => one.name).join(' ') === '#atlas-talk #drafts' && theirs.every((one) => one.where === 'Studio'));
  expect('Other workspaces over them', (await picker(page).locator('.pin-picker-rule').innerText()).trim() === 'Other workspaces');
  await page.screenshot({ path: `${out}/pinpicker-3-workspaces-${scheme}.png` });
  await page.keyboard.press('Escape');
  await picker(page).waitFor({ state: 'detached' });

  // ── 390 across: inside the screen, a choice tapped ──
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await phone.newPage();
  await signIn(small, 'board/shop');
  await openPicker(small, 'tap');
  const fits = await small.evaluate(() => {
    const box = document.querySelector('.pin-picker').getBoundingClientRect();
    const lines = [...document.querySelectorAll('.pin-picker [role="group"]')].map((one) => {
      const at = one.getBoundingClientRect();
      const name = one.querySelector('.pin-pick-says').getBoundingClientRect();
      const choices = one.querySelector('.pin-pick-for').getBoundingClientRect();
      return { left: at.left, right: at.right, nameRight: name.right, choicesLeft: choices.left, choicesRight: choices.right };
    });
    return { left: box.left, right: box.right, top: box.top, bottom: box.bottom, width: window.innerWidth, height: window.innerHeight, wide: document.documentElement.scrollWidth, lines };
  });
  expect(`the picker inside the screen, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width && fits.top >= 0 && fits.bottom <= fits.height && fits.wide <= fits.width);
  expect(`each line whole, its name beside its choices, got ${JSON.stringify(fits.lines)}`, fits.lines.length === 5 && fits.lines.every((one) => one.left >= fits.left && one.choicesRight <= fits.right && one.nameRight <= one.choicesLeft + 0.5));
  await small.screenshot({ path: `${out}/pinpicker-4-phone-${scheme}.png` });
  await picker(small).getByRole('option', { name: '#zeta-notes, for me' }).tap();
  await toast(small, 'Pinned to #zeta-notes for you.');
  expect(`no error on the pages, got ${problems.join(' | ')}`, problems.length === 0);
  console.log(`pinpicker: ok (${out}/pinpicker-*.png)`);
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill();
  await new Promise((done) => (daemon.exitCode !== null ? done() : daemon.once('exit', done)));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true }).catch(() => {});
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
