// A table's search, Filter and Sort as quiet as a chart's (card 877; the
// owner, 2026-12-03: "the chart filter / sort / search is the muted I'm
// looking for but the table is weirdly bright. also should follow the
// charts implementation of the search functionality").
//
//   DAEMON=../target/debug/factory node scripts/tablequiet.mjs [out-dir]
//
// Shop has a table, Builds, with a view laid out as a table and one laid out
// as a chart. Held here, by what the page shows:
//
//   - the table's row of tools is the magnifier, Filter and Sort, each an
//     icon in the faint grey with nothing set, no edge and no ground; the
//     table's search is no field until its magnifier is pressed; the
//     chart's row has none of them, its Filter and magnifier on its own bar
//     and no Sort (card 1060);
//   - the magnifier opens a box with no edge that takes the keyboard; words
//     typed there narrow the table's rows (the daemon looks for them), the
//     magnifier then in the words' colour; Escape clears it and puts it
//     away, every row back; Ctrl+F from the table opens it again;
//   - pointed at, Filter is the words' colour; with a filter set it stays
//     so while the pointer is away, Sort still faint.
//
// Run with SCHEME=light too (`tablequiet-*.png`).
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
const own = `tablequiet-${process.pid}`;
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
        fields: { title: { type: 'text', required: true }, date: { type: 'date' }, seconds: { type: 'number' } },
        views: { all: { kind: 'table' }, charted: { kind: 'chart', chart: { kind: 'scatter', x: 'date', y: ['seconds'] } } },
      },
    },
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
  const names = ['Cart', 'Checkout', 'Basket', 'Search', 'Cart again', 'Payments'];
  for (const [nth, name] of names.entries()) await cli('record', 'add', 'shop', 'builds', `title=${name}`, `date=2026-11-${String(10 + nth).padStart(2, '0')}`, `seconds=${30 + nth * 7}`);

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
  await page.locator('.view-head h1', { hasText: 'Shop builds' }).waitFor();
  const head = page.locator('.split .view-head').first();
  const tools = head.locator('.view-tools');
  const rows = page.locator('.split table.grid tbody tr[data-row]');
  await rows.nth(5).waitFor();
  /** A colour of the theme as the page computes a colour: what a probe wearing it is drawn in. */
  const colour = (name) =>
    page.evaluate((name) => {
      const probe = document.body.appendChild(document.createElement('span'));
      probe.style.color = `var(${name})`;
      const said = getComputedStyle(probe).color;
      probe.remove();
      return said;
    }, name);
  const [dim, text] = [await colour('--dim'), await colour('--text')];
  /** How the row's tools are drawn, button for button: the magnifier, Filter and Sort. */
  const drawn = () =>
    tools.evaluate((row) =>
      ['.view-filter-open', '.view-sort-open', '.view-find-button'].map((sel) => {
        const one = row.querySelector(sel);
        const style = getComputedStyle(one);
        const box = one.getBoundingClientRect();
        return { sel, color: style.color, background: style.backgroundColor, border: style.borderTopColor, width: Math.round(box.width), height: Math.round(box.height) };
      }),
    );
  // Away from the tools, so that none is pointed at.
  await page.mouse.move(640, 780);
  const asTable = await drawn();
  expect(`the table's search no field until its magnifier is pressed, as a chart's`, (await tools.locator('input').count()) === 0);
  expect(`the table's tools in the muted grey with nothing set, got ${JSON.stringify(asTable)}`, asTable.every((one) => one.color === dim));
  let box = await head.boundingBox();
  await page.screenshot({ path: `${out}/tablequiet-table-${scheme}.png`, clip: { x: box.x - 8, y: box.y - 8, width: box.width + 16, height: box.height + 100 } });

  // ── A chart has no such row: its Filter and search are on its own bar, and it offers no Sort (card 1060) ──
  await head.getByText('Charted', { exact: true }).first().click();
  await page.locator('.split svg').first().waitFor();
  await page.mouse.move(640, 780);
  expect("no Filter, Sort nor magnifier in a chart's row", (await head.locator('.view-filter-open, .view-sort-open, .view-find-button').count()) === 0);
  const bar = page.locator('.split .chart-layout .chart-tools');
  expect("Filter and the magnifier on the chart's bar, and no Sort", (await bar.locator('.view-filter-open').count()) === 1 && (await bar.locator('.view-find-button').count()) === 1 && (await page.locator('.split .view-sort-open').count()) === 0);
  box = await head.boundingBox();
  await page.screenshot({ path: `${out}/tablequiet-chart-${scheme}.png`, clip: { x: box.x - 8, y: box.y - 8, width: box.width + 16, height: box.height + 100 } });
  await head.getByText('All', { exact: true }).first().click();
  await rows.nth(5).waitFor();

  // ── The magnifier opens a box with no edge, whose words the daemon looks for ──
  await tools.locator('.view-find-button').click();
  const find = page.getByRole('searchbox', { name: 'Search this table' });
  await find.waitFor();
  expect('the box has the keyboard as it opens', await find.evaluate((one) => document.activeElement === one));
  await page.keyboard.type('cart');
  await page.waitForFunction(() => document.querySelectorAll('.split table.grid tbody tr[data-row]').length === 2);
  const said = await rows.allTextContents();
  expect(`the rows with the words, got ${JSON.stringify(said)}`, said.every((one) => /cart/i.test(one)));
  const opened = await tools.evaluate((row) => {
    const [button, input] = [row.querySelector('.view-find-button'), row.querySelector('input')];
    return { button: getComputedStyle(button).color, border: getComputedStyle(input).borderTopColor, background: getComputedStyle(input).backgroundColor };
  });
  expect(`the open box with no edge or ground and the magnifier in the words' colour, got ${JSON.stringify(opened)}`, opened.button === text && opened.border === 'rgba(0, 0, 0, 0)' && opened.background === 'rgba(0, 0, 0, 0)');
  box = await head.boundingBox();
  await page.screenshot({ path: `${out}/tablequiet-sought-${scheme}.png`, clip: { x: box.x - 8, y: box.y - 8, width: box.width + 16, height: box.height + 100 } });
  await find.press('Escape');
  await find.waitFor({ state: 'detached' });
  await rows.nth(5).waitFor();
  // Ctrl+F from the table, where nothing is typed into, opens it again.
  await page.locator('.split .grid-scroll').focus();
  await page.keyboard.press('Control+f');
  await find.waitFor();
  expect('Ctrl+F puts the keyboard in the box', await find.evaluate((one) => document.activeElement === one));
  await find.press('Escape');
  await find.waitFor({ state: 'detached' });

  // ── Pointed at, a tool is the words' colour; a filter set keeps Filter so ──
  const filter = tools.locator('.view-filter-open');
  await filter.hover();
  await page.waitForFunction(([sel, to]) => getComputedStyle(document.querySelector(sel)).color === to, ['.split .view-tools .view-filter-open', text]);
  await filter.click();
  await page.locator('.dropdown').waitFor();
  await page.keyboard.press('Enter');
  await page.locator('.view-chip').first().waitFor();
  await page.keyboard.press('Escape');
  await page.locator('.dropdown').waitFor({ state: 'detached' });
  await page.mouse.move(640, 780);
  const set = await drawn();
  expect(`Filter in the words' colour with a filter set, Sort still muted, got ${JSON.stringify(set)}`, set[0].color === text && set[1].color === dim);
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
