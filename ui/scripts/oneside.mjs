// One thing at a time at the right of the page, and every one headed alike (card 881; the owner, 2026-12-03: "we can
// technically open two drawers at once, I'd prefer just one active at a time. also the headings of these look
// different, I feel like they should look the same?"), by what the page shows and element boxes.
//
//   DAEMON=../target/debug/factory node scripts/oneside.mjs [out-dir]
//
// Ada's shop has a table of stock and a channel, yard. On the stock's page its Tools panel, opened by the head's gear,
// stands at the right; a row opened then puts it away, and the row's drawer is all there is at the right. The gear
// pressed again puts the drawer away and the panel is all there is, and another row opened puts the panel away again.
// The panel's head and the drawer's are one head (`.panel-top`): the title in the one size and weight, the » the same
// size and as far from the right edge, and as tall; the panel's on the line of the page's own title, the drawer's just
// under the page's action row, which stays in sight beside it (card 995). Beside yard, its Tools panel
// is opened and put away by the channel's button. (A drawer opened beside a channel puts its panel away the
// same way, `views/oneside.ts`; what opens one there now opens it over its own table's tab.) The Pipelines page's
// settings panel giving way to a drawer is `pipelinesettings.mjs`'s. Pictures of each, dark and (`SCHEME=light`) light. The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 881) one thing at a time at the right: a table's Tools panel put away by a row opened, the drawer by the
// gear, by the boxes; the panel's head and the drawer's one head (the title in one size and weight, the » as big as
// tall; the panel's on the page title's line, the drawer's level with it over the page's top row and its » at its
// left, card 1218), the table's head keeping its buttons beside a row's drawer (`pageRowKept`, card 1241); a
// channel's gear (`oneside-*-<scheme>.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { DRAWER_AT_REST, TOOLS_AT_REST, pageRowKept, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `oneside-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const STOCK = blueprint({
  name: 'stock',
  description: 'A table of stock.',
  holds: ['projects', 'board'],
  steps: [{ key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, points: { type: 'number' } } } }],
});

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
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, STOCK);
  await cli('apply', 'stock', '--project', 'shop');
  for (const [title, points] of [['Crates', 5], ['Shelving', 9]]) await cli('record', 'add', 'shop', 'stock', `title=${title}`, `points=${points}`);
  await cli('channel', 'create', 'yard', '--project', 'shop');
  await cli('post', 'yard', 'The crates came in.');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/#/table/shop/stock`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const rowOf = (id) => page.locator(`.view:not([hidden]) tr[data-row="${id}"]`);
  await rowOf('shop-stock-1').waitFor();

  const tools = page.locator('.table-tools');
  const drawer = page.locator('.main > .drawer');
  // The button at the end of the head that opens the panel beside the page.
  // In the page's head, or over the drawer while the drawer is open beside it (card 1013).
  const gear = page.locator('.view:not([hidden]) .view-head .head-acts').locator('.head-tool');
  const openRow = async (id) => {
    await rowOf(id).hover();
    await rowOf(id).locator('.grid-open').click();
    await page.locator(DRAWER_AT_REST).waitFor();
  };
  /** A head as it is drawn: its box, its title's size, weight and middle, and its »'s box. */
  const headOf = (selector) =>
    page.locator(selector).evaluate((head) => {
      const box = head.getBoundingClientRect();
      const title = head.querySelector('.panel-top-title');
      const away = head.querySelector('.panel-top-away').getBoundingClientRect();
      const words = title?.getBoundingClientRect();
      return {
        height: box.height,
        top: box.top,
        size: title ? getComputedStyle(title).fontSize : null,
        weight: title ? getComputedStyle(title).fontWeight : null,
        middle: words ? words.top + words.height / 2 : null,
        away: { width: away.width, height: away.height, fromRight: box.right - away.right, fromLeft: away.left - box.left, middle: away.top + away.height / 2 },
      };
    });

  // ── The stock: its panel, then a row, then the panel again ──
  await gear.click();
  await page.locator('.table-tools[data-rest]').waitFor();
  const toolsHead = await headOf('.table-tools .panel-top');
  const pageTitle = await page.locator('.view:not([hidden]) .view-head h1').evaluate((one) => {
    const box = one.getBoundingClientRect();
    return box.top + box.height / 2;
  });
  // A table has its project's path above its head (card 1112): the panel stands from the top beside the two.
  const pageTop = await page.locator('.view:not([hidden]) .table-main > .sametab-trail').evaluate((one) => one.getBoundingClientRect().top);
  await openRow('shop-stock-1');
  await tools.waitFor({ state: 'detached' });
  await page.locator('.table-tools-leaving').waitFor({ state: 'detached' });
  expect('the row’s drawer alone at the right once a row is opened, the panel put away', (await drawer.count()) === 1 && (await tools.count()) === 0);
  expect('the gear no longer pressed', (await gear.getAttribute('aria-pressed')) === 'false');
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/oneside-1-row-${scheme}.png` });
  // The table keeps its own head's buttons beside the row's drawer, none of them in the drawer (card 1241).
  await pageRowKept(page, "with a row's drawer open beside the table");
  const drawerHead = await headOf('.main > .drawer .panel-top');
  const acts = await page.locator('.view:not([data-away]) .view-head .head-acts').first().evaluate((one) => {
    const box = one.getBoundingClientRect();
    return { top: box.top, bottom: box.bottom };
  });
  const said = JSON.stringify({ toolsHead, drawerHead, pageTitle, pageTop, acts });
  // The Tools panel is the page's, under its row of tabs, its head beginning where the page's does, with the table's path
  // above its title (card 1112); the drawer rises as high, over the page's top row on its side (card 1218), its head as
  // tall as the panel's, its » first at its left as a side peek's.
  expect(`the Tools panel's head level with the top of the page, its path over its title, got ${said}`, Math.abs(toolsHead.top - pageTop) <= 0.5 && toolsHead.middle < pageTitle);
  expect(`the drawer's head level with the panel's, and as tall, got ${said}`, Math.abs(drawerHead.top - toolsHead.top) <= 0.5 && Math.abs(drawerHead.height - toolsHead.height) < 0.5 && acts.bottom > acts.top);
  expect(`the two titles in one size and weight, got ${said}`, toolsHead.size === drawerHead.size && toolsHead.weight === drawerHead.weight);
  expect(`the » of each as big and on the title's line, the drawer's at its left, got ${said}`, Math.abs(toolsHead.away.width - drawerHead.away.width) < 0.5 && Math.abs(toolsHead.away.height - drawerHead.away.height) < 0.5 && drawerHead.away.fromLeft <= 20 && Math.abs(drawerHead.away.middle - drawerHead.middle) <= 1);

  await gear.click();
  await page.locator('.table-tools[data-rest]').waitFor();
  await drawer.waitFor({ state: 'detached' });
  expect('the panel alone at the right once the gear is pressed, the drawer put away', (await drawer.count()) === 0 && (await tools.count()) === 1);
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/oneside-2-tools-${scheme}.png` });

  // Another row opened is no exception: the last opened is what is there.
  await openRow('shop-stock-2');
  await tools.waitFor({ state: 'detached' });

  // ── Beside yard: its Tools panel, by the channel's button ──
  await page.locator('.drawer .drawer-fold').click();
  await drawer.waitFor({ state: 'detached' });
  await page.evaluate(() => (location.hash = ''));
  await sideSettled(page);
  await unfoldChannels(page);
  const channels = page.getByRole('navigation', { name: 'Channels' });
  if ((await channels.count()) === 0) await page.locator('.rail').getByRole('button', { name: 'Channels', exact: true }).click();
  await channels.getByText('yard', { exact: true }).click();
  await page.getByRole('heading', { name: '# yard' }).waitFor();
  const context_ = page.locator('.channel > .context');
  if ((await context_.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await page.locator(TOOLS_AT_REST).waitFor();
  const channelGear = page.locator('.context-fold');
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/oneside-3-channel-tools-${scheme}.png` });
  await channelGear.click();
  await context_.waitFor({ state: 'detached' });
  expect('the channel’s button, pressed again, putting its panel away', (await channelGear.getAttribute('aria-pressed')) === 'false');

  if (problems.length) throw new Error(`the page reported errors: ${problems.join(' | ')}`);
  console.log(`oneside: one drawer or panel at a time at the right, each headed alike (${scheme})`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill();
  await rm(data, { recursive: true, force: true });
  await rm(home, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
