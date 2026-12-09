// A table filled by a pipeline whose contract says its views (`[[views]]`, card 1097): the rest rates a train's
// resting-rate check measured, a row a figure, as `rest.measured` says them. Held here, by what the page shows and by
// the boxes:
//
//   - the table opens at the view its contract says first, By train, a band for each train holding its figures, the
//     newest first, as its sort by date, newest first, says (card 1195);
//   - Over time, its chart laid out by the contract, draws a line for each thing measured (`what`), each line
//     joining every point of its own along the time and passing over the others' between them: before, a line
//     coloured by a column was broken at every row of another, so rows of three things along a time drew no line;
//   - the legend says each, and at a phone's width both views are inside the screen, nothing over anything.
//
//   DAEMON=../target/debug/factory node scripts/chartlines.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs. Several may be run at once, each with a folder of its own
// under `out-dir`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `chartlines-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

/** The rest rates' contract as the resting-rate check's figures are kept, with the views it is first looked at by. */
const FIELDS = [['title', 'text'], ['train', 'text'], ['commit', 'text'], ['date', 'date'], ['page', 'text'], ['ms_a_minute', 'number'], ['wakes_a_minute', 'number'], ['budget_ms', 'number']];
const CONTRACT = `name = "Rest rates"
fills = "rest-rates"

[source]
kind = "event"
topic = "rest.measured"

[sync]
when = "each"
history = true

${FIELDS.map(([name, kind]) => `[[fields]]\nfrom = "${name}"\nto = "${name}"\nkind = "${kind}"\n`).join('\n')}
[[fields]]
from = "what"
to = "what"
kind = "choice"
of = ["daemon", "daemon with a page", "page"]

[[views]]
name = "By train"
sort = "date"
down = true
group = "train"

[[views]]
name = "Over time"
layout = "chart"
chart = { kind = "lines", x = "date", y = ["ms_a_minute"], colour = "what" }
`;

/** Four trains, each measured once: the daemon alone, with a page open, and two pages, as restmeasures.py says them. */
const TRAINS = ['t130', 't131', 't132', 't133'];
const FIGURES = TRAINS.flatMap((train, nth) => {
  const date = `2026-12-0${4 + nth}T21:${10 + nth}:00+01:00`;
  const base = { train, commit: `abc${nth}def`, date };
  return [
    { ...base, title: `${train}: the daemon, no page open`, what: 'daemon', ms_a_minute: 40 + nth * 3, wakes_a_minute: 60, budget_ms: 120 },
    { ...base, title: `${train}: the daemon, a page open`, what: 'daemon with a page', ms_a_minute: 90 - nth * 5, wakes_a_minute: 80, budget_ms: 200 },
    { ...base, title: `${train}: a board's table`, what: 'page', page: "Board's table", ms_a_minute: 150 + (nth % 2) * 20, budget_ms: 400 },
    { ...base, title: `${train}: Pages page`, what: 'page', page: 'Pages', ms_a_minute: 130 + nth * 4, budget_ms: 400 },
  ];
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that nothing here reads or writes what a factory
// already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const contract = join(home, 'rest-rates.toml');
  await writeFile(contract, CONTRACT);
  await cli('pipeline', 'set', 'shop', contract);
  // What says the figures holds only that: a key that may say `rest.measured` and nothing else.
  const key = JSON.parse((await cli('key', 'rest', '--scope', 'emit:rest.measured', '--json')).stdout).token;
  for (const figure of FIGURES) {
    const answer = await fetch(`${url}/api/emit/rest.measured?from=restmeasures`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(figure) });
    if (!answer.ok) throw new Error(`rest.measured was refused: ${answer.status} ${await answer.text()}`);
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  const opened = async (context, touch = false) => {
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      const signIn = page.getByRole('button', { name: 'Sign in', exact: true }).last();
      await (touch ? signIn.tap() : signIn.click());
    }
    await page.locator('.panes').waitFor();
    return page;
  };
  /** Opens the project's Rest rates from the side panel. */
  const show = async (page, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    if (touch) await press(page.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(resources);
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await press(twist);
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name: 'Rest rates', exact: true }).first());
    await page.getByRole('heading', { name: 'Rest rates', level: 1 }).waitFor();
  };
  const chart = (page) => page.locator('.table-main .chart-layout');
  /** The heads of the bands drawn, each its words. */
  const bands = (page) =>
    page.locator('table.grid tr.grid-gathered .bands-head').evaluateAll((all) => all.map((one) => [...one.children].filter((part) => !part.matches('.bands-fold')).map((part) => part.textContent.trim()).join(' ')));
  /** Of each line drawn, its series, the points of it and the places its line goes on to after its first. */
  const lines = (page) =>
    chart(page).locator('g[data-series]').evaluateAll((all) =>
      all.map((one) => ({ series: one.getAttribute('data-series'), points: one.querySelectorAll('.chart-mark').length, joins: ((one.querySelector('.chart-line')?.getAttribute('d') ?? '').match(/L/g) ?? []).length })),
    );
  /** The table opened at its first view, gathered by train, then Over time: each line joining all its points. */
  const looked = async (page, width, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    const first = page.locator('.view-tab[aria-selected="true"]');
    await first.waitFor();
    expect(`the table to open at By train, got ${await first.innerText()}`, /By train/.test(await first.innerText()));
    await page.waitForFunction((many) => document.querySelectorAll('table.grid tr.grid-gathered').length === many, TRAINS.length);
    const heads = await bands(page);
    // By train is sorted by date, newest first, and a text's bands follow the view's sort (card 1195): the latest train first.
    const newest = [...TRAINS].reverse();
    expect(`a band for each train holding its four figures, the newest first, got ${JSON.stringify(heads)}`, JSON.stringify(heads) === JSON.stringify(newest.map((train) => `${train} 4`)));
    if (width > 400) await page.screenshot({ path: `${out}/chartlines-${width}-1-by-train.png` });
    else await page.screenshot({ path: `${out}/chartlines-${width}-1-by-train.png`, fullPage: true });
    await press(page.getByRole('tab', { name: /Over time/ }));
    await chart(page).locator('.chart-legend[aria-label="Coloured by What"]').waitFor();
    await page.waitForFunction(() => document.querySelectorAll('.table-main .chart-layout .chart-mark').length === 16);
    const drawn = await lines(page);
    // A choice is kept by its slug (`daemon-with-a-page`), which a series and its legend are known by.
    const want = [['daemon', 4], ['daemon-with-a-page', 4], ['page', 8]];
    expect(
      `a line for each thing measured, each joining all its points, got ${JSON.stringify(drawn)}`,
      JSON.stringify(drawn.map((one) => [one.series, one.points, one.joins])) === JSON.stringify(want.map(([series, points]) => [series, points, points - 1])),
    );
    const legend = await chart(page).locator('.chart-legend li:not(.chart-legend-head)').allTextContents();
    expect(`the legend to name each, got ${JSON.stringify(legend)}`, legend.map((one) => one.trim()).join(',') === 'daemon,daemon-with-a-page,page');
    const crowded = await pageCrowded(page, '.table-main .chart-layout');
    expect(`nothing of the chart over anything else or past the window at ${width}: ${crowded.join('; ')}`, crowded.length === 0);
    const fits = await page.evaluate(() => ({ wide: document.documentElement.scrollWidth, width: window.innerWidth }));
    expect(`the page inside the screen at ${width}, got ${JSON.stringify(fits)}`, fits.wide <= fits.width);
    await page.screenshot({ path: `${out}/chartlines-${width}-2-over-time.png` });
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context);
  await show(page);
  await looked(page, 1280);
  await context.close();

  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, true);
  await show(small, true);
  await sideSettled(small);
  await small.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await looked(small, 390, true);
  await phone.close();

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
console.log(`chartlines: a pipeline's table opens gathered by train as its contract says, and Over time draws a line for each thing measured joining all its points, at 1280 and 390; pictures are in ${out}`);
