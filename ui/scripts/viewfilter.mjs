// A view's Filter and Sort, as Notion has them: each drops a panel down under
// its button, and what is in force stands as chips under the row of tools
// (`views/viewtune.tsx`, `filtermenu.tsx`, `sortmenu.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/viewfilter.mjs [out-dir]
//
// A shop with a table of builds (words, a number, a day, a choice, a list, a
// tick), a view of it saved before a filter could say more (`only`), and a
// board. Held here, by what the page shows and by element boxes:
//
//   - Filter, opened by Enter, drops a dialog under itself, inside the window,
//     with the keyboard in its box; what is typed narrows the columns, Enter
//     chooses one, and its editor opens at once; Escape puts it away and the
//     keyboard is back on Filter;
//   - each kind is filtered as its conditions say: a day is Today (builds only
//     from today, the owner's question), a number greater than, words
//     contain and are empty, a choice is any of, a tick is checked, when a row
//     was made is today; every filter holds at once, each a chip that says
//     its column, condition and value, opens its editor pressed, and is taken
//     away by its ×;
//   - Sort lists the columns first, then what the view is sorted by: a second
//     sort, moved first by the arrows on its handle and back by dragging it,
//     each way said by the column's head; one chip says it;
//   - all of it is the reader's own until Save for everyone, and is there
//     after the page is read again;
//   - a view saved with `only` shows the rows it showed, as a chip;
//   - a board's Filter and Sort are the same, its columns still drawn;
//   - the palette's Filter this view opens the same;
//   - at a phone's width the dropdown and the chips are inside the screen.
//
// Pictures in the dark and the light theme. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { pageErrors } from './networked.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'viewfilter-data');
const home = join(out, 'viewfilter-home');

const TABLES = blueprint({
  name: 'builds',
  description: 'A table of builds, filtered and sorted by every kind of column.',
  holds: ['projects', 'board'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, points: { type: 'number' }, built: { type: 'date' }, state: { type: 'choice', of: ['queued', 'passed', 'failed'] }, tags: { type: 'list' }, green: { type: 'flag' }, note: { type: 'text' } },
        views: { 'All builds': { kind: 'table' }, Passed: { kind: 'table', only: { state: ['passed'] } } },
      },
    },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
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
  await loaded(cli, home, TABLES);
  await cli('apply', 'builds', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Paint the door', '--label', 'ui');
  await cli('board', 'add', 'shop', 'Fix the till', '--label', 'ops');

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
  const signIn = async (on) => {
    on.setDefaultTimeout(20_000);
    pageErrors(on, problems);
    await on.goto(url);
    await on.locator('.panes').or(on.getByLabel('Email')).first().waitFor();
    if (await on.getByLabel('Email').count()) {
      await on.getByLabel('Email').fill('ada@example.com');
      await on.getByLabel('Password').fill('correct horse');
      await on.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await on.locator('.rail').first().waitFor({ state: 'attached' });
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: 'dark' });
  const page = await context.newPage();
  await signIn(page);

  // The days the builds were built on, as the page's clock has them: today, yesterday, five and forty days ago.
  const days = await page.evaluate(() => {
    const day = (back) => {
      const at = new Date();
      at.setDate(at.getDate() - back);
      return `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, '0')}-${String(at.getDate()).padStart(2, '0')}`;
    };
    return { today: day(0), yesterday: day(1), week: day(5), old: day(40) };
  });
  const builds = [
    ['title=Nightly 1', `built=${days.today}`, 'points=8', 'state=passed', 'tags=["web","api"]', 'green=true'],
    ['title=Nightly 2', `built=${days.today}`, 'points=2', 'state=failed', 'tags=["web"]', 'note=flaky test'],
    ['title=Deploy shop', `built=${days.yesterday}`, 'points=5', 'state=passed', 'green=true'],
    ['title=Deploy till', `built=${days.week}`, 'points=1', 'state=queued', 'note=waits on review'],
    ['title=Release', `built=${days.old}`, 'points=13', 'state=passed', 'tags=["api"]'],
    ['title=Spike'],
  ];
  for (const one of builds) await cli('record', 'add', 'shop', 'builds', ...one);

  await page.evaluate(() => (location.hash = '#/table/shop/builds'));
  const view = page.locator('.view').first();
  const grid = view.locator('.grid');
  /** The titles of the rows the table shows, as it shows them. */
  const titlesIn = () => [...document.querySelectorAll('.view .grid tbody tr[data-row]')].map((row) => ['Nightly 1', 'Nightly 2', 'Deploy shop', 'Deploy till', 'Release', 'Spike'][Number(row.dataset.row.replace(/^.*-/, '')) - 1] ?? row.dataset.row);
  const titles = () => page.evaluate(titlesIn);
  /** Waits until the table shows these titles, in this order where `ordered`. */
  const shows = async (what, wanted, ordered = false) => {
    const said = (list) => (ordered ? list : [...list].sort()).join(' | ');
    const done = await page
      .waitForFunction(
        ([source, want, inOrder]) => {
          const got = new Function(`return (${source})()`)();
          return (inOrder ? got : [...got].sort()).join(' | ') === want;
        },
        [titlesIn.toString(), said(wanted), ordered],
        { timeout: 10_000 },
      )
      .then(() => true, () => false);
    if (!done) {
      const chips = await page.locator('.view-chip-said').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label')));
      const empty = await page.locator('.view .empty, .view .grid-empty').allInnerTexts().catch(() => []);
      throw new Error(`expected ${what}: ${said(wanted)}, got ${said(await titles())} (chips ${chips.join(' | ')}; ${empty.join(' ')}; ${problems.join('; ')})`);
    }
  };
  const ALL = ['Nightly 1', 'Nightly 2', 'Deploy shop', 'Deploy till', 'Release', 'Spike'];
  await shows('every build at first', ALL);
  const filterButton = view.locator('.view-filter-open');
  const sortButton = view.locator('.view-sort-open');
  const dropdown = page.locator('.dropdown[role="dialog"]');
  const chip = (field) => view.locator(`.view-chip[data-chip="${field}"]`);
  const chipSaid = async (field) => (await chip(field).locator('.view-chip-said').getAttribute('aria-label')) ?? '';
  const inWindow = async (what) => {
    const box = await dropdown.boundingBox();
    const size = page.viewportSize();
    expect(`${what} inside the window, got ${JSON.stringify(box)}`, box && box.x >= 0 && box.y >= 0 && box.x + box.width <= size.width + 0.5 && box.y + box.height <= size.height + 0.5);
    return box;
  };
  const focusedIn = (selector) => page.evaluate((sel) => Boolean(document.activeElement?.closest(sel)), selector);
  const shoot = async (target, name) => {
    for (const scheme of ['dark', 'light']) {
      await page.emulateMedia({ colorScheme: scheme });
      await target.screenshot({ path: `${out}/viewfilter-${name}-${scheme}.png`, animations: 'disabled' });
    }
    await page.emulateMedia({ colorScheme: 'dark' });
  };

  // ── Filter by keys: under its button, the keyboard in its box, a column found by typing ──
  await filterButton.focus();
  await page.keyboard.press('Enter');
  await dropdown.waitFor();
  const under = await filterButton.boundingBox();
  const dropped = await inWindow('the Filter dropdown');
  expect(`the dropdown under Filter, got ${dropped.y} under ${under.y + under.height}`, dropped.y >= under.y + under.height - 0.5);
  expect('the keyboard in its box', await focusedIn('.tune-pick'));
  const lines = await dropdown.locator('.tune-pick-line').allInnerTexts();
  for (const name of ['Title', 'Points', 'Built', 'State', 'Tags', 'Green', 'Created', 'Last edited by']) expect(`${name} among the columns: ${lines.join(', ')}`, lines.some((one) => one.trim() === name));
  await page.keyboard.type('bui');
  expect('typing to narrow the columns to Built', (await dropdown.locator('.tune-pick-line').allInnerTexts()).map((one) => one.trim()).join() === 'Built');
  await shoot(dropdown, 'pick');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-editor[data-filter="built"]').waitFor();
  expect('the editor to begin at "is"', (await dropdown.locator('.tune-is').inputValue()) === 'is');
  await dropdown.locator('.tune-day select').selectOption('today');
  // Builds only from today.
  await shows('builds only from today', ['Nightly 1', 'Nightly 2']);
  expect(`the chip to say the column, condition and day, got ${await chipSaid('built')}`, (await chipSaid('built')) === 'Built: is Today');
  await shoot(view.locator('.view-head').first(), 'today');
  await page.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });
  expect('the keyboard back on Filter', await filterButton.evaluate((one) => document.activeElement === one));

  // ── Every filter holds at once; a chip opens its editor; its × takes it away ──
  const addFilter = async (name) => {
    // Add filter at the end of the chips where there are any, else Filter itself.
    const more = view.locator('.view-chip-add');
    await ((await more.count()) > 0 ? more : filterButton).click();
    await dropdown.locator('.tune-pick-box').fill(name);
    await page.keyboard.press('Enter');
    await dropdown.locator('.tune-editor').waitFor();
  };
  await addFilter('Points');
  await dropdown.locator('.tune-is').selectOption('gt');
  await dropdown.locator('input.tune-value').fill('3');
  await shows('built today and more than 3 points', ['Nightly 1']);
  expect(`the chip of Points, got ${await chipSaid('points')}`, (await chipSaid('points')) === 'Points: > 3');
  await page.keyboard.press('Escape');
  await chip('built').locator('.view-chip-out').click();
  await shows('more than 3 points', ['Nightly 1', 'Deploy shop', 'Release']);
  await chip('points').locator('.view-chip-said').click();
  await dropdown.locator('.tune-editor[data-filter="points"]').waitFor();
  await dropdown.locator('.tune-is').selectOption('le');
  await dropdown.locator('input.tune-value').fill('2');
  await dropdown.locator('input.tune-value').press('Enter');
  await shows('at most 2 points, the chip pressed and changed', ['Nightly 2', 'Deploy till']);
  await page.keyboard.press('Escape');
  await chip('points').locator('.view-chip-out').click();
  await shows('every build again', ALL);

  // Words: contain, and are empty.
  await addFilter('Note');
  await dropdown.locator('input.tune-value').fill('FLAKY');
  await shows('a note that has "flaky" in any case', ['Nightly 2']);
  await dropdown.locator('.tune-is').selectOption('empty');
  await shows('no note', ['Nightly 1', 'Deploy shop', 'Release', 'Spike']);
  await page.keyboard.press('Escape');
  await chip('note').locator('.view-chip-out').click();
  // A choice is any of what is ticked; a tick is checked.
  await addFilter('State');
  await dropdown.locator('.tune-thing', { hasText: 'passed' }).locator('input').check();
  await shows('passed builds', ['Nightly 1', 'Deploy shop', 'Release']);
  await page.keyboard.press('Escape');
  await addFilter('Green');
  await shows('passed and green', ['Nightly 1', 'Deploy shop']);
  expect(`the chips to say each, got ${await chipSaid('state')} and ${await chipSaid('green')}`, (await chipSaid('state')) === 'State: passed' && (await chipSaid('green')) === 'Green: is checked');
  await page.keyboard.press('Escape');
  await chip('green').locator('.view-chip-out').click();
  await chip('state').locator('.view-chip-out').click();
  // When a row was made: every one was made today.
  await addFilter('Created');
  await dropdown.locator('.tune-day select').selectOption('today');
  await shows('every build made today', ALL);
  await dropdown.locator('.tune-day select').selectOption('yesterday');
  await shows('none made yesterday', []);
  await page.keyboard.press('Escape');
  await chip('created').locator('.view-chip-out').click();
  await shows('every build again, the chips gone', ALL);
  expect('no chip left', (await view.locator('.view-chip').count()) === 0);

  // ── Sort: a column first, then a second, moved by keys and by dragging ──
  await sortButton.click();
  await dropdown.locator('.tune-pick-box').fill('Points');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-sort').first().waitFor();
  await dropdown.locator('.tune-sort').first().locator('select').nth(1).selectOption('down');
  // Spike says no points: last either way.
  await shows('the most points first', ['Release', 'Nightly 1', 'Deploy shop', 'Nightly 2', 'Deploy till', 'Spike'], true);
  await dropdown.locator('.tune-add').click();
  const second = dropdown.locator('.tune-sort').nth(1);
  await second.locator('select').first().selectOption('built');
  expect('two sorts', (await dropdown.locator('.tune-sort').count()) === 2);
  // The second sort, first by the arrow on its handle: by the day built, then the most points.
  await second.locator('.tune-grip').focus();
  await page.keyboard.press('ArrowUp');
  await page.waitForFunction(() => document.querySelector('.dropdown .tune-sort select')?.value === 'built');
  expect('the keyboard still on the handle it moved', await page.evaluate(() => document.activeElement?.classList.contains('tune-grip') && document.activeElement?.dataset.grip === '0'));
  await shows('the oldest first, then the most points', ['Release', 'Deploy till', 'Deploy shop', 'Nightly 1', 'Nightly 2', 'Spike'], true);
  expect('the head of Built to say it is sorted first', (await grid.locator('th[data-column="built"]').getAttribute('aria-sort')) === 'ascending');
  await shoot(dropdown, 'sorts');
  // Dragged back by its handle: points first again.
  const grips = dropdown.locator('.tune-grip');
  const from = await grips.nth(1).boundingBox();
  const to = await grips.nth(0).boundingBox();
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(to.x + to.width / 2, to.y + 2, { steps: 6 });
  await page.mouse.up();
  await page.waitForFunction(() => document.querySelector('.dropdown .tune-sort select')?.value === 'points');
  await page.keyboard.press('Escape');
  expect(`one chip for the sorts, got ${await chipSaid('sort')}`, (await chipSaid('sort')) === 'Sorted by Points, then Built');

  // ── The reader's own until saved for everyone, and there after the page is read again ──
  await filterButton.click();
  await dropdown.locator('.tune-pick-box').fill('Built');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-day select').selectOption('past_week');
  await page.keyboard.press('Escape');
  await shows('built in the past week, the most points first', ['Nightly 1', 'Deploy shop', 'Nightly 2', 'Deploy till'], true);
  const bar = view.locator('.view-drafted');
  await bar.getByText('Only you see these changes').waitFor();
  await shoot(view.locator('.view-head').first(), 'chips');
  await bar.getByRole('button', { name: 'Save for everyone', exact: true }).click();
  await bar.waitFor({ state: 'detached' });
  await page.reload();
  await grid.waitFor();
  await shows('the same after the page is read again', ['Nightly 1', 'Deploy shop', 'Nightly 2', 'Deploy till'], true);
  expect(`the chips again, got ${await chipSaid('built')}`, (await chipSaid('built')) === 'Built: is Past week' && (await chipSaid('sort')) === 'Sorted by Points, then Built');

  // ── A view saved before a filter could say more shows what it showed ──
  await view.locator('.view-tabs').getByRole('tab', { name: 'Passed', exact: true }).click();
  await shows('the view held to passed', ['Nightly 1', 'Deploy shop', 'Release']);
  expect(`its chip, got ${await chipSaid('state')}`, (await chipSaid('state')) === 'State: passed');

  // ── The palette's Filter this view opens the same ──
  await page.keyboard.press('Control+Shift+P');
  await page.keyboard.type('Filter this view');
  await page.keyboard.press('Enter');
  await dropdown.waitFor();
  expect('the keyboard in the dropdown opened from the palette', await focusedIn('.dropdown'));
  await page.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });

  // ── A board: the same Filter and Sort, its columns still drawn ──
  await page.evaluate(() => (location.hash = '#/board/shop'));
  const board = page.locator('.board[data-board="shop"]').first();
  await board.locator('[data-card]').first().waitFor();
  const cards = () => board.locator('[data-card]').evaluateAll((all) => all.map((one) => one.textContent ?? ''));
  const boardView = page.locator('.view').first();
  await boardView.locator('.view-filter-open').click();
  await dropdown.locator('.tune-pick-box').fill('Label');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-thing', { hasText: 'ui' }).locator('input').check();
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.querySelectorAll('.board[data-board="shop"] [data-card]').length === 1);
  expect(`the card labelled ui alone, got ${(await cards()).join(' | ')}`, (await cards()).join(' ').includes('Paint the door'));
  expect('the board still in its columns', (await board.locator('.column-head').count()) >= 3);
  await boardView.locator('.view-sort-open').click();
  await dropdown.locator('.tune-pick-box').fill('Title');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-sort').first().waitFor();
  await page.keyboard.press('Escape');
  await boardView.locator('.view-chip[data-chip="sort"]').waitFor();
  await shoot(boardView.locator('.view-head').first(), 'board');

  // ── At a phone's width: the dropdown and the chips inside the screen ──
  const small = await (await browser.newContext({ viewport: { width: 390, height: 780 }, colorScheme: 'dark', hasTouch: true, isMobile: true })).newPage();
  await signIn(small);
  await small.evaluate(() => (location.hash = '#/table/shop/builds'));
  const smallView = small.locator('.view').first();
  await smallView.locator('.view-chip[data-chip="built"]').waitFor();
  for (const one of await smallView.locator('.view-chip').all()) {
    const box = await one.boundingBox();
    expect(`a chip inside the screen, got ${JSON.stringify(box)}`, box && box.x >= 0 && box.x + box.width <= 390.5);
  }
  await smallView.locator('.view-chip[data-chip="built"] .view-chip-said').tap();
  const smallDrop = small.locator('.dropdown[role="dialog"]');
  await smallDrop.locator('.tune-editor').waitFor();
  const box = await smallDrop.boundingBox();
  expect(`the editor inside the screen at a phone's width, got ${JSON.stringify(box)}`, box.x >= 0 && box.x + box.width <= 390.5 && box.y + box.height <= 780.5);
  for (const scheme of ['dark', 'light']) {
    await small.emulateMedia({ colorScheme: scheme });
    await small.screenshot({ path: `${out}/viewfilter-phone-${scheme}.png`, animations: 'disabled' });
  }

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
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
console.log('viewfilter: each kind filtered from the dropdown under Filter, chips, sorts moved by keys and dragging, saved for everyone and read again, a view from before, a board, and a phone');
