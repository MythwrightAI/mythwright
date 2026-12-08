// A chart's tooltip only near a mark, and zooming into a range (card 879:
// `chartzoom.ts`, `views/charted.tsx`, `views/chartpart.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/chartzoom.mjs [out-dir]
//
// A table of builds (a day, the time of day it began, seconds from 3 to 900,
// a kind and a result) with three views laid out as charts: Over (points of
// Seconds over the days, coloured by Result), Kinds (the builds counted by
// kind, as bars) and Lines (Seconds as a line over the days). Held here, by
// what the page shows and by the boxes:
//
//   - over empty plot nothing is said; a point says its row within a few
//     pixels of its middle and not twenty away;
//   - the keyboard on the chart: the arrows go from point to point, the
//     first the earliest build, End the last, Enter opening its row;
//   - a box dragged over the plot zooms it, x and y: the head says Zoomed,
//     the y axis is ruled from and to where the box was, fewer points are
//     on the plot, and the marks settle in by their opacity (not where less
//     motion is asked for); a double-click and Reset zoom each put it back;
//   - Ctrl and the wheel zooms the x axis round the pointer, the point under
//     it staying there, out again a notch the same; Shift and the wheel pans
//     it while zoomed; a plain wheel changes nothing and is let go to the
//     page (as is Shift and the wheel with nothing zoomed); Reset puts it
//     back (card 989);
//   - Keep range keeps a zoom with the view (its draft says `y_from`,
//     `y_to`, `x_from`, `x_to`), said Held in its head, and the page read
//     again opens so; Auto under the chart's settings lets it go, and Y from
//     75 to 150 there rules the y axis from 75 to 150, ends named;
//   - bars: a bar says its count when pointed at, and nothing between two;
//     Ctrl and the wheel over the kinds zooms by whole kinds, never to
//     fewer than two, and back;
//   - lines: anywhere over the plot the crosshair finds the nearest build,
//     over the y axis's words nothing;
//   - at a phone's width the held chart's head inside the screen, nothing
//     over anything.
//
// The environment variables are those of walkthrough.mjs. Run it with
// `SCHEME=light` too.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const own = `chartzoom-${process.pid}`;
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
    await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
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

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context);
  await show(page);
  await view(page, 'Over');
  await until(page, (count) => document.querySelectorAll('.table-main .chart-layout .chart-mark').length === count, BUILDS.length, `a point for each of ${BUILDS.length} builds`);

  // ---- a point says its row only near it; over empty plot nothing is said
  const all = await points(page);
  const highest = all.reduce((a, b) => (b.y < a.y ? b : a));
  await page.mouse.move(highest.x + 8, highest.y);
  await tip(page).waitFor();
  expect(`a point eight pixels away to say its row, got ${await said(page)}`, (await said(page)).includes('900'));
  await page.screenshot({ path: `${out}/chartzoom-1-near-${scheme}.png` });
  const empty = await emptyAt(page, 40);
  await page.mouse.move(empty.x, empty.y);
  await gone(page, 'nothing said over empty plot, forty pixels from any point');
  await page.mouse.move(highest.x, highest.y);
  await tip(page).waitFor();
  const away = all.find((one) => all.every((other) => other === one || Math.hypot(other.x - one.x, other.y - one.y) > 60)) ?? highest;
  await page.mouse.move(away.x + 20, away.y);
  await gone(page, 'nothing said twenty pixels from a point');

  // ---- the keyboard goes from point to point, and Enter opens the row
  await plot(page).focus();
  await page.keyboard.press('ArrowRight');
  await tip(page).waitFor();
  expect(`the first point the earliest build, Nov 22 at 9 AM, got ${await said(page)}`, (await said(page)).includes('Nov 22, 2026, 9:00 AM'));
  await page.keyboard.press('End');
  await until(page, () => (document.querySelector('.table-main .chart-tip')?.textContent ?? '').includes('Nov 24, 2026, 4:49 PM'), null, 'End to say the last build, Nov 24 at 4:49 PM');
  await page.keyboard.press('Enter');
  await page.locator('.drawer .drawer-head h2').filter({ hasText: /^install 24$/ }).waitFor();
  await drawerAtRest(page);
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ---- a box dragged over the plot zooms it, x and y
  const before = await yTicks(page);
  let box = await area(page);
  const inner = async () => (await points(page)).filter((one) => one.on).length;
  const whole = await inner();
  const corner = (fx, fy) => ({ x: box.left + box.width * fx, y: box.top + box.height * fy });
  await drag(page, corner(0.15, 0.55), corner(0.85, 0.95));
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor();
  const zoomed = await yTicks(page);
  expect(`the head to say Zoomed, got ${await head(page).innerText()}`, (await head(page).innerText()).startsWith('Zoomed:'));
  expect(`the y axis ruled anew, from above nothing, got ${zoomed.join(', ')} (was ${before.join(', ')})`, zoomed.join() !== before.join() && Number(zoomed[0].replace(/,/g, '')) > 0);
  expect(`fewer points on the plot, got ${await inner()} of ${whole}`, (await inner()) < whole && (await inner()) > 0);
  expect('no box left once let go', (await chart(page).locator('.chart-zoom-box').count()) === 0);
  const settles = await chart(page).locator('.chart-marks').evaluate((one) => getComputedStyle(one).animationName);
  expect(`the marks to settle in where motion is welcome, got ${settles}`, settles === 'chart-settle');
  await chart(page).locator('.chart-marks').evaluate((one) => Promise.all(one.getAnimations().map((each) => each.finished)));
  await page.screenshot({ path: `${out}/chartzoom-2-zoomed-${scheme}.png` });
  box = await area(page);
  await page.mouse.dblclick(box.left + box.width / 2, box.top + 4);
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor({ state: 'detached' });
  expect(`a double-click to put the axis back, got ${(await yTicks(page)).join(', ')}`, (await yTicks(page)).join() === before.join() && (await inner()) === whole);
  await drag(page, corner(0.15, 0.55), corner(0.85, 0.95));
  await chart(page).getByRole('button', { name: 'Reset zoom' }).click();
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor({ state: 'detached' });
  expect('Reset zoom to put the axis back', (await yTicks(page)).join() === before.join());

  // ---- Ctrl and the wheel zooms the x axis round the pointer (a pinch is the same), Shift and the wheel pans it while it
  // is zoomed, and a plain wheel is the page's: never kept from scrolling it (card 989)
  const xTicks = (page) => chart(page).locator('.chart-xtick').allTextContents();
  const markAt = (page, at) =>
    chart(page).evaluate((root, at) => {
      const one = root.querySelector(`.chart-mark[data-at="${at}"]`);
      if (!one) return null;
      const mark = one.getBoundingClientRect();
      return { x: mark.left + mark.width / 2, y: mark.top + mark.height / 2 };
    }, at);
  const plotTop = (page) => plot(page).evaluate((one) => one.getBoundingClientRect().top);
  // A wheel turned over the page, and whether the chart kept it from the page: heard on the window after the chart heard it.
  const wheeled = async (page, dy, held = null, dx = 0) => {
    const turns = await page.evaluate(() => {
      window.wheelTurns = (window.wheelTurns ?? 0) + 1;
      window.addEventListener('wheel', (event) => ((window.wheelKept = event.defaultPrevented), (window.wheelHeard = window.wheelTurns)), { once: true, passive: true });
      return window.wheelTurns;
    });
    if (held) await page.keyboard.down(held);
    await page.mouse.wheel(dx, dy);
    if (held) await page.keyboard.up(held);
    await until(page, (turns) => window.wheelHeard === turns, turns, 'the wheel heard on the page');
    return page.evaluate(() => window.wheelKept);
  };
  const xWhole = await xTicks(page);
  box = await area(page);
  const middle = (await points(page)).length > 12 ? 12 : 0;
  const pointed = await markAt(page, middle);
  await page.mouse.move(pointed.x, box.top + box.height * 0.5);
  const topWas = await plotTop(page);
  expect('Ctrl and the wheel kept from the page, which would zoom it', (await wheeled(page, -300, 'Control')) === true);
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor();
  expect(`the head to say Zoomed along the x axis alone, got ${await head(page).innerText()}`, /^Zoomed: Date /.test(await head(page).innerText()));
  expect(`the y axis as it was, got ${(await yTicks(page)).join(', ')}`, (await yTicks(page)).join() === before.join());
  expect(`the x axis ruled anew, got ${(await xTicks(page)).join(', ')} (was ${xWhole.join(', ')})`, (await xTicks(page)).join() !== xWhole.join());
  expect(`fewer points on the plot, got ${await inner()} of ${whole}`, (await inner()) < whole && (await inner()) > 0);
  const stayed = await markAt(page, middle);
  expect(`the point under the pointer where it was, got ${stayed.x.toFixed(1)} (was ${pointed.x.toFixed(1)})`, Math.abs(stayed.x - pointed.x) < 2);
  expect('the page where it was', (await plotTop(page)) === topWas);
  expect('no settling at a turn of the wheel', (await chart(page).locator('.chart-marks.chart-zoomed').count()) === 0);
  await page.screenshot({ path: `${out}/chartzoom-7-wheel-${scheme}.png` });
  // Out again a little: wider, the point still under the pointer.
  const narrow = await xTicks(page);
  await wheeled(page, 100, 'Control');
  await until(page, (was) => [...document.querySelectorAll('.table-main .chart-layout .chart-xtick')].map((one) => one.textContent).join() !== was, narrow.join(), 'Ctrl and the wheel down to zoom out');
  expect(`the point under the pointer as it was zoomed out, got ${(await markAt(page, middle)).x.toFixed(1)}`, Math.abs((await markAt(page, middle)).x - pointed.x) < 2);
  // Shift and the wheel pans: later builds come in from the right, and the point goes left.
  const panned = await xTicks(page);
  expect('Shift and the wheel kept from the page while zoomed', (await wheeled(page, 200, 'Shift')) === true);
  await until(page, (was) => [...document.querySelectorAll('.table-main .chart-layout .chart-xtick')].map((one) => one.textContent).join() !== was, panned.join(), 'Shift and the wheel to pan the x axis');
  expect(`the point moved left as the axis panned, got ${(await markAt(page, middle))?.x.toFixed(1)} (was ${pointed.x.toFixed(1)})`, ((await markAt(page, middle))?.x ?? -Infinity) < pointed.x - 10);
  expect(`still zoomed along x alone, got ${await head(page).innerText()}`, /^Zoomed: Date /.test(await head(page).innerText()));
  // A plain wheel is the page's, zoomed as it is: nothing of the chart changes and the page is let scroll.
  const unmoved = await xTicks(page);
  expect('a plain wheel let go to the page', (await wheeled(page, 120)) === false);
  expect('a plain wheel changing nothing of the chart', (await xTicks(page)).join() === unmoved.join());
  // Reset ends a wheel's zoom as it ends a box's.
  await chart(page).getByRole('button', { name: 'Reset zoom' }).click();
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor({ state: 'detached' });
  expect(`Reset to put the x axis back, got ${(await xTicks(page)).join(', ')}`, (await xTicks(page)).join() === xWhole.join() && (await inner()) === whole);
  expect('Shift and the wheel let go to the page where nothing is zoomed', (await wheeled(page, 120, 'Shift')) === false);
  expect('nothing zoomed by Shift and the wheel', (await plot(page).getAttribute('data-zoomed')) === null);
  // Where less motion is asked for, the marks are simply there.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await drag(page, corner(0.15, 0.55), corner(0.85, 0.95));
  const still = await chart(page).locator('.chart-marks').evaluate((one) => getComputedStyle(one).animationName);
  expect(`no settling where less motion is asked for, got ${still}`, still === 'none');
  await page.emulateMedia({ reducedMotion: 'no-preference' });

  // ---- Keep range keeps the zoom with the view: Held, and so after the page is read again
  const kept = await yTicks(page);
  await chart(page).getByRole('button', { name: 'Keep range' }).click();
  await plot(page).locator('xpath=self::*[@data-held]').waitFor();
  expect(`the head to say Held, got ${await head(page).innerText()}`, (await head(page).innerText()).startsWith('Held:'));
  await page.locator('.view-drafted').waitFor();
  const draft = (await views()).drafts?.find((one) => one.name === 'over')?.chart ?? {};
  expect(`the draft to hold both axes, got ${JSON.stringify(draft)}`, typeof draft.y_from === 'number' && typeof draft.y_to === 'number' && /^2026-11-2\dT\d\d:\d\d$|^2026-11-2\d$/.test(draft.x_from) && typeof draft.x_to === 'string');
  expect(`the kept axis ruled as the zoom was, got ${(await yTicks(page)).join(', ')} (zoomed ${kept.join(', ')})`, (await yTicks(page)).length >= 2);
  await page.reload();
  await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  await plot(page).locator('xpath=self::*[@data-held]').waitFor();
  expect(`still held after the page is read again, got ${await head(page).innerText()}`, (await head(page).innerText()).startsWith('Held:'));
  await page.screenshot({ path: `${out}/chartzoom-3-held-${scheme}.png` });

  // ---- the chart's settings: Auto lets it go; Y from 75 to 150 rules it so
  await page.locator('.view .view-head h1').first().click();
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('Settings of this page');
  await page.keyboard.press('Enter');
  const panel = page.locator('.table-with > .table-tools[data-rest]');
  await panel.waitFor();
  await panel.locator('.table-details .table-detail[data-line="layout"]').click();
  const ranges = panel.locator('.chart-ranges');
  await ranges.waitFor();
  expect(`the y axis's ends in the settings, got ${await ranges.getByLabel('Y from', { exact: true }).inputValue()}`, Number(await ranges.getByLabel('Y from', { exact: true }).inputValue()) === draft.y_from);
  expect(`the x axis's ends as times, got ${await ranges.getByLabel('X from', { exact: true }).inputValue()}`, (await ranges.getByLabel('X from', { exact: true }).getAttribute('type')) === 'datetime-local');
  await ranges.getByRole('button', { name: 'Auto' }).click();
  await plot(page).locator('xpath=self::*[@data-held]').waitFor({ state: 'detached' });
  expect(`Auto to draw the axis over its rows again, got ${(await yTicks(page)).join(', ')}`, (await yTicks(page)).join() === before.join());
  await ranges.getByLabel('Y from', { exact: true }).fill('75');
  await ranges.getByLabel('Y from', { exact: true }).press('Enter');
  await ranges.getByLabel('Y to', { exact: true }).fill('150');
  await ranges.getByLabel('Y to', { exact: true }).press('Enter');
  await until(page, () => { const all = [...document.querySelectorAll('.table-main .chart-layout .chart-tick:not(.chart-xtick):not(.chart-label)')].map((one) => one.textContent); return all[0] === '75' && all.at(-1) === '150'; }, null, 'the y axis ruled from 75 to 150, ends named');
  expect(`the head to say the y axis is held from 75 to 150, got ${await head(page).innerText()}`, (await head(page).innerText()) === 'Held: Y 75 to 150');
  const onPlot = (await points(page)).filter((one) => one.on).length;
  expect(`only the builds from 75 to 150 seconds on the plot, got ${onPlot}`, onPlot === BUILDS.filter((one) => one.seconds >= 75 && one.seconds <= 150).length);
  await page.screenshot({ path: `${out}/chartzoom-4-settings-${scheme}.png` });
  const draft75 = (await views()).drafts?.find((one) => one.name === 'over')?.chart ?? {};
  expect(`the draft held from 75 to 150 alone, got ${JSON.stringify(draft75)}`, draft75.y_from === 75 && draft75.y_to === 150 && draft75.x_from === undefined);

  // ---- bars: a bar says its count when pointed at, nothing between two
  await view(page, 'Kinds');
  const bars = await chart(page).locator('.chart-bar').evaluateAll((all) => all.map((one) => { const box = one.getBoundingClientRect(); return { left: box.left, right: box.right, top: box.top, bottom: box.bottom }; }));
  expect(`a bar for each kind, got ${bars.length}`, bars.length === 3);
  bars.sort((a, b) => a.left - b.left);
  await page.mouse.move((bars[0].left + bars[0].right) / 2, bars[0].top - 2);
  await tip(page).waitFor();
  expect(`the first bar's count, got ${await said(page)}`, (await said(page)).startsWith('build') && (await said(page)).includes('8'));
  await page.mouse.move((bars[0].right + bars[1].left) / 2, (bars[0].top + bars[0].bottom) / 2);
  await gone(page, 'nothing said between two bars');
  await page.mouse.move((bars[1].left + bars[1].right) / 2, bars[1].top - 40);
  await gone(page, 'nothing said well above a bar');
  // An axis of words zooms by whole places or not at all: Ctrl and the wheel up takes one kind away, down puts it back.
  const labels = () => chart(page).locator('.chart-label').allTextContents();
  await page.mouse.move((bars[2].left + bars[2].right) / 2, (bars[2].top + bars[2].bottom) / 2);
  expect('Ctrl and the wheel over bars kept from the page', (await wheeled(page, -100, 'Control')) === true);
  await until(page, () => document.querySelectorAll('.table-main .chart-layout .chart-label').length === 2, null, 'two kinds of three once zoomed in a notch');
  expect(`the two kinds nearest the pointer, got ${(await labels()).join(', ')}`, (await labels()).join() === 'check,install');
  expect(`the head to say the places zoomed to, got ${await head(page).innerText()}`, (await head(page).innerText()) === 'Zoomed: Kind check to install');
  await wheeled(page, -100, 'Control');
  expect(`never fewer than two kinds, got ${(await labels()).join(', ')}`, (await labels()).length === 2);
  await wheeled(page, 100, 'Control');
  await until(page, () => document.querySelectorAll('.table-main .chart-layout .chart-label').length === 3, null, 'all three kinds once zoomed out a notch');
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor({ state: 'detached' });

  // ---- lines: anywhere over the plot the crosshair finds the nearest build; over the axis's words nothing
  await view(page, 'Lines');
  box = await area(page);
  await page.mouse.move(box.left + box.width * 0.5, box.top + 6);
  await tip(page).waitFor();
  expect('a crosshair over the plot', (await chart(page).locator('.chart-cross').count()) === 1);
  await page.mouse.move(box.left - 14, box.top + box.height / 2);
  await gone(page, "nothing said over the y axis's words");
  await page.screenshot({ path: `${out}/chartzoom-5-lines-${scheme}.png` });
  await context.close();

  // ---- a phone's width: the held chart's head inside the screen, nothing over anything
  await send('/collections/shop/builds/views', { name: 'over', kind: 'chart', chart: { kind: 'scatter', x: 'date', time: 'began', y: ['seconds'], colour: 'result', y_from: 75, y_to: 150 } });
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, true);
  await show(small, true);
  await sideSettled(small);
  await small.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await small.getByRole('tab', { name: /^Over/ }).tap();
  await head(small).waitFor();
  const fits = await small.evaluate(() => {
    const box = document.querySelector('.table-main .chart-layout .chart-panel-head').getBoundingClientRect();
    return { left: box.left, right: box.right, width: window.innerWidth, wide: document.documentElement.scrollWidth };
  });
  expect(`the head inside the screen on a phone, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width + 0.5 && fits.wide <= fits.width);
  const crowded = await pageCrowded(small, '.table-main .chart-layout');
  expect(`nothing of the chart over anything else on a phone: ${crowded.join('; ')}`, crowded.length === 0);
  await small.screenshot({ path: `${out}/chartzoom-6-phone-${scheme}.png` });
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
console.log(`a chart's tooltip only near a mark, read by keys, zoomed by a box and by the wheel and back, panned, its range kept and set in its settings, bars and lines, on a phone; pictures are in ${out}`);
