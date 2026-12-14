// The ⋯ at the right of each group's head in the Channels panel (card 1109; the owner: "i should have a three dot icon
// to modify properties of this group (includes renaming and deleting) IF i have permission to do so"), by what the
// page shows and element boxes.
//
//   DAEMON=../target/debug/factory node scripts/groupmenu.mjs [out-dir]
//
// Ada owns a factory with the shop, whose channels are a group of the Channels panel, and makes a group of her own,
// Work. Pointed at, the shop's head shows its ⋯ at its right, and it offers what the shop's own menu does with the
// project: New channel…, Rename…, Move to… (Studio beside it) and Move to Trash…, which asks first, saying what goes with
// it. New channel… makes the channel the shop's, saying so and asking no workspace; Rename… asks the project's new name.
// By the keyboard, the head's name and then Tab reach the ⋯, shown, and Enter opens its menu with the keyboard in it.
// Work's ⋯ offers New channel…, Rename… and Remove group, which says its channels stay. Somebody who may make channels
// and change no project is offered New channel… alone, and somebody who may do neither has no ⋯ on the shop's head,
// while Work, their own, keeps its. At a phone's 390 the ⋯ stands in the head's room, and its menu is inside the
// screen. Pictures at 1280 and 390. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `groupmenu-${process.pid}`;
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
  await cli('project', 'create', '--bare', 'shop');
  for (const name of ['orders', 'yard']) await cli('channel', 'create', name, '--project', 'shop');
  await cli('workspace', 'create', 'Studio');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** A page signed in as Ada; with `scopes`, one whose client is told she holds those alone, as somebody given less would. */
  const signedIn = async (viewport, scopes = null, phone = false) => {
    const context = await browser.newContext({ viewport, isMobile: phone, hasTouch: phone, deviceScaleFactor: phone ? 2 : 1, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (scopes)
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = scopes;
        await route.fulfill({ response: answer, json: me });
      });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    const opener = page.getByRole('button', { name: 'Expand the side panel', exact: true });
    if (phone && (await opener.count())) await opener.tap();
    await sideSettled(page);
    await page.getByRole('navigation', { name: 'Channels' }).waitFor();
    return page;
  };
  const panel = (page) => page.getByRole('navigation', { name: 'Channels' });
  const head = (page, name) => panel(page).locator('.nav-row').filter({ has: page.locator('.nav-item .truncate', { hasText: new RegExp(`^${name}$`) }) }).first();
  const rowMenu = (page) => page.locator('.row-menu:not(.row-beside)');
  const lines = async (page) => (await rowMenu(page).locator(':scope > button').evaluateAll((all) => all.map((one) => [...one.querySelectorAll('.truncate, .hint')].map((part) => part.textContent).join(' ').trim()))).join(' | ');
  const opened = async (page, name, how = 'click') => {
    const row = head(page, name);
    if (how === 'click') await row.hover();
    await row.getByRole('button', { name: `More for ${name}`, exact: true })[how]();
    await rowMenu(page).waitFor();
  };
  const away = async (page) => {
    await page.keyboard.press('Escape');
    await rowMenu(page).waitFor({ state: 'detached' });
  };

  // ── 1280 across, as the owner ──
  const page = await signedIn({ width: 1280, height: 860 });
  // A group of her own, Work.
  await panel(page).getByRole('button', { name: 'New group', exact: true }).click();
  await page.getByRole('dialog').getByLabel('Name').fill('Work');
  await page.getByRole('dialog').getByRole('button', { name: 'Create', exact: true }).click();
  await head(page, 'Work').waitFor();

  // Pointed at, the shop's head shows its ⋯ at its right.
  const shop = head(page, 'shop');
  await shop.hover();
  const more = shop.getByRole('button', { name: 'More for shop', exact: true });
  await more.waitFor();
  const boxes = await shop.evaluate((row) => {
    const box = (one) => one.getBoundingClientRect();
    const dots = row.querySelector('.row-more');
    return { row: [box(row).left, box(row).right], dots: [box(dots).left, box(dots).right], name: box(row.querySelector('.nav-item .truncate')).left, shown: getComputedStyle(row.querySelector('.nav-acts')).opacity };
  });
  expect(`the ⋯ shown at the right of the shop's head, got ${JSON.stringify(boxes)}`, Number(boxes.shown) === 1 && boxes.dots[1] <= boxes.row[1] + 0.5 && boxes.dots[0] > boxes.name);
  await page.screenshot({ path: `${out}/groupmenu-1-pointed-${scheme}.png` });
  await opened(page, 'shop');
  // Change id… since card 1326, offered to whoever manages the factory, as the owner does.
  expect(`what the project's own menu does with it, got "${await lines(page)}"`, (await lines(page)) === 'New channel… | Rename… | Change id… | Move to… | Move to Trash…');
  await page.screenshot({ path: `${out}/groupmenu-2-menu-${scheme}.png` });

  // New channel… makes one of the shop's, asking no workspace.
  await rowMenu(page).getByRole('menuitem', { name: 'New channel…', exact: true }).click();
  const making = page.getByRole('dialog');
  await making.getByText('It belongs to shop.', { exact: true }).waitFor();
  expect('no workspace asked of a channel of the shop', (await making.getByLabel('Workspace').count()) === 0);
  await making.getByLabel('Name').fill('invoices');
  await making.getByRole('button', { name: 'Create', exact: true }).click();
  await making.waitFor({ state: 'detached' });
  // Listed under the shop's head, as its channels are.
  const shopBranch = panel(page).locator('.spaced').filter({ has: page.locator(':scope > .nav-row .nav-item .truncate', { hasText: /^shop$/ }) });
  if ((await shop.getByRole('button', { name: 'Unfold shop', exact: true }).count()) > 0) await shop.getByRole('button', { name: 'Unfold shop', exact: true }).click();
  await shopBranch.locator('.tree').getByText(/invoices$/).first().waitFor();

  // Rename… asks the project's new name; Move to… offers Studio; Move to Trash… asks first, saying what goes with it.
  await opened(page, 'shop');
  await rowMenu(page).getByRole('menuitem', { name: 'Rename…', exact: true }).click();
  const naming = page.getByRole('dialog');
  expect(`the project's name to be asked, got ${await naming.locator('input').first().inputValue()}`, (await naming.locator('input').first().inputValue()) === 'shop');
  await naming.getByRole('button', { name: 'Cancel', exact: true }).click();
  await naming.waitFor({ state: 'detached' });
  await opened(page, 'shop');
  await rowMenu(page).getByRole('menuitem', { name: 'Move to…', exact: true }).click();
  await page.locator('.row-menu.row-beside').getByRole('menuitemradio', { name: 'Studio', exact: true }).waitFor();
  // Escape puts away the menu beside first, then the menu.
  await page.keyboard.press('Escape');
  await page.locator('.row-menu.row-beside').waitFor({ state: 'detached' });
  if (await rowMenu(page).count()) await away(page);
  await opened(page, 'shop');
  await rowMenu(page).getByRole('menuitem', { name: 'Move to Trash…', exact: true }).click();
  const trashing = page.getByRole('dialog');
  await trashing.waitFor();
  expect(`moving the shop to the Trash asked first, got ${await trashing.innerText()}`, /Trash/.test(await trashing.innerText()) && (await trashing.getByRole('button', { name: 'Cancel', exact: true }).count()) === 1);
  await page.screenshot({ path: `${out}/groupmenu-3-trash-asked-${scheme}.png` });
  await trashing.getByRole('button', { name: 'Cancel', exact: true }).click();
  await trashing.waitFor({ state: 'detached' });

  // By the keyboard: the head's name, then Tab to the ⋯, shown, and Enter opens the menu with the keyboard in it.
  await page.mouse.move(900, 700);
  await shop.locator('.nav-item').focus();
  await page.keyboard.press('Tab');
  expect('the keyboard on the shop\'s ⋯', await more.evaluate((one) => one === document.activeElement));
  expect('the ⋯ shown while it has the keyboard', Number(await shop.locator('.nav-acts').evaluate((one) => getComputedStyle(one).opacity)) === 1);
  await page.keyboard.press('Enter');
  await rowMenu(page).waitFor();
  expect('the keyboard in the menu', await rowMenu(page).evaluate((menu) => menu.contains(document.activeElement)));
  await away(page);

  // A group of one's own: renamed and removed, its channels staying.
  await opened(page, 'Work');
  expect(`a group of her own renamed and removed, got "${await lines(page)}"`, (await lines(page)) === 'New channel… | Rename… | Remove group its channels stay');
  await away(page);

  // ── Somebody given less ──
  const maker = await signedIn({ width: 1280, height: 860 }, ['projects:read', 'channels:read', 'channels:write', 'arranged:read', 'arranged:write']);
  await opened(maker, 'shop');
  expect(`somebody who may make channels and change no project offered New channel… alone, got "${await lines(maker)}"`, (await lines(maker)) === 'New channel…');
  await away(maker);
  const reader = await signedIn({ width: 1280, height: 860 }, ['projects:read', 'channels:read', 'arranged:read', 'arranged:write']);
  await head(reader, 'shop').hover();
  expect('no ⋯ on the shop\'s head for somebody who may do nothing with it', (await head(reader, 'shop').locator('.row-more').count()) === 0);
  await opened(reader, 'Work');
  expect(`their own group still theirs to rename and remove, got "${await lines(reader)}"`, (await lines(reader)) === 'Rename… | Remove group its channels stay');
  await away(reader);

  // ── 390 across: the ⋯ in the head's room, its menu on the screen ──
  const small = await signedIn({ width: 390, height: 844 }, null, true);
  const smallMore = head(small, 'shop').getByRole('button', { name: 'More for shop', exact: true });
  await smallMore.waitFor();
  await opened(small, 'shop', 'tap');
  const fits = await small.evaluate(() => {
    const menu = document.querySelector('.row-menu').getBoundingClientRect();
    return { left: menu.left, right: menu.right, top: menu.top, bottom: menu.bottom, width: window.innerWidth, height: window.innerHeight };
  });
  expect(`the menu inside the screen, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width + 0.5 && fits.top >= 0 && fits.bottom <= fits.height + 0.5);
  expect(`the same lines on a phone, got "${await lines(small)}"`, (await lines(small)) === 'New channel… | Rename… | Change id… | Move to… | Move to Trash…');
  await small.screenshot({ path: `${out}/groupmenu-4-phone-${scheme}.png` });
  expect(`no error on the pages, got ${problems.join(' | ')}`, problems.length === 0);
  console.log(`groupmenu: ok (${out}/groupmenu-*.png)`);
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
