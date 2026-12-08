// A chart's zoom said and set (card 1060: `views/chartlevel.tsx`, `views/chartrange.tsx`, `chartlevel.ts`), on the
// table of builds `chartbar.mjs` draws.
//
//   DAEMON=../target/debug/factory node scripts/chartlevel.mjs [out-dir]
//
// Held here, by what the page shows and by the boxes:
//
//   - beside Zoom out a box says the zoom as a percentage, 100% for all of it, named for a reader (Zoom, 100 percent);
//   - it follows Zoom in, the zoom-in key, a box drawn and the y axis alone, and Reset brings it back to 100%;
//   - typed, with or without %, Enter zooms; Escape puts back what was there; a word is said to be no zoom;
//   - the wheel over it zooms in a notch up and out a notch down, and the page is not scrolled by it;
//   - the line that says what it is zoomed to, pressed, takes an x range of dates and times and a y range of
//     numbers: a range that is no range said in a sentence and nothing zoomed, an empty end all of it, Enter zooming
//     there and Escape leaving it as it was;
//   - in full screen the bar is on Exit full screen's line, its middle at the button's, clear of it;
//   - at a phone's width the box and the ranges inside the screen, and the bar on Exit's line in full screen;
//   - a chart view has no row of filter, sort and search: Filter and Search are on the chart's bar, a filter's chips
//     under it, no Sort anywhere; its bars put in an order of its own in its settings, by value high to low and back
//     by the axis; and a chart view saved with a sort keeps it.
//
// The environment variables are those of walkthrough.mjs. Run it with `SCHEME=light` too.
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
const own = `chartlevel-${process.pid}`;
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
  // Two more installs, so that counted by kind the installs are the most.
  for (const nth of [1, 2]) await send('/collections/shop/builds/records', { fields: { title: `install late ${nth}`, date: '2026-11-24', seconds: 60, kind: 'install', result: 'passed' } });
  // A chart view saved with a sort, which a chart keeps though it offers none.
  await send('/collections/shop/builds/views', { name: 'Sorted', kind: 'chart', chart: { kind: 'bars', x: 'kind', count: true }, sorts: [{ field: 'title', down: true }] });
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

  const levelBox = (page) => chart(page).locator('.chart-tools input.chart-level');
  const level = async (page) => (await levelBox(page).inputValue()).trim();
  const tool = (page, name) => chart(page).locator('.chart-tools').getByRole('button', { name, exact: true });
  const levelIs = (page, said, what) => until(page, (said) => document.querySelector('.table-main .chart-layout .chart-level')?.value === said, said, `${what}: the zoom's box to say ${said}`);

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context);
  await show(page);
  await view(page, 'Lines');
  const box0 = await area(page);
  await page.mouse.move(box0.left + box0.width / 2, box0.top + box0.height / 2);

  // ---- the zoom said beside the zoom buttons, named for a reader
  await levelIs(page, '100%', 'unzoomed');
  expect(`the box named for a reader, got ${await levelBox(page).getAttribute('aria-label')}`, (await levelBox(page).getAttribute('aria-label')) === 'Zoom, 100 percent');
  const order = await chart(page).locator('.chart-tools').evaluate((bar) => [...bar.querySelectorAll('button, input')].slice(0, 4).map((one) => one.getAttribute('aria-label')?.split(',')[0]));
  expect(`the box beside Zoom out, got ${order.join(', ')}`, order.join() === 'Zoom in,Zoom out,Zoom,Reset');
  await page.screenshot({ path: `${out}/chartlevel-1-box-1280-${scheme}.png` });

  // ---- it follows the buttons, the keys and a box drawn, and Reset brings it back to 100%
  await tool(page, 'Zoom in').click();
  await levelIs(page, '150%', 'Zoom in');
  await plot(page).focus();
  await page.keyboard.press('=');
  await levelIs(page, '225%', 'the zoom-in key');
  await tool(page, 'Reset').click();
  await levelIs(page, '100%', 'Reset');
  const box1 = await area(page);
  await drag(page, { x: box1.left + box1.width * 0.25, y: box1.top + box1.height * 0.2 }, { x: box1.left + box1.width * 0.5, y: box1.top + box1.height * 0.8 });
  await until(page, () => document.querySelector('.table-main .chart-layout .chart-level')?.value !== '100%', null, 'the box to follow a box drawn');
  await tool(page, 'Reset').click();
  await levelIs(page, '100%', 'Reset after a box');

  // ---- typed: with or without %, Enter zooms, Escape puts back what was there, a word is no zoom
  await levelBox(page).click();
  await levelBox(page).fill('300');
  await levelBox(page).press('Enter');
  await levelIs(page, '300%', 'typed 300 and Enter');
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor();
  await levelBox(page).click();
  await levelBox(page).fill('999%');
  await levelBox(page).press('Escape');
  await levelIs(page, '300%', 'Escape after typing');
  await levelBox(page).fill('lots');
  await levelBox(page).press('Enter');
  expect('a word said to be no zoom', (await levelBox(page).getAttribute('data-wrong')) === '');
  await levelBox(page).fill('100%');
  await levelBox(page).press('Enter');
  await levelIs(page, '100%', 'typed 100% and Enter');
  await plot(page).locator('xpath=self::*[@data-zoomed]').waitFor({ state: 'detached' });

  // ---- turned with the wheel: up is in, down is out, a press a notch, the page not scrolled by it
  const scrolled = () => page.evaluate(() => [...document.querySelectorAll('.table-main, .table-body, .rows-page')].map((one) => one.scrollTop).join());
  const scrollWas = await scrolled();
  const where = await levelBox(page).boundingBox();
  await page.mouse.move(where.x + where.width / 2, where.y + where.height / 2);
  await page.mouse.wheel(0, -100);
  await levelIs(page, '150%', 'a notch up over the box');
  await page.mouse.wheel(0, -100);
  await levelIs(page, '225%', 'two notches up');
  await page.mouse.wheel(0, 100);
  await levelIs(page, '150%', 'a notch down');
  expect('the page not scrolled by the wheel over the box', (await scrolled()) === scrollWas);
  await tool(page, 'Reset').click();
  await levelIs(page, '100%', 'Reset after the wheel');

  // ---- the y axis alone says its own zoom
  await plot(page).focus();
  await page.keyboard.press('y');
  await tool(page, 'Zoom in').click();
  await levelIs(page, '150%', 'Zoom in of the y axis alone');
  await plot(page).focus();
  await page.keyboard.press('b');
  await until(page, () => document.querySelector('.table-main .chart-layout [data-tool="xy"]')?.getAttribute('aria-pressed') === 'true', null, 'both axes zoomed again');
  await tool(page, 'Reset').click();
  await levelIs(page, '100%', 'Reset of the y axis');

  // ---- the ranges typed into the line that says what it is zoomed to
  await tool(page, 'Zoom in').click();
  await chart(page).locator('.chart-held').click();
  const range = chart(page).locator('.chart-ranged');
  await range.waitFor();
  const kinds = await range.locator('input, select').evaluateAll((all) => all.map((one) => `${one.getAttribute('aria-label')}:${one.type}`));
  expect(`an x of dates and times and a y of numbers, got ${kinds.join(', ')}`, kinds.join() === 'Date from:datetime-local,Date to:datetime-local,Y from:number,Y to:number');
  await page.screenshot({ path: `${out}/chartlevel-2-range-1280-${scheme}.png` });
  await range.getByLabel('Y from').fill('500');
  await range.getByLabel('Y to').fill('100');
  await range.getByLabel('Y to').press('Enter');
  await range.locator('.chart-ranged-wrong').waitFor();
  expect(`a range that is no range said in a sentence, got ${await range.locator('.chart-ranged-wrong').innerText()}`, (await range.locator('.chart-ranged-wrong').innerText()).includes("Y's from is at or after its to"));
  await range.getByLabel('Y from').fill('75');
  await range.getByLabel('Y to').fill('150');
  // A date and time box is emptied as a person empties it, a part at a time; here at once.
  const emptied = (label) => range.getByLabel(label).evaluate((box) => ((box.value = ''), box.dispatchEvent(new Event('input', { bubbles: true }))));
  await emptied('Date from');
  await emptied('Date to');
  await range.getByLabel('Y to').press('Enter');
  await range.waitFor({ state: 'detached' });
  await until(page, () => /Zoomed: Y 75 to 150/.test(document.querySelector('.table-main .chart-layout .chart-held')?.textContent ?? ''), null, 'the chart zoomed to the y range typed, the x axis to all of it');
  expect(`the y axis's ends where they were typed, got ${(await yTicks(page)).join(', ')}`, (await yTicks(page))[0] === '75' && (await yTicks(page)).at(-1) === '150');
  await levelIs(page, '100%', 'the x axis all of it again');
  await chart(page).locator('.chart-held').click();
  await range.getByLabel('Date from').fill('2026-11-23T00:00');
  await range.getByLabel('Date to').fill('2026-11-24T00:00');
  await range.getByLabel('Date to').press('Enter');
  await until(page, () => /Date Nov 23, 2026 to Nov 24, 2026/.test(document.querySelector('.table-main .chart-layout .chart-held')?.textContent ?? ''), null, 'the chart zoomed to the dates typed');
  await until(page, () => document.querySelector('.table-main .chart-layout .chart-level')?.value !== '100%', null, 'the box to follow the range typed');
  await chart(page).locator('.chart-held').click();
  await range.getByLabel('Y from').fill('1');
  await range.getByLabel('Y from').press('Escape');
  await range.waitFor({ state: 'detached' });
  expect('Escape to leave the range as it was', /Y 75 to 150/.test(await chart(page).locator('.chart-held').innerText()));
  await page.screenshot({ path: `${out}/chartlevel-3-ranged-1280-${scheme}.png` });
  await tool(page, 'Reset').click();
  await levelIs(page, '100%', 'Reset after the ranges');

  // ---- full screen: the bar on Exit full screen's line
  const inline = async (page, width) => {
    await plot(page).focus();
    await page.keyboard.press('f');
    await until(page, () => document.fullscreenElement?.classList.contains('full-box') === true, null, '`f` to put the chart in full screen');
    await page.locator('.full-box:fullscreen > .full-exit').waitFor();
    const lines = await page.evaluate(() => {
      const box = document.fullscreenElement;
      const exit = box.querySelector(':scope > .full-exit').getBoundingClientRect();
      const tools = box.querySelector('.chart-tools').getBoundingClientRect();
      const row = box.querySelector('.chart-tools-row').getBoundingClientRect();
      return { exit: exit.top + exit.height / 2, tools: tools.top + tools.height / 2, row: row.top + row.height / 2, apart: tools.right <= exit.left, shown: Number(getComputedStyle(box.querySelector('.chart-tools')).opacity) };
    });
    expect(`the bar on Exit full screen's line and clear of it at ${width}, got ${JSON.stringify(lines)}`, Math.abs(lines.exit - lines.tools) <= 2 && Math.abs(lines.exit - lines.row) <= 2 && lines.apart && lines.shown === 1);
    await page.screenshot({ path: `${out}/chartlevel-4-full-${width}-${scheme}.png` });
    await page.keyboard.press('Escape');
    await until(page, () => document.fullscreenElement === null, null, 'Escape to leave full screen');
  };
  await inline(page, 1280);

  // ---- a chart view: no row of filter, sort and search; Filter and Search on the chart's bar, the chips under it
  await view(page, 'Kinds');
  const bars = async () => chart(page).locator('.chart-label').allTextContents();
  expect(`the kinds as the choice declares them at first, got ${(await bars()).join(', ')}`, (await bars()).join() === 'build,check,install');
  expect('no row of filter, sort and search over a chart', (await page.locator('.view-tools .view-filter-open, .view-tools .view-sort-open, .view-tools .view-find-button').count()) === 0);
  expect('no Sort offered for a chart', (await page.locator('.view-sort-open').count()) === 0);
  const barTools = chart(page).locator('.chart-tools');
  expect('Filter and Search on the chart\'s bar', (await barTools.locator('.view-filter-open').count()) === 1 && (await barTools.locator('.view-find-button').count()) === 1);
  await page.screenshot({ path: `${out}/chartlevel-5-tools-1280-${scheme}.png` });
  const dropdown = page.locator('.dropdown[role="dialog"]');
  await barTools.locator('.view-filter-open').click();
  await dropdown.locator('.tune-pick-box').fill('Kind');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-thing', { hasText: /^install$/ }).locator('input').check();
  await page.keyboard.press('Escape');
  const chips = chart(page).locator('.view-chips');
  await chips.waitFor();
  const placed = await chart(page).evaluate((root) => ({ chips: root.querySelector('.view-chips').getBoundingClientRect().top, bar: root.querySelector('.chart-tools-row').getBoundingClientRect().bottom, plot: root.querySelector('.chart-plot').getBoundingClientRect().top }));
  expect(`the filter's chips under the bar and over the chart, got ${JSON.stringify(placed)}`, placed.chips >= placed.bar - 1 && placed.chips < placed.plot);
  // A choice counted says each of its options, a bar where some row is one: the installs' alone.
  await until(page, () => [...document.querySelectorAll('.table-main .chart-layout .chart-bar')].map((one) => one.getAttribute('data-value')).join() === '10', null, 'the chart filtered to the installs');
  await page.screenshot({ path: `${out}/chartlevel-6-filtered-1280-${scheme}.png` });
  await chips.getByRole('button', { name: /^Remove the filter/ }).click();
  await chips.waitFor({ state: 'detached' });
  await barTools.locator('.view-find-button').click();
  await page.keyboard.type('install');
  await until(page, () => [...document.querySelectorAll('.table-main .chart-layout .chart-bar')].map((one) => one.getAttribute('data-value')).join() === '10', null, 'the chart searched to the installs');
  await page.keyboard.press('Escape');
  await until(page, () => document.querySelectorAll('.table-main .chart-layout .chart-bar').length === 3, null, 'every kind again once the search is cleared');

  // ---- bars in an order of the chart's own, set in its settings: by value, high to low
  await page.locator('.view .view-head h1').first().click();
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('Settings of this page');
  await page.keyboard.press('Enter');
  const tools = page.locator('.table-with > .table-tools');
  await tools.locator('.table-details .table-detail[data-line="layout"]').click();
  const ordered = tools.locator('.chart-settings').getByRole('radiogroup', { name: 'Bars in order' });
  await ordered.getByRole('radio', { name: 'Value, high to low' }).click();
  await until(page, () => [...document.querySelectorAll('.table-main .chart-layout .chart-label')].map((one) => one.textContent).join() === 'install,build,check', null, 'the bars the most first');
  await page.screenshot({ path: `${out}/chartlevel-7-ordered-1280-${scheme}.png` });
  await ordered.getByRole('radio', { name: 'Axis' }).click();
  await until(page, () => [...document.querySelectorAll('.table-main .chart-layout .chart-label')].map((one) => one.textContent).join() === 'build,check,install', null, 'the bars by the axis again');

  // ---- a chart view saved with a sort keeps it
  await view(page, 'Sorted');
  await ordered.getByRole('radio', { name: 'Value, high to low' }).click();
  await until(page, () => [...document.querySelectorAll('.table-main .chart-layout .chart-label')].map((one) => one.textContent).join() === 'install,build,check', null, "the sorted view's bars the most first");
  const sortedView = (await views()).views.find((one) => one.name === 'Sorted');
  expect(`the view's sort kept, got ${JSON.stringify(sortedView?.sorts)}`, sortedView?.sorts?.length === 1 && sortedView.sorts[0].field === 'title' && sortedView.sorts[0].down === true);
  await context.close();

  // ---- a phone's width: the box among the zooms, inside the screen; full screen inline there too
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, true);
  await show(small, true);
  await sideSettled(small);
  await small.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await small.getByRole('tab', { name: /^Lines/ }).tap();
  await chart(small).locator('.chart-tick').first().waitFor();
  await levelIs(small, '100%', 'on a phone');
  const inside = await small.evaluate(() => [...document.querySelectorAll('.table-main .chart-tools')].every((one) => one.getBoundingClientRect().right <= window.innerWidth + 0.5) && document.documentElement.scrollWidth <= window.innerWidth);
  expect('the bar and its box inside the screen on a phone', inside);
  await tool(small, 'Zoom in').tap();
  await levelIs(small, '150%', 'Zoom in on a phone');
  await small.screenshot({ path: `${out}/chartlevel-1-box-390-${scheme}.png` });
  await chart(small).locator('.chart-held').tap();
  await chart(small).locator('.chart-ranged').waitFor();
  const rangeInside = await small.evaluate(() => {
    const box = document.querySelector('.table-main .chart-ranged').getBoundingClientRect();
    return box.left >= 0 && box.right <= window.innerWidth + 0.5 && document.documentElement.scrollWidth <= window.innerWidth;
  });
  expect('the ranges inside the screen on a phone', rangeInside);
  await small.screenshot({ path: `${out}/chartlevel-2-range-390-${scheme}.png` });
  await chart(small).locator('.chart-ranged').getByRole('button', { name: 'Cancel' }).tap();
  await inline(small, 390);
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
console.log(`a chart's zoom: said in a box beside the zoom buttons, following every way of zooming and Reset, typed and turned; its ranges typed; the bar on Exit full screen's line; at 1280 and 390; pictures are in ${out}`);
