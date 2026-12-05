// When a row was made and last edited, and by whom (`src/stamps.ts`), as a
// person sees it.
//
//   DAEMON=../target/debug/factory node scripts/stamps.mjs [out-dir]
//
// A project has a board with a card and a table of notes, three rows
// written by Ada, one of them changed since with a key of hers. Held here:
//
//   - the notes' view, made before a view could say, shows none of the four
//     and its layout panel offers nothing of them; Created and Last edited
//     turned on under Columns shown are among its columns, read and not
//     written;
//   - sorted by Last edited, greatest first, the row changed last is first;
//   - held from Last edited by's menu to Me, the row the key changed goes;
//     held to Last edited in the last day, every row stays;
//   - pointed at, a time says exactly when, in the reader's zone;
//   - the board's view is offered nothing of them; Last edited turned on under the board's Properties puts a quiet
//     line on its card, and turned off takes it away;
//   - a card's form says the four under Details.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { closeTools, openProperties } from './gear.mjs';
import { pageErrors, sendsAgain } from './networked.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'stamps-data');
const home = join(out, 'stamps-home');

const NOTES = blueprint({
  name: 'notes',
  description: 'A table of notes.',
  holds: ['projects', 'board'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true }, size: { type: 'number' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Basket');
  await loaded(cli, home, NOTES);
  await cli('apply', 'notes', '--project', 'shop');
  for (const title of ['Tea', 'Coffee', 'Cocoa']) await cli('record', 'add', 'shop', 'notes', `title=${title}`);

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark', timezoneId: 'America/Denver' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  pageErrors(page, problems);
  await page.goto(url);
  await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
  if (await page.getByLabel('Email').count()) {
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  }
  await page.locator('.panes').waitFor();

  // Coffee is changed since with a key of Ada's, which is not Ada reading: the page's own request makes the key. What the
  // check sends for itself is sent once more where the browser dropped it as the network changed (`networked.mjs`).
  await sendsAgain(page);
  const changed = await page.evaluate(async () => {
    const asked = (path, method, body, key) =>
      window.sentAgain(path, { method, headers: { 'content-type': 'application/json', ...(key ? { authorization: `Bearer ${key}` } : { 'x-page-key': localStorage.getItem('page-key') ?? '' }) }, body: JSON.stringify(body) });
    const made = await (await asked('/api/credentials', 'POST', { name: 'script', scopes: ['records'] })).json();
    const answer = await asked('/api/records/shop-notes-2', 'PATCH', { fields: { title: 'Black coffee' } }, made.token);
    return answer.ok ? 'ok' : `${answer.status} ${await answer.text()}`;
  });
  expect(`a row to be changed with a key, got ${changed}`, changed === 'ok');

  /** Shows one of the project's tables, from the side panel. */
  const show = async (table) => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    const called = table.charAt(0).toUpperCase() + table.slice(1);
    await nav.locator('[data-project="shop"]').getByRole('button', { name: called, exact: true }).first().click();
  };
  const heads = () => page.locator('table.grid thead th[data-column] .grid-head .truncate').allInnerTexts();
  const rows = () => page.locator('table.grid tbody tr[data-row]').evaluateAll((all) => all.map((one) => one.dataset.row));
  const rowsAre = (what, wanted) =>
    page
      .waitForFunction((wanted) => [...document.querySelectorAll('table.grid tbody tr[data-row]')].map((one) => one.dataset.row).join(' ') === wanted, wanted.join(' '), { timeout: 10_000 })
      .catch(async () => expect(`${what}: ${wanted.join(' ')}, and the rows are ${(await rows()).join(' ')}`, false));
  const menu = () => page.locator('.headmenu');
  const openHead = async (column) => {
    await page.locator('table.grid thead th[data-column]', { has: page.locator('.grid-head .truncate', { hasText: new RegExp(`^${column}$`) }) }).locator('.grid-head').click();
    await menu().waitFor();
  };
  const line = (name) => menu().getByRole('menuitem', { name }).or(menu().getByRole('menuitemcheckbox', { name }));

  // ---- the notes: offered the four, and shown them
  await show('notes');
  await page.getByRole('heading', { name: 'Shop notes', level: 1 }).waitFor();
  await page.locator('tr[data-row="shop-notes-3"]').waitFor();
  expect(`no column of the four before the view says so, got ${(await heads()).join(' ')}`, !(await heads()).some((one) => /Created|Last edited/.test(one)));
  // Which columns the view shows is Property visibility in its Tools panel: the head has no button for its layout.
  expect('no Layout button in the head of a page with a Tools panel', (await page.locator('.view-head').getByRole('button', { name: /^Layout/ }).count()) === 0);
  const shown = (await openProperties(page)).getByRole('group', { name: 'Columns shown' });
  await shown.waitFor();
  expect('nothing offering them in the layout panel', (await page.getByText('Show when rows were made and last edited?').count()) === 0);
  await page.screenshot({ path: `${out}/stamps-01-layout.png` });
  await shown.getByRole('switch', { name: 'Created', exact: true }).check();
  await shown.getByRole('switch', { name: 'Last edited', exact: true }).check();
  await page.waitForFunction(() => [...document.querySelectorAll('table.grid thead th[data-column]')].map((one) => one.dataset.column).join(' ').includes('created edited'));
  expect('Last edited to be on in the list of columns', await shown.getByRole('switch', { name: 'Last edited', exact: true }).isChecked());
  expect('Last edited by to be off there', !(await shown.getByRole('switch', { name: 'Last edited by', exact: true }).isChecked()));
  await shown.getByRole('switch', { name: 'Last edited by', exact: true }).check();
  await page.waitForFunction(() => document.querySelector('table.grid thead th[data-column="edited_by"]') !== null);
  await closeTools(page);
  // A cell of the four is read and not written: pressed, nothing opens to change it.
  const cell = page.locator('tr[data-row="shop-notes-1"] td').nth(2);
  expect('a time of the four to be drawn as a time', (await cell.locator('time.cell-when').count()) === 1);
  const exact = await cell.locator('time').getAttribute('title');
  expect(`the exact time on pointing, in the reader's zone, got ${exact}`, /\d{4}, .* M[SD]T$/.test(exact ?? ''));
  expect('nothing to press in a cell of the four', (await cell.locator('button.cell').count()) === 0);
  expect(`the key named as somebody, got ${await page.locator('tr[data-row="shop-notes-2"] td').nth(4).innerText()}`, (await page.locator('tr[data-row="shop-notes-2"] td').nth(4).innerText()).includes('a key'));
  expect(`a person named by their name, got ${await page.locator('tr[data-row="shop-notes-1"] td').nth(4).innerText()}`, (await page.locator('tr[data-row="shop-notes-1"] td').nth(4).innerText()).includes('Ada'));
  // Scrolled to the four, which stand after the table's own columns.
  await page.locator('.grid-scroll').evaluate((box) => (box.scrollLeft = box.scrollWidth));
  await page.screenshot({ path: `${out}/stamps-02-columns.png` });
  await page.locator('.grid-scroll').evaluate((box) => (box.scrollLeft = 0));

  // Tea is changed last, by Ada in the page.
  const tea = await page.evaluate(async () => {
    const answer = await window.sentAgain('/api/records/shop-notes-1', { method: 'PATCH', headers: { 'content-type': 'application/json', 'x-page-key': localStorage.getItem('page-key') ?? '' }, body: JSON.stringify({ fields: { title: 'Green tea' } }) });
    return answer.ok ? 'ok' : `${answer.status}`;
  });
  expect(`Tea to be changed, got ${tea}`, tea === 'ok');

  // ---- sorted by Last edited
  await openHead('Last edited');
  expect('the menu of one of the four to say who keeps it', (await menu().innerText()).includes('Kept by the factory'));
  expect('the menu of one of the four to offer no new name or kind', (await menu().locator('input').count()) === 0 && (await line(/^Change type/).count()) === 0);
  await line('Sort descending').click();
  await rowsAre('sorted by Last edited, the row changed last first', ['shop-notes-1', 'shop-notes-2', 'shop-notes-3']);
  await page.locator('.grid-scroll').evaluate((box) => (box.scrollLeft = box.scrollWidth));
  await page.screenshot({ path: `${out}/stamps-03-sorted.png` });

  // ---- held to what Ada last edited, then to the last day
  const dropdown = page.locator('.dropdown[role="dialog"]');
  const thing = (name) => dropdown.locator('.tune-thing', { hasText: new RegExp(`^${name}$`) }).locator('input');
  await openHead('Last edited by');
  await line(/^Filter/).click();
  await thing('Me').check();
  await rowsAre('held to what the reader last edited', ['shop-notes-1', 'shop-notes-3']);
  await page.locator('.view-chip[data-chip="edited_by"]', { hasText: 'Me' }).waitFor();
  await page.screenshot({ path: `${out}/stamps-04-by-me.png` });
  await thing('Me').uncheck();
  await page.keyboard.press('Escape');
  await page.locator('.view-chip[data-chip="edited_by"] .view-chip-out').click();
  await rowsAre('held to nothing again', ['shop-notes-1', 'shop-notes-2', 'shop-notes-3']);
  await openHead('Last edited');
  await line(/^Filter/).click();
  await dropdown.locator('.tune-is').selectOption('since');
  await dropdown.locator('select.tune-value').selectOption('day');
  await page.keyboard.press('Escape');
  await page.locator('.view-chip[data-chip="edited"]', { hasText: 'is within the last day' }).waitFor();
  await rowsAre('held to the last day, where every row was edited', ['shop-notes-1', 'shop-notes-2', 'shop-notes-3']);

  // ---- the board: offered nothing of them, a quiet line on its card turned on and off
  await show('board');
  const card = page.locator('.card', { hasText: 'Basket' });
  await card.waitFor();
  expect('no quiet line on a card before its view says so', (await card.locator('.card-stamps').count()) === 0);
  const panel = await openProperties(page);
  await panel.getByRole('group', { name: 'Properties shown' }).waitFor();
  expect('nothing offering them in the board\'s layout panel', (await panel.getByText('Show when cards were made and last edited?').count()) === 0);
  await page.screenshot({ path: `${out}/stamps-05-board-layout.png` });
  const properties = panel.getByRole('group', { name: 'Properties shown' });
  await properties.getByRole('switch', { name: 'Last edited', exact: true }).check();
  await card.locator('.card-stamp[data-stamp="edited"]').waitFor();
  expect(`the card to say when it was last edited, got ${await card.locator('.card-stamps').innerText()}`, /^Updated (just now|\dm ago)$/.test(await card.locator('.card-stamps').innerText()));
  await page.screenshot({ path: `${out}/stamps-06-card-face.png` });
  await properties.getByRole('switch', { name: 'Last edited', exact: true }).uncheck();
  await card.locator('.card-stamps').waitFor({ state: 'detached' });
  await closeTools(page);

  // ---- a card's form says the four under Details
  await card.click();
  await drawerAtRest(page).waitFor();
  const details = page.locator('.stamps-details');
  await details.waitFor();
  await details.scrollIntoViewIfNeeded();
  const said = await details.innerText();
  expect(`the card's form to say who made it and when it was last edited, got ${said}`, said.includes('Created by') && said.includes('Ada') && said.includes('Last edited'));
  await page.screenshot({ path: `${out}/stamps-07-card-details.png` });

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
