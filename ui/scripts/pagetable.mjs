// A table on a page looks like the table (card 1316): the page's table block drawn as the table's own page draws the
// same view, as Notion's inline database is the database.
//
//   DAEMON=../target/debug/factory node scripts/pagetable.mjs [out-dir]
//
// A project, Life, with a table of tasks (Title, Done, Day, Note) and a saved view, Today: Note left out, sorted by
// Day, Title and Day given widths, and a rule colouring a Day before today red. Two tasks are due yesterday, one
// tomorrow and done. A page, Daily, holds a table block naming the view. At 1280 and at 390, the table's own page at
// Today and the block on Daily are measured by their boxes and what they say, and held to each other: the same
// headings, whole, each with its icon; the widths the view gives; heads and a row's cells as tall, their words as far
// in, on the same ground, with the same edges and the same colour from the rule; the same count in the table's own
// words ("2 tasks"). The block is titled by the table's title, a link that opens the table at the view; it has one
// frame at most round it; its Edit as text is there and is not its head. Nothing lies over anything on the page.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `pagetable-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const TASKS = blueprint({
  name: 'tasks',
  steps: [{ key: 'table', do: 'collection.ensure', with: { project: 'life', name: 'tasks', fields: { title: { type: 'text', required: true }, done: { type: 'flag' }, day: { type: 'date' }, note: { type: 'text' } } } }],
});

/** A day `by` days from today, as a date is written, in this machine's zone (the browser's). */
const dayFrom = (by) => {
  const at = new Date();
  at.setDate(at.getDate() + by);
  return `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, '0')}-${String(at.getDate()).padStart(2, '0')}`;
};

/** The view the block names: what the table's page shows at its tab Today. */
const TODAY = {
  name: 'Today',
  kind: 'table',
  hides: ['note'],
  sorts: [{ field: 'day', down: false }],
  widths: { title: 300, day: 170 },
  colours: [{ field: 'day', is: 'before', value: 'today', colour: 'red', cell: 'day' }],
  // Held to the days before today: what the view shows of the three is the two due yesterday.
  filter: [{ field: 'day', is: 'before', value: 'today' }],
};
/** The columns the view gives a width, which the block keeps to the pixel. */
const SIZED = Object.keys(TODAY.widths);

/**
 * What a table drawn as a grid shows, measured: each head (its column, words, whether they are cut, icon, box, how far
 * in its words are, its ground and edges) and the cells of the row called `row` likewise, and the count at its foot.
 */
const measure = (grid, row) =>
  grid.evaluate((table, row) => {
    const style = (one) => getComputedStyle(one);
    const looks = (cell) => {
      const box = cell.getBoundingClientRect();
      const words = [...cell.querySelectorAll('.truncate, .cell-words, .cell')].find((one) => one.getBoundingClientRect().width > 0) ?? cell;
      const said = cell.querySelector('.truncate') ?? words;
      const s = style(cell);
      return {
        text: (said.innerText ?? '').trim(),
        cut: said.scrollWidth > said.clientWidth + 1,
        icon: cell.querySelector('svg') !== null,
        width: Math.round(box.width),
        height: Math.round(box.height),
        // How far in its words are from where its content begins: the table's page has room at a row's start for the box
        // that chooses rows to act on together (`rowschoose.tsx`), which a table on a page, with no bar for them, has not.
        inset: Math.round((cell.querySelector('.truncate') ?? cell.querySelector('.cell-words') ?? cell.querySelector('input') ?? cell).getBoundingClientRect().left - (cell.querySelector(':scope > .grid-head, :scope > .cell, :scope > label.cell') ?? cell).getBoundingClientRect().left),
        ground: s.backgroundColor,
        edges: [s.borderTopWidth, s.borderRightWidth, s.borderBottomWidth, s.borderLeftWidth].join(' '),
        weight: s.fontWeight,
        size: s.fontSize,
        tinted: cell.classList.contains('tinted-cell'),
      };
    };
    const heads = [...table.querySelectorAll('thead th[data-column]')].map((th) => ({ column: th.dataset.column, ...looks(th) }));
    const line = [...table.querySelectorAll('tbody tr[data-row]')].find((tr) => tr.innerText.includes(row));
    const cells = line ? [...line.children].filter((td) => td.tagName === 'TD' && !td.classList.contains('grid-adds') && !td.classList.contains('grid-button')).map((td, nth) => ({ column: heads[nth]?.column ?? String(nth), ...looks(td) })) : [];
    return { heads, cells, count: (table.querySelector('.grid-count')?.innerText ?? '').trim() };
  }, row);

let failed = null;
/** The page looked at last, pictured where the check fails. */
let looking = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Life', '--bare');
  await loaded(cli, home, TASKS);
  await cli('apply', 'tasks', '--project', 'life');
  await cli('record', 'add', 'life', 'tasks', 'title=Do the dishes', `day=${dayFrom(-1)}`);
  await cli('record', 'add', 'life', 'tasks', 'title=Finish the laundry', `day=${dayFrom(-1)}`);
  await cli('record', 'add', 'life', 'tasks', 'title=Plan the week', `day=${dayFrom(1)}`, 'done=true');
  const owner = JSON.parse((await cli('key', 'checker', '--json')).stdout).token;
  const asked = (path, init = {}) => fetch(`${url}/api${path}`, { ...init, headers: { authorization: `Bearer ${owner}`, 'content-type': 'application/json', ...(init.headers ?? {}) } });
  const saved = await asked('/collections/life/tasks/views', { method: 'POST', body: JSON.stringify(TODAY) });
  if (!saved.ok) throw new Error(`expected the view Today saved, got ${saved.status} ${await saved.text()}`);
  // The table's row, made by the keeper once the pages' table is there (a first page makes it): the block names it, and no table's name.
  await cli('page', 'make', 'Notes', '--project', 'life', '--body', 'Notes.');
  let row = null;
  let last = null;
  for (let tries = 0; tries < 200 && !row; tries += 1) row = (await asked("/collections/life/tasks/page").then(async (answer) => (answer.ok ? answer.json() : ((last = `${answer.status} ${await answer.text()}`), null))))?.page ?? null;
  if (!row) throw new Error(`expected the table of tasks to be given a row, last answered ${last}`);
  const daily = (await cli('page', 'make', 'Daily', '--project', 'life', '--body', `Weather: mostly sunny.\n\n## Today\n\n\`\`\`table\npage: ${row}\nview: Today\n\`\`\`\n\n## Goals\n\nRun on three days.`)).stdout.match(/@-topics-\d+/)[0];

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const wrong = [];
  const expect = (what, ok) => {
    if (!ok) wrong.push(`expected ${what}`);
  };

  for (const [width, height, phone] of [
    [1280, 860, false],
    [390, 844, true],
  ]) {
    const at = `${width}`;
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, isMobile: phone, hasTouch: phone });
    const page = await context.newPage();
    looking = page;
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(`${at}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });

    // ── The table's own page at Today ───────────────────────────────────────
    await page.goto(`${url}/resource/${encodeURIComponent('table:life/tasks')}`);
    await page.getByRole('tab', { name: 'Today' }).click();
    const own = page.locator('.table-body .grid').filter({ hasText: 'Do the dishes' }).first();
    await own.locator('tbody tr[data-row]', { hasText: 'Finish the laundry' }).waitFor();
    await own.locator('tbody tr[data-row]', { hasText: 'Plan the week' }).waitFor({ state: 'detached' });
    await own.locator('thead th[data-column="note"]').waitFor({ state: 'detached' });
    const table = await measure(own, 'Do the dishes');
    await page.screenshot({ path: `${out}/pagetable-${at}-table-${scheme}.png` });

    // ── The block on Daily ──────────────────────────────────────────────────
    await page.goto(`${url}/topic/${encodeURIComponent(daily)}`);
    // Drawn by the page's editor, once it has joined the page's room: what is read before it is drawn again by it.
    const drawn = page.locator('.ProseMirror .writer-drawn[data-drawn="table-block"]');
    const grid = drawn.locator('.grid');
    await grid.locator('tbody tr[data-row]', { hasText: 'Finish the laundry' }).waitFor();
    // Drawn as the view says: Note left out, and only the days before today.
    expect(`${at}: the block's table drawn as the view Today says, Note left out`, (await grid.locator('thead th[data-column="note"]').count()) === 0);
    expect(`${at}: the block's rows those the view Today shows, Plan the week left out`, (await grid.locator('tbody tr[data-row]', { hasText: 'Plan the week' }).count()) === 0);
    // Out of the way of what is measured: nothing pointed at, the keyboard on nothing in it.
    await page.mouse.move(0, height - 1);
    const block = await measure(grid, 'Do the dishes');
    await grid.scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/pagetable-${at}-block-${scheme}.png` });

    // ── Held to each other ─────────────────────────────────────────────────
    const said = (list) => list.map((one) => one.text).join(' | ');
    expect(`${at}: the block's headings those of the table's page (${said(table.heads)}), got ${said(block.heads)}`, said(block.heads) === said(table.heads));
    for (const head of block.heads) {
      const theirs = table.heads.find((one) => one.column === head.column);
      if (!theirs) continue;
      expect(`${at}: the heading ${head.column} whole, as the table's page has it, got ${JSON.stringify(head.text)} cut`, !head.cut);
      expect(`${at}: the heading ${head.column} with its icon as on the table's page`, head.icon === theirs.icon);
      if (SIZED.includes(head.column)) expect(`${at}: the heading ${head.column} as wide as the view says, as on the table's page (${theirs.width}px), got ${head.width}px`, Math.abs(head.width - theirs.width) <= 1);
      for (const key of ['height', 'inset']) expect(`${at}: the heading ${head.column}'s ${key} that of the table's page (${theirs[key]}), got ${head[key]}`, Math.abs(head[key] - theirs[key]) <= 1);
      for (const key of ['ground', 'edges', 'weight', 'size']) expect(`${at}: the heading ${head.column}'s ${key} that of the table's page (${theirs[key]}), got ${head[key]}`, head[key] === theirs[key]);
    }
    expect(`${at}: a row of the block drawn with as many cells as the table's page (${table.cells.length}), got ${block.cells.length}`, block.cells.length === table.cells.length && block.cells.length > 0);
    for (const cell of block.cells) {
      const theirs = table.cells.find((one) => one.column === cell.column);
      if (!theirs) continue;
      expect(`${at}: the cell ${cell.column} saying what the table's page says (${JSON.stringify(theirs.text)}), got ${JSON.stringify(cell.text)}`, cell.text === theirs.text);
      if (SIZED.includes(cell.column)) expect(`${at}: the cell ${cell.column} as wide as on the table's page (${theirs.width}px), got ${cell.width}px`, Math.abs(cell.width - theirs.width) <= 1);
      for (const key of ['height', 'inset']) expect(`${at}: the cell ${cell.column}'s ${key} that of the table's page (${theirs[key]}), got ${cell[key]}`, Math.abs(cell[key] - theirs[key]) <= 1);
      for (const key of ['ground', 'edges', 'weight', 'size', 'tinted']) expect(`${at}: the cell ${cell.column}'s ${key} that of the table's page (${theirs[key]}), got ${cell[key]}`, cell[key] === theirs[key]);
    }
    expect(`${at}: the past day's cell coloured by the view's rule on the table's page`, table.cells.find((one) => one.column === 'day')?.tinted === true);
    expect(`${at}: the block's count in the table's words, as its page says it (${JSON.stringify(table.count)}), got ${JSON.stringify(block.count)}`, block.count === table.count && table.count === '2 tasks');

    // One frame at most from the block's edge to its cells: no box inside a box.
    const frames = await grid.evaluate((one) => {
      const boxed = (el) => {
        const s = getComputedStyle(el);
        return ['Top', 'Right', 'Bottom', 'Left'].every((side) => parseFloat(s[`border${side}Width`]) > 0 && s[`border${side}Style`] !== 'none');
      };
      const chain = [];
      for (let at = one; at && !at.classList.contains('ProseMirror'); at = at.parentElement) chain.push(at);
      return chain.filter(boxed).map((el) => el.className || el.tagName);
    });
    expect(`${at}: one frame at most round the block's table, got ${frames.length} (${frames.join(', ')})`, frames.length <= 1);

    // Titled by the table's title, the head; Edit as text there, and not its head.
    const title = drawn.locator('a.table-block-title');
    const titled = (await title.count()) === 1;
    expect(`${at}: the block titled by a link saying the table's title, Tasks`, titled && (await title.innerText()).trim() === 'Tasks');
    const edit = drawn.locator(':scope > .writer-drawn-edit');
    expect(`${at}: the block's Edit as text there`, (await edit.count()) === 1);
    if (titled && (await edit.count()) === 1) {
      const [t, e, rest] = await Promise.all([title.boundingBox(), edit.boundingBox(), edit.evaluate((one) => getComputedStyle(one).opacity)]);
      // At the head's right end, after the title and over none of it; at a desk shown as the block is pointed at, on a
      // phone, where nothing is pointed at, always.
      expect(`${at}: Edit as text after the block's title and over none of it (title ${Math.round(t.x)}..${Math.round(t.x + t.width)}, Edit as text from ${Math.round(e.x)})`, e.x >= t.x + t.width && e.y < t.y + t.height && t.y < e.y + e.height);
      expect(`${at}: Edit as text ${phone ? 'shown on a phone' : 'shown only as the block is pointed at'}, seen ${rest}`, phone ? rest === '1' : rest === '0');
    }
    const crowded = await pageCrowded(page, '.topic-article');
    expect(`${at}: nothing of the block over anything else: ${crowded.join('; ')}`, crowded.length === 0);

    // Changed where it is, as on the table's page: Done ticked in the block is the row's, and the page's text is as it was.
    const tick = grid.locator('tbody tr[data-row]', { hasText: 'Do the dishes' }).locator('input[type="checkbox"]');
    const ticks = await tick.isEnabled();
    expect(`${at}: Done changed in the block as on the table's page, a table written by hand`, ticks);
    if (!phone && ticks) {
      await tick.click();
      let done = null;
      for (let tries = 0; tries < 200 && done !== true; tries += 1) done = (await (await asked('/collections/life/tasks/records')).json()).records.find((one) => one.data.title === 'Do the dishes')?.data.done ?? null;
      expect(`${at}: Done ticked in the block kept as the row's, got ${done}`, done === true);
      await grid.locator('tbody tr[data-row]', { hasText: 'Do the dishes' }).locator('input[type="checkbox"]:checked').waitFor();
      const body = (await cli('page', 'show', daily)).stdout;
      expect(`${at}: the page's text as it was written, got ${body}`, body.includes(`\`\`\`table\npage: ${row}\nview: Today\n\`\`\``));
      await tick.click();
      await grid.locator('tbody tr[data-row]', { hasText: 'Do the dishes' }).locator('input[type="checkbox"]:not(:checked)').waitFor();
    }

    // The title opens the table at the view.
    if (titled) {
      await title.click();
      await page.locator('.table-body .grid tbody tr[data-row]', { hasText: 'Finish the laundry' }).waitFor();
      expect(`${at}: the title opening the table at Today`, (await page.getByRole('tab', { name: 'Today' }).getAttribute('aria-selected')) === 'true');
    }
    await context.close();
  }
  await browser.close();
  if (problems.length) wrong.push(`errors in the page:\n${problems.join('\n')}`);
  if (wrong.length) throw new Error(`${wrong.length} wrong:\n${wrong.join('\n')}`);
} catch (err) {
  failed = err;
  await looking?.screenshot({ path: `${out}/pagetable-failed-${scheme}.png` }).catch(() => {});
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
