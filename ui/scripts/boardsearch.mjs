// A board's own search, and its Filter and Sort for the whole view
// (`views/viewfind.tsx` over `ui/src/viewfind.ts`), and the search of
// everything opened by its keys, which the rail's Search says.
//
//   DAEMON=../target/debug/factory node scripts/boardsearch.mjs [out-dir]
//
// A shop's board (no fleet) with six cards in three columns. Ctrl+F on the
// board goes to the box behind the magnifier; "cart" narrows every column,
// each count saying "n of m", with the word marked on the cards' faces;
// words in a card's details and its labels find it too. Escape clears the
// box and every card is back. Filter holds the whole view to the label ui,
// then to the kind Bug, each a chip under the row of views, and a bar under
// them that says only the reader sees it, with Reset and Save for everyone;
// saved, the chips and cards are as they were after a reload. A
// chip's × takes it away, and Save for everyone keeps that; Ready's own filter, the kind
// Bug, then holds Ready to one of its two on top of the view's. Sort puts
// every column newest first and says so in a chip, and Reset puts it back.
// Grouped by label with a band folded, a search that finds a card in it
// unfolds it. Laid out as a table, the same search narrows its rows. The rail's Search says the keys of
// the search of everything in a dialog, and Ctrl and K open it. The environment variables are those
// of walkthrough.mjs; `SHOTS_TO` copies the pictures there.
import { execFile, spawn } from 'node:child_process';
import { copyFile, mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { closeTools, openSettings } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'boardsearch-data');
const home = join(out, 'boardsearch-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'fleet', '--without', 'docs');
  // The board's kinds, as a new project's board starts with them: Feature, Task, Bug, Issue.
  const [feature, task, bug] = ['shop-kinds-1', 'shop-kinds-2', 'shop-kinds-3'];
  const add = (title, status, labels, kind, ...more) => cli('board', 'add', 'shop', title, '--status', status, ...labels.flatMap((one) => ['--label', one]), '--field', `kind=${kind}`, ...more);
  await add('Add a cart', 'backlog', ['ui'], feature, '--body', 'A basket that keeps what was chosen');
  await add('Fix the till', 'backlog', ['ops'], bug);
  await add('Paint the door', 'ready', ['ui', 'ops'], bug);
  await add('Count the stock', 'ready', ['ops'], task);
  await add('Cart icon', 'doing', ['ui'], feature);
  await add('Tidy the shelf', 'ready', ['ui'], task);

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
  const shots = [];
  const shoot = async (name) => {
    const at = `${out}/boardsearch-${name}.png`;
    await page.screenshot({ path: at, animations: 'disabled' });
    shots.push(at);
  };
  page = await browser.newPage({ viewport: { width: 1360, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').first().waitFor({ state: 'attached' });
  await page.evaluate(() => (location.hash = '#/board/shop'));

  const column = (name) => page.locator(`.board .column[data-column="${name}"]`);
  const count = async (name) => (await column(name).locator('.column-head > .column-count').first().innerText()).trim();
  const cards = async () => (await page.locator('.board .card').evaluateAll((all) => all.map((one) => one.getAttribute('data-card')))).sort().join(' ');
  const shown = async (want, what) => {
    await page.waitForFunction((ids) => [...document.querySelectorAll('.board .card')].map((one) => one.getAttribute('data-card')).sort().join(' ') === ids, want.split(' ').sort().join(' '), { timeout: 10_000 }).catch(() => undefined);
    const now = await cards();
    expect(`${what}: the cards ${want}, got ${now}`, now === want.split(' ').sort().join(' '));
  };
  const counts = async (want, what) => {
    for (const [name, said] of Object.entries(want)) {
      await page.waitForFunction(([name, said]) => document.querySelector(`.board .column[data-column="${name}"] .column-head > .column-count`)?.textContent?.trim() === said, [name, said], { timeout: 10_000 }).catch(() => undefined);
      expect(`${what}: ${name} to count "${said}", got "${await count(name)}"`, (await count(name)) === said);
    }
  };
  const box = page.getByRole('searchbox', { name: 'Search the cards of this view' });
  const menu = page.locator('.row-menu').first();
  const beside = page.locator('.row-beside');
  const dropdown = page.locator('.dropdown[role="dialog"]');
  const chips = page.getByRole('group', { name: 'How this view is filtered and sorted' });
  // What the reader changed of the view and keeps to themselves until saved for everybody (`views/drafted.tsx`).
  const drafted = page.locator('.view-drafted');
  const chipsSaid = async () => (await chips.count()) === 0 ? '' : (await chips.locator('.view-chip-said').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label')))).join(' | ');
  const filterBy = async (field, thing) => {
    await page.locator('.view-tools').getByRole('button', { name: 'Filter', exact: true }).click();
    await dropdown.locator('.tune-pick-box').fill(field);
    await page.keyboard.press('Enter');
    await dropdown.locator('.tune-thing', { hasText: new RegExp(`^${thing}$`) }).locator('input').check();
    await page.keyboard.press('Escape');
    await dropdown.waitFor({ state: 'detached' });
  };
  await column('ready').locator('.card[data-card="shop-6"]').waitFor();
  await shown('shop-1 shop-2 shop-3 shop-4 shop-5 shop-6', 'the board as it is');

  // ── Ctrl+F goes to the board's search; what is typed narrows every column ──
  expect('the search behind its magnifier until it is asked for', (await box.count()) === 0);
  await page.locator('.view-head h1').first().click();
  await page.keyboard.press('Control+f');
  await box.waitFor();
  expect('the keyboard in the box as soon as it shows', await box.evaluate((one) => one === document.activeElement));
  await page.keyboard.type('cart');
  await shown('shop-1 shop-5', 'searched for "cart"');
  await counts({ backlog: '1 of 2', ready: '0 of 3', doing: '1 of 1' }, 'searched for "cart"');
  const marked = await page.locator('.board .card mark.found').allInnerTexts();
  expect(`the word marked on each card it was found on, got ${marked.join()}`, marked.sort().join() === 'Cart,cart');
  expect('the page head to count what is shown', (await page.locator('.view-head .muted').first().innerText()).trim() === '2 of 6 cards');
  await shoot('0-searched');
  // Words in a card's details, and its labels, find it too.
  await box.fill('basket');
  await shown('shop-1', 'searched for words in a card’s details');
  await box.fill('ops door');
  await shown('shop-3', 'searched for a label and a word of the title');
  // Escape clears it, and every card is back.
  await box.press('Escape');
  await box.waitFor({ state: 'detached' });
  await shown('shop-1 shop-2 shop-3 shop-4 shop-5 shop-6', 'the search cleared by Escape');
  await counts({ backlog: '2', ready: '3', doing: '1' }, 'the search cleared');

  // ── Filter for the whole view: a chip each, Reset and Save for everyone ──
  await filterBy('Labels', 'ui');
  await shown('shop-1 shop-3 shop-5 shop-6', 'the view held to the label ui');
  await filterBy('Kind', 'Bug');
  await shown('shop-3', 'the view held to the label ui and the kind Bug');
  await chips.waitFor();
  expect(`a chip for each, got ${await chipsSaid()}`, (await chipsSaid()) === 'Labels: ui | Kind: Bug');
  await drafted.getByRole('button', { name: 'Reset', exact: true }).waitFor();
  expect('the bar to say only the reader sees it', (await drafted.innerText()).includes('Only you see these changes'));
  await shoot('1-filtered');
  await drafted.getByRole('button', { name: 'Save for everyone', exact: true }).click();
  await drafted.getByRole('button', { name: 'Save for everyone', exact: true }).waitFor({ state: 'detached' });
  const { stdout: saved } = await cli('api', 'GET', '/api/collections?project=shop');
  const board = (JSON.parse(saved).collections ?? JSON.parse(saved)).find((one) => one.name === 'board');
  const kept = JSON.stringify(board.views.find((one) => one.name === 'board')?.filter);
  expect(`the filter to be saved with the view as its conditions, got ${kept}`, kept === JSON.stringify([{ field: 'labels', is: 'any', value: ['ui'] }, { field: 'kind', is: 'any', value: [bug] }]));
  await page.reload();
  await column('ready').locator('.card[data-card="shop-3"]').waitFor();
  await shown('shop-3', 'the saved view read again');
  // The kind is said by its name once the board's kinds are read, which may be a moment after its cards.
  await page.waitForFunction(() => [...document.querySelectorAll('.view-chips .view-chip-said')].map((one) => one.getAttribute('aria-label')).join(' | ') === 'Labels: ui | Kind: Bug', null, { timeout: 10_000 }).catch(() => undefined);
  expect(`the chips again after a reload, got ${await chipsSaid()}`, (await chipsSaid()) === 'Labels: ui | Kind: Bug');

  // ── A chip taken away and saved; a column's own filter on top of the view's ──
  await chips.getByRole('button', { name: 'Remove the filter Kind: Bug', exact: true }).click();
  await shown('shop-1 shop-3 shop-5 shop-6', 'the kind taken away');
  await drafted.getByRole('button', { name: 'Save for everyone', exact: true }).click();
  await drafted.getByRole('button', { name: 'Save for everyone', exact: true }).waitFor({ state: 'detached' });
  await column('ready').locator('button.column-menu').click();
  await menu.waitFor();
  await menu.getByRole('menuitem', { name: /^Kind/ }).click();
  await beside.getByRole('menuitemcheckbox', { name: 'Bug', exact: true }).click();
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await shown('shop-1 shop-3 shop-5', 'Ready held to Bug on top of the view held to ui');
  await counts({ backlog: '1', ready: '1 of 2', doing: '1' }, 'Ready held to Bug on top');
  await shoot('2-column-on-top');
  await column('ready').getByRole('button', { name: 'Show every card of this column' }).click();
  await shown('shop-1 shop-3 shop-5 shop-6', 'Ready shown whole again');

  // ── Sort for the whole view, a chip of its own, and Reset ──
  const ready = async () => (await column('ready').locator('.card').evaluateAll((all) => all.map((one) => one.getAttribute('data-card')))).join(' ');
  expect(`Ready as placed at first, got ${await ready()}`, (await ready()) === 'shop-3 shop-6');
  await page.locator('.view-tools').getByRole('button', { name: 'Sort', exact: true }).click();
  await dropdown.locator('.tune-pick-box').fill('Created');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-sort select').nth(1).selectOption('down');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.querySelector('.board .column[data-column="ready"] .card')?.getAttribute('data-card') === 'shop-6');
  expect(`a chip for the order, got ${await chipsSaid()}`, (await chipsSaid()) === 'Sorted by Created | Labels: ui');
  await shoot('3-sorted');
  await drafted.getByRole('button', { name: 'Reset', exact: true }).click();
  await page.waitForFunction(() => document.querySelector('.board .column[data-column="ready"] .card')?.getAttribute('data-card') === 'shop-3');
  expect(`the chips as saved after Reset, got ${await chipsSaid()}`, (await chipsSaid()) === 'Labels: ui');

  // ── A folded band that holds what is searched for is unfolded ──
  await chips.getByRole('button', { name: 'Remove the filter Labels: ui', exact: true }).click();
  await drafted.getByRole('button', { name: 'Save for everyone', exact: true }).click();
  await chips.waitFor({ state: 'detached' });
  const layout = await openSettings(page);
  await layout.getByLabel('Group by').selectOption('labels');
  await closeTools(page);
  const band = (name) => page.locator('.bands-band', { has: page.locator('.bands-head', { hasText: name }) });
  await band('ops').locator('.bands-head').click();
  await band('ops').locator('.board').waitFor({ state: 'detached' });
  await page.locator('.view-head h1').first().click();
  await page.keyboard.press('Control+f');
  await box.waitFor();
  expect('the keyboard in the box again', await box.evaluate((one) => one === document.activeElement));
  await page.keyboard.type('till');
  await band('ops').locator('.board .card[data-card="shop-2"]').waitFor();
  await shoot('4-band-unfolded');
  await box.press('Escape');
  await band('ops').locator('.board').waitFor({ state: 'detached' });

  // ── Laid out as a table, the same search narrows its rows ──
  await page.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^Table/ }).click();
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  await page.locator('.view-head h1').first().click();
  await page.keyboard.press('Control+f');
  await box.waitFor();
  await page.keyboard.type('cart');
  await page.waitForFunction(() => document.querySelectorAll('table.grid tbody tr[data-row]').length === 2);
  await shoot('5-table');
  await box.press('Escape');
  await page.locator('table.grid tbody tr[data-row]', { hasText: 'Count the stock' }).waitFor();

  // ── The search of everything: the rail's Search says the keys that open it as a dialog, and they do ──
  const rail = page.locator('.rail').getByRole('button', { name: 'Search', exact: true });
  expect(`the rail's Search to say the keys of the dialog, got ${await rail.getAttribute('data-tip')}`, (await rail.getAttribute('data-tip')) === 'Search (in a dialog: Ctrl K · Ctrl Shift F)');
  await rail.hover();
  await shoot('6-rail');
  await page.keyboard.press('Control+k');
  const everything = page.getByRole('textbox', { name: 'Search', exact: true });
  await everything.waitFor();
  expect('the keyboard in the search of everything', await everything.evaluate((one) => one === document.activeElement));
  await page.getByText('Type to search everything you may read').waitFor();
  await shoot('7-everything');
  await page.keyboard.press('Escape');
  await everything.waitFor({ state: 'detached' });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (process.env.SHOTS_TO) for (const shot of shots) await copyFile(shot, join(process.env.SHOTS_TO, shot.slice(out.length + 1)));
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/boardsearch-failed.png` }).catch(() => {});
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
