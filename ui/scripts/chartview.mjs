// A view laid out as a chart (`views/chartlayout.tsx`, `views/chartpart.tsx`,
// `chartviews.ts`, `charttime.ts`), as Notion's chart views are.
//
//   DAEMON=../target/debug/factory node scripts/chartview.mjs [out-dir]
//
// A project has a table of builds, as the insights blueprint keeps one: a
// day, the time of day it began written beside it (`6:00:00 PM CET`), how
// many seconds it took, its kind and its result, with two views everybody
// sees. Held here, by what the page shows and by the boxes:
//
//   - from Details, the second view laid out as a Chart under Layout: the
//     reader's draft, drawn as points over its dates at once; the time of
//     day chosen as Began, Seconds up the y axis and the points coloured by
//     Result, in the same part;
//   - its x axis ruled in times a person reads (an hour, a day), every row a
//     point, each placed by its day and time: the leftmost the earliest, the
//     highest the slowest;
//   - the legend headed Result, a line for passed and failed, each its
//     colour, the two colours not the page's orange accent;
//   - pointing at the slowest point says its row: its title, when it began,
//     its seconds and its result; pressing it opens the row;
//   - saved for everyone, the view is kept with what it draws, and is a
//     chart after the page is read again; the other view is still a table;
//   - at a phone's width the chart inside the screen, nothing over anything;
//   - a table of more rows than a page reads whole (`ROWS`, 5,100 where
//     nothing is said), with a chart view its blueprint declares: read a
//     window at a time and never whole, at most 2,000 points drawn, and
//     the chart saying it was drawn from the most recent 2,000 of them.
//
// The environment variables are those of walkthrough.mjs. Several may be
// run at once, each with a folder of its own under `out-dir`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const ROWS = Number(process.env.ROWS ?? 5_100);
const own = `chartview-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'builds',
  description: 'A table of builds as a script keeps them, and a large table of runs with a chart of its own.',
  holds: ['projects'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, date: { type: 'date' }, began: { type: 'text' }, seconds: { type: 'number' }, kind: { type: 'choice', of: ['build', 'check', 'install'] }, result: { type: 'choice', of: ['passed', 'failed'] } },
        views: { all: { kind: 'table' }, timed: { kind: 'table' } },
      },
    },
    {
      key: 'runs',
      do: 'collection.ensure',
      with: {
        name: 'runs',
        fields: { title: { type: 'text', required: true }, date: { type: 'date' }, seconds: { type: 'number' } },
        views: { charted: { kind: 'chart', chart: { kind: 'scatter', x: 'date', y: ['seconds'] } }, all: { kind: 'table' } },
      },
    },
  ],
});

/** The builds: three days of them, at times of day written as the insights blueprint writes them. */
const BUILDS = [];
const KINDS = ['build', 'check', 'install'];
for (let day = 0; day < 3; day += 1) {
  for (let nth = 0; nth < 8; nth += 1) {
    const hour = 9 + nth;
    BUILDS.push({
      title: `${KINDS[nth % 3]} ${day * 8 + nth + 1}`,
      date: `2026-11-${22 + day}`,
      began: `${hour % 12 === 0 ? 12 : hour % 12}:${String((nth * 7) % 60).padStart(2, '0')}:00 ${hour < 12 ? 'AM' : 'PM'} CET`,
      seconds: 60 + ((day * 8 + nth) * 37) % 300,
      kind: KINDS[nth % 3],
      result: nth % 4 === 3 ? 'failed' : 'passed',
    });
  }
}
// The slowest of them, in the middle: the highest point.
BUILDS.push({ title: 'check slowest', date: '2026-11-23', began: '6:00:00 PM CET', seconds: 900, kind: 'check', result: 'failed' });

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

let failure = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'builds', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const send = (path, body) =>
    fetch(`${url}/api${path}`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(body) }).then(async (answer) => {
      if (!answer.ok) throw new Error(`${path} was refused: ${answer.status} ${await answer.text()}`);
      return answer.json();
    });
  const fill = async (count, one) => {
    let next = 0;
    await Promise.all(
      Array.from({ length: 16 }, async () => {
        while (next < count) await one(next++);
      }),
    );
  };
  for (const fields of BUILDS) await send('/collections/shop/builds/records', { fields });
  // The runs: a day each so many, so that the most recent are the last made.
  const dayOf = (nth) => new Date(Date.UTC(2020, 0, 1) + Math.floor(nth / 4) * 86_400_000).toISOString().slice(0, 10);
  await fill(ROWS, (nth) => send('/collections/shop/runs/records', { fields: { title: `Run ${nth + 1}`, date: dayOf(nth), seconds: (nth * 37) % 1000 } }));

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
  /** What the page asked of the daemon, in order. */
  const asked = [];

  const opened = async (context, touch = false) => {
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (request) => asked.push(request.url()));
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
  /** Opens one of the project's tables from the side panel. */
  const show = async (page, name, touch = false) => {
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
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name, exact: true }).first());
  };
  const panel = (page) => page.locator('.table-with > .table-tools');
  const line = (page, at) => panel(page).locator(`.table-details .table-detail[data-line="${at}"]`);
  const shows = (page, name) => panel(page).locator('.tools-title').filter({ hasText: new RegExp(`^${name}$`) }).waitFor();
  const toolsShown = async (page) => {
    await page.locator('.view .view-head h1').first().click();
    await page.keyboard.press('Control+Shift+P');
    await page.locator('.commands-dialog').waitFor();
    await page.keyboard.type('Settings of this page');
    await page.keyboard.press('Enter');
    await page.locator('.table-with > .table-tools[data-rest]').waitFor();
  };
  const chart = (page) => page.locator('.table-main .chart-layout');
  const marks = (page) => chart(page).locator('.chart-mark');
  /** The x axis's rulings as they read. */
  const ticks = (page) => chart(page).locator('.chart-xtick').allTextContents();
  /** Each point drawn, by its box's middle. */
  const points = (page) => marks(page).evaluateAll((all) => all.map((one) => { const box = one.getBoundingClientRect(); return { x: box.left + box.width / 2, y: box.top + box.height / 2 }; }));
  /** Points at the point and what is then said of it. */
  const pointAt = async (page, point) => {
    await page.mouse.move(point.x, point.y);
    const tip = chart(page).locator('.chart-tip');
    await tip.waitFor();
    return (await tip.innerText()).replace(/\s+/g, ' ').trim();
  };
  /** What an object says, whatever order its keys were written in. */
  const sorted = (said) => JSON.stringify(Object.fromEntries(Object.entries(said ?? {}).sort(([a], [b]) => a.localeCompare(b))));
  const views = async () => (await (await fetch(`${url}/api/collections/shop/builds/views`, { headers: { authorization: `Bearer ${key}` } })).json()).views;

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context);
  await show(page, 'Builds');
  await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  await page.getByRole('tab', { name: /Timed/ }).click();
  await page.locator('.table-main table.grid tbody tr[data-row]').first().waitFor();

  // ---- from Details: laid out as a chart, the reader's draft, set up in the Layout part
  await toolsShown(page);
  await line(page, 'layout').click();
  await shows(page, 'Layout');
  await panel(page).getByRole('radio', { name: 'Chart', exact: true }).click();
  await chart(page).waitFor();
  await page.locator('.view-drafted').waitFor();
  // Its first guess: points of Seconds over the dates, coloured by the first choice.
  await marks(page).first().waitFor();
  const settings = panel(page).locator('.chart-settings');
  expect('Scatter chosen at first', (await settings.getByRole('radio', { name: 'Scatter', exact: true }).getAttribute('aria-checked')) === 'true');
  expect(`the x axis Date at first, got ${await settings.getByLabel('X axis').inputValue()}`, (await settings.getByLabel('X axis').inputValue()) === 'date');
  await settings.getByLabel('Time of day').selectOption('began');
  await page.waitForFunction(() => [...document.querySelectorAll('.table-main .chart-layout .chart-xtick')].some((one) => /(AM|PM)$/.test(one.textContent ?? '')), null, { timeout: 15_000 }).catch(async () => expect(`hours among the rulings once the time of day is read, got ${(await ticks(page)).join(', ')}`, false));
  await settings.getByLabel('Colour by').selectOption('result');
  await chart(page).locator('.chart-legend[aria-label="Coloured by Result"]').waitFor();
  expect('Seconds up the y axis', (await settings.getByRole('button', { name: 'Seconds', exact: true }).getAttribute('aria-pressed')) === 'true');
  // The chart takes the page's height down to its foot (the owner, 2026-12-03), not a fixed share of the window.
  const reach = await page.evaluate(() => {
    const plot = document.querySelector('.table-main .chart-layout .chart-plot').getBoundingClientRect();
    const view = document.querySelector('.table-main .chart-layout').getBoundingClientRect();
    return { plot: Math.round(plot.bottom), page: Math.round(view.bottom), height: Math.round(plot.height) };
  });
  expect(`the chart down to the page's foot, got ${JSON.stringify(reach)}`, reach.page - reach.plot <= 48 && reach.height >= 260);
  await page.screenshot({ path: `${out}/chartview-1-made.png` });

  // ---- the x axis ruled in times, every row a point placed by its time
  const said = await ticks(page);
  expect(`the rulings to read as times (an hour, a day), got ${said.join(', ')}`, said.length >= 3 && said.every((one) => /^(\d{1,2}(:\d{2})? (AM|PM)|[A-Z][a-z]{2} \d{1,2})$/.test(one)) && said.some((one) => /^[A-Z][a-z]{2} \d{1,2}$/.test(one)) && said.some((one) => /(AM|PM)$/.test(one)));
  expect(`a point for each of ${BUILDS.length} builds, got ${await marks(page).count()}`, (await marks(page).count()) === BUILDS.length);
  const all = await points(page);
  const leftmost = all.reduce((a, b) => (b.x < a.x ? b : a));
  const highest = all.reduce((a, b) => (b.y < a.y ? b : a));
  const first = await pointAt(page, leftmost);
  expect(`the leftmost point the earliest build, Nov 22 at 9 AM, got ${first}`, first.includes('Nov 22, 2026, 9:00 AM'));

  // ---- the legend: Result, passed and failed, each its colour, not the accent
  const legend = await chart(page).locator('.chart-legend li:not(.chart-legend-head)').evaluateAll((all) => all.map((one) => ({ name: one.textContent.trim(), colour: getComputedStyle(one.querySelector('.chart-point')).fill })));
  const accent = await page.evaluate(() => { const probe = document.createElement('span'); probe.style.color = 'var(--accent)'; document.body.append(probe); const got = getComputedStyle(probe).color; probe.remove(); return got; });
  expect(`a legend line for passed and failed, got ${JSON.stringify(legend)}`, legend.map((one) => one.name).join(',') === 'passed,failed');
  expect(`each its own colour, neither the accent ${accent}, got ${JSON.stringify(legend)}`, legend[0].colour !== legend[1].colour && legend.every((one) => one.colour !== accent));

  // ---- pointing at the slowest says its row; pressing it opens the row
  const tip = await pointAt(page, highest);
  expect(`pointing at the slowest point to say its row, got ${tip}`, tip.startsWith('check slowest') && tip.includes('Nov 23, 2026, 6:00 PM') && tip.includes('900') && tip.includes('Result') && tip.includes('failed'));
  const tipBox = await chart(page).locator('.chart-tip').boundingBox();
  expect(`the tip inside the window, got ${JSON.stringify(tipBox)}`, tipBox.x >= 0 && tipBox.x + tipBox.width <= 1280);
  await page.screenshot({ path: `${out}/chartview-2-pointed.png` });
  await page.mouse.click(highest.x, highest.y);
  await page.locator('.drawer .drawer-head h2').filter({ hasText: 'check slowest' }).waitFor();
  await page.screenshot({ path: `${out}/chartview-3-opened.png` });
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ---- saved for everyone: kept with the view, a chart after the page is read again
  await page.getByRole('button', { name: 'Save for everyone' }).click();
  await page.locator('.view-drafted').waitFor({ state: 'detached' });
  const timed = (await views()).find((one) => one.name === 'timed');
  expect(`the view kept as a chart with what it draws, got ${JSON.stringify(timed)}`, timed?.kind === 'chart' && sorted(timed.chart) === sorted({ kind: 'scatter', x: 'date', time: 'began', y: ['seconds'], colour: 'result' }));
  await page.reload();
  await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  await chart(page).locator('.chart-legend[aria-label="Coloured by Result"]').waitFor();
  expect('every point drawn again', (await marks(page).count()) === BUILDS.length);
  expect('no draft after the page is read again', (await page.locator('.view-drafted').count()) === 0);
  await page.getByRole('tab', { name: /All/ }).click();
  await page.locator('.table-main table.grid tbody tr[data-row]').first().waitFor();
  expect('the other view still a table', (await chart(page).count()) === 0);
  await page.screenshot({ path: `${out}/chartview-4-kept.png` });

  // ---- a table too large to read whole: its latest 2,000 drawn, and said so
  let from = asked.length;
  await show(page, 'Runs');
  await page.getByRole('heading', { name: 'Shop runs', level: 1 }).waitFor();
  await page.getByRole('tab', { name: /Charted/ }).click();
  const capped = chart(page).locator('.chart-capped');
  await capped.waitFor({ timeout: 30_000 });
  const note = (await capped.innerText()).replace(/\s+/g, ' ');
  expect(`the chart to say it was drawn from the most recent 2,000, got ${note}`, note.includes(`Drawn from the 2,000 most recent of ${ROWS.toLocaleString('en-US')} runs by Date`));
  await page.waitForFunction(() => document.querySelectorAll('.table-main .chart-layout .chart-mark').length === 2000, null, { timeout: 30_000 }).catch(async () => expect(`2,000 points, got ${await marks(page).count()}`, false));
  const windows = asked.slice(from).filter((one) => /\/api\/collections\/shop\/runs\/rows\?/.test(one)).map((one) => new URL(one).searchParams);
  const whole = asked.slice(from).filter((one) => /\/api\/collections\/shop\/runs\/records(\?|$)/.test(one));
  expect(`the runs never read whole, got ${whole.length}`, whole.length === 0);
  expect(`windows of at most 200, latest first by date, got ${windows.map((one) => one.toString()).join(' | ')}`, windows.length >= 10 && windows.every((one) => Number(one.get('limit')) <= 200) && windows.some((one) => one.get('sort') === 'date' && one.get('down') === '1'));
  const lastSaid = await pointAt(page, (await points(page)).reduce((a, b) => (b.x > a.x ? b : a)));
  // Four a day, the latest day's four the last made.
  expect(`the rightmost point one of the latest runs, got ${lastSaid}`, Number(/^Run (\d+)/.exec(lastSaid)?.[1] ?? 0) > ROWS - 4);
  await page.screenshot({ path: `${out}/chartview-5-capped.png` });
  await context.close();

  // ---- a phone's width: the chart inside the screen
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, true);
  await show(small, 'Builds', true);
  await small.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  await sideSettled(small);
  await small.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await small.getByRole('tab', { name: /Timed/ }).tap();
  await chart(small).locator('.chart-legend').waitFor();
  await marks(small).first().waitFor();
  const fits = await small.evaluate(() => {
    const box = document.querySelector('.table-main .chart-layout .chart-plot svg').getBoundingClientRect();
    return { left: box.left, right: box.right, width: window.innerWidth, wide: document.documentElement.scrollWidth };
  });
  expect(`the chart inside the screen on a phone, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width + 0.5 && fits.wide <= fits.width);
  const crowded = await pageCrowded(small, '.table-main .chart-layout');
  expect(`nothing of the chart over anything else or past the window on a phone: ${crowded.join('; ')}`, crowded.length === 0);
  await small.screenshot({ path: `${out}/chartview-6-phone.png` });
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
console.log(`a view laid out as a chart over time from Details, coloured by a column, said and opened by its points, saved for everyone, on a phone; a large table's chart capped and said so; pictures are in ${out}`);
