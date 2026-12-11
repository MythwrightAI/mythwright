// A table's New button on the row of its tools, at its right end, as
// Notion's New (card 885; the owner, 2026-12-03: "lets make an add record
// button at the top right across from the search / filter / sort buttons
// (on the same line)").
//
//   DAEMON=../target/debug/factory node scripts/tablenew.mjs [out-dir]
//
// Shop has a table, Builds, people write, seen four ways (a table, a chart,
// a calendar, a board), and a table, Runs, its blueprint keeps. Held here,
// by what the page shows and by the boxes:
//
//   - Builds has New on the row of its tools in every layout (card 1313: it says
//     New, and is called New build where it is read out or pointed at), its
//     right end at the row's, on the line of Filter and Sort (their middles
//     level) where the row has them (a chart's are on its own bar, card
//     1060), at the same place in each; the head has no button of its own
//     for a new row;
//   - pressed on the table, a row is written at the table's foot as + New
//     there does, and Enter adds it; pressed on the chart, the calendar and
//     the board, the name of the new build is asked above what is laid out,
//     and Enter adds it, the count in the head saying so each time;
//   - a filter set makes the view the reader's draft: its note stands just
//     before New build, over none of the row's own, and New build stays;
//   - Runs, which its blueprint keeps, has no New at all;
//   - at a phone's width New build is inside the screen and apart from the
//     row's other tools;
//   - card 1113: a draft is one quiet line (the lock, its words, Reset and Save
//     for everyone, level, nothing wrapped), New build the one orange button of
//     the row; with too little room for it (1024 with the Tools panel open, a
//     phone's 390) it folds into a … just before New, its menu saying whose the
//     changes are and offering Reset and Save for everyone.
//
// Run with SCHEME=light too (`tablenew-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tablenew-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'shop-builds',
  holds: ['projects'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, date: { type: 'date' }, seconds: { type: 'number' }, result: { type: 'choice', of: ['passed', 'failed'] } },
        views: {
          all: { kind: 'table' },
          charted: { kind: 'chart', chart: { kind: 'scatter', x: 'date', y: ['seconds'] } },
          days: { kind: 'calendar', by: 'date' },
          lanes: { kind: 'board', by: 'result' },
        },
      },
    },
    { key: 'runs', do: 'collection.ensure', with: { name: 'runs', by_hand: false, fields: { title: { type: 'text', required: true } } } },
  ],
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
  await cli('apply', 'shop-builds', '--project', 'shop');
  const today = new Date();
  const day = `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}-${String(today.getDate()).padStart(2, '0')}`;
  for (const [nth, name] of ['Cart', 'Checkout', 'Basket'].entries()) await cli('record', 'add', 'shop', 'builds', `title=${name}`, `date=${day}`, `seconds=${30 + nth * 7}`, `result=${nth ? 'passed' : 'failed'}`);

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: scheme });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const rail = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  await rail.waitFor();
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfold(page, 'Shop');
  await resourcesOf(page).getByRole('button', { name: 'Builds', exact: true }).click();
  await page.locator('.view-head h1', { hasText: 'Builds' }).waitFor();
  const head = page.locator('.split .view-head').first();
  const tools = head.locator('.view-tools');
  const newBuild = tools.getByRole('button', { name: 'New build', exact: true });
  const counted = (n) => head.locator('h1 + .muted', { hasText: new RegExp(`^${n} builds$`) }).waitFor();
  await page.locator('.split table.grid tbody tr[data-row]').nth(2).waitFor();
  expect('no button of the head for a new row but New build', (await head.getByRole('button', { name: /^Add an? build$/ }).count()) === 0 && (await head.getByRole('button', { name: 'New build', exact: true }).count()) === 1);
  // It says New, whatever a row is called (card 1313); what it makes is in its name and where it is pointed at.
  const says = await newBuild.evaluate((one) => ({ words: one.textContent.trim(), title: one.title }));
  expect(`New build saying New, called New build when pointed at, got ${JSON.stringify(says)}`, says.words === 'New' && says.title.startsWith('New build'));

  /** Where New stands in the row of tools: its box, the row's, and Filter's. */
  const placed = () =>
    tools.evaluate((row) => {
      const of = (el) => {
        const box = el.getBoundingClientRect();
        return { left: box.left, right: box.right, top: box.top, bottom: box.bottom, middle: (box.top + box.bottom) / 2 };
      };
      const adds = row.querySelector(':scope > .view-new');
      const filter = row.querySelector('.view-filter-open');
      const sort = row.querySelector('.view-sort-open');
      return { adds: adds && of(adds), row: of(row), filter: filter && of(filter), sort: sort && of(sort) };
    });
  const near = (a, b) => Math.abs(a - b) <= 1;
  const seen = [];
  for (const [view, layout] of [['All', 'table'], ['Charted', 'chart'], ['Days', 'calendar'], ['Lanes', 'board']]) {
    await head.locator('.view-tabs').getByText(view, { exact: true }).first().click();
    await newBuild.waitFor();
    const at = await placed();
    const said = `${layout}: ${JSON.stringify(at)}`;
    expect(`New build at the row's right end, ${said}`, near(at.adds.right, at.row.right));
    // A chart's Filter and search are on its own bar and it has no Sort (card 1060): its row holds New alone.
    if (layout === 'chart') expect(`no Filter nor Sort in a chart's row, ${said}`, at.filter === null && at.sort === null);
    else expect(`New build on the line of Filter and Sort, ${said}`, near(at.adds.middle, at.filter.middle) && near(at.adds.middle, at.sort.middle) && at.adds.left > at.sort.right);
    seen.push(at.adds);
    if (layout === 'table') {
      await newBuild.click();
      const writing = page.locator('.split table.grid tbody td.editing input');
      await writing.waitFor();
      await writing.fill('Deploy');
      await writing.press('Enter');
      await counted(4);
      await page.locator('.split table.grid tbody tr[data-row]', { hasText: 'Deploy' }).waitFor();
      const box = await head.boundingBox();
      await page.screenshot({ path: `${out}/tablenew-table-${scheme}.png`, clip: { x: box.x - 8, y: box.y - 8, width: box.width + 16, height: box.height + 120 } });
    } else {
      await newBuild.click();
      const name = page.getByRole('textbox', { name: 'What the new build is called', exact: true });
      await name.waitFor();
      // It takes the keyboard as it is drawn.
      await page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'What the new build is called', null, { timeout: 5_000 }).catch(() => expect(`the new build's name asked above the ${layout} to have the keyboard`, false));
      const [asked, laid] = [await name.boundingBox(), await page.locator('.split .table-body').boundingBox()];
      expect(`the name asked at the top of what is laid out, got ${JSON.stringify({ asked, laid })}`, asked.y - laid.y < 60);
      const word = `Release ${layout}`;
      await name.fill(word);
      await name.press('Enter');
      await name.waitFor({ state: 'detached' });
      await counted(4 + seen.length - 1);
    }
  }
  expect(`New build at the same place in every layout, got ${JSON.stringify(seen)}`, seen.every((one) => near(one.left, seen[0].left) && near(one.top, seen[0].top)));

  // ── A draft's note stands just before New, over none of the row's own ──
  await head.locator('.view-tabs').getByText('All', { exact: true }).first().click();
  await tools.locator('.view-filter-open').click();
  await page.locator('.dropdown').waitFor();
  await page.keyboard.press('Enter');
  await page.locator('.view-chip').first().waitFor();
  await page.keyboard.press('Escape');
  await page.locator('.dropdown').waitFor({ state: 'detached' });
  const note = head.locator('.view-drafted');
  await note.waitFor();
  const drafted = await tools.evaluate((row) => {
    const box = (el) => el.getBoundingClientRect();
    const [note, adds] = [box(row.querySelector('.view-drafted')), box(row.querySelector('.view-new'))];
    const own = [...row.children].filter((one) => !one.matches('.view-drafted, .view-new')).map(box);
    return { note: { left: note.left, right: note.right }, adds: { left: adds.left }, clear: own.every((one) => one.right <= note.left) };
  });
  expect(`the draft's note just before New build, over none of the row's own, got ${JSON.stringify(drafted)}`, drafted.note.right <= drafted.adds.left && drafted.adds.left - drafted.note.right <= 12 && drafted.clear);
  let box = await head.boundingBox();
  await page.screenshot({ path: `${out}/tablenew-drafted-${scheme}.png`, clip: { x: box.x - 8, y: box.y - 8, width: box.width + 16, height: box.height + 60 } });
  // One quiet line (card 1113, the owner: "right side buttons look weird and jumbled"): the lock, its words, Reset and
  // Save for everyone, their middles level and nothing wrapped; the one orange button of the row is New.
  const line = await tools.evaluate((row) => {
    const note = row.querySelector('.view-drafted');
    const parts = [note.querySelector('.view-drafted-said'), ...note.querySelectorAll('button')].map((one) => one.getBoundingClientRect());
    const middles = parts.map((one) => (one.top + one.bottom) / 2);
    const orange = [...row.querySelectorAll('button')].filter((one) => one.matches('.primary') || getComputedStyle(one).backgroundColor === getComputedStyle(row.querySelector('.view-new')).backgroundColor);
    return {
      level: Math.max(...middles) - Math.min(...middles) <= 1,
      inOrder: parts.every((one, at) => at === 0 || one.left >= parts[at - 1].right - 0.5),
      words: [...note.querySelectorAll('button')].map((one) => one.textContent.trim()),
      oneLine: [...note.querySelectorAll('.view-drafted-said, button')].every((one) => one.getBoundingClientRect().height < 34),
      orange: orange.map((one) => one.textContent.trim()),
    };
  });
  expect(`the draft on one line, its words then Reset and Save for everyone, level and unwrapped, got ${JSON.stringify(line)}`, line.level && line.inOrder && line.oneLine && JSON.stringify(line.words) === JSON.stringify(['Reset', 'Save for everyone']));
  expect(`New build the one orange button of the row, got ${JSON.stringify(line.orange)}`, JSON.stringify(line.orange) === JSON.stringify(['New']));
  // At 1024 with the Tools panel beside the table, nothing of the row wraps: the draft folds into a … beside New.
  await page.setViewportSize({ width: 1024, height: 800 });
  await page.waitForFunction(() => innerWidth === 1024);
  await head.locator('.head-acts').getByRole('button', { name: 'Page settings', exact: true }).click();
  await page.locator('.table-with > .table-tools[data-rest]').waitFor();
  const folded = async (what) => {
    const more = tools.getByRole('button', { name: 'Changes only you see', exact: true });
    await more.waitFor({ timeout: 10_000 }).catch(() => expect(`${what}: the draft folded into a … beside New`, false));
    const at = await tools.evaluate((row) => {
      const box = (el) => el.getBoundingClientRect();
      const [more, adds] = [box(row.querySelector('.view-draft-more')), box(row.querySelector('.view-new'))];
      const own = [...row.children].filter((one) => !one.matches('.view-drafted, .view-new')).map(box);
      const middle = (one) => (one.top + one.bottom) / 2;
      return { beside: more.right <= adds.left && adds.left - more.right <= 12 && Math.abs(middle(more) - middle(adds)) <= 1, clear: own.every((one) => one.right <= more.left || one.bottom <= more.top || one.top >= more.bottom), inside: more.left >= 0 && adds.right <= innerWidth, rows: new Set([...row.children].filter((one) => !one.matches('.view-drafted')).map((one) => Math.round(middle(box(one)) / 4))).size };
    });
    expect(`${what}: the … just before New, on its line, over none of the row's own, nothing wrapped, got ${JSON.stringify(at)}`, at.beside && at.clear && at.inside && at.rows === 1);
    return more;
  };
  await folded('at 1024 with the panel open');
  await page.screenshot({ path: `${out}/tablenew-folded-${scheme}.png` });
  await head.locator('.head-acts').getByRole('button', { name: 'Page settings', exact: true }).click();
  await page.locator('.table-with > .table-tools').waitFor({ state: 'detached' });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.waitForFunction(() => innerWidth === 1280);
  await head.locator('.view-drafted-said').waitFor();
  await head.getByRole('button', { name: 'Reset', exact: true }).click();
  await note.waitFor({ state: 'detached' });

  // ── A table its blueprint keeps offers no New ──
  await resourcesOf(page).getByRole('button', { name: 'Runs', exact: true }).click();
  await page.locator('.view-head h1', { hasText: 'Runs' }).waitFor();
  await page.locator('.split .view-tools .view-filter-open').waitFor();
  expect('no New on a table its blueprint keeps', (await page.locator('.split .view-head .view-new').count()) === 0 && (await page.locator('.split .view-head').getByRole('button', { name: /^(New|Add an? run$)/ }).count()) === 0);

  // ── At a phone's width, inside the screen and apart from the row's other tools ──
  await resourcesOf(page).getByRole('button', { name: 'Builds', exact: true }).click();
  await newBuild.waitFor();
  await page.setViewportSize({ width: 390, height: 800 });
  await page.waitForFunction(() => innerWidth === 390);
  const narrow = await tools.evaluate((row) => {
    const box = (el) => el.getBoundingClientRect();
    const adds = box(row.querySelector('.view-new'));
    const own = [...row.children].filter((one) => one.matches('.view-whole, .view-find, .rows-find')).map(box);
    return { adds: { left: adds.left, right: adds.right, top: adds.top, bottom: adds.bottom }, apart: own.every((one) => one.right <= adds.left || one.bottom <= adds.top || one.top >= adds.bottom), room: innerWidth };
  });
  expect(`New build inside the screen and apart from the row's tools at 390px, got ${JSON.stringify(narrow)}`, narrow.adds.right <= narrow.room && narrow.adds.left >= 0 && narrow.apart);
  // A draft there is the … beside New, its menu saying whose the changes are, with Reset and Save for everyone (card 1113).
  await tools.locator('.view-filter-open').click();
  await page.locator('.dropdown').waitFor();
  await page.keyboard.press('Enter');
  await page.locator('.view-chip').first().waitFor();
  await page.keyboard.press('Escape');
  await page.locator('.dropdown').waitFor({ state: 'detached' });
  const more = await folded('at 390');
  await page.screenshot({ path: `${out}/tablenew-phone-folded-${scheme}.png` });
  await more.click();
  const menu = page.locator('.row-menu').last();
  await menu.getByText('Only you see these changes').waitFor();
  expect("the …'s menu to offer Reset and Save for everyone", (await menu.getByRole('menuitem', { name: 'Reset', exact: true }).count()) === 1 && (await menu.getByRole('menuitem', { name: 'Save for everyone', exact: true }).count()) === 1);
  const menuBox = await menu.boundingBox();
  expect(`the menu inside the screen, got ${JSON.stringify(menuBox)}`, menuBox.x >= 0 && menuBox.x + menuBox.width <= 390.5);
  await page.screenshot({ path: `${out}/tablenew-phone-menu-${scheme}.png` });
  await menu.getByRole('menuitem', { name: 'Reset', exact: true }).click();
  await tools.locator('.view-drafted').waitFor({ state: 'detached' });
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
