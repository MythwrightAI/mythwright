// A table seen as a chart, by whoever reads it.
//
//   DAEMON=../target/debug/factory node scripts/charts.mjs [out-dir]
//
// A topic says how four ways of sharing load did, in a Markdown table of
// three measures in three units; a project has a table of stock with a
// choice of where each stands, and a document with a table in it. Held
// here:
//
//   - pointing at the topic's table shows its Chart button; pressed, the
//     table is drawn as a chart in its place, a panel for each unit, with
//     a legend for its three series; the bars of Dropped % are as tall as
//     0.52, 0.65, 0.08 and 0.08 are to each other, on one baseline, and
//     pointing at one says its value as the table wrote it;
//   - as lines, each panel has its line; on a log scale the points stand as
//     far apart as the logarithms of their values;
//   - in full screen the same controls change the chart there, and its
//     panels take the room; Table puts the table back, and the reader's
//     choice holds as the page is read again, the text unchanged;
//   - at a phone's width the chart fits the screen;
//   - a document being written draws its table as it is read, with the
//     Chart button, and draws the chart there, the document's text unchanged;
//   - and the Tools panel beside the stock has a Chart line, a bar for each
//     choice of where the stock stands, as tall as how many stand there.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'charts-data');
const home = join(out, 'charts-home');

const TITLE = 'Sharing the load';
const TABLE = [
  '| Strategy | Throughput | p99 | Dropped % |',
  '|:--|--:|--:|--:|',
  '| Round robin | 1,303 / s | 958 ms | 0.52 |',
  '| Random | 1,250 / s | 1,020 ms | 0.65 |',
  '| Least load | 1,410 / s | 611 ms | 0.08 |',
  '| Two choices | 1,402 / s | 640 ms | 0.08 |',
].join('\n');
const BODY = `Four ways to share the load, an hour each.\n\n${TABLE}\n\nThe two that ask before they send drop least.\n`;
const DROPPED = [0.52, 0.65, 0.08, 0.08];
const DOCUMENT = `# Numbers\n\nWhat each aisle holds.\n\n| Aisle | Crates |\n|---|---:|\n| North | 12 |\n| South | 30 |\n| East | 6 |\n\nCounted on Monday.\n`;

const TABLES = blueprint({
  name: 'stock',
  description: 'A table of stock, to chart from the Tools panel.',
  holds: ['projects', 'board'],
  steps: [{ key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] }, points: { type: 'number' } } } }],
});
const STOCK = [
  ['Crates', 'doing', 5],
  ['Shelving', 'todo', 9],
  ['Ladders', 'doing', 12],
  ['Boxes', 'done', 3],
  ['Pallets', 'doing', 1],
];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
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
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'numbers.md'), DOCUMENT);
  await cli('apply', 'std/docs', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'stock', '--project', 'shop');
  for (const [title, status, points] of STOCK) await cli('record', 'add', 'shop', 'stock', `title=${title}`, `status=${status}`, `points=${points}`);
  const topic = JSON.parse((await cli('page', 'make', '--discussion', TITLE, '--body', BODY, '--json')).stdout).id;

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
  const scheme = process.env.SCHEME ?? 'dark';

  // The topic's table is looked at as somebody who may only read it: whoever may write has the article written in place,
  // its table the text it is written as, with the Chart button under it, as a document's (the end of this check).
  let reading = true;
  const asReader = (context) =>
    context.route('**/api/me', async (route) => {
      const answer = await route.fetch();
      const me = await answer.json();
      if (!reading || !me.principal) return route.fulfill({ response: answer });
      me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read', 'projects:read', 'search']);
      await route.fulfill({ response: answer, json: me });
    });
  const signIn = async (page) => {
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await page.locator('.panes').waitFor();
  };
  const openTopic = async (page, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    if (touch) await press(page.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(page);
    const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
    await rail.waitFor();
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await press(rail);
    await press(page.getByRole('navigation', { name: 'Pages', exact: true }).locator('.topic-line .nav-item', { hasText: TITLE }));
    return page.locator(`.topic-page[data-topic="${topic}"]`);
  };
  /** The boxes of a panel's marks, by the panel's title: each bar's or point's, in the order of its place along the axis. */
  const marksOf = (page, title, what) =>
    page.evaluate(
      ({ title, what }) => {
        const panel = [...document.querySelectorAll('.chart-panel')].find((one) => one.querySelector('.chart-panel-title')?.textContent === title && one.offsetParent !== null);
        if (!panel) return null;
        return [...panel.querySelectorAll(what)].map((one) => {
          const { top, bottom, left, width, height } = one.getBoundingClientRect();
          return { at: Number(one.dataset.at), value: Number(one.dataset.value), top, bottom, middle: top + height / 2, left, width, height };
        });
      },
      { title, what },
    );
  const near = (a, b, by = 1.5) => Math.abs(a - b) <= by;
  /** The bars of Dropped % as tall as their values are to each other, on one baseline. */
  const barsHold = async (page, where) => {
    const bars = await marksOf(page, 'Dropped %', 'path.chart-bar');
    expect(`${where}: four bars of Dropped %, got ${JSON.stringify(bars)}`, bars?.length === 4);
    const tallest = Math.max(...bars.map((one) => one.height));
    for (const [nth, bar] of bars.entries()) {
      expect(`${where}: bar ${nth} as tall as ${DROPPED[nth]} is of 0.65 (${tallest}), got ${bar.height}`, near(bar.height, (tallest * DROPPED[nth]) / 0.65));
      expect(`${where}: bar ${nth} on the baseline of the others`, near(bar.bottom, bars[0].bottom, 0.5));
      if (nth > 0) expect(`${where}: bar ${nth} right of the one before`, bar.left > bars[nth - 1].left);
    }
    return tallest;
  };
  const kind = (page, name) => page.locator('.chart-view').getByRole('radio', { name, exact: true });

  // ── A topic's table, seen as a chart ─────────────────────────────────
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  await asReader(context);
  const page = await context.newPage();
  await signIn(page);
  const ours = await openTopic(page);
  const table = ours.locator('.topic-post table.prose-table');
  await table.waitFor();
  const toggle = ours.locator('.table-charted > .chart-toggle');
  expect('the Chart button hidden until the table is pointed at', (await toggle.evaluate((one) => getComputedStyle(one).opacity)) === '0');
  await table.hover();
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.topic-post .table-charted > .chart-toggle')).opacity === '1');
  await page.screenshot({ path: `${out}/charts-1-pointed.png` });
  const chartAt = await toggle.evaluate((one) => one.getBoundingClientRect().toJSON());
  // In a topic's article the table has the column's whole width, and its Chart button stands in the margin beside it.
  const columned = await table.evaluate((one) => ({ table: one.getBoundingClientRect().toJSON(), column: one.closest('.table-charted').getBoundingClientRect().toJSON() }));
  expect(`the table the column's whole width, the Chart button beside it in the margin: ${JSON.stringify(columned)}, Chart ${JSON.stringify(chartAt)}`, Math.abs(columned.table.width - columned.column.width) <= 1 && chartAt.left >= columned.column.right && Math.abs(chartAt.top - columned.column.top) <= 1);
  await toggle.click();
  await ours.locator('.chart-view svg[data-kind="bars"]').first().waitFor();
  expect('the table to be gone where its chart is', (await table.count()) === 0);
  const titles = await ours.locator('.chart-panel-title').allInnerTexts();
  expect(`a panel for each unit: Throughput, p99 and Dropped %, got ${titles.join(' | ')}`, titles.join(' | ') === 'Throughput (/ s) | p99 (ms) | Dropped %');
  // The series are said once, by the chips that choose them, each in its colour: no legend beside them says them again.
  expect('a chip for each of the three series drawn', (await ours.locator('.chart-series .chart-chip[aria-pressed="true"]').allInnerTexts()).map((one) => one.trim()).join(' | ') === 'Throughput | p99 | Dropped %');
  expect('no legend saying the series again', (await ours.locator('.chart-legend').count()) === 0);
  // The way back to the table stands as the way to the chart stood: beside the top right of what is shown, the chart
  // now as the table then, and in sight without pointing.
  const back = ours.locator('.table-charted > .chart-toggle');
  const tableAt = await back.evaluate((one) => ({ ...one.getBoundingClientRect().toJSON(), opacity: getComputedStyle(one).opacity, says: one.textContent.trim() }));
  const tableWas = { right: chartAt.left - 6 };
  const drawnAt = await ours.locator('.table-charted > .chart-full').evaluate((one) => one.getBoundingClientRect().toJSON());
  expect(`Table beside the chart's top right as Chart was beside the table's, and in sight: Chart ${JSON.stringify(chartAt)} after a table to ${tableWas.right}, Table ${JSON.stringify(tableAt)} after a chart ${JSON.stringify(drawnAt)}`, tableAt.says === 'Table' && tableAt.opacity === '1' && tableAt.left >= drawnAt.right && tableAt.left - drawnAt.right <= 12 && Math.abs(tableAt.top - drawnAt.top) <= 1 && tableAt.height === chartAt.height);
  expect('the chart drawn as bars at first', (await kind(page, 'Bars').getAttribute('aria-checked')) === 'true');
  const tallest = await barsHold(page, 'as bars');
  const firstBar = (await marksOf(page, 'Dropped %', 'path.chart-bar'))[0];
  await page.mouse.move(firstBar.left + firstBar.width / 2, firstBar.top + firstBar.height / 2);
  const tip = ours.locator('.chart-tip');
  await tip.waitFor();
  const said = await tip.innerText();
  expect(`pointing at the first bar to say where it is and its value as written, got ${JSON.stringify(said)}`, said.includes('Round robin') && said.includes('Dropped %') && said.includes('0.52'));
  await page.screenshot({ path: `${out}/charts-2-bars.png` });
  await page.mouse.move(5, 5);

  // As lines: each panel has its line, through a point at each place.
  await kind(page, 'Lines').click();
  await page.waitForFunction(() => document.querySelectorAll('.topic-post .chart-plot svg[data-kind="lines"] path.chart-line').length === 3);
  const linear = await marksOf(page, 'Dropped %', 'g.chart-mark');
  expect(`a point at each of the four places, got ${linear?.length}`, linear?.length === 4);
  expect('a point of 0.52 under one of 0.65 and over one of 0.08', linear[1].middle < linear[0].middle && linear[0].middle < linear[2].middle && near(linear[2].middle, linear[3].middle, 0.5));
  await page.screenshot({ path: `${out}/charts-3-lines.png` });

  // On a log scale, points stand as far apart as the logarithms of their values.
  await ours.getByLabel('Log scale').check();
  await page.waitForFunction(() => document.querySelectorAll('.topic-post .chart-plot svg[data-scale="log"]').length === 3);
  const logged = await marksOf(page, 'Dropped %', 'g.chart-mark');
  const ratio = (logged[2].middle - logged[0].middle) / (logged[2].middle - logged[1].middle);
  const wanted = (Math.log10(0.52) - Math.log10(0.08)) / (Math.log10(0.65) - Math.log10(0.08));
  expect(`points on a log scale as far apart as their logarithms, ${ratio.toFixed(3)} for ${wanted.toFixed(3)}`, Math.abs(ratio - wanted) < 0.02);
  const ticks = await ours.locator('.chart-panel', { hasText: 'Dropped %' }).locator('.chart-tick').allTextContents();
  expect(`the log scale ruled at powers of ten, got ${ticks.join(' ')}`, ['0.01%', '0.1%', '1%'].every((one) => ticks.includes(one)));
  await page.screenshot({ path: `${out}/charts-4-log.png` });

  // Full screen: the same controls, changing the chart there; its panels take the room.
  await ours.locator('.chart-full-enter').click();
  await page.waitForFunction(() => document.fullscreenElement?.classList.contains('chart-full') === true);
  const full = page.locator('.chart-full[data-full]');
  await full.getByRole('radio', { name: 'Bars', exact: true }).click();
  await full.getByLabel('Log scale').uncheck();
  await page.waitForFunction(() => document.querySelectorAll('.chart-full[data-full] svg[data-kind="bars"][data-scale="linear"]').length === 3);
  const fullTallest = await barsHold(page, 'in full screen');
  expect(`the bars in full screen taller than among the words, ${fullTallest} against ${tallest}`, fullTallest > tallest * 1.4);
  const fullBox = await full.evaluate((one) => one.getBoundingClientRect().height);
  expect(`full screen the window's height, got ${fullBox}`, near(fullBox, 860, 2));
  await page.screenshot({ path: `${out}/charts-5-full.png` });
  await full.getByRole('button', { name: 'Exit full screen' }).click();
  await page.waitForFunction(() => document.fullscreenElement === null);

  // Table puts the table back; Chart again draws it as it was left, and so does the page read again.
  await back.click();
  await table.waitFor();
  await table.hover();
  await toggle.click();
  await ours.locator('.chart-view').waitFor();
  expect('the chart drawn again as bars, as it was left', (await kind(page, 'Bars').getAttribute('aria-checked')) === 'true');
  await kind(page, 'Lines').click();
  await page.reload();
  await page.locator('.panes').waitFor();
  await ours.locator('.chart-view svg[data-kind="lines"]').first().waitFor();
  const post = JSON.parse((await cli('page', 'show', TITLE, '--json')).stdout);
  expect('nothing of the chart written into the topic', JSON.stringify(post).includes(TABLE.split('\n')[2]) && !JSON.stringify(post).includes('chart'));
  await page.screenshot({ path: `${out}/charts-6-again.png` });

  // A phone: the chart, kept, fits the screen.
  const phone = await browser.newContext({ storageState: await context.storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  await asReader(phone);
  const small = await phone.newPage();
  await signIn(small);
  const smallTopic = await openTopic(small, true);
  await smallTopic.locator('.chart-view svg[data-kind="lines"]').first().waitFor();
  const fold = small.getByRole('button', { name: 'Collapse the side panel', exact: true });
  if (await fold.count()) await fold.first().tap();
  await sideSettled(small);
  const fits = await small.evaluate(() => {
    const view = document.querySelector('.topic-post .chart-view').getBoundingClientRect();
    const svgs = [...document.querySelectorAll('.topic-post .chart-plot svg')].map((one) => one.getBoundingClientRect());
    const back = document.querySelector('.topic-post .table-charted > .chart-toggle').getBoundingClientRect();
    return { left: view.left, right: view.right, top: view.top, width: window.innerWidth, wide: document.documentElement.scrollWidth, svgs: svgs.map((one) => [one.left, one.right]), back: { bottom: back.bottom, right: back.right } };
  });
  expect(`the chart inside a phone's screen, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width + 0.5 && fits.wide <= fits.width && fits.svgs.every(([left, right]) => left >= 0 && right <= fits.width + 0.5));
  // On a phone Table stands over the chart's top right, and the chart has the column's whole width.
  expect(`Table over the chart's top right on a phone, got ${JSON.stringify(fits)}`, fits.back.bottom <= fits.top + 0.5 && Math.abs(fits.back.right - fits.right) <= 1 && fits.right - fits.left >= fits.width - 48);
  await smallTopic.locator('.chart-view').scrollIntoViewIfNeeded();
  await small.screenshot({ path: `${out}/charts-7-phone.png` });
  await phone.close();

  // ── A document being written: its table drawn as it is read, with Chart ──
  reading = false;
  await page.goto(`${url}/shop/repo/docs/numbers.md`);
  const drawnTable = page.locator('.writer .ProseMirror .writer-drawn[data-drawn="table"]');
  await drawnTable.locator('table.prose-table').waitFor();
  await drawnTable.hover();
  const under = drawnTable.getByRole('button', { name: 'Chart', exact: true });
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.writer .writer-drawn .chart-toggle')).opacity === '1');
  await under.click();
  await drawnTable.locator('.chart-view svg[data-kind="bars"]').waitFor();
  const crates = await marksOf(page, 'Crates', 'path.chart-bar');
  expect(`a bar for each aisle, as tall as its crates, got ${JSON.stringify(crates)}`, crates?.length === 3 && near(crates[0].height / crates[1].height, 12 / 30, 0.02) && near(crates[2].height / crates[1].height, 6 / 30, 0.02));
  expect("the table's text kept as it is, out of sight while it is drawn", (await page.locator('.writer .ProseMirror pre.writer-table').textContent()).includes('| South | 30 |'));
  await page.screenshot({ path: `${out}/charts-8-document.png` });
  expect('nothing of the chart written into the document', (await readFile(join(docs, 'numbers.md'), 'utf8')) === DOCUMENT);

  // ── A project's table: the Chart line of the Tools panel, a bar per choice ───
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Stock', exact: true }).first().click();
  await page.getByRole('heading', { name: 'Shop stock', level: 1 }).waitFor();
  await page.locator('.view .split > .view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true }).click();
  const tools = page.locator('.table-with > .table-tools[data-rest]');
  await tools.waitFor();
  await tools.locator('.table-detail[data-line="chart"]').click();
  await tools.locator('.chart-view svg[data-kind="bars"]').waitFor();
  const labels = await tools.locator('.chart-label').allTextContents();
  expect(`a place for each choice in the order the table declares them, got ${labels.join(' ')}`, labels.join(' ') === 'todo doing done');
  const counts = await marksOf(page, 'Rows', 'path.chart-bar');
  expect(`a bar per choice as tall as how many stand there (1, 3, 1), got ${JSON.stringify(counts)}`, counts?.length === 3 && near(counts[0].height * 3, counts[1].height, 2) && near(counts[2].height, counts[0].height, 0.5));
  expect('the rows counted, by the reader', await tools.getByLabel('Count rows').isChecked());
  await page.screenshot({ path: `${out}/charts-9-table.png` });
  // A row changed beside it is a bar changed: Boxes is doing now, so four stand there.
  await cli('record', 'set', 'shop-stock-4', 'status=doing');
  await page.waitForFunction(() => [...document.querySelectorAll('.table-tools .chart-bar')].map((one) => one.dataset.value).join(' ') === '1 4');
  await page.screenshot({ path: `${out}/charts-10-changed.png` });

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
console.log(`a table was seen as a chart in a topic, a document and a project's Tools panel; pictures are in ${out}`);
