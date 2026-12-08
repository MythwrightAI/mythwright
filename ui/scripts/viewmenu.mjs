// A view's tab in the row of views opens a menu (`src/viewmenu.ts`,
// `ViewTabs` in `views/layouts.tsx`, its lines in `ViewsHead` of
// `views/laid.tsx`): by the right button, by the keyboard's Shift and F10,
// and by a finger resting on it at a phone's width.
//
//   DAEMON=../target/debug/factory node scripts/viewmenu.mjs [out-dir]
//
// Shop has a table, Runs, with its one view. Its menu offers Rename,
// Duplicate, Copy link and Settings, and not Remove, which a table's last
// view is not offered. Duplicate saves Runs copy beside it, looked at, which
// is Ada's own: its menu offers Share with everyone and Remove too. Rename writes the name in the tab itself: Escape
// leaves it as it was, Enter keeps what was written, and the page opened
// again shows it. Copy link copies the address that opens the table at that
// view; Settings opens the Tools panel beside the table at its Layout tab, which is where a page with that panel
// has its layout (its head has no Layout button). Remove takes the view away. Shift
// and F10 on a tab open its menu, Escape puts it away. At a phone's width a
// finger resting on a tab opens the menu, a press does not.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { closeTools, toolsOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `viewmenu-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'shop-runs',
  holds: ['projects'],
  steps: [{ key: 'runs', do: 'collection.ensure', with: { name: 'runs', fields: { title: { type: 'text', required: true } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await loaded(cli, home, TABLES);
  await cli('apply', 'shop-runs', '--project', 'shop');
  await cli('record', 'add', 'shop', 'runs', 'title=First run');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** Signed in, with Runs open by its line in the side panel. */
  const signedIn = async (how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme, permissions: ['clipboard-read', 'clipboard-write'] });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    if (how.isMobile) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    const rail = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    await rail.waitFor();
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await (how.isMobile ? rail.tap() : rail.click());
    await unfold(page, 'Shop');
    const runs = resourcesOf(page).getByRole('button', { name: 'Runs', exact: true });
    await (how.isMobile ? runs.tap() : runs.click());
    await page.locator('.view-head h1', { hasText: 'Shop runs' }).waitFor();
    return page;
  };
  const tabs = (page) => page.locator('.view-tabs-list');
  const tab = (page, name) => tabs(page).getByRole('tab', { name, exact: true });
  const names = async (page) => (await tabs(page).locator('.view-tab').allInnerTexts()).map((one) => one.trim());
  const menu = (page) => page.getByRole('menu');
  const lines = async (page) => (await menu(page).getByRole('menuitem').allInnerTexts()).map((one) => one.trim());
  const choose = (page, words) => menu(page).getByRole('menuitem', { name: words, exact: true }).click();

  // ── The one view's menu: no Remove ─────────────────────────────────────
  const page = await signedIn();
  await tab(page, 'Runs').click({ button: 'right' });
  await menu(page).waitFor();
  expect(`the one view's menu to offer Rename, Duplicate, Copy link and Settings, got ${await lines(page)}`, (await lines(page)).join() === 'Rename,Duplicate,Copy link,Settings');
  await page.screenshot({ path: `${out}/viewmenu-1-menu.png` });

  // ── Duplicate ──────────────────────────────────────────────────────────
  await choose(page, 'Duplicate');
  await tab(page, 'Runs copy').and(page.locator('[aria-selected="true"]')).waitFor();
  expect(`both views in the row, got ${await names(page)}`, (await names(page)).join() === 'Runs,Runs copy');

  // ── Rename in the tab: Escape leaves it, Enter keeps it, and it is kept ──
  await tab(page, 'Runs copy').click({ button: 'right' });
  // The copy is Ada's own, which she may share with everyone.
  expect(`a view's menu to offer Share with everyone and Remove beside another, got ${await lines(page)}`, (await lines(page)).join() === 'Rename,Duplicate,Share with everyone,Copy link,Settings,Remove');
  // The tab's box before it is renamed, and the row's, which the field and the line under it are held to (card 839).
  const boxOf = (one) => one.evaluate((el) => {
    const { left, top, width, height } = el.getBoundingClientRect();
    return { left, top, width, height };
  });
  const tabBox = await boxOf(tab(page, 'Runs copy'));
  const rowBox = await boxOf(tabs(page));
  await choose(page, 'Rename');
  const field = tabs(page).getByLabel('What this view is called');
  await field.waitFor();
  await menu(page).waitFor({ state: 'detached' });
  // The tab being renamed is the tab's own box, in the row's; the field is inside it, about its middle, as its words were;
  // the one line under it is the row's mark, as wide as the tab and at its foot.
  const naming = tabs(page).locator('.view-tab-naming');
  const namingBox = await boxOf(naming);
  const fieldBox = await boxOf(field);
  const near = (a, b, by = 0.6) => Math.abs(a - b) <= by;
  const said = JSON.stringify({ tabBox, namingBox, fieldBox, rowBox });
  expect(`the tab being renamed in the tab's own box, ${said}`, near(namingBox.left, tabBox.left) && near(namingBox.top, tabBox.top) && near(namingBox.height, tabBox.height) && near(namingBox.width, tabBox.width, 1.5));
  expect(`the field inside the tab, about its middle, ${said}`, fieldBox.top >= namingBox.top && fieldBox.top + fieldBox.height <= namingBox.top + namingBox.height && near(fieldBox.top + fieldBox.height / 2, namingBox.top + namingBox.height / 2, 1));
  expect(`the row no taller than it was, ${said}`, near((await boxOf(tabs(page))).height, rowBox.height));
  const markUnder = await page
    .waitForFunction(
      ([tabbed]) => {
        const mark = document.querySelector('.view-tabs-list > .slide-mark')?.getBoundingClientRect();
        return mark && Math.abs(mark.left - tabbed.left) <= 0.6 && Math.abs(mark.width - tabbed.width) <= 0.6 && Math.abs(mark.bottom - (tabbed.top + tabbed.height)) <= 0.6;
      },
      [namingBox],
      { timeout: 5000 },
    )
    .then(() => true, () => false);
  expect(`the line under the tab being renamed as wide as it and at its foot, got ${JSON.stringify(await boxOf(page.locator('.view-tabs-list > .slide-mark')))} under ${JSON.stringify(namingBox)}`, markUnder);
  expect('no edge of the field\'s own', await field.evaluate((input) => {
    const style = getComputedStyle(input);
    return style.borderTopWidth === '0px' && style.borderBottomWidth === '0px' && style.outlineStyle === 'none' && style.boxShadow === 'none';
  }));
  await page.screenshot({ path: `${out}/viewmenu-renaming-${scheme}.png`, clip: { x: Math.max(0, rowBox.left - 20), y: Math.max(0, rowBox.top - 20), width: 420, height: rowBox.height + 40 } });
  expect('the name written in the tab, all of it chosen', (await field.inputValue()) === 'Runs copy' && (await field.evaluate((input) => input === document.activeElement && input.selectionStart === 0 && input.selectionEnd === input.value.length)));
  // Written longer, the tab grows with its words, and its line with it.
  await field.press('End');
  await field.pressSequentially(' and more');
  const longer = await boxOf(naming);
  expect(`the tab wider as its name is written longer, ${JSON.stringify(longer)} from ${JSON.stringify(namingBox)}`, longer.width > namingBox.width + 20 && near(longer.height, tabBox.height));
  await field.fill('Thrown away');
  await field.press('Escape');
  await tab(page, 'Runs copy').waitFor();
  expect(`Escape to leave the name as it was, got ${await names(page)}`, (await names(page)).join() === 'Runs,Runs copy');
  await tab(page, 'Runs copy').click({ button: 'right' });
  await choose(page, 'Rename');
  await field.fill('Recent');
  await field.press('Enter');
  await tab(page, 'Recent').waitFor();
  await page.reload();
  await tab(page, 'Recent').waitFor();
  expect(`the new name kept when the page is opened again, got ${await names(page)}`, (await names(page)).join() === 'Runs,Recent');

  // ── Copy link and Settings ─────────────────────────────────────────────
  await tab(page, 'Recent').click({ button: 'right' });
  await choose(page, 'Copy link');
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(`the address of the table at the view copied, got ${copied}`, copied.startsWith(url) && copied.includes('/shop/runs') && copied.toLowerCase().includes('recent'));
  await tab(page, 'Recent').click({ button: 'right' });
  await choose(page, 'Settings');
  const laying = toolsOf(page).locator('.table-details');
  await laying.waitFor();
  expect('the Tools panel open at its list, Settings', (await toolsOf(page).locator('.tools-title').textContent()) === 'Settings');
  expect('the settings of the view the menu was opened on', (await laying.getByLabel('What this view is called', { exact: true }).inputValue()) === 'Recent');
  expect('the keyboard in the panel, on the view\'s name', await laying.getByLabel('What this view is called', { exact: true }).evaluate((one) => one === document.activeElement));
  await closeTools(page);

  // ── The keyboard: Shift and F10 ────────────────────────────────────────
  await tab(page, 'Runs').focus();
  await page.keyboard.press('Shift+F10');
  await menu(page).waitFor();
  expect(`the menu of the tab with the keyboard, got ${await lines(page)}`, (await lines(page)).includes('Remove'));
  await page.keyboard.press('Escape');
  await menu(page).waitFor({ state: 'detached' });

  // ── Remove ─────────────────────────────────────────────────────────────
  await tab(page, 'Recent').click({ button: 'right' });
  await choose(page, 'Remove');
  await tab(page, 'Recent').waitFor({ state: 'detached' });
  expect(`one view left, got ${await names(page)}`, (await names(page)).join() === 'Runs');

  // ── A finger resting on a tab, at a phone's width ──────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await tab(phone, 'Runs').tap();
  expect('a press to open no menu', (await menu(phone).count()) === 0);
  const box = await tab(phone, 'Runs').boundingBox();
  const at = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  await tab(phone, 'Runs').dispatchEvent('pointerdown', { pointerType: 'touch', isPrimary: true, clientX: at.x, clientY: at.y, bubbles: true });
  await menu(phone).waitFor();
  await tab(phone, 'Runs').dispatchEvent('pointerup', { pointerType: 'touch', isPrimary: true, clientX: at.x, clientY: at.y, bubbles: true });
  expect(`the menu opened by a finger resting there, got ${await lines(phone)}`, (await lines(phone)).join() === 'Rename,Duplicate,Copy link,Settings');
  const inside = await menu(phone).evaluate((one) => {
    const box = one.getBoundingClientRect();
    return box.left >= 0 && box.right <= window.innerWidth && box.top >= 0 && box.bottom <= window.innerHeight;
  });
  expect("the menu whole on a phone's screen", inside);
  await phone.screenshot({ path: `${out}/viewmenu-2-phone.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
