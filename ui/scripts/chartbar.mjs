// A chart's bar (card 990: `views/chartbar.tsx`, `chartcommands.ts`,
// `chartsaved.ts`), on the table of builds `chartzoom.mjs` draws.
//
//   DAEMON=../target/debug/factory node scripts/chartbar.mjs [out-dir]
//
// Held here, by what the page shows and by the boxes:
//
//   - the bar is shown while the pointer is over the chart, at its top
//     centre, over no point, and not otherwise; the keyboard reaches it,
//     which shows it too; each button's tooltip says its keys;
//   - Zoom in zooms both axes, Zoom out back to none, Reset ends it; with
//     the x axis alone chosen, Zoom in zooms x alone; with the y axis alone
//     (its key, `y`, on the plot), the zoom key `=` zooms y alone, and `0`
//     ends it;
//   - Drag to pan (`p`): a drag moves a zoomed chart, the point under the
//     pointer following it;
//   - Drag to choose points (`s`): a box chooses the points in it, said in
//     the head, the rest faint; Copy as CSV copies those alone, Escape lets
//     them go, and copied again it is every point in range;
//   - the log scale kept with the view's draft, and back;
//   - a series hidden by its legend's button and shown again from the
//     bar's Series menu;
//   - saved as a picture (PNG) and a drawing (SVG), named by the chart, the
//     drawing with the page's colours written on it;
//   - full screen by its key, the chart as tall as the screen, Escape out;
//   - at a phone's width the bar folded to the zooms and More, inside the
//     screen, the menu inside it too, nothing over anything.
//
// The environment variables are those of walkthrough.mjs. Run it with
// `SCHEME=light` too.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 990) a chart's bar on the table of builds `chartzoom.mjs` draws: shown
// with the pointer over the chart and not away, at its top centre (within 2 px)
// over no point nor the plot, reached by Shift+Tab from the plot (shown then
// too), Zoom in's tooltip `Zoom in (+)` and the log scale's `(Shift+L)`; Zoom
// in zooms both axes (fewer points), Zoom out puts both back, the x axis alone
// and Zoom in zooms Date alone, Reset puts it back; on the plot `y` then `=`
// zooms Y alone, `0` ends it, `b` both; `p` makes a drag pan, the point under
// the pointer following it 100 px (within 3), no box drawn; Copy gives the
// heads `Name,Date,Seconds (passed),Seconds (failed)` and a line a point in
// range; `s` makes a box choose points, the head saying `N chosen`, the rest
// under half opacity, nothing zoomed, Copy giving those alone, Escape letting
// them go and Copy then giving all 24; the log scale drawn and in the view's
// draft (`log: true`), and back; `failed` hidden by its legend button (only the
// passed points drawn), unchecked in the bar's Series menu, shown again from
// it; a PNG and an SVG saved, named `Seconds.png`/`.svg`, the SVG with no
// classes and the theme's colours written on it; `f` puts it in full screen,
// taller, Escape out; no fading where less motion is asked for; at 390 px the
// bar folded to Zoom in, Zoom out, Reset and More, then the view's Filter and
// Search (card 1060), shown with nothing hovering, it and its menu inside the
// screen, nothing over anything (`chartbar-*-<scheme>.png`). Run it with
// `SCHEME=light` too.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `chartbar-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const TABLES = blueprint({
  name: 'builds',
  description: 'A table of builds as a script keeps them, seen as charts three ways.',
  holds: ['projects'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, date: { type: 'date' }, began: { type: 'text' }, seconds: { type: 'number' }, kind: { type: 'choice', of: ['build', 'check', 'install'] }, result: { type: 'choice', of: ['passed', 'failed'] } },
        views: {
          over: { kind: 'chart', chart: { kind: 'scatter', x: 'date', time: 'began', y: ['seconds'], colour: 'result' } },
          kinds: { kind: 'chart', chart: { kind: 'bars', x: 'kind', count: true } },
          lines: { kind: 'chart', chart: { kind: 'lines', x: 'date', time: 'began', y: ['seconds'] } },
          all: { kind: 'table' },
        },
      },
    },
  ],
});

/** Three days of builds, eight a day, their seconds spread from a few to nine hundred. */
const BUILDS = [];
const KINDS = ['build', 'check', 'install'];
for (let day = 0; day < 3; day += 1) {
  for (let nth = 0; nth < 8; nth += 1) {
    const hour = 9 + nth;
    const at = day * 8 + nth;
    BUILDS.push({
      title: `${KINDS[at % 3]} ${at + 1}`,
      date: `2026-11-${22 + day}`,
      began: `${hour % 12 === 0 ? 12 : hour % 12}:${String((nth * 7) % 60).padStart(2, '0')}:00 ${hour < 12 ? 'AM' : 'PM'} CET`,
      seconds: [3, 40, 75, 90, 110, 130, 150, 180, 240, 400, 650, 900][(at * 5) % 12],
      kind: KINDS[at % 3],
      result: nth % 4 === 3 ? 'failed' : 'passed',
    });
  }
}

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
  await cli('apply', 'builds', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const send = (path, body) =>
    fetch(`${url}/api${path}`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(body) }).then(async (answer) => {
      if (!answer.ok) throw new Error(`${path} was refused: ${answer.status} ${await answer.text()}`);
      return answer.json();
    });
  for (const fields of BUILDS) await send('/collections/shop/builds/records', { fields });
  const views = async () => (await (await fetch(`${url}/api/collections/shop/builds/views`, { headers: { authorization: `Bearer ${key}` } })).json());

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
  const until = (page, test, arg, what) => page.waitForFunction(test, arg, { timeout: 15_000 }).catch(() => expect(what, false));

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
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name: 'Builds', exact: true }).first());
    await page.getByRole('heading', { name: 'Builds', level: 1 }).waitFor();
  };
  const chart = (page) => page.locator('.table-main .chart-layout');
  const plot = (page) => chart(page).locator('.chart-plot');
  const tip = (page) => chart(page).locator('.chart-tip');
  const head = (page) => chart(page).locator('.chart-held');
  /** The y axis's rulings as they read, from its foot up. */
  const yTicks = (page) => chart(page).locator('.chart-tick:not(.chart-xtick):not(.chart-label)').allTextContents();
  /** The plot's box in the window: where its rulings run. */
  const area = (page) =>
    chart(page).evaluate((root) => {
      const boxes = [...root.querySelectorAll('line.chart-grid, line.chart-base')].map((one) => one.getBoundingClientRect());
      const left = Math.min(...boxes.map((one) => one.left));
      const right = Math.max(...boxes.map((one) => one.right));
      const top = Math.min(...boxes.map((one) => one.top));
      const bottom = Math.max(...boxes.map((one) => one.bottom));
      return { left, right, top, bottom, width: right - left, height: bottom - top };
    });
  /** Each point drawn, by its box's middle, and whether it is on the plot. */
  const points = (page) =>
    chart(page).evaluate((root) => {
      const boxes = [...root.querySelectorAll('line.chart-grid, line.chart-base')].map((one) => one.getBoundingClientRect());
      const [top, bottom] = [Math.min(...boxes.map((one) => one.top)), Math.max(...boxes.map((one) => one.bottom))];
      const [left, right] = [Math.min(...boxes.map((one) => one.left)), Math.max(...boxes.map((one) => one.right))];
      return [...root.querySelectorAll('.chart-mark')].map((one) => {
        const box = one.getBoundingClientRect();
        const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
        return { x, y, on: x >= left - 1 && x <= right + 1 && y >= top - 1 && y <= bottom + 1 };
      });
    });
  /** A place over the plot at least `far` from every point. */
  const emptyAt = async (page, far) => {
    const box = await area(page);
    const all = await points(page);
    for (let fy = 0.1; fy < 0.95; fy += 0.05) {
      for (let fx = 0.05; fx < 0.95; fx += 0.03) {
        const at = { x: box.left + box.width * fx, y: box.top + box.height * fy };
        if (all.every((one) => Math.hypot(one.x - at.x, one.y - at.y) >= far)) return at;
      }
    }
    throw new Error('expected a place of the plot with no point near it');
  };
  const said = async (page) => (await tip(page).innerText()).replace(/\s+/g, ' ').trim();
  const gone = (page, what) => tip(page).waitFor({ state: 'detached', timeout: 5000 }).catch(() => expect(what, false));
  const view = async (page, name) => {
    await page.getByRole('tab', { name: new RegExp(`^${name}`) }).click();
    await chart(page).locator('.chart-tick').first().waitFor();
  };
  const drag = async (page, from, to) => {
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move((from.x + to.x) / 2, (from.y + to.y) / 2, { steps: 4 });
    await page.mouse.move(to.x, to.y, { steps: 4 });
    await chart(page).locator('.chart-zoom-box').waitFor();
    await page.mouse.up();
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme, acceptDownloads: true });
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url });
  const page = await opened(context);
  await show(page);
  await view(page, 'Over');
  await until(page, (count) => document.querySelectorAll('.table-main .chart-layout .chart-mark').length === count, BUILDS.length, `a point for each of ${BUILDS.length} builds`);
  const bar = (page) => chart(page).locator('.chart-tools');
  const tool = (page, name) => bar(page).getByRole('button', { name, exact: true });
  const shown = (page) => bar(page).evaluate((one) => Number(getComputedStyle(one).opacity));
  const zoomed = (page) => plot(page).locator('xpath=self::*[@data-zoomed]');
  const xTicks = (page) => chart(page).locator('.chart-xtick').allTextContents();
  const inner = async () => (await points(page)).filter((one) => one.on).length;
  const whole = await inner();
  const yWhole = await yTicks(page);
  const xWhole = await xTicks(page);
  const pasted = () => page.evaluate(() => navigator.clipboard.readText());
  const reset = async () => {
    await tool(page, 'Reset').click();
    await zoomed(page).waitFor({ state: 'detached' });
  };

  // ---- the bar: shown over the chart at its top centre, over no point; not otherwise; reached by the keyboard
  await page.mouse.move(5, 5);
  await until(page, () => Number(getComputedStyle(document.querySelector('.table-main .chart-layout .chart-tools')).opacity) === 0, null, 'the bar out of sight with the pointer away');
  let box = await area(page);
  await page.mouse.move(box.left + box.width / 2, box.top + box.height / 2);
  await until(page, () => Number(getComputedStyle(document.querySelector('.table-main .chart-layout .chart-tools')).opacity) === 1, null, 'the bar shown with the pointer over the chart');
  const where = await chart(page).evaluate((root) => {
    const tools = root.querySelector('.chart-tools').getBoundingClientRect();
    const charted = root.querySelector('.chart-charted').getBoundingClientRect();
    const marks = [...root.querySelectorAll('.chart-mark, .chart-plot')].map((one) => one.getBoundingClientRect());
    const over = marks.filter((one) => one.bottom > tools.top && one.top < tools.bottom && one.right > tools.left && one.left < tools.right).length;
    return { middle: tools.left + tools.width / 2, centre: charted.left + charted.width / 2, top: tools.top - charted.top, over };
  });
  expect(`the bar at the chart's top centre, got ${JSON.stringify(where)}`, Math.abs(where.middle - where.centre) < 2 && where.top < 4);
  expect(`the bar over no point nor the plot, got ${where.over}`, where.over === 0);
  expect(`Zoom in's tooltip to say its key, got ${await tool(page, 'Zoom in').getAttribute('title')}`, (await tool(page, 'Zoom in').getAttribute('title')) === 'Zoom in (+)');
  expect(`the log scale's tooltip to say its key, got ${await tool(page, 'Logarithmic y axis').getAttribute('title')}`, (await tool(page, 'Logarithmic y axis').getAttribute('title')) === 'Logarithmic y axis (Shift+L)');
  await page.screenshot({ path: `${out}/chartbar-1-shown-${scheme}.png` });
  await page.mouse.move(5, 5);
  await plot(page).focus();
  for (let tab = 0; tab < 12 && !(await page.evaluate(() => !!document.activeElement?.closest('.chart-tools'))); tab += 1) await page.keyboard.press('Shift+Tab');
  expect('the keyboard to reach the bar', await page.evaluate(() => !!document.activeElement?.closest('.chart-tools')));
  expect(`the bar shown where the keyboard is in it, got ${await shown(page)}`, (await shown(page)) === 1);

  // ---- Zoom in, Zoom out and Reset; the axes zoomed
  await tool(page, 'Zoom in').click();
  await zoomed(page).waitFor();
  expect(`Zoom in to zoom both axes, got ${await head(page).innerText()}`, /^Zoomed: Y .* · Date /.test(await head(page).innerText()));
  expect(`fewer points on the plot, got ${await inner()} of ${whole}`, (await inner()) < whole);
  await tool(page, 'Zoom out').click();
  await zoomed(page).waitFor({ state: 'detached' });
  expect('Zoom out to put both axes back', (await yTicks(page)).join() === yWhole.join() && (await xTicks(page)).join() === xWhole.join());
  await tool(page, 'Zoom the x axis alone').click();
  expect('the x axis alone chosen', (await tool(page, 'Zoom the x axis alone').getAttribute('aria-pressed')) === 'true');
  await tool(page, 'Zoom in').click();
  await zoomed(page).waitFor();
  expect(`Zoom in to zoom the x axis alone, got ${await head(page).innerText()}`, /^Zoomed: Date /.test(await head(page).innerText()));
  await reset();
  expect('Reset to put the x axis back', (await xTicks(page)).join() === xWhole.join());
  // By the keys, on the plot: the y axis alone, zoomed in, and back.
  await plot(page).focus();
  await page.keyboard.press('y');
  await until(page, () => document.querySelector('.table-main .chart-layout .chart-tools [data-tool="y"]')?.getAttribute('aria-pressed') === 'true', null, '`y` to choose the y axis alone');
  await page.keyboard.press('=');
  await zoomed(page).waitFor();
  expect(`= to zoom the y axis alone, got ${await head(page).innerText()}`, /^Zoomed: Y [^·]*$/.test(await head(page).innerText()));
  await page.keyboard.press('0');
  await zoomed(page).waitFor({ state: 'detached' });
  await page.keyboard.press('b');
  await until(page, () => document.querySelector('.table-main .chart-layout .chart-tools [data-tool="xy"]')?.getAttribute('aria-pressed') === 'true', null, '`b` to choose both axes');

  // ---- a drag pans, the point under the pointer following it
  await page.keyboard.press('x');
  await page.keyboard.press('=');
  await zoomed(page).waitFor();
  await page.keyboard.press('p');
  await until(page, () => document.querySelector('.table-main .chart-layout .chart-plot')?.dataset.dragging === 'pan', null, '`p` to make a drag pan');
  box = await area(page);
  const marked = await chart(page).evaluate((root) => {
    const [left, right] = (() => { const lines = [...root.querySelectorAll('line.chart-grid, line.chart-base')].map((one) => one.getBoundingClientRect()); return [Math.min(...lines.map((one) => one.left)), Math.max(...lines.map((one) => one.right))]; })();
    const all = [...root.querySelectorAll('.chart-mark')].map((one) => { const mark = one.getBoundingClientRect(); return { at: one.dataset.at, x: mark.left + mark.width / 2, y: mark.top + mark.height / 2 }; });
    return all.filter((one) => one.x > left + 150 && one.x < right - 150).sort((a, b) => a.x - b.x)[0];
  });
  const panHead = await head(page).innerText();
  await page.mouse.move(marked.x, box.top + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(marked.x + 50, box.top + box.height / 2, { steps: 4 });
  await page.mouse.move(marked.x + 100, box.top + box.height / 2, { steps: 4 });
  await page.mouse.up();
  const followed = await chart(page).evaluate((root, at) => { const mark = root.querySelector(`.chart-mark[data-at="${at}"]`).getBoundingClientRect(); return mark.left + mark.width / 2; }, marked.at);
  expect(`the point under the pointer to follow it a hundred pixels, got ${(followed - marked.x).toFixed(1)}`, Math.abs(followed - marked.x - 100) < 3);
  expect(`still zoomed along the x axis alone, got ${await head(page).innerText()}`, /^Zoomed: Date /.test(await head(page).innerText()) && (await head(page).innerText()) !== panHead);
  expect('no box drawn by a pan', (await chart(page).locator('.chart-zoom-box').count()) === 0);
  await page.screenshot({ path: `${out}/chartbar-2-panned-${scheme}.png` });

  // ---- the points in range copied as CSV
  await tool(page, 'Copy the points in range as CSV').click();
  await chart(page).locator('.chart-told').filter({ hasText: /^Copied \d+ points as CSV$/ }).waitFor();
  const ranged = (await pasted()).trim().split('\r\n');
  expect(`the heads first, got ${ranged[0]}`, ranged[0] === 'Name,Date,Seconds (passed),Seconds (failed)');
  expect(`a line for each point in range, got ${ranged.length - 1} of ${await inner()}`, ranged.length - 1 === (await inner()));
  await reset();

  // ---- a box chooses points: said in the head, the rest faint; copied alone; Escape lets them go
  await plot(page).focus();
  await page.keyboard.press('s');
  await until(page, () => document.querySelector('.table-main .chart-layout .chart-plot')?.dataset.dragging === 'choose', null, '`s` to make a drag choose points');
  box = await area(page);
  const corner = (fx, fy) => ({ x: box.left + box.width * fx, y: box.top + box.height * fy });
  await drag(page, corner(0.02, 0.6), corner(0.98, 0.99));
  await plot(page).locator('xpath=self::*[@data-chosen]').waitFor();
  const chosenCount = await chart(page).locator('.chart-mark.chart-chosen').count();
  expect(`some points chosen, not all, got ${chosenCount}`, chosenCount > 0 && chosenCount < BUILDS.length);
  expect(`the head to say how many, got ${await chart(page).locator('.chart-chosen-count').innerText()}`, (await chart(page).locator('.chart-chosen-count').innerText()) === `${chosenCount} chosen`);
  expect('nothing zoomed by a box that chooses', (await plot(page).getAttribute('data-zoomed')) === null);
  const faint = await chart(page).locator('.chart-mark:not(.chart-chosen)').first().evaluate((one) => Number(getComputedStyle(one).opacity));
  expect(`the rest faint, got ${faint}`, faint < 0.5);
  await page.screenshot({ path: `${out}/chartbar-3-chosen-${scheme}.png` });
  await tool(page, 'Copy the points in range as CSV').click();
  await chart(page).locator('.chart-told').filter({ hasText: `Copied ${chosenCount} points as CSV` }).waitFor();
  expect('the chosen points alone copied', (await pasted()).trim().split('\r\n').length - 1 === chosenCount);
  await plot(page).focus();
  await page.keyboard.press('Escape');
  await plot(page).locator('xpath=self::*[@data-chosen]').waitFor({ state: 'detached' });
  await tool(page, 'Copy the points in range as CSV').click();
  await chart(page).locator('.chart-told').filter({ hasText: `Copied ${BUILDS.length} points as CSV` }).waitFor();
  await tool(page, 'Drag to zoom into a box').click();

  // ---- the log scale, kept with the view's draft, and back
  await tool(page, 'Logarithmic y axis').click();
  await chart(page).locator('svg[data-scale="log"]').waitFor();
  await page.locator('.view-drafted').waitFor();
  const logged = (await views()).drafts?.find((one) => one.name === 'over')?.chart ?? {};
  expect(`the draft to hold the log scale, got ${JSON.stringify(logged)}`, logged.log === true);
  expect('the log scale pressed', (await tool(page, 'Logarithmic y axis').getAttribute('aria-pressed')) === 'true');
  await tool(page, 'Logarithmic y axis').click();
  await chart(page).locator('svg[data-scale="linear"]').waitFor();

  // ---- a series hidden by the legend, shown again from the bar's menu
  const failed = BUILDS.filter((one) => one.result === 'failed').length;
  await chart(page).locator('.chart-legend').getByRole('button', { name: 'failed' }).click();
  await until(page, (count) => document.querySelectorAll('.table-main .chart-layout .chart-mark').length === count, BUILDS.length - failed, 'the failed builds hidden');
  expect('the legend to say failed is hidden', (await chart(page).locator('.chart-legend').getByRole('button', { name: 'failed' }).getAttribute('aria-pressed')) === 'false');
  await tool(page, 'Show or hide series').click();
  const line = chart(page).getByRole('menuitemcheckbox', { name: 'Seconds: failed' });
  expect('the menu to say failed is hidden', (await line.getAttribute('aria-checked')) === 'false');
  await page.screenshot({ path: `${out}/chartbar-4-series-${scheme}.png` });
  await line.click();
  await until(page, (count) => document.querySelectorAll('.table-main .chart-layout .chart-mark').length === count, BUILDS.length, 'every build shown again');
  await page.keyboard.press('Escape');
  await chart(page).getByRole('menu').waitFor({ state: 'detached' });

  // ---- saved as a picture and a drawing
  const download = async (name) => {
    const [file] = await Promise.all([page.waitForEvent('download'), tool(page, name).click()]);
    const path = join(out, `chartbar-${file.suggestedFilename().replace(/\.(\w+)$/, `-${scheme}.$1`)}`);
    await file.saveAs(path);
    return { name: file.suggestedFilename(), bytes: await readFile(path) };
  };
  const png = await download('Save as a picture (PNG)');
  expect(`a picture named by the chart, got ${png.name}`, png.name === 'Seconds.png');
  expect(`a PNG of some size, got ${png.bytes.length} bytes`, png.bytes.subarray(1, 4).toString() === 'PNG' && png.bytes.length > 4000);
  const svg = await download('Save as a drawing (SVG)');
  const drawn = svg.bytes.toString();
  expect(`a drawing named by the chart, got ${svg.name}`, svg.name === 'Seconds.svg');
  expect('a drawing of every point, its colours written on it', drawn.startsWith('<svg') && (drawn.match(/class="chart-point"/g) ?? []).length === 0 && /fill:\s*rgb/.test(drawn) && drawn.includes('Seconds') && drawn.includes('passed'));

  // ---- full screen by its key, as tall as the screen, Escape out
  const tallWas = await plot(page).evaluate((one) => one.getBoundingClientRect().height);
  await plot(page).focus();
  await page.keyboard.press('f');
  await until(page, () => document.fullscreenElement?.classList.contains('full-box') === true, null, '`f` to put the chart in full screen');
  await until(page, (was) => document.querySelector('.chart-plot').getBoundingClientRect().height > was + 50, tallWas, 'the chart taller in full screen');
  await page.screenshot({ path: `${out}/chartbar-5-full-${scheme}.png` });
  await page.keyboard.press('Escape');
  await until(page, () => document.fullscreenElement === null, null, 'Escape to leave full screen');
  // Where less motion is asked for, the bar is simply there.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  const fades = await bar(page).evaluate((one) => getComputedStyle(one).transitionDuration);
  expect(`no fading where less motion is asked for, got ${fades}`, parseFloat(fades) < 0.001);
  await context.close();

  // ---- a phone's width: the zooms and More, inside the screen; the menu inside it too; nothing over anything
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, true);
  await show(small, true);
  await sideSettled(small);
  await small.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await small.getByRole('tab', { name: /^Over/ }).tap();
  await chart(small).locator('.chart-mark').first().waitFor();
  expect('the bar shown where nothing hovers', (await shown(small)) === 1);
  const names = await bar(small).getByRole('button').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label')));
  // A chart view's Filter and search stand at the bar's end (card 1060).
  expect(`the bar folded to the zooms and More, then Filter and Search, got ${names.join(', ')}`, names.join() === 'Zoom in,Zoom out,Reset,More ways to work the chart,Filter,Search builds');
  await tool(small, 'More ways to work the chart').tap();
  const menu = bar(small).getByRole('menu', { name: 'More ways to work the chart' });
  await menu.waitFor();
  const inside = await small.evaluate(() => {
    const boxes = [...document.querySelectorAll('.table-main .chart-tools, .table-main .chart-tools [role="menu"]')].map((one) => one.getBoundingClientRect());
    return boxes.every((one) => one.left >= 0 && one.right <= window.innerWidth + 0.5) && document.documentElement.scrollWidth <= window.innerWidth;
  });
  expect('the bar and its menu inside the screen', inside);
  await small.screenshot({ path: `${out}/chartbar-6-phone-${scheme}.png` });
  await menu.getByRole('menuitemcheckbox', { name: 'Zoom the x axis alone' }).tap();
  await menu.waitFor({ state: 'detached' });
  const crowded = await pageCrowded(small, '.table-main .chart-layout');
  expect(`nothing of the chart over anything else on a phone: ${crowded.join('; ')}`, crowded.length === 0);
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
console.log(`a chart's bar: shown at its top centre over no point, zoomed in, out and back on each axis by its buttons and keys, panned by a drag, points chosen and copied as CSV, a log scale kept, a series hidden and shown, saved as PNG and SVG, full screen, folded on a phone; pictures are in ${out}`);
