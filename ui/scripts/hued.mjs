// The colour each option of a choice is drawn in, chosen by a person
// (`hues.ts`, `views/huepick.tsx`, `typed::hues`), as Notion's option
// colours.
//
//   DAEMON=../target/debug/factory node scripts/hued.mjs [out-dir]
//
// Ada, who owns the factory. A project has a table of builds people keep
// (a title, its seconds, its day, its kind and its result: passed, failed
// or skipped), seen as a table, as boards by result and by kind, and as a chart of the
// seconds over the days coloured by result; and a table of runs its
// pipeline keeps (`by_hand: false`). Held here, by what the page shows
// and by the colours elements are drawn in (computed styles):
//
//   - from the Result column's menu, Options lists each option with the
//     button that opens its colours; failed given Red there is drawn red
//     on every chip of it in the table, and the daemon keeps it;
//   - from a cell's dropdown, the button beside passed opens its colours
//     in the options' place; Green chosen there, the dropdown is the
//     options again and every passed chip is green; the button beside an
//     option is its own size, and pressing an option still chooses it;
//   - on the board by result, each column is headed by its option's chip,
//     failed red and passed green, and skipped, which nobody gave a colour,
//     in the one its word comes to; on a board by kind each card's result
//     is a chip in its colour;
//   - on the chart coloured by result, the points and the legend of
//     passed are green and of failed red, and of skipped the palette's;
//   - in light the same, each colour the light theme's own;
//   - back to as declared (card 818): Kind declares check blue; from a
//     cell's dropdown check given Purple, and then As declared, offered
//     first with the declared colour's swatch only once another was chosen,
//     draws it blue again and the daemon keeps no colour chosen of it;
//   - the runs, which only what keeps them writes, offer Options in
//     Result's menu all the same, which declares failed pink: failed given
//     Red there (no As declared before, nor of passed, which declares
//     none), and As declared makes it pink again.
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
const own = `hued-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const looked = process.env.LOOK ? '-looked' : '';

const TABLES = blueprint({
  name: 'hued',
  description: 'A table of builds people keep, seen three ways, and a table of runs its pipeline keeps.',
  holds: ['projects'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, seconds: { type: 'number' }, date: { type: 'date' }, kind: { type: 'choice', of: ['build', 'check'], colours: { check: 'blue' } }, result: { type: 'choice', of: ['passed', 'failed', 'skipped'] } },
        views: { all: { kind: 'table' }, lanes: { kind: 'board', by: 'result' }, kinds: { kind: 'board', by: 'kind' }, charted: { kind: 'chart', chart: { kind: 'scatter', x: 'date', y: ['seconds'], colour: 'result' } } },
      },
    },
    {
      key: 'runs',
      do: 'collection.ensure',
      with: { name: 'runs', by_hand: false, fields: { title: { type: 'text', required: true }, result: { type: 'choice', of: ['passed', 'failed'], colours: { failed: 'pink' } } } },
    },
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
let shown = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'hued', '--project', 'shop');
  const RESULTS = ['passed', 'failed', 'passed', 'skipped', 'failed', 'passed'];
  for (const [nth, result] of RESULTS.entries()) {
    await cli('record', 'add', 'shop', 'builds', `title=Build ${nth + 1}`, `seconds=${60 + nth * 30}`, `date=2026-11-${20 + nth}`, `kind=${nth % 2 ? 'check' : 'build'}`, `result=${result}`);
  }
  await cli('record', 'add', 'shop', 'runs', '--override', 'title=Run 1', 'result=passed');
  await cli('record', 'add', 'shop', 'runs', '--override', 'title=Run 2', 'result=failed');
  const token = JSON.parse((await cli('key', 'reader', '--json')).stdout).token;
  const fieldOf = async (table, name) => {
    const tables = await (await fetch(`${url}/api/collections?project=shop`, { headers: { authorization: `Bearer ${token}` } })).json();
    return tables.collections.find((one) => one.name === table)?.fields.find((one) => one.name === name);
  };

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

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  shown = page;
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
  const grid = () => page.locator('.table-main table.grid');
  const menu = () => page.locator('.headmenu:not(.colform)');
  const openMenu = async (column) => {
    await grid().locator('thead th[data-column]', { has: page.locator('.grid-head .truncate', { hasText: new RegExp(`^${column}$`) }) }).locator('.grid-head').click();
    await menu().waitFor();
    await page.waitForFunction(() => document.querySelector('.headmenu')?.style.visibility !== 'hidden');
  };
  const lines = () => menu().locator('.headmenu-line .grow').allInnerTexts();

  /**
   * The colour each chip of `selector` is drawn in, by its words: its `--tag` resolved as a colour, read from a probe put
   * inside it; and the colour each option's own colour comes to on this page (`--hue-<name>`), and each tag colour.
   */
  const chips = (selector) =>
    page.evaluate((selector) => {
      const colourOf = (inside, expression) => {
        const probe = document.createElement('span');
        probe.style.color = expression;
        inside.append(probe);
        const got = getComputedStyle(probe).color;
        probe.remove();
        return got;
      };
      const seen = {};
      for (const chip of document.querySelectorAll(selector)) (seen[chip.textContent.trim()] ??= new Set()).add(colourOf(chip, 'var(--tag)'));
      return Object.fromEntries(Object.entries(seen).map(([words, all]) => [words, [...all]]));
    }, selector);
  const hues = () =>
    page.evaluate(() => {
      const colourOf = (expression) => {
        const probe = document.createElement('span');
        probe.style.color = expression;
        document.body.append(probe);
        const got = getComputedStyle(probe).color;
        probe.remove();
        return got;
      };
      return { red: colourOf('var(--hue-red)'), green: colourOf('var(--hue-green)'), blue: colourOf('var(--hue-blue)'), purple: colourOf('var(--hue-purple)'), pink: colourOf('var(--hue-pink)'), accent: colourOf('var(--accent)'), soft: colourOf('var(--accent-soft)'), chart7: colourOf('var(--chart-7)') };
    });
  /** Each chip of `selector` drawn in the colour said of its words, and every one of them in one colour. */
  const drawnAs = async (selector, wanted, where) => {
    const holds = (seen) => Object.entries(wanted).every(([words, colour]) => seen[words]?.length === 1 && (colour === null ? true : seen[words][0] === colour));
    const done = await page.waitForFunction(
      ([selector, wanted]) => {
        const seen = {};
        for (const chip of document.querySelectorAll(selector)) {
          const probe = document.createElement('span');
          probe.style.color = 'var(--tag)';
          chip.append(probe);
          (seen[chip.textContent.trim()] ??= new Set()).add(getComputedStyle(probe).color);
          probe.remove();
        }
        return Object.entries(wanted).every(([words, colour]) => seen[words]?.size === 1 && (colour === null || [...seen[words]][0] === colour));
      },
      [selector, wanted],
      { timeout: 15_000 },
    ).catch(() => null);
    const seen = await chips(selector);
    expect(`${where}: each chip in its colour ${JSON.stringify(wanted)}, got ${JSON.stringify(seen)}`, done !== null && holds(seen));
    return seen;
  };

  // ---- from the column's menu: Options, failed given Red
  await show('Builds', 'Shop builds');
  await page.getByRole('tab', { name: /^All/ }).click();
  await grid().locator('tbody tr[data-row]').first().waitFor();
  const dark = await hues();
  const before = await chips('.table-main table.grid tbody .tag');
  expect(`failed and passed each drawn in the one its word comes to before any is chosen, got ${JSON.stringify(before)}`, before.failed?.length === 1 && before.passed?.length === 1 && before.failed[0] !== dark.red);
  await openMenu('Result');
  expect(`Options first in a choice's menu, got ${(await lines()).join(' | ')}`, (await lines())[0] === 'Options');
  await menu().getByRole('menuitem', { name: /^Options/ }).click();
  await menu().getByRole('button', { name: 'Colour of failed', exact: true }).click();
  const pick = menu().getByRole('radiogroup', { name: 'Colour of failed' });
  await pick.waitFor();
  const offered = await pick.getByRole('radio').allInnerTexts();
  expect(`the ten colours offered in order, got ${offered.join(', ')}`, offered.map((one) => one.trim()).join(', ') === 'Default, Grey, Brown, Orange, Yellow, Green, Blue, Purple, Pink, Red');
  await page.screenshot({ path: `${out}/hued-1-options-${scheme}${looked}.png` });
  await pick.getByRole('radio', { name: 'Red', exact: true }).click();
  await menu().locator('.options-edit [data-option="failed"] .tag.hue-red').waitFor();
  await drawnAs('.table-main table.grid tbody .tag', { failed: dark.red, passed: before.passed[0] }, 'failed given Red from the column\'s Options');
  expect('the daemon keeping failed red', JSON.stringify((await fieldOf('builds', 'result'))?.colours_chosen) === '{"failed":"red"}');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await menu().waitFor({ state: 'detached' });

  // ---- from a cell's dropdown: passed given Green beside it
  await grid().getByRole('button', { name: 'Result of Build 1', exact: true }).click();
  const dropdown = page.locator('.cell-edit .select-menu');
  await dropdown.getByRole('option', { name: /passed/ }).waitFor();
  await dropdown.getByRole('button', { name: 'Colour of passed', exact: true }).click();
  await dropdown.getByRole('radiogroup', { name: 'Colour of passed' }).waitFor();
  const crowded = await pageCrowded(page, '.cell-edit .select-menu');
  expect(`nothing of the colours over anything else in the dropdown: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/hued-2-cell-${scheme}${looked}.png` });
  await dropdown.getByRole('radio', { name: 'Green', exact: true }).click();
  // Chosen, the dropdown is the options again, with the caret still in it.
  await dropdown.getByRole('option', { name: /passed/ }).locator('.tag.hue-green').waitFor();
  // Opened again, Green is ticked and not grounded in the accent; Escape goes back to the options.
  await dropdown.getByRole('button', { name: 'Colour of passed', exact: true }).click();
  const green = dropdown.getByRole('radio', { name: 'Green', exact: true });
  await green.waitFor();
  expect('Green ticked', (await green.getAttribute('aria-checked')) === 'true');
  const ground = await green.evaluate((one) => getComputedStyle(one).backgroundColor);
  expect(`the ticked colour not grounded in the accent (${dark.accent}, ${dark.soft}), got ${ground}`, ground !== dark.accent && ground !== dark.soft);
  await page.keyboard.press('Escape');
  // An option's button is its own size beside it, and the option is chosen by pressing it as ever.
  const skipped = dropdown.getByRole('option', { name: /skipped/ });
  await skipped.waitFor();
  const sized = await skipped.evaluate((one) => [one.getBoundingClientRect().width, one.querySelector('.hue-open').getBoundingClientRect().width]);
  expect(`the colour button beside an option its own size, got ${JSON.stringify(sized)}`, sized[1] <= 40 && sized[1] < sized[0] / 3);
  await skipped.click();
  await page.locator('.cell-edit').waitFor({ state: 'detached' });
  await grid().getByRole('button', { name: 'Result of Build 1', exact: true }).getByText('skipped').waitFor();
  await drawnAs('.table-main table.grid tbody .tag', { failed: dark.red, passed: dark.green }, 'passed given Green from a cell');
  expect('the daemon keeping both', JSON.stringify((await fieldOf('builds', 'result'))?.colours_chosen) === '{"failed":"red","passed":"green"}');

  // ---- back to as declared, from a cell's dropdown: Kind declares check blue
  await drawnAs('.table-main table.grid tbody .tag', { check: dark.blue }, 'check drawn as its table declares it');
  const kindOf = async () => {
    await grid().getByRole('button', { name: 'Kind of Build 2', exact: true }).click();
    await dropdown.getByRole('option', { name: /check/ }).waitFor();
    await dropdown.getByRole('button', { name: 'Colour of check', exact: true }).click();
    const colours = dropdown.getByRole('radiogroup', { name: 'Colour of check' });
    await colours.waitFor();
    return colours;
  };
  let kinds = await kindOf();
  expect('no As declared where nobody chose another colour', (await kinds.getByRole('radio', { name: 'As declared' }).count()) === 0);
  await kinds.getByRole('radio', { name: 'Purple', exact: true }).click();
  await dropdown.getByRole('option', { name: /check/ }).locator('.tag.hue-purple').waitFor();
  await dropdown.getByRole('option', { name: /check/ }).click();
  await page.locator('.cell-edit').waitFor({ state: 'detached' });
  await drawnAs('.table-main table.grid tbody .tag', { check: dark.purple }, 'check given Purple from a cell');
  kinds = await kindOf();
  const declaredLine = kinds.getByRole('radio', { name: 'As declared', exact: true });
  await declaredLine.waitFor();
  expect('As declared first, with the declared colour\'s swatch', (await kinds.getByRole('radio').first().innerText()).trim() === 'As declared' && (await declaredLine.locator('.hue-swatch.hue-blue').count()) === 1);
  const crowdedBack = await pageCrowded(page, '.cell-edit .select-menu');
  expect(`nothing of the colours over anything else with As declared: ${crowdedBack.join('; ')}`, crowdedBack.length === 0);
  await page.screenshot({ path: `${out}/hued-2-declared-${scheme}${looked}.png` });
  await declaredLine.click();
  await dropdown.getByRole('option', { name: /check/ }).locator('.tag.hue-blue').waitFor();
  await dropdown.getByRole('option', { name: /check/ }).click();
  await page.locator('.cell-edit').waitFor({ state: 'detached' });
  await drawnAs('.table-main table.grid tbody .tag', { check: dark.blue }, 'check back to as declared');
  expect('the daemon keeping no colour chosen of check', JSON.stringify((await fieldOf('builds', 'kind'))?.colours_chosen ?? {}) === '{}' && JSON.stringify((await fieldOf('builds', 'kind'))?.colours) === '{"check":"blue"}');

  // ---- the board by result: column heads and cards
  await page.getByRole('tab', { name: /^Lanes/ }).click();
  await page.locator('.table-main .column .card').first().waitFor();
  const board = await drawnAs('.table-main .column-head .tag', { failed: dark.red, passed: dark.green, skipped: null }, 'the board\'s column heads');
  expect(`skipped in a colour of its own, neither red nor green, got ${JSON.stringify(board)}`, board.skipped[0] !== dark.red && board.skipped[0] !== dark.green);
  await page.screenshot({ path: `${out}/hued-3-board-${scheme}${looked}.png` });
  // On a board by kind each card says its result, as a chip in its colour.
  await page.getByRole('tab', { name: /^Kinds/ }).click();
  await page.locator('.table-main .column[aria-label="check"] .card').first().waitFor();
  await drawnAs('.table-main .column .card .tag', { failed: dark.red, passed: dark.green, skipped: board.skipped[0] }, 'the board\'s cards');
  await page.screenshot({ path: `${out}/hued-3-cards-${scheme}${looked}.png` });

  // ---- the chart coloured by result: points and legend
  const charted = async (want, where) => {
    await page.getByRole('tab', { name: /^Charted/ }).click();
    await page.locator('.table-main .chart-legend[aria-label="Coloured by Result"]').waitFor();
    const legend = await page.locator('.table-main .chart-legend li:not(.chart-legend-head)').evaluateAll((all) => all.map((one) => [one.textContent.trim(), getComputedStyle(one.querySelector('.chart-point')).fill]));
    expect(`${where}: the legend passed green, failed red and skipped the palette's, ${JSON.stringify(want)}, got ${JSON.stringify(legend)}`, JSON.stringify(legend) === JSON.stringify([['passed', want.green], ['failed', want.red], ['skipped', want.chart7]]));
    // The panels are drawn once their box is measured, which may be a moment after the legend: wait for the points
    // themselves, bounded, and say how the chart stood if they never come.
    const fills = { passed: want.green, failed: want.red, skipped: want.chart7 };
    const drawn = await page
      .waitForFunction(
        (fills) => {
          const series = [...document.querySelectorAll('.table-main .chart-layout g[data-series]')];
          return series.length === 3 && series.every((one) => {
            const seen = new Set([...one.querySelectorAll('.chart-point')].map((point) => getComputedStyle(point).fill));
            return seen.size === 1 && [...seen][0] === fills[one.dataset.series];
          });
        },
        fills,
        { timeout: 15_000 },
      )
      .catch(() => null);
    const chart = await page.evaluate(() => {
      const points = [...document.querySelectorAll('.table-main .chart-layout g[data-series]')].map((one) => [one.dataset.series, [...new Set([...one.querySelectorAll('.chart-point')].map((point) => getComputedStyle(point).fill))]]);
      const panels = [...document.querySelectorAll('.table-main .chart-panel')].map((one) => ({ width: one.querySelector('.chart-plot')?.clientWidth, svgs: one.querySelectorAll('svg').length }));
      return { points, panels, layout: document.querySelector('.table-main .chart-layout')?.dataset.kind ?? null };
    });
    const points = chart.points;
    expect(`${where}: each series' points in its colour, got ${JSON.stringify(points)} (the chart laid out as ${chart.layout}, its panels ${JSON.stringify(chart.panels)})`, drawn !== null && points.length === 3 && points.every(([name, seen]) => seen.length === 1 && seen[0] === fills[name]));
    expect(`${where}: no colour the accent ${want.accent}`, ![want.red, want.green].includes(want.accent));
  };
  await charted(dark, 'in dark');
  await page.screenshot({ path: `${out}/hued-4-chart-${scheme}${looked}.png` });

  // ---- the other scheme: each colour the other theme's own
  const other = scheme === 'dark' ? 'light' : 'dark';
  await page.emulateMedia({ colorScheme: other });
  await page.waitForFunction((light) => document.documentElement.hasAttribute('data-light') === light, other === 'light');
  const otherHues = await hues();
  expect(`red and green stepped for ${other}, got ${JSON.stringify([dark, otherHues])}`, otherHues.red !== dark.red && otherHues.green !== dark.green);
  await charted(otherHues, `in ${other}`);
  await page.screenshot({ path: `${out}/hued-4-chart-${other}${looked}.png` });
  await page.getByRole('tab', { name: /^Kinds/ }).click();
  await page.locator('.table-main .column[aria-label="check"] .card').first().waitFor();
  await drawnAs('.table-main .column .card .tag', { failed: otherHues.red, passed: otherHues.green }, `the board's cards in ${other}`);
  await page.screenshot({ path: `${out}/hued-3-cards-${other}${looked}.png` });
  await page.emulateMedia({ colorScheme: scheme });
  await page.waitForFunction((light) => document.documentElement.hasAttribute('data-light') === light, scheme === 'light');

  // ---- a table only what keeps it writes: Options all the same, for its colours
  await show('Runs', 'Shop runs');
  await grid().locator('tbody tr[data-row]').first().waitFor();
  await openMenu('Result');
  const kept = await lines();
  expect(`Options and nothing else of what changes the columns in a kept table's choice, got ${kept.join(' | ')}`, kept[0] === 'Options' && !kept.some((one) => ['Change type', 'Insert left', 'Insert right', 'Duplicate column', 'Delete column'].includes(one)));
  await menu().getByRole('menuitem', { name: /^Options/ }).click();
  expect('what a kept choice offers neither added to, renamed nor taken away', (await menu().getByRole('button', { name: /^(Rename|Remove) / }).count()) === 0 && (await menu().getByLabel(/^Add something/).count()) === 0);
  await menu().locator('.options-edit [data-option="failed"] .tag.hue-pink').waitFor();
  await menu().getByRole('button', { name: 'Colour of failed', exact: true }).click();
  const failedPick = menu().getByRole('radiogroup', { name: 'Colour of failed' });
  await failedPick.waitFor();
  expect('no As declared where the colour is the declared one', (await failedPick.getByRole('radio', { name: 'As declared' }).count()) === 0);
  await failedPick.getByRole('radio', { name: 'Red', exact: true }).click();
  await menu().locator('.options-edit [data-option="failed"] .tag.hue-red').waitFor();
  // Passed, which the table declares nothing of, offers no As declared.
  await menu().getByRole('button', { name: 'Colour of passed', exact: true }).click();
  const passedPick = menu().getByRole('radiogroup', { name: 'Colour of passed' });
  await passedPick.waitFor();
  expect('no As declared of an option the table declares no colour of', (await passedPick.getByRole('radio', { name: 'As declared' }).count()) === 0);
  await menu().getByRole('button', { name: /All options/ }).click();
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await menu().waitFor({ state: 'detached' });
  const keptHues = await hues();
  await drawnAs('.table-main table.grid tbody .tag', { failed: keptHues.red }, 'a kept table\'s failed given Red');
  await page.screenshot({ path: `${out}/hued-5-kept-${scheme}${looked}.png` });
  // Back to as declared from the column's Options: pink, as the table declares it, and nothing kept as chosen.
  await openMenu('Result');
  await menu().getByRole('menuitem', { name: /^Options/ }).click();
  await menu().getByRole('button', { name: 'Colour of failed', exact: true }).click();
  await menu().getByRole('radiogroup', { name: 'Colour of failed' }).getByRole('radio', { name: 'As declared', exact: true }).click();
  await menu().locator('.options-edit [data-option="failed"] .tag.hue-pink').waitFor();
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await menu().waitFor({ state: 'detached' });
  await drawnAs('.table-main table.grid tbody .tag', { failed: keptHues.pink }, 'a kept table\'s failed back to as declared');
  expect('the daemon keeping no colour chosen of failed', JSON.stringify((await fieldOf('runs', 'result'))?.colours_chosen ?? {}) === '{}');

  await context.close();
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
  // Where it stood as it failed, to be looked at.
  await shown?.screenshot({ path: `${out}/hued-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`each option of a choice in the colour a person chose, from a column's Options and a cell's dropdown, on the table's chips, the board's and the chart's, in dark and light, and of a kept table; pictures are in ${out}`);
