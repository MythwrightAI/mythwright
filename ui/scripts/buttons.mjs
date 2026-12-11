// A column that is a button (card 801): Process logs made by hand on a wide
// table of builds, from the `+` after its last head (Button, the file the
// Log column says, in the drawer); held at the table's right edge however
// it is scrolled; pressed for a build whose log is in a folder the factory
// does not read, which the drawer refuses in the daemon's sentence saying
// where to add it; the folder added; pressed again, the log raw in the
// drawer under its Log view, at its end, found in, wrapped and copied, and a
// line the build writes shown without a reload; a build whose log is gone,
// and a log taken away while it is open, said plainly; a button that does an
// automation's step (State set to seen) pressed as whoever presses it;
// somebody who may not change the table's columns given nothing that changes
// them, and the button all the same; and a phone, where the buttons are not
// held at the edge but are columns as any other (card 823), the one scrolled to
// is whole, its words not cut, and opens the drawer.
//
//   DAEMON=../target/debug/factory node scripts/buttons.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { appendFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { confirmItsYou } from './confirming.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';
import { settingsAt } from './settingsat.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const scheme = process.env.SCHEME ?? 'dark';
// A check run several at once is given folders of its own.
const data = join(out, 'buttons-data');
const home = join(out, 'buttons-home');
const runs = join(out, 'buttons-runs');
const elsewhere = join(out, 'buttons-elsewhere');
const log = join(runs, 'nightly.log');

// Many columns, so that the table is far wider than the window.
const MORE = ['branch', 'commit', 'runner', 'system', 'arch', 'cache', 'tests', 'failed', 'skipped', 'warnings', 'queued', 'started', 'finished', 'notes'];
const TABLES = blueprint({
  name: 'builds',
  description: 'A table of builds, each with where its log is.',
  holds: ['projects', 'board'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, log: { type: 'text' }, state: { type: 'text' }, ...Object.fromEntries(MORE.map((one) => [one, { type: 'text' }])) },
        views: { rows: { kind: 'table' } },
      },
    },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home, runs, elsewhere]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, runs, elsewhere]) await mkdir(dir, { recursive: true });
const lines = Array.from({ length: 3000 }, (_, at) => `${String(at).padStart(5, '0')} ${at % 100 === 7 ? 'ERROR the step failed' : 'ok'} and went on${at % 500 === 3 ? ` ${'with a very long line '.repeat(30)}` : ''}\n`);
await writeFile(log, lines.join(''));
await writeFile(join(elsewhere, 'other.log'), 'not to be read\n');

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'builds', '--project', 'shop');
  const wide = MORE.map((one) => `${one}=${one} of the build`);
  await cli('record', 'add', 'shop', 'builds', 'title=Nightly', `log=${log}`, ...wide);
  await cli('record', 'add', 'shop', 'builds', 'title=Stray', `log=${join(elsewhere, 'other.log')}`, ...wide);
  await cli('record', 'add', 'shop', 'builds', 'title=Cleaned', `log=${join(runs, 'cleaned.log')}`, ...wide);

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
  /** A page signed in; `lacking`, the scopes it is said to hold, for a page drawn as for somebody who holds less. */
  const opened = async (context, { touch = false, holds = null, at = '' } = {}) => {
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (holds) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = holds;
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(`${url}${at}`);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      const signIn = page.getByRole('button', { name: 'Sign in', exact: true }).last();
      await (touch ? signIn.tap() : signIn.click());
    }
    await page.locator('.panes').waitFor();
    return page;
  };
  /** Shows the project's table of builds, from the side panel. */
  const showBuilds = async (page) => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Builds', exact: true }).first().click();
    await page.getByRole('heading', { name: 'Builds', level: 1 }).waitFor();
    await page.locator('tr[data-row="shop-builds-1"]').waitFor();
  };
  const pressFor = (page, row, called) => page.locator(`tr[data-row="${row}"] td.grid-button .row-button`, { hasText: called });
  const drawn = (page) => drawerAtRest(page);
  const closeDrawer = async (page) => {
    await drawn(page).getByRole('button', { name: 'Close', exact: true }).click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url });
  const page = await opened(context);
  await showBuilds(page);

  // ---- Process logs made by hand, from the + after the last head
  await page.getByRole('button', { name: 'Add a column', exact: true }).click();
  const form = page.locator('.headmenu.colform');
  await form.waitFor();
  await form.getByLabel('What the column is called').fill('Process logs');
  await form.getByRole('menuitemradio', { name: 'Button' }).click();
  await form.getByLabel('What it opens').selectOption('file');
  await form.getByLabel('The column it goes by').selectOption('log');
  expect('the drawer to be where it opens, as usual', (await form.getByLabel('Where it opens').inputValue()) === 'drawer');
  await page.screenshot({ path: `${out}/buttons-0-made.png` });
  await form.getByRole('button', { name: 'Add column', exact: true }).click();
  await form.waitFor({ state: 'detached' });
  await page.locator('thead th.grid-button[data-column="process_logs"]').waitFor();
  const button = pressFor(page, 'shop-builds-1', 'Process logs');
  await button.waitFor();

  // ---- pinned at the right edge, however far the table is scrolled
  const scroller = page.locator('.grid-scroll').first();
  const widths = await scroller.evaluate((box) => ({ scroll: box.scrollWidth, client: box.clientWidth }));
  expect(`the table far wider than its place, and it is ${widths.scroll} in ${widths.client}`, widths.scroll > widths.client * 1.5);
  const edge = async () => {
    const [cell, box] = await Promise.all([page.locator('tr[data-row="shop-builds-1"] td.grid-button').boundingBox(), scroller.evaluate((one) => one.getBoundingClientRect().left + one.clientWidth - parseFloat(getComputedStyle(one).paddingRight))]);
    return { right: cell ? cell.x + cell.width : null, edge: box };
  };
  for (const left of [0, 900, 100000]) {
    await scroller.evaluate((box, to) => (box.scrollLeft = to), left);
    await page.waitForFunction(() => true);
    const at = await edge();
    expect(`the button at the table's right edge when scrolled to ${left}, its right at ${at.right} and the edge at ${at.edge}`, at.right !== null && Math.abs(at.right - at.edge) <= 1.5);
  }
  await page.screenshot({ path: `${out}/buttons-1-pinned.png` });
  await scroller.evaluate((box) => (box.scrollLeft = 0));

  // ---- a log in a folder the factory does not read: refused, saying where to add it
  await pressFor(page, 'shop-builds-2', 'Process logs').click();
  const refused = drawn(page).locator('.machinefile-refused[role="alert"]');
  await refused.getByText('is in no folder whose files this factory reads').waitFor();
  expect('the refusal to say where to add the folder', (await refused.innerText()).includes('Settings, under Files of this machine'));
  expect('nothing of the file read', !(await drawn(page).innerText()).includes('not to be read'));
  await drawn(page).getByRole('tab', { name: 'Log', selected: true }).waitFor();
  await page.screenshot({ path: `${out}/buttons-2-not-allowed.png` });
  await closeDrawer(page);

  // The folder added in System, as the owner.
  await page.locator('.rail').getByRole('button', { name: 'System', exact: true }).click();
  await settingsAt(page, 'files');
  const panel = page.locator('.folders-setting');
  await panel.getByRole('heading', { name: 'Files of this machine', level: 2 }).waitFor();
  await panel.getByLabel('Folder whose files are read').fill(runs);
  await panel.getByRole('button', { name: 'Add folder', exact: true }).click();
  await confirmItsYou(page, { password: 'correct horse' });
  await panel.locator('.folders-line', { hasText: 'read by whoever manages the factory' }).waitFor();

  // ---- the log raw in the drawer: at its end, found in, wrapped, copied, followed
  await showBuilds(page);
  await pressFor(page, 'shop-builds-1', 'Process logs').click();
  const text = drawn(page).locator('.machinefile-text');
  await text.getByText('02999 ok and went on').waitFor();
  await drawn(page).locator('.drawer-out').waitFor();
  // Nothing of the table, its pinned buttons and heads included, is drawn over the drawer.
  const over = await page.evaluate(() => {
    const drawer = document.querySelector('.drawer').getBoundingClientRect();
    const head = document.querySelector('.grid thead').getBoundingClientRect();
    const found = [];
    for (let y = head.top - 3; y <= head.bottom + 40; y += 2) {
      for (const x of [drawer.left + 20, drawer.left + drawer.width / 2, drawer.right - 20]) {
        const one = document.elementFromPoint(x, y);
        if (one && !one.closest('.drawer, .toast, .toasts')) found.push(`${one.tagName}.${one.className} at ${x},${y}`);
      }
    }
    return found;
  });
  expect(`nothing over the drawer, got ${over.slice(0, 3).join('; ')}`, over.length === 0);
  await page
    .waitForFunction(() => {
      const box = document.querySelector('.drawer .machinefile-text');
      return box !== null && box.scrollHeight > box.clientHeight && box.scrollHeight - box.scrollTop - box.clientHeight < 4;
    })
    .catch(async () => {
      // Said with what the box measured, so that a run that fails says which of the three it was.
      const box = await page.evaluate(() => {
        const one = document.querySelector('.drawer .machinefile-text');
        const body = document.querySelector('.drawer .drawer-body');
        return one && { scrollHeight: one.scrollHeight, clientHeight: one.clientHeight, scrollTop: one.scrollTop, body: body && { scrollHeight: body.scrollHeight, clientHeight: body.clientHeight, scrollTop: body.scrollTop } };
      });
      expect(`the log in the drawer to scroll in its own box, at its end, got ${JSON.stringify(box)}`, false);
    });
  const find = drawn(page).getByLabel('Find in nightly.log');
  await find.fill('error');
  await drawn(page).locator('.machinefile-count', { hasText: /found$/ }).waitFor();
  await find.press('Enter');
  await drawn(page).locator('.machinefile-count', { hasText: /^1 of / }).waitFor();
  await drawn(page).locator('.machinefile-match.now').waitFor();
  await find.fill('');
  const whiteSpace = () => text.evaluate((box) => getComputedStyle(box).whiteSpace);
  expect('long lines to run on at first', (await whiteSpace()) === 'pre');
  await drawn(page).getByRole('button', { name: 'Wrap', exact: true }).click();
  expect('long lines wrapped once Wrap is pressed', (await whiteSpace()) === 'pre-wrap');
  expect('nothing to scroll sideways once wrapped', await text.evaluate((box) => box.scrollWidth <= box.clientWidth + 1));
  await drawn(page).getByRole('button', { name: 'Copy', exact: true }).click();
  await page.locator('.toast', { hasText: /^Copied/ }).waitFor();
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(`what was read to be copied, ${copied.length} letters`, copied.includes('02999 ok and went on'));
  await appendFile(log, '03000 ERROR the last step, written as the drawer was open\n');
  await text.getByText('03000 ERROR the last step, written as the drawer was open').waitFor();
  await page.screenshot({ path: `${out}/buttons-3-log.png` });
  await closeDrawer(page);

  // ---- a log gone from the disk, and one taken away while it is read
  await pressFor(page, 'shop-builds-3', 'Process logs').click();
  await drawn(page).locator('.machinefile-refused', { hasText: 'cleaned.log is gone: there is no file at' }).waitFor();
  await page.screenshot({ path: `${out}/buttons-4-gone.png` });
  await closeDrawer(page);
  await pressFor(page, 'shop-builds-1', 'Process logs').click();
  await drawn(page).locator('.machinefile-text').getByText('03000 ERROR the last step').waitFor();
  await rm(log);
  await drawn(page).locator('.machinefile-refused', { hasText: 'nightly.log is gone' }).waitFor();
  await closeDrawer(page);

  // ---- a button that does an automation's step, as whoever presses it
  await page.getByRole('button', { name: 'Add a column', exact: true }).click();
  await form.waitFor();
  await form.getByLabel('What the column is called').fill('Mark seen');
  await form.getByRole('menuitemradio', { name: 'Button' }).click();
  await form.getByRole('button', { name: 'Does', exact: true }).click();
  await form.getByLabel('What to do').selectOption('set');
  await form.getByLabel('Property').selectOption('state');
  await form.getByLabel('What State is set to').fill('seen');
  await page.screenshot({ path: `${out}/buttons-5-does.png` });
  await form.getByRole('button', { name: 'Add column', exact: true }).click();
  await form.waitFor({ state: 'detached' });
  await pressFor(page, 'shop-builds-2', 'Mark seen').click();
  await page.locator('.toast', { hasText: 'Mark seen: set.' }).waitFor();
  const shown = JSON.parse((await cli('record', 'show', 'shop-builds-2', '--json')).stdout);
  expect(`State set by the press, got ${JSON.stringify(shown.data)}`, shown.data?.state === 'seen');
  // Two buttons, side by side at the right edge, in the order the view has them.
  const order = await page.locator('thead th.grid-button').evaluateAll((all) => all.map((one) => one.getAttribute('data-column')));
  expect(`both buttons at the edge, got ${order}`, [...order].sort().join(' ') === 'mark_seen process_logs');
  const touching = await page.locator('tr[data-row="shop-builds-1"] td.grid-button').evaluateAll((all) => all.map((one) => one.getBoundingClientRect().toJSON()));
  expect('the two side by side', Math.abs(touching[0].right - touching[1].left) <= 1.5);
  expect('the last at the edge', await page.locator('tr[data-row="shop-builds-1"] td.grid-button').last().evaluate((cell) => {
    const box = cell.closest('.grid-scroll');
    return Math.abs(cell.getBoundingClientRect().right - (box.getBoundingClientRect().left + box.clientWidth - parseFloat(getComputedStyle(box).paddingRight))) <= 1.5;
  }));
  // What it does is changed from its column's menu.
  await page.locator('thead th[data-column="process_logs"] .grid-head').click();
  const menu = page.locator('.headmenu:not(.colform)');
  await menu.getByRole('menuitem', { name: /^What a press does/ }).click();
  await menu.getByLabel('Words on the button').fill('Logs');
  await menu.getByRole('button', { name: 'Save', exact: true }).click();
  await menu.waitFor({ state: 'detached' });
  await pressFor(page, 'shop-builds-1', 'Logs').waitFor();
  await page.screenshot({ path: `${out}/buttons-6-two.png` });

  // ---- somebody who may not change the table's columns: nothing that changes them, and the button all the same
  const narrow = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const less = await opened(narrow, { holds: ['projects', 'channels', 'board', 'records', 'blueprints', 'agents', 'fleet', 'search'] });
  await showBuilds(less);
  expect('nowhere to add a column from', (await less.getByRole('button', { name: 'Add a column' }).count()) === 0);
  await less.locator('thead th[data-column="process_logs"] .grid-head').click();
  const theirs = less.locator('.headmenu:not(.colform)');
  await theirs.waitFor();
  const offered = await theirs.locator('.headmenu-line').evaluateAll((all) => all.map((one) => one.textContent.trim()));
  expect(`nothing that changes the button, got ${offered.join(' | ')}`, !offered.some((one) => /What a press does|Delete column|Duplicate column|Change type/.test(one)));
  await less.keyboard.press('Escape');
  await pressFor(less, 'shop-builds-2', 'Logs').click();
  await drawn(less).locator('.machinefile-refused').waitFor();
  await narrow.close();

  // ---- a phone: the buttons are columns as any other, reached by scrolling, whole, and open the drawer
  await writeFile(log, 'written again\n');
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, { touch: true, at: '/shop/builds' });
  const there = pressFor(small, 'shop-builds-1', 'Logs');
  await there.waitFor();
  const held = await small.locator('tr[data-row="shop-builds-1"] td.grid-button').first().evaluate((cell) => getComputedStyle(cell).position);
  expect(`no button held at the edge on a phone, got ${held}`, held !== 'sticky');
  await there.scrollIntoViewIfNeeded();
  const reach = await there.boundingBox();
  expect(`the button inside the window at a phone's width once scrolled to, at ${reach?.x}..${(reach?.x ?? 0) + (reach?.width ?? 0)}`, reach !== null && reach.x >= 0 && reach.x + reach.width <= 390 && reach.height >= 34);
  const cut = await there.locator('.row-button-words').evaluate((words) => words.scrollWidth > words.clientWidth + 0.5);
  expect('its words whole, not cut short', !cut);
  await there.tap();
  await drawn(small).locator('.machinefile-text').getByText('written again').waitFor();
  const laid = await small.evaluate(() => ({ wide: document.documentElement.scrollWidth, width: window.innerWidth }));
  expect(`the page no wider than the window, and it is ${laid.wide} in ${laid.width}`, laid.wide <= laid.width);
  await small.screenshot({ path: `${out}/buttons-7-phone.png` });
  await phone.close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, runs, elsewhere]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
