// A run's log opened from a table, in a tab of its own (card 730): a text
// column said to name a file from its menu, Open beside a cell's words and
// beside the field in the row's form; a file in a folder the factory does
// not read refused in the daemon's sentence, which says where to add it;
// the folder added in Settings, confirmed as the owner; the file's last
// part shown in letters of one width, at its end; found in and stepped
// through, after and before and round; Jump to end; a line the check adds
// to the file shown without a reload; and the tab at a phone's width,
// wholly in the window with nothing scrolling the page sideways.
//
//   DAEMON=../target/debug/factory node scripts/logtab.mjs [out-dir]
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
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';
import { settingsAt } from './settingsat.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
// A check run several at once is given folders of its own.
const data = join(out, 'logtab-data');
const home = join(out, 'logtab-home');
const runs = join(out, 'logtab-runs');
const elsewhere = join(out, 'logtab-elsewhere');
const log = join(runs, 'run.log');

const TABLES = blueprint({
  name: 'runs',
  description: 'A table of runs, each with where its log is.',
  holds: ['projects', 'board'],
  steps: [{ key: 'runs', do: 'collection.ensure', with: { name: 'runs', fields: { title: { type: 'text', required: true }, log: { type: 'text' } }, views: { rows: { kind: 'table' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home, runs, elsewhere]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, runs, elsewhere]) await mkdir(dir, { recursive: true });
// Six thousand lines, every hundredth of them an ERROR, and a log in a folder nobody said.
const lines = Array.from({ length: 6000 }, (_, at) => `${String(at).padStart(5, '0')} ${at % 100 === 7 ? 'ERROR the step failed' : 'ok'} and went on\n`);
await writeFile(log, lines.join(''));
await writeFile(join(elsewhere, 'other.log'), 'not to be read\n');

// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'runs', '--project', 'shop');
  await cli('record', 'add', 'shop', 'runs', 'title=Nightly', `log=${log}`);
  await cli('record', 'add', 'shop', 'runs', 'title=Stray', `log=${join(elsewhere, 'other.log')}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes').waitFor();

  /** Shows the project's table of runs, from the side panel. */
  const showRuns = async () => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Runs', exact: true }).first().click();
    await page.getByRole('heading', { name: 'Shop runs', level: 1 }).waitFor();
    await page.locator('tr[data-row="shop-runs-1"]').waitFor();
  };
  /** Presses Open beside the log's words in a row, pointed at first as a person would. */
  const openFrom = async (row) => {
    const cell = page.locator(`tr[data-row="${row}"] td`, { has: page.locator('.grid-open-file') });
    await cell.hover();
    await cell.locator('.grid-open-file').click();
    await page.locator('.machinefile').waitFor();
  };
  const atEnd = () =>
    page.waitForFunction(() => {
      const box = document.querySelector('.machinefile-text');
      return box !== null && box.scrollHeight > box.clientHeight && box.scrollHeight - box.scrollTop - box.clientHeight < 4;
    });
  const counted = (words) => page.locator('.machinefile-count', { hasText: new RegExp(`^${words}$`) }).waitFor();

  // A text column is no file's until somebody says so: then each cell has Open.
  await showRuns();
  expect('no Open before the column says its words name a file', (await page.locator('.grid-open-file').count()) === 0);
  await page.locator('thead th[data-column="log"] .grid-head').click();
  const menu = page.locator('.headmenu:not(.colform)');
  await menu.waitFor();
  const switched = menu.getByRole('menuitemcheckbox', { name: 'Opens a file' });
  expect('the switch off at first', (await switched.getAttribute('aria-checked')) === 'false');
  await switched.click();
  await menu.locator('.headmenu-line[aria-checked="true"]', { hasText: 'Opens a file' }).waitFor();
  await page.screenshot({ path: `${out}/logtab-0-switched.png` });
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await page.locator('tr[data-row="shop-runs-1"] .grid-open-file').waitFor({ state: 'attached' });

  // A file in a folder nobody said is refused, saying where to add it.
  await openFrom('shop-runs-2');
  const refused = page.locator('.machinefile-refused[role="alert"]');
  await refused.getByText('is in no folder whose files this factory reads').waitFor();
  expect('the refusal to say where to add the folder', (await refused.innerText()).includes('Settings, under Files of this machine'));
  expect('nothing of the file shown', (await page.locator('.machinefile').innerText()).includes('not to be read') === false);
  await page.screenshot({ path: `${out}/logtab-1-refused.png` });

  // The folder added in Settings, confirmed as the owner.
  await page.getByRole('button', { name: 'Settings', exact: true }).click();
  await settingsAt(page, 'files');
  const panel = page.locator('.folders-setting');
  await panel.getByRole('heading', { name: 'Files of this machine', level: 2 }).waitFor();
  await panel.getByLabel('Folder whose files are read').fill(runs);
  await panel.getByRole('button', { name: 'Add folder', exact: true }).click();
  await confirmItsYou(page, { password: 'correct horse' });
  await panel.locator('.folders-line', { hasText: 'read by whoever manages the factory' }).waitFor();
  await panel.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/logtab-2-settings.png` });

  // Opened from the table: its last part, at its end, in letters of one width.
  await showRuns();
  await openFrom('shop-runs-1');
  const text = page.locator('.machinefile-text');
  await text.getByText('05999 ok and went on').waitFor();
  await page.getByRole('heading', { name: 'run.log', level: 1 }).waitFor();
  await atEnd();
  const font = await text.evaluate((box) => getComputedStyle(box).fontFamily);
  expect(`letters of one width, got ${font}`, /mono/i.test(font));
  expect('the part before to be offered, not read', (await page.locator('.machinefile-earlier').count()) === 1 && !(await text.innerText()).includes('00000 ok'));
  await page.screenshot({ path: `${out}/logtab-3-opened.png` });

  // Found in, and stepped through after and before, round from one end to the other.
  const find = page.getByLabel('Find in run.log');
  await page.locator('.machinefile-text').click();
  await page.keyboard.press('Control+f');
  await page.waitForFunction(() => document.activeElement?.classList.contains('machinefile-find'));
  // As many as the part read holds, whatever their capitals.
  const errors = (await text.innerText()).toLowerCase().split('error').length - 1;
  expect(`some matches in the part read, got ${errors}`, errors > 2);
  await find.fill('error');
  await counted(`${errors} found`);
  await find.press('Enter');
  await counted(`1 of ${errors}`);
  await page.locator('.machinefile-match.now').waitFor();
  const shown = async () => {
    const [match, box] = await Promise.all([page.locator('.machinefile-match.now').boundingBox(), text.boundingBox()]);
    return match !== null && box !== null && match.y >= box.y && match.y + match.height <= box.y + box.height;
  };
  expect('the match shown in the text', await shown());
  await find.press('Enter');
  await counted(`2 of ${errors}`);
  await find.press('Shift+Enter');
  await counted(`1 of ${errors}`);
  await page.getByRole('button', { name: 'The match before', exact: true }).click();
  await counted(`${errors} of ${errors}`);
  await page.getByRole('button', { name: 'The match after', exact: true }).click();
  await counted(`1 of ${errors}`);
  expect('the first match shown', await shown());
  await find.fill('nowhere at all');
  await counted('No match');
  await page.screenshot({ path: `${out}/logtab-4-found.png` });
  await find.fill('');

  // Jump to end, from where the first match left it.
  await page.getByRole('button', { name: 'Jump to end', exact: true }).click();
  await atEnd();

  // A line the run adds is shown without a reload, and kept at the end.
  await appendFile(log, '06000 ERROR the last step, written as the tab was open\n');
  await text.getByText('06000 ERROR the last step, written as the tab was open').waitFor();
  await atEnd();
  await page.locator('.machinefile-said', { hasText: 'followed' }).waitFor();
  await page.screenshot({ path: `${out}/logtab-5-followed.png` });

  // Beside the field in the row's form too.
  await showRuns();
  const title = page.locator('tr[data-row="shop-runs-1"] td.grid-title');
  await title.hover();
  await title.locator('.grid-open').click();
  const opener = page.locator('.row-props .doc-prop-open-file');
  await opener.waitFor();
  await opener.click();
  await page.locator('.machinefile').waitFor();
  await text.getByText('06000 ERROR the last step').waitFor();

  await page.screenshot({ path: `${out}/logtab-6-from-the-form.png` });

  // At a phone's width, by touch: Open is there without the cell being pointed at, and the tab is wholly in the
  // window, with nothing scrolling the page sideways.
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const small = await phone.newPage();
  small.setDefaultTimeout(20_000);
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(`${url}/shop/runs`);
  await small.getByLabel('Email').fill('ada@example.com');
  await small.getByLabel('Password').fill('correct horse');
  await small.getByRole('button', { name: 'Sign in', exact: true }).last().tap();
  const there = small.locator('tr[data-row="shop-runs-1"] .grid-open-file');
  await there.waitFor();
  await there.scrollIntoViewIfNeeded();
  await there.tap();
  await small.locator('.machinefile-text').getByText('06000 ERROR the last step').waitFor();
  await small.waitForFunction(() => document.querySelector('.sidebar') === null);
  const laid = await small.evaluate(() => {
    const box = (one) => one.getBoundingClientRect();
    const parts = [...document.querySelectorAll('.machinefile-head h1, .machinefile-find, .machinefile-step, .machinefile-end, .machinefile-text')].map((one) => ({ words: one.className, ...box(one).toJSON() }));
    return { wide: document.documentElement.scrollWidth, width: window.innerWidth, parts };
  });
  expect(`the page no wider than the window, and it is ${laid.wide} in ${laid.width}`, laid.wide <= laid.width);
  expect('every part of the tab drawn', laid.parts.length === 6);
  for (const one of laid.parts) expect(`${one.words} inside the window at a phone's width, and it is at ${one.left}..${one.right}`, one.left >= -0.5 && one.right <= laid.width + 0.5 && one.width > 0);
  const step = laid.parts.find((one) => one.words.includes('machinefile-step'));
  expect(`a step large enough for a finger, and it is ${step.height} high`, step.height >= 31.5);
  await small.screenshot({ path: `${out}/logtab-7-phone.png` });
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
