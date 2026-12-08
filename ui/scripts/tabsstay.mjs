// A row's drawer: its row of tabs stays where it is, as wide, whichever
// tab shows (`views/recordtabs.tsx` in the drawer's body, `.drawer-body`
// in `style.css`).
//
//   DAEMON=../target/debug/factory node scripts/tabsstay.mjs [out-dir]
//
// Ada, who owns the factory. A project has a table of runs that what
// keeps it fills (`by_hand: false`), with a view of it laid out as a chart
// over time, and a table of notes people write in. A run opened from its
// table, a run opened by pressing a point of its chart, and a note opened
// from its table: in each, Details, Comments, History and Attachments are
// shown in turn, and the row of tabs and the copy-link mark at its right end,
// on its line (card 880), are at the same top, left and width on every one;
// a run's fields read as a document's Details, labels in one column and
// values beside them at one point; and the drawer's content
// as wide (the owner, 2 Dec: on Comments a run's tabs stood a grid gap
// lower, and its content was a scrollbar narrower on Details). Plainly
// and with `LOOK="size=largest density=compact"`; `SCHEME=light` for the
// light theme. The environment variables are those of walkthrough.mjs.
// Several may be run at once, each with a folder of its own under
// `out-dir`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { DRAWER_AT_REST, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tabsstay-${process.pid}`;
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'kept',
  description: 'A table of runs that what keeps it fills, charted over time, and a table of notes people write in.',
  holds: ['projects'],
  steps: [
    {
      key: 'runs',
      do: 'collection.ensure',
      with: {
        name: 'runs',
        by_hand: false,
        fields: { title: { type: 'text', required: true }, date: { type: 'date' }, seconds: { type: 'number' }, result: { type: 'choice', of: ['passed', 'failed'] }, commit: { type: 'text' }, where: { type: 'text' }, lane: { type: 'text' } },
        views: { all: { kind: 'table' }, charted: { kind: 'chart', chart: { kind: 'scatter', x: 'date', y: ['seconds'], colour: 'result' } } },
      },
    },
    { key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'done'] } } } },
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

let failure = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'kept', '--project', 'shop');
  for (let nth = 0; nth < 6; nth += 1) {
    await cli('record', 'add', 'shop', 'runs', '--override', `title=Run ${nth + 1}`, `date=2026-11-${20 + nth}`, `seconds=${100 + nth * 40}`, `result=${nth % 3 === 2 ? 'failed' : 'passed'}`, `commit=a0a76d9${nth}`, 'where=compare/target/work/lib811', 'lane=2');
  }
  await cli('record', 'add', 'shop', 'notes', 'title=Till numbers', 'status=todo');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  // With scroll bars that take room, as a desktop's do: a headless browser hides them, and a drawer that scrolls on one
  // tab and not on another would be as wide on both.
  const browser = await chromium.launch({
    ignoreDefaultArgs: ['--hide-scrollbars'],
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
  if (await page.getByLabel('Email').count()) {
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  }
  await page.locator('.panes').waitFor();

  /** Opens one of the project's tables from the side panel. */
  const show = async (name, heading) => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    await nav.locator('[data-project="shop"]').getByRole('button', { name, exact: true }).first().click();
    await page.getByRole('heading', { name: heading, level: 1 }).waitFor();
  };
  const drawer = page.locator(DRAWER_AT_REST);
  /** The boxes that must not move: the row of tabs, the copy-link mark, and the drawer's content. */
  const boxes = () =>
    drawer.evaluate((root) => {
      const box = (selector) => {
        const one = root.querySelector(selector);
        if (!one) return null;
        const at = one.getBoundingClientRect();
        return { top: at.top, left: at.left, width: at.width };
      };
      return { tabs: box('.record-tabs .view-tabs-list'), link: box('.row-link'), content: box('.record-tabs') };
    });
  const TABS = ['Details', 'Comments', 'History', 'Attachments'];
  /** Shows each tab in turn, Details last again, and holds the boxes to where they were on Details. */
  const held = async (what) => {
    await drawer.locator('.record-tabs').waitFor();
    await drawer.getByRole('tab', { name: 'Details' }).click();
    await drawer.locator('[role="tabpanel"][aria-label="Details"]:not([hidden])').waitFor();
    const first = await boxes();
    expect(`${what}: a row of tabs and a copy-link mark, got ${JSON.stringify(first)}`, first.tabs && first.link && first.content);
    // The link is on the row of its tabs, at their right, on their line, and nothing stands between the head and the tabs (card 880).
    const inline = await drawer.evaluate((root) => {
      const box = (one) => one?.getBoundingClientRect();
      const tabs = box(root.querySelector('.record-tabs .view-tabs-list'));
      const row = box(root.querySelector('.record-tabs > .view-tabs'));
      const link = box(root.querySelector('.record-tabs > .view-tabs > .record-tabs-acts .row-link'));
      const body = box(root.querySelector('.drawer-body'));
      return { tabs: tabs && [tabs.left, tabs.right, tabs.top + tabs.height / 2], row: row && [row.right, row.top], link: link && [link.left, link.right, link.top + link.height / 2], body: body && body.top, over: root.querySelectorAll('.row-acts .row-link').length };
    });
    const said = JSON.stringify(inline);
    expect(`${what}: the copy-link mark at the right end of the row of tabs, on their line, got ${said}`, inline.link && inline.over === 0 && inline.link[0] >= inline.tabs[1] - 0.5 && inline.link[1] <= inline.row[0] + 0.5 && Math.abs(inline.link[2] - inline.tabs[2]) <= 1.5);
    expect(`${what}: no row of its own between the drawer's head and its tabs, got ${said}`, inline.row[1] - inline.body <= 16);
    // A row nobody writes here reads as a document's Details do: its labels in one column, its values beside them at one point (card 880).
    const read = await drawer.evaluate((root) => [...root.querySelectorAll('.row-props .doc-prop')].filter((one) => one.querySelector('.doc-prop-read')).map((one) => [one.querySelector('dt').getBoundingClientRect(), one.querySelector('.doc-prop-read').getBoundingClientRect()].map((box) => [box.left, box.right, box.top])));
    if (read.length > 0) {
      const lefts = new Set(read.map(([name]) => Math.round(name[0])));
      const values = new Set(read.map(([, value]) => Math.round(value[0])));
      expect(`${what}: its labels in one column and its values beside them at one point, got ${JSON.stringify(read)}`, lefts.size === 1 && values.size === 1 && read.every(([name, value]) => value[0] >= name[1] - 0.5 && Math.abs(value[2] - name[2]) <= 4));
    }
    for (const name of [...TABS.slice(1), 'Details']) {
      await drawer.getByRole('tab', { name: new RegExp(`^${name}`) }).click();
      await drawer.locator(`[role="tab"][aria-selected="true"][data-name^="${name}"]`).waitFor();
      if (name === 'Comments' || name === 'History') await drawer.locator('.journey.talked').waitFor();
      if (name === 'Attachments') await drawer.locator('.journey.talked').waitFor({ state: 'detached' });
      const now = await boxes();
      for (const part of ['tabs', 'link', 'content']) {
        const [was, is] = [first[part], now[part]];
        const same = is && Math.abs(was.top - is.top) < 0.5 && Math.abs(was.left - is.left) < 0.5 && Math.abs(was.width - is.width) < 0.5;
        expect(`${what}: the ${part === 'tabs' ? 'row of tabs' : part === 'link' ? 'copy-link mark' : 'drawer’s content'} where it was on Details with ${name} showing, ${JSON.stringify(was)}, got ${JSON.stringify(is)}`, same);
      }
      await page.screenshot({ path: `${out}/tabsstay-${what.replace(/\W+/g, '-')}-${name.toLowerCase()}${looked}.png` });
    }
    await drawer.locator('.drawer-fold').click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
  };

  // ---- a run, opened from its table
  await show('Runs', 'Shop runs');
  await page.getByRole('tab', { name: /^All/ }).click();
  await page.locator('.table-main table.grid tbody tr[data-row]').first().waitFor();
  await page.locator('.table-main table.grid tbody tr[data-row]').first().hover();
  await page.locator('.table-main table.grid tbody tr[data-row]').first().locator('.grid-open').click();
  await held('a run from its table');

  // ---- a run, opened by pressing a point of its chart
  await page.getByRole('tab', { name: /^Charted/ }).click();
  const marks = page.locator('.table-main .chart-layout .chart-mark');
  await marks.first().waitFor();
  const point = await marks.first().evaluate((one) => {
    const box = one.getBoundingClientRect();
    return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
  });
  await page.mouse.move(point.x, point.y);
  await page.locator('.table-main .chart-layout .chart-tip').waitFor();
  await page.mouse.click(point.x, point.y);
  await drawer.locator('.drawer-head h2').filter({ hasText: /^Run \d$/ }).waitFor();
  await held('a run from its chart');

  // ---- a note, opened from its table
  await show('Notes', 'Shop notes');
  await page.locator('.table-main table.grid tbody tr[data-row]').first().waitFor();
  await page.locator('.table-main table.grid tbody tr[data-row]').first().hover();
  await page.locator('.table-main table.grid tbody tr[data-row]').first().locator('.grid-open').click();
  await held('a note from its table');

  await context.close();
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a row's drawer keeps its row of tabs where it is, as wide, on every tab: a kept table's row from its table and from its chart, and a note; pictures are in ${out}`);
