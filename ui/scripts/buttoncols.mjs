// A table's button columns: each button set in its cell, and several buttons in one column (card 882; the owner,
// 2026-12-03: "button alignment is off here. also lets make it so we can have one column with multiple buttons (icon
// buttons preferably but I guess we shouldn't force a user to pick that)", and "optionally for a button column if a
// user wants to remove the header"), by what the page shows and element boxes.
//
//   DAEMON=../target/debug/factory node scripts/buttoncols.mjs [out-dir]
//
// Ada's stock has a column Actions of three buttons: Mark done, an icon alone that sets the row's status; Open, an
// icon with its words; and Ask, its words. In every row its buttons stand side by side in that order, each on the
// row's middle and at the same inset from the cell's left as in every other row; Open and Ask as wide as each other,
// Mark done square, called Mark done (its tip and its name) with no words drawn. Mark done pressed on Crates sets its
// status to done, as Ada. In the column's menu, What a press does lists the three in order; Add a button adds a
// fourth, which moved up stands third, and removed is gone; one renamed and saved is kept for everybody, in order.
// Hide heading leaves the column's head empty, as wide as it was, its name its buttons' still; Show heading brings it
// back. `mw record press <row> actions 1` presses Mark done from a terminal. On the Pipelines page, Sync now, Pause and
// the gear of its details (card 1100) are one Actions column of three icons, each a square on its row's middle, each
// called by its words, under its whole heading; Pause pressed, that row's second button shows its other face, Resume with a play icon, and pressed again,
// Pause. Every icon alone, the stock's Mark done and the Pipelines' two, is quiet (card 1098): the theme's muted ink, no
// border and no ground at rest; pointed at, a ground; reached by the keyboard, its ring.
// Pictures, dark and (`SCHEME=light`) light. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `buttoncols-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const STOCK = blueprint({
  name: 'stock',
  description: 'A table of stock.',
  holds: ['projects', 'board'],
  steps: [{ key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] }, points: { type: 'number' } } } }],
});
const ACTIONS = [
  { label: 'Mark done', icon: 'check', shows: 'icon', do: { do: 'set', field: 'status', to: 'done' } },
  { label: 'Open', icon: 'external-link', shows: 'both' },
  { label: 'Ask' },
];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const actionsOf = async () => {
  const tables = JSON.parse((await cli('api', 'GET', '/api/collections?project=shop')).stdout);
  const stock = tables.collections.find((one) => one.name === 'stock');
  return stock.fields.find((one) => one.name === 'actions')?.button;
};

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, STOCK);
  await cli('apply', 'stock', '--project', 'shop');
  for (const [title, status, points] of [['Crates', 'doing', 5], ['Shelving', 'todo', 9], ['A ladder long enough to wrap its title over two lines of the cell', 'todo', 2]]) await cli('record', 'add', 'shop', 'stock', `title=${title}`, `status=${status}`, `points=${points}`);
  await cli('api', 'POST', '/api/collections/shop/stock/fields', '--body', JSON.stringify({ label: 'Actions', kind: 'button', button: ACTIONS }));
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  await cli('pipeline', 'set', 'shop', 'examples/insights/merge-trains.toml');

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
  const context = await browser.newContext({ viewport: { width: 1360, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/#/table/shop/stock`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const grid = page.locator('.view:not([hidden]) table.grid');
  await grid.locator('tbody tr[data-row="shop-stock-3"] td.grid-button .row-button').first().waitFor();

  /**
   * Each row's buttons in the column `name`, read from their boxes: where each stands against its cell and its row,
   * how wide and tall, its name, the words drawn and whether an icon is.
   */
  const cells = (where, name) =>
      where.evaluate((table, name) => {
        const head = [...table.querySelectorAll('thead th.grid-button')].findIndex((one) => one.dataset.column === name);
        return [...table.querySelectorAll('tbody tr[data-row]')].map((row) => {
          const cell = row.querySelectorAll('td.grid-button')[head];
          const box = cell.getBoundingClientRect();
          const line = row.getBoundingClientRect();
          return [...cell.querySelectorAll('.row-button')].map((one) => {
            const at = one.getBoundingClientRect();
            const words = one.querySelector('.row-button-words');
            return { inset: at.left - box.left, middle: at.top + at.height / 2 - (line.top + line.height / 2), width: at.width, height: at.height, name: one.getAttribute('aria-label'), tip: one.getAttribute('title'), words: words?.textContent ?? null, icon: one.querySelector('svg') !== null };
          });
        });
      }, name);
  const aligned = (what, rows) => {
    const said = JSON.stringify(rows);
    expect(`${what}: buttons in every row, got ${said}`, rows.length > 0 && rows.every((one) => one.length === rows[0].length));
    for (let at = 0; at < rows[0].length; at += 1) {
      const nth = rows.map((one) => one[at]);
      expect(`${what}: button ${at + 1} on its row's middle in every row, got ${said}`, nth.every((one) => Math.abs(one.middle) <= 1));
      expect(`${what}: button ${at + 1} at one inset from its cell's left in every row, got ${said}`, nth.every((one) => Math.abs(one.inset - nth[0].inset) <= 0.5));
      expect(`${what}: button ${at + 1} as wide and tall in every row, got ${said}`, nth.every((one) => Math.abs(one.width - nth[0].width) <= 0.5 && Math.abs(one.height - nth[0].height) <= 0.5));
    }
  };
  /**
   * The `nth` button of a row as drawn at rest, pointed at and reached by the keyboard (card 1098): its ink against the
   * theme's muted ink, its ground and its border at rest, its ground pointed at, and its ring once Tab reaches it.
   */
  const quiet = async (what, row, nth) => {
    const button = row.locator('td.grid-button .row-button').nth(nth);
    const look = () =>
      button.evaluate((one) => {
        const probe = document.createElement('span');
        probe.style.color = 'var(--dim)';
        document.body.append(probe);
        const dim = getComputedStyle(probe).color;
        probe.remove();
        const style = getComputedStyle(one);
        const clear = (colour) => colour === 'transparent' || /^rgba\(.*,\s*0\)$/.test(colour);
        return { ink: style.color, dim, ground: clear(style.backgroundColor), border: ['Top', 'Right', 'Bottom', 'Left'].every((side) => clear(style[`border${side}Color`]) || style[`border${side}Width`] === '0px'), ring: one.matches(':focus-visible') && style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0 };
      });
    await page.mouse.move(0, 0);
    const rest = await look();
    expect(`${what} in the theme's muted ink with no ground and no border at rest, got ${JSON.stringify(rest)}`, rest.ink === rest.dim && rest.ground && rest.border);
    await button.hover();
    const pointed = await look();
    expect(`${what} on a ground where it is pointed at, got ${JSON.stringify(pointed)}`, !pointed.ground);
    await page.mouse.move(0, 0);
    // Reached with the keyboard in use (the grid's own keys move by cells, so the key is pressed and the button given the
    // focus): the keyboard's ring shows.
    await page.keyboard.press('Shift');
    await button.focus();
    const reached = await look();
    expect(`${what} ringed once the keyboard reaches it, got ${JSON.stringify(reached)}`, reached.ring);
    await button.evaluate((one) => one.blur());
  };

  // ── Three buttons side by side, set in their cells ──
  // The icons are drawn once their set is read, which the page asks for as it draws one.
  await grid.locator('tr[data-row="shop-stock-3"] .row-button svg[data-icon="check"]').waitFor();
  const actions = await cells(grid, 'actions');
  aligned('the stock’s Actions', actions);
  const [done, open, ask] = actions[0];
  const said = JSON.stringify(actions[0]);
  expect(`Mark done an icon alone, square, called by its words for whoever points at it or hears it, got ${said}`, done.icon && done.words === null && Math.abs(done.width - done.height) <= 1 && done.name === 'Mark done, for Crates' && done.tip.startsWith('Mark done:'));
  expect(`Open its icon and its words, Ask its words, the two as wide, got ${said}`, open.icon && open.words === 'Open' && !ask.icon && ask.words === 'Ask' && Math.abs(open.width - ask.width) <= 0.5);
  expect(`the three in order, side by side, got ${said}`, done.inset < open.inset && open.inset < ask.inset && done.inset + done.width <= open.inset && open.inset + open.width <= ask.inset);
  await quiet('the stock’s Mark done', grid.locator('tr[data-row="shop-stock-1"]'), 0);
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/buttoncols-1-actions-${scheme}.png` });

  // Mark done does what it says, as Ada.
  await grid.locator('tr[data-row="shop-stock-1"]').getByRole('button', { name: 'Mark done, for Crates' }).click();
  await page.locator('.toast', { hasText: 'Mark done: set.' }).first().waitFor();
  const crates = (await cli('record', 'show', 'shop-stock-1')).stdout;
  expect(`Crates done, got ${crates}`, /status: done/.test(crates));

  // ── Its menu: the buttons listed, one added, moved, removed, and one renamed and saved ──
  const headOf = () => grid.locator('thead th.grid-button[data-column="actions"] .grid-head');
  await headOf().click();
  await page.getByRole('menuitem', { name: 'What a press does' }).click();
  const listed = page.getByRole('list', { name: 'The buttons of Actions' });
  const names = () => listed.locator('.buttonlist-name .grow').allInnerTexts();
  await listed.waitFor();
  expect(`the three listed in order, got ${await names()}`, (await names()).join(' | ') === 'Mark done | Open | Ask');
  await listed.getByRole('button', { name: 'Add a button' }).click();
  expect(`a fourth added, got ${await names()}`, (await names()).join(' | ') === 'Mark done | Open | Ask | Button 4');
  await listed.getByRole('button', { name: 'Move Button 4 up' }).click();
  expect(`the fourth moved up stands third, got ${await names()}`, (await names()).join(' | ') === 'Mark done | Open | Button 4 | Ask');
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/buttoncols-2-menu-${scheme}.png` });
  await listed.getByRole('button', { name: 'Remove Button 4' }).click();
  expect(`it removed, got ${await names()}`, (await names()).join(' | ') === 'Mark done | Open | Ask');
  await listed.locator('.buttonlist-name', { hasText: 'Ask' }).click();
  await page.getByLabel('Words on the button').fill('Ask Ada');
  await page.locator('.headmenu').getByRole('button', { name: 'Save', exact: true }).click();
  await page.locator('.headmenu').waitFor({ state: 'detached' });
  await grid.locator('tr[data-row="shop-stock-1"]').getByRole('button', { name: 'Ask Ada, for Crates' }).waitFor();
  const kept = await actionsOf();
  expect(`the three kept for everybody, in order, got ${JSON.stringify(kept)}`, Array.isArray(kept) && kept.map((one) => one.label).join(' | ') === 'Mark done | Open | Ask Ada' && kept[0].shows === 'icon');

  // ── Its heading hidden, and shown again ──
  const wide = (await headOf().evaluate((one) => one.closest('th').getBoundingClientRect().width));
  await headOf().click();
  await page.getByRole('menuitem', { name: 'Hide heading' }).click();
  await grid.locator('thead th.grid-button.unheaded[data-column="actions"]').waitFor();
  await page.mouse.move(0, 0);
  const bare = await headOf().evaluate((one) => ({ seen: [...one.children].filter((part) => getComputedStyle(part).visibility === 'visible').length, wide: one.closest('th').getBoundingClientRect().width }));
  expect(`the head empty and as wide as it was, got ${JSON.stringify(bare)} from ${wide}`, bare.seen === 0 && Math.abs(bare.wide - wide) <= 0.5);
  expect('its buttons still called by their words', (await grid.locator('tr[data-row="shop-stock-1"]').getByRole('button', { name: 'Mark done, for Crates' }).count()) === 1);
  await page.screenshot({ path: `${out}/buttoncols-3-unheaded-${scheme}.png` });
  await headOf().click();
  await page.getByRole('menuitem', { name: 'Show heading' }).click();
  await grid.locator('thead th.grid-button.unheaded').waitFor({ state: 'detached' });

  // ── Pressed from a terminal, by which it is ──
  await cli('record', 'press', 'shop-stock-2', 'actions', '1');
  const shelving = (await cli('record', 'show', 'shop-stock-2')).stdout;
  expect(`Shelving done from a terminal, got ${shelving}`, /status: done/.test(shelving));

  // ── The Pipelines page: one Actions column of three icons ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const pipelines = page.locator('.view:not([hidden]) .pipelines-page table.grid');
  await pipelines.locator('tr[data-row="fill:Build times"] td.grid-button .row-button').first().waitFor();
  const columns = await pipelines.locator('thead th.grid-button').evaluateAll((all) => all.map((one) => one.dataset.column));
  expect(`one button column of the pipelines, Actions, got ${columns}`, columns.join() === 'actions');
  await pipelines.locator('tr[data-row="fill:Build times"] .row-button svg[data-icon="circle-pause"]').waitFor();
  const piped = await cells(pipelines, 'actions');
  aligned('the Pipelines’ Actions', piped);
  const [sync, pause, gear] = piped[0];
  expect(`Sync now, Pause and Details three squares, called by their words, got ${JSON.stringify(piped[0])}`, [sync, pause, gear].every((one) => one?.icon && one.words === null && Math.abs(one.width - one.height) <= 1) && /^Sync now, for /.test(sync.name) && /^Pause, for /.test(pause.name) && /^Details, for /.test(gear.name));
  // The column's heading is whole: the column is as wide as its word, not cut to "Ac…".
  const headed = await pipelines.locator('thead th.grid-button[data-column="actions"] .grid-head .truncate').evaluate((one) => ({ words: one.textContent, cut: one.scrollWidth > one.clientWidth + 0.5 }));
  expect(`the Actions heading whole, got ${JSON.stringify(headed)}`, headed.words === 'Actions' && !headed.cut);
  const built = pipelines.locator('tr[data-row="fill:Build times"]');
  await quiet('the Pipelines’ Sync now', built, 0);
  await quiet('the Pipelines’ Pause', built, 1);
  await quiet('the Pipelines’ gear', built, 2);
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/buttoncols-4-pipelines-${scheme}.png` });
  // Paused, its row's second button shows its other face: Resume, with a play icon; pressed, Pause again (card 882).
  const trains = pipelines.locator('tr[data-row="fill:Merge trains"]');
  await trains.getByRole('button', { name: 'Pause, for Merge trains' }).click();
  await page.locator('.toast', { hasText: 'is paused' }).first().waitFor();
  const resume = trains.getByRole('button', { name: 'Resume, for Merge trains' });
  await resume.locator('svg[data-icon="circle-play"]').waitFor();
  expect('the State of the row to say Paused', (await trains.locator('td').filter({ hasText: /^Paused$/ }).count()) >= 1);
  expect('Build times, still on, showing Pause', (await pipelines.locator('tr[data-row="fill:Build times"]').getByRole('button', { name: 'Pause, for Build times' }).locator('svg[data-icon="circle-pause"]').count()) === 1);
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/buttoncols-5-paused-${scheme}.png` });
  await resume.click();
  await trains.getByRole('button', { name: 'Pause, for Merge trains' }).locator('svg[data-icon="circle-pause"]').waitFor();

  if (problems.length) throw new Error(`the page reported errors: ${problems.join(' | ')}`);
  console.log(`buttoncols: buttons set in their cells, several in one column, each words, an icon or both, a heading hidden and shown (${scheme})`);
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
