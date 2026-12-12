// A project's Pipelines page as one table, and a view of it laid out as a
// graph (`views/pipelines.tsx` over `ui/src/pipelinerows.ts`; the Graph
// layout `views/rowgraph.tsx` over `ui/src/rowgraph.ts`, drawn by the one
// stage `views/graphstage.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/pipelinetable.mjs [out-dir]
//
// The insights example's Build times and Merge trains set from a terminal
// and a build and a train said by a script (`--from gate.sh`), beside a
// pipeline of the project's own, run once. Held here:
//
//   - the page is headed with the pipelines mark, as its line in the side
//     panel is (a drawing, not the play triangle), and lists the three as
//     rows of a table, each saying what it does, what sets it off and
//     what it writes or runs (`build.ran → Build times`, card 901: no kind
//     beside), its name, Does and Blueprint its first columns; a row's
//     title opens it in the drawer;
//   - the view's search holds the table to Merge trains alone, and to all
//     three again once it is emptied;
//   - its Pipelines view laid out as a graph draws three pipelines, their three sources and
//     two tables (eight things) and five links, said by the stage and each
//     thing named where it is drawn (every name written, shortened where it
//     must be, whole where the pointer is over it), inside the stage's box; its legend
//     says the rows, the sources and the tables;
//   - gathered by its state, the legend says how many are on;
//   - a pipeline pressed where it is drawn opens it in the drawer, as its
//     row does; a table pressed opens that table;
//   - searched, the graph holds what the search finds and what it names;
//   - a board laid out as a graph draws its two cards and the line from
//     the shelves to the floor they wait on, and a card pressed opens it;
//   - at a phone's width nothing scrolls sideways, the stage is in the
//     window, and a pipeline tapped where it is drawn opens it;
//   - and nothing on a page throws.
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 809) the Pipelines page as one table and a view of it laid out as a graph: headed
// with the pipelines mark, as its side panel line is (not ▶); Build times, Merge trains and
// a pipeline of the project's own as rows, Name, Does and Blueprint first, each saying what
// it does (`build.ran → Build times`, `by hand → nightly`; card 901, no kind); a row's
// title opening it in the drawer; the view's search holding it to one row and back; its
// Pipelines view laid out as a graph (a view added would begin with no filter, and draw
// every process): eight things (three pipelines, three sources, two tables) and five links
// said by the stage, each thing said where it is seen inside the stage's box, none over
// another, most names written, the legend saying Pipelines 3, Sources 3, Tables 2; gathered
// by State, the legend On 2 first and a pipeline drawn in its state's colour (read off the
// canvas where it is seen); a pipeline pressed where it is drawn opening its drawer and
// chosen, a table pressed opening that table; searched, the graph holding what is found and
// what it names; at a phone's width (a phone of its own) the table and the graph with
// nothing scrolling sideways, the stage in the window and a pipeline tapped opening it;
// nothing thrown, the page never read again. `SCHEME=light` for the light
// (`pipelinetable-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { closeTools, openGroup, openLayout } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pipelinetable-data');
const home = join(out, 'pipelinetable-home');

const NIGHTLY = blueprint({ name: 'nightly', description: 'Builds the shop every night.', steps: [{ key: 'build', do: 'shell', with: { cmd: ['echo', 'built'] } }] });

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
let key = '';
/** Something said by a script outside, with a key that may say it. */
const said = (topic, body) => run(binary, ['emit', topic, '--from', 'gate.sh', '--data', JSON.stringify({ ...body, project: 'shop' }), '--token', key, '--url', url], { cwd: repo, env });

let failed = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  await cli('pipeline', 'set', 'shop', 'examples/insights/merge-trains.toml');
  await loaded(cli, home, NIGHTLY, '--project', 'shop');
  await cli('apply', 'nightly', '--project', 'shop');
  // A board whose cards wait on cards: the shelves on the floor.
  await cli('board', 'add', 'shop', 'Lay the floor');
  await cli('board', 'add', 'shop', 'Put the shelves up');
  await cli('board', 'set', 'shop-2', 'after=shop-1');
  key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:build.ran', '--scope', 'emit:train.landed', '--json')).stdout).token;
  await said('build.ran', { kind: 'check', built: 'gate', worktree: 'w1', seconds: 201, result: 'passed' });
  await said('train.landed', { release: 'abcdef0123', landed: 'Dec 1, 5:00 PM', on_main: 'no', commits: 3 });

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
  const context = await browser.newContext({ viewport: { width: 1360, height: 900 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  last = page;
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes').waitFor();
  let loads = 0;
  page.on('load', () => (loads += 1));

  // ── The page: its mark, and a row a pipeline ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const list = page.locator('.view:not([hidden]) .pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  expect('the page headed with the pipelines mark, a drawing', (await list.locator('h1 .pipelines-mark svg').count()) === 1);
  const rows = ['fill:Build times', 'fill:Merge trains', 'runs:nightly'];
  for (const id of rows) await list.locator(`tr[data-row="${id}"]`).waitFor();
  const columns = await list.evaluate((at) => {
    const heads = [...at.querySelectorAll('table.grid thead tr:last-child th')].map((th) => th.dataset.column);
    const nth = heads.indexOf('does');
    return { heads: heads.slice(0, 3), does: Object.fromEntries([...at.querySelectorAll('tbody tr[data-row]')].map((tr) => [tr.dataset.row, tr.children[nth]?.textContent?.trim()])) };
  });
  expect(`its first columns Name, Does and Blueprint, got ${columns.heads.join(', ')}`, columns.heads.join() === 'title,does,blueprint');
  const does = columns.does;
  expect(`each row what it does, got ${JSON.stringify(does)}`, does['fill:Build times'] === 'build.ran → Build times' && does['fill:Merge trains'] === 'train.landed → Merge trains' && does['runs:nightly'] === 'by hand → nightly');
  // Its line in the side panel is drawn with the same mark, and not the play triangle.
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const line = page.locator('.nav [data-project="shop"]').getByRole('button', { name: /Pipelines/ }).first();
  await line.waitFor();
  const drawnWith = await line.evaluate((one) => {
    const whole = one.closest('[data-place]') ?? one.parentElement;
    return { words: whole?.textContent ?? '', signs: whole?.querySelectorAll('svg.sign').length ?? 0 };
  });
  expect(`the side panel line of Pipelines drawn with the mark, not ▶, got ${JSON.stringify(drawnWith)}`, !drawnWith.words.includes('▶') && drawnWith.signs >= 1);
  await page.screenshot({ path: `${out}/pipelinetable-1-${scheme}.png` });
  await list.locator('tr[data-row="fill:Build times"] .cell-opens').click();
  const drawn = page.locator('.drawer');
  await drawn.locator('.pipeline-about[data-fill="Build times"] .pipeline-step[data-step="Source"]').waitFor();
  await drawerAtRest(page).waitFor();
  await page.screenshot({ path: `${out}/pipelinetable-2-drawer-${scheme}.png` });
  const shut = async () => {
    await drawn.getByRole('button', { name: 'Close', exact: true }).first().click();
    await drawn.waitFor({ state: 'hidden' });
  };
  await shut();

  // ── The view's search ──
  const shown = () => list.locator('tbody tr[data-row]').evaluateAll((all) => all.map((one) => one.dataset.row));
  const search = async (words) => {
    const box = list.getByLabel('Search the pipelines of this view');
    if ((await box.count()) === 0) await list.getByRole('button', { name: 'Search pipelines' }).click();
    await box.fill(words);
  };
  await search('trains');
  await page.waitForFunction(() => document.querySelectorAll('.view:not([hidden]) .pipelines-page tbody tr[data-row]').length === 1);
  expect(`the search to hold it to Merge trains, got ${await shown()}`, (await shown())[0] === 'fill:Merge trains');
  await search('');
  await page.waitForFunction(() => document.querySelectorAll('.view:not([hidden]) .pipelines-page tbody tr[data-row]').length === 3);

  // ── The Pipelines view laid out as a graph ──
  // Its Pipelines view, held to the label, laid out so (card 858): a view added begins with no filter, as Notion's does,
  // and would draw every process of the project.
  // Its layout is a line of the page's settings, in the panel its gear opens beside it (card 883).
  const asGraph = async (on, at) => {
    const layout = await openLayout(on);
    await layout.getByRole('radiogroup', { name: 'Laid out as' }).getByRole('radio', { name: /Graph/ }).click();
    await closeTools(on);
    await at.getByRole('tablist', { name: 'Views' }).getByRole('tab', { name: 'Pipelines', exact: true, selected: true }).waitFor();
    await at.locator('.graph-stage').waitFor();
  };
  await asGraph(page, list);
  const stage = list.locator('.graph-stage');
  const settled = () =>
    page.waitForFunction(() => {
      const stage = document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage');
      return stage && stage.dataset.settled === 'yes' && [...stage.querySelectorAll('.graph-name')].every((one) => one.dataset.cx !== undefined);
    });
  await settled();
  expect(`eight things and five links, got ${await stage.getAttribute('data-nodes')} and ${await stage.getAttribute('data-edges')}`, (await stage.getAttribute('data-nodes')) === '8' && (await stage.getAttribute('data-edges')) === '5');
  const box = await stage.boundingBox();
  // Each thing is said where it is seen, its name written beside it where it fits among the others' (`graphstage.tsx`).
  const named = await stage.locator('.graph-name').evaluateAll((all) => all.map((one) => ({ id: one.dataset.node, title: one.textContent, written: !one.hidden, x: Number(one.dataset.cx), y: Number(one.dataset.cy) })));
  expect(`each thing said, got ${named.map((one) => one.title).join(', ')}`, named.length === 8 && ['Build times', 'Merge trains', 'nightly', 'By hand'].every((title) => named.some((one) => one.title === title)));
  expect(`every name written, got ${named.filter((one) => !one.written).map((one) => one.title).join(', ') || 'all'} left out`, named.every((one) => one.written));
  // No two things drawn one over the other.
  for (const one of named) for (const other of named) if (one !== other) expect(`${one.title} and ${other.title} apart`, Math.hypot(one.x - other.x, one.y - other.y) > 8);
  for (const one of named) expect(`${one.title} drawn inside the stage, at ${one.x},${one.y} of ${box.width}×${box.height}`, one.x >= 0 && one.y >= 0 && one.x <= box.width && one.y <= box.height);
  /** The legend's lines, each what is drawn in its colour and how many: `Pipelines3`. */
  const legend = () => list.locator('.rowgraph-legend li').evaluateAll((all) => all.map((one) => one.textContent.trim()).join('|'));
  expect(`the legend to say the pipelines, the sources and the tables, got ${await legend()}`, (await legend()) === 'Pipelines3|Sources3|Tables2');
  await page.screenshot({ path: `${out}/pipelinetable-3-graph-${scheme}.png` });
  // The whole name of a thing, however short it is written, as the pointer is over it.
  const long = named.find((one) => one.title.startsWith('build.ran, said by'));
  await page.mouse.move(box.x + long.x, box.y + long.y);
  // Said by the client's tip while the pointer rests there, which holds the words as `data-title` (card 1062).
  await page.waitForFunction((whole) => {
    const stage = document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage');
    return (stage?.getAttribute('title') ?? stage?.getAttribute('data-title')) === whole;
  }, long.title);
  await page.screenshot({ path: `${out}/pipelinetable-3-graph-pointed-${scheme}.png` });
  await page.mouse.move(box.x + 4, box.y + 4);

  // ── Gathered by its state: a colour each ──
  const group = await openGroup(page);
  await group.getByRole('radio', { name: /^State/ }).click();
  await closeTools(page);
  const legendSays = () => page.evaluate(() => [...document.querySelectorAll('.view:not([hidden]) .rowgraph-legend li')].map((one) => one.textContent.trim()).join('|'));
  await page
    .waitForFunction(() => [...document.querySelectorAll('.view:not([hidden]) .rowgraph-legend li')].map((one) => one.textContent.trim()).join('|').startsWith('On2|'), null, { timeout: 10_000 })
    .catch(async () => {
      throw new Error(`expected the legend to say two on, got ${await legendSays()}`);
    });
  // Each pipeline drawn in the colour its state has in the legend: read off the canvas where it is seen.
  await settled();
  await page.waitForFunction(() => {
    const stage = document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage');
    const mark = stage?.querySelector('.graph-name[data-node="fill:Build times"]');
    const dot = [...document.querySelectorAll('.view:not([hidden]) .rowgraph-legend li')].find((one) => one.textContent.startsWith('On'))?.querySelector('.graph-dot');
    const canvas = stage?.querySelector('canvas.graph-canvas');
    if (!mark || !dot || !canvas || mark.dataset.cx === undefined) return false;
    const ratio = canvas.width / canvas.getBoundingClientRect().width;
    const [r, g, b] = canvas.getContext('2d').getImageData(Math.round(Number(mark.dataset.cx) * ratio), Math.round(Number(mark.dataset.cy) * ratio), 1, 1).data;
    const want = getComputedStyle(dot).backgroundColor.match(/\d+/g).map(Number);
    return Math.abs(r - want[0]) + Math.abs(g - want[1]) + Math.abs(b - want[2]) < 40;
  });
  await page.screenshot({ path: `${out}/pipelinetable-4-grouped-${scheme}.png` });

  // ── A thing pressed opens it ──
  const press = async (id) => {
    // Where it is said to be once drawn for the stage as it is now: a drawer gone widens the stage, and its graph is
    // drawn again for that a frame later, its middle kept in the middle (`graphdraw.ts`), so each thing moves.
    await page.waitForFunction(() => {
      const stage = document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage');
      const canvas = stage?.querySelector('canvas.graph-canvas');
      return stage && canvas && stage.dataset.settled === 'yes' && Math.abs(canvas.width - Math.round(canvas.getBoundingClientRect().width * (window.devicePixelRatio || 1))) <= 1;
    });
    const at = await stage.locator(`.graph-name[data-node="${id}"]`).evaluate((one) => [Number(one.dataset.cx), Number(one.dataset.cy)]);
    const now = await stage.boundingBox();
    await page.mouse.click(now.x + at[0], now.y + at[1]);
  };
  await press('fill:Merge trains');
  await drawn.locator('.pipeline-about[data-fill="Merge trains"]').waitFor();
  expect('the pipeline pressed chosen in the graph', (await stage.getAttribute('data-chosen')) === 'fill:Merge trains');
  await shut();
  await press('~@tables:build-times');
  await page.locator('.view:not([hidden]) h1', { hasText: 'Build times' }).waitFor();
  await page.locator('.tabs .tab', { hasText: 'Shop pipelines' }).first().click();
  await settled();

  // ── Searched, the graph holds what is found and what it names ──
  await search('nightly');
  await page.waitForFunction(() => document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage')?.dataset.nodes === '2');
  expect('one link left', (await stage.getAttribute('data-edges')) === '1');
  await search('');
  await page.waitForFunction(() => document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage')?.dataset.nodes === '8');
  await settled();

  // ── A board laid out as a graph: a card a thing, a line to what it waits on ──
  await page.locator('.nav [data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  const board = page.locator('.view:not([hidden])');
  await board.locator('.board .card[data-card="shop-2"]').waitFor();
  await board.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^Graph/ }).click();
  await page.waitForFunction(() => {
    const stage = document.querySelector('.view:not([hidden]) .graph-stage');
    return stage && stage.dataset.settled === 'yes' && stage.dataset.nodes === '2' && stage.dataset.edges === '1' && [...stage.querySelectorAll('.graph-name')].every((one) => one.dataset.cx !== undefined);
  });
  await page.screenshot({ path: `${out}/pipelinetable-board-graph-${scheme}.png` });
  const cards = board.locator('.graph-stage');
  const shelves = await cards.locator('.graph-name[data-node="shop-2"]').evaluate((one) => [Number(one.dataset.cx), Number(one.dataset.cy)]);
  const where = await cards.boundingBox();
  await page.mouse.click(where.x + shelves[0], where.y + shelves[1]);
  const title = drawerAtRest(page).getByLabel('Title', { exact: true });
  await title.waitFor();
  expect(`the card pressed opened, got ${await title.inputValue()}`, (await title.inputValue()) === 'Put the shelves up');
  await shut();

  // ── At a phone's width, as a phone opens it ──
  const phones = await browser.newContext({ viewport: { width: 390, height: 844 }, colorScheme: scheme, isMobile: true, hasTouch: true });
  const phone = await phones.newPage();
  phone.setDefaultTimeout(20_000);
  const phoneErrors = (err) => problems.push(`on the phone: ${err.message}`);
  phone.on('pageerror', phoneErrors);
  last = phone;
  await phone.goto(url);
  await phone.getByLabel('Email').fill('ada@example.com');
  await phone.getByLabel('Password').fill('correct horse');
  await phone.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await phone.locator('.panes').waitFor();
  await phone.evaluate(() => (location.hash = '/pipelines/shop'));
  const small = phone.locator('.view:not([hidden]) .pipelines-page');
  for (const id of rows) await small.locator(`tr[data-row="${id}"]`).waitFor();
  const across = () => phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways on a phone, by ${await across()}`, (await across()) <= 0);
  await phone.screenshot({ path: `${out}/pipelinetable-5-phone-${scheme}.png` });
  await asGraph(phone, small);
  const tiny = small.locator('.graph-stage');
  await phone.waitForFunction(() => {
    const stage = document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage');
    return stage && stage.dataset.settled === 'yes' && stage.dataset.nodes === '8' && [...stage.querySelectorAll('.graph-name')].every((one) => one.dataset.cx !== undefined);
  });
  const room = await tiny.boundingBox();
  expect(`the stage in the window on a phone, got ${JSON.stringify(room)}`, room.x >= 0 && room.x + room.width <= 390 && room.height >= 200);
  expect(`nothing scrolling sideways on a phone with the graph, by ${await across()}`, (await across()) <= 0);
  await phone.screenshot({ path: `${out}/pipelinetable-6-phone-graph-${scheme}.png` });
  const spot = await tiny.locator('.graph-name[data-node="runs:nightly"]').evaluate((one) => [Number(one.dataset.cx), Number(one.dataset.cy)]);
  await phone.touchscreen.tap(room.x + spot[0], room.y + spot[1]);
  await phone.locator('.drawer .pipeline-about[data-pipeline="nightly"]').waitFor();
  // What the phone still had on its way to the daemon fails as its page is closed, which is no fault of the page's.
  phone.off('pageerror', phoneErrors);
  await phones.close();
  last = page;

  expect(`the page never read again, got ${loads} loads`, loads === 0);
  expect(`no error on a page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log('pipelinetable: ok');
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/pipelinetable-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
