// A run's page shows its steps as a graph on a canvas, with their list beside it (`views/rungraph.tsx`, `rungraph.ts`,
// card 930), as a CI service's run summary shows a workflow's.
//
//   DAEMON=../target/debug/factory node scripts/rungraph.mjs [out-dir]
//
// Ada applies from a terminal three blueprints of her own. A run of four steps one after another (`night`) draws
// four nodes left to right in their order with three edges, one from each to the next, fitted in its canvas as it
// opens (every node inside it), and lists the four beside it, each with its mark and how long it took. Pressing the
// second node chooses it in both and opens it in the drawer: how it stands, its action, how long it took, and what it
// gave. In the list, j goes to the next step and Enter opens it. Zoom in grows the nodes about the canvas's middle, and
// Fit fits them again. The graph is the steps' first view, Graph, in their one row of views, the only tablist on the
// page (card 975), with the path of boxes over it in both views and its line under the view chosen once it has slid
// there: All steps shows them as a table, and is kept across a reload; Graph again, its Layout offering no Group by. A view of their own,
// filtered to the second and third steps and laid out as a graph, draws those two nodes and the edge between them. A run
// whose fourth step failed (`failing`) shows that node failed. A run waiting on an event (`waiting`) shows its first
// step ended and its wait running; the event said from a terminal, the page shows the wait ended and the last step
// ended, with no reload (`rungraph-*-<scheme>.png`). The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a run's steps as a graph beside their list (`views/rungraph.tsx`, card 930): a run of four steps one after another
// four nodes left to right in order with three edges, every node inside the canvas as it opens, the four listed with
// how long each took; the second node pressed chosen in both and opened in the drawer (Status Ended, Action shell,
// Took, what it gave); j choosing the next line and Enter opening it; Zoom in growing the nodes and Fit fitting them
// again; the path of boxes over the views in Graph, in All steps and in Graph after a reload, and Steps where it was
// first drawn once the path has come (its row held while it is read, card 912); one tablist on the page, its views
// Graph and All steps (card 975), the row's line under the view chosen by element boxes once it has slid there (each
// picture taken then); All steps showing the steps' table, kept across a reload, and Graph again drawing the same
// four nodes and edges, its Layout offering the ways to lay it out and no Group by; a view of their own filtered to
// the middle two steps and laid out as a graph drawing those two and the edge between them; a run whose fourth step
// failed showing that node failed and the three before it ended; a run waiting on an event its wait running, and once
// the event is said from a terminal the wait and the last step ended with no reload (`rungraph-*-<scheme>.png`). Run
// it with `SCHEME=light` too.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `rungraph-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const ok = (key) => ({ key, do: 'shell', with: { cmd: [binary, 'help'] } });
const BLUEPRINTS = [
  blueprint({ name: 'night', description: "The night's four steps, one after another.", holds: ['shell'], steps: ['first', 'second', 'third', 'fourth'].map(ok) }),
  blueprint({ name: 'failing', description: 'Three steps that go well and one that fails.', holds: ['shell'], steps: [...['first', 'second', 'third'].map(ok), { key: 'fourth', do: 'shell', with: { cmd: [binary, '--no-such-flag'] } }] }),
  blueprint({ name: 'waiting', description: 'A step, a wait for a word, and a step.', holds: ['shell'], steps: [ok('first'), { key: 'held', do: 'wait', with: { event: 'waiting.go' } }, ok('last')] }),
];

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  for (const text of BLUEPRINTS) await loaded(cli, home, text);
  const applied = async (name, wait) => JSON.parse((await cli('api', 'POST', '/api/apply', '--body', JSON.stringify({ blueprint: name, wait }))).stdout);
  const night = await applied('night', true);
  const failing = await applied('failing', true);
  const waiting = await applied('waiting', false);
  for (const [name, one] of [['night', night], ['failing', failing], ['waiting', waiting]]) if (!one.run) throw new Error(`expected a run of ${name}, got ${JSON.stringify(one)}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const page = await browser.newPage({ viewport: { width: 1440, height: 960 }, colorScheme: scheme });
  pages.push(page);
  page.on('pageerror', (err) => problems.push(err.message));
  let loads = 0;
  page.on('load', () => (loads += 1));
  // Where the Steps head is as a run's page is first drawn, measured as it is put on the page, before that frame is
  // painted: the page holds its place while it reads (card 912), and the path of boxes coming does not move it.
  await page.addInitScript(() => {
    new MutationObserver((_, seen) => {
      const head = document.querySelector('.view:not([hidden]) .run-steps-head');
      if (!head || window.stepsFirst !== undefined) return;
      window.stepsFirst = { top: head.getBoundingClientRect().top, path: document.querySelector('.view:not([hidden]) .run-boxes:not(.run-boxes-held)') !== null };
      seen.disconnect();
    }).observe(document, { childList: true, subtree: true });
  });
  await page.goto(`${url}/run/${night.run}`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const graph = page.locator('.view:not([hidden]) .run-graph');
  /** The graph as drawn, by element boxes: each node, each edge, the canvas, and the list's lines. */
  const drawn = () =>
    graph.evaluate((root) => {
      const canvas = root.querySelector('.run-canvas').getBoundingClientRect();
      const nodes = [...root.querySelectorAll('.run-node')].map((one) => {
        const box = one.getBoundingClientRect();
        return { key: one.dataset.node, lit: one.dataset.lit, left: box.left, right: box.right, top: box.top, bottom: box.bottom, chosen: one.classList.contains('chosen') };
      });
      const edges = [...root.querySelectorAll('.run-edge')].map((one) => `${one.dataset.from}>${one.dataset.to}`);
      const lines = [...root.querySelectorAll('.run-list-line[data-node]')].map((one) => ({ key: one.dataset.node, words: one.textContent, chosen: one.getAttribute('aria-current') === 'true' }));
      return { canvas: { left: canvas.left, right: canvas.right, top: canvas.top, bottom: canvas.bottom }, nodes, edges, lines, fitted: root.querySelector('.run-canvas').hasAttribute('data-fitted') };
    });
  /** Waits for the graph to come to what `ok` asks, by what the page shows. */
  const until = async (ok, what) => {
    for (let frames = 0; frames < 600; frames += 1) {
      const now = await drawn().catch(() => null);
      if (now && ok(now)) return now;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
    throw new Error(`expected ${what}, got ${JSON.stringify(await drawn().catch((err) => String(err)))}`);
  };
  const inside = (node, canvas) => node.left >= canvas.left - 0.5 && node.right <= canvas.right + 0.5 && node.top >= canvas.top - 0.5 && node.bottom <= canvas.bottom + 0.5;

  // ── Four steps: four nodes in order, three edges, fitted ───────────────
  await graph.waitFor();
  const four = await until((now) => now.nodes.length === 4, 'four nodes');
  expect(`the four in their order, left to right, got ${JSON.stringify(four.nodes.map((one) => [one.key, Math.round(one.left)]))}`, JSON.stringify(four.nodes.map((one) => one.key)) === JSON.stringify(['first', 'second', 'third', 'fourth']) && four.nodes.every((one, at) => at === 0 || one.left > four.nodes[at - 1].right));
  expect(`three edges, each to the next, got ${JSON.stringify(four.edges)}`, JSON.stringify(four.edges) === JSON.stringify(['first>second', 'second>third', 'third>fourth']));
  expect(`every node ended, got ${JSON.stringify(four.nodes.map((one) => one.lit))}`, four.nodes.every((one) => one.lit === 'ok'));
  expect(`fitted in its canvas as it opens, got ${JSON.stringify(four)}`, four.fitted && four.nodes.every((one) => inside(one, four.canvas)));
  expect(`the four listed beside it with how long each took, got ${JSON.stringify(four.lines)}`, four.lines.map((one) => one.key).join() === 'first,second,third,fourth' && four.lines.every((one) => /\d/.test(one.words)));
  const viewRow = page.locator('.view:not([hidden]) .pipeline-run [role="tablist"]');
  // Its path in one line above its views, its summary, whichever view shows (card 975): its four boxes over the row of
  // views, by their boxes.
  const pathAbove = async (shown) => {
    const path = page.locator('.view:not([hidden]) .pipeline-run .run-boxes:not(.run-boxes-held)');
    await path.waitFor();
    const [over, row] = [await path.boundingBox(), await viewRow.boundingBox()];
    expect(`the path's four boxes over the views in ${shown}, got ${JSON.stringify({ boxes: await path.locator('.run-box').count(), over, row })}`, (await path.locator('.run-box').count()) === 4 && over.y + over.height <= row.y);
  };
  // The row's one line under the view chosen, by element boxes, once it has slid there: what is drawn under a tab is
  // never the line on its way, nor where the tab chosen before was.
  const lineUnder = async (name) => {
    let got = null;
    for (let frames = 0; frames < 120; frames += 1) {
      got = await viewRow.evaluate(async (row, name) => {
        const mark = row.querySelector(':scope > .slide-mark');
        await Promise.all(mark.getAnimations().map((one) => one.finished));
        const tab = [...row.querySelectorAll('[role="tab"]')].find((one) => one.textContent.trim() === name);
        const box = (one) => {
          const at = one.getBoundingClientRect();
          return { left: at.left, right: at.right, bottom: at.bottom };
        };
        return { tab: box(tab), mark: box(mark), chosen: tab.getAttribute('aria-selected') === 'true', still: mark.getAnimations().length === 0 };
      }, name);
      if (got.chosen && got.still && Math.abs(got.mark.left - got.tab.left) <= 1 && Math.abs(got.mark.right - got.tab.right) <= 1 && Math.abs(got.mark.bottom - got.tab.bottom) <= 1) return;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
    throw new Error(`expected the row's line under ${name}, chosen, once it stopped sliding, got ${JSON.stringify(got)}`);
  };
  // Steps where it was first drawn, the path come since: its row was held from the first frame.
  const heldPlace = async (when) => {
    const first = await page.evaluate(() => window.stepsFirst);
    const now = (await page.locator('.view:not([hidden]) .run-steps-head').boundingBox()).y;
    expect(`Steps where it was first drawn ${when}, the path drawn since, got ${JSON.stringify({ first, now })}`, first && Math.abs(first.top - now) <= 0.5);
    return first;
  };
  await pathAbove('Graph');
  await heldPlace('as the run opened');
  await lineUnder('Graph');
  await page.screenshot({ path: `${out}/rungraph-1-fitted-${scheme}.png` });

  // ── A node pressed: chosen in both, opened in the drawer ───────────────
  await graph.locator('.run-node[data-node="second"]').click();
  const opened = drawerAtRest(page);
  await opened.locator('.step-inside[data-step="second"]').waitFor();
  const about = await opened.locator('.step-about').innerText();
  expect(`what the step is said in the drawer, got "${about}"`, /Status\s+Ended/.test(about) && /Action\s+shell/.test(about) && /Took/.test(about));
  expect('what it gave shown', (await opened.locator('.step-part-gave, .step-gave').count()) > 0);
  const chosen = await drawn();
  expect(`the node and its line chosen, got ${JSON.stringify(chosen)}`, chosen.nodes.find((one) => one.key === 'second').chosen && chosen.lines.find((one) => one.key === 'second').chosen);
  await page.screenshot({ path: `${out}/rungraph-2-opened-${scheme}.png` });

  // ── The list by the keys: j to the next, Enter to open ─────────────────
  await graph.locator('.run-list-line[data-node="second"]').focus();
  await page.keyboard.press('j');
  await until((now) => now.lines.find((one) => one.key === 'third')?.chosen, 'j to choose the next step');
  await page.keyboard.press('Enter');
  await drawerAtRest(page).locator('.step-inside[data-step="third"]').waitFor();
  await page.keyboard.press('Escape');

  // ── Zoom and Fit ───────────────────────────────────────────────────────
  const width = (now) => now.nodes[0].right - now.nodes[0].left;
  // The drawer put away gives its room back to the page, and the graph, fitted as its canvas grows (a resize it is
  // told of a moment later), is fitted again to it: what Fit is to come back to. Read before that, on a busy machine,
  // the width was of the narrower canvas, and Fit, fitting the wider one, never came back to it (card 965).
  await page.locator('.main > .drawer, .main > .drawer-leaving').waitFor({ state: 'detached' });
  let was = null;
  const settled = await until((now) => {
    const same = was !== null && now.fitted && now.canvas.right === was.canvas.right && now.canvas.left === was.canvas.left && width(now) === width(was);
    was = now;
    return same;
  }, 'the graph fitted again to the room the drawer gave back, the same two frames running');
  const before = width(settled);
  await graph.getByRole('button', { name: 'Zoom in' }).click();
  const larger = await until((now) => width(now) > before * 1.2, 'Zoom in to grow the nodes');
  expect('the graph no longer said to be fitted once zoomed', !larger.fitted);
  await graph.getByRole('button', { name: 'Fit', exact: true }).click();
  const fit = await until((now) => now.fitted && Math.abs(width(now) - before) < 1, 'Fit to fit it again');
  expect('every node inside the canvas once fitted again', fit.nodes.every((one) => inside(one, fit.canvas)));

  // ── One row of views: Graph, then All steps, a table, kept ─────────────
  const lists = viewRow;
  expect(`one tablist on the page, got ${await lists.count()}`, (await lists.count()) === 1);
  const tabs = lists.getByRole('tab');
  expect(`its views Graph and All steps, Graph chosen, got ${JSON.stringify(await tabs.allInnerTexts())}`, JSON.stringify((await tabs.allInnerTexts()).map((one) => one.trim())) === JSON.stringify(['Graph', 'All steps']) && (await tabs.first().getAttribute('aria-selected')) === 'true');
  await lists.getByRole('tab', { name: 'All steps' }).click();
  await page.locator('.view:not([hidden]) .pipeline-run tr[data-row$="/fourth"]').waitFor();
  expect('no graph while the table shows', (await graph.count()) === 0);
  await pathAbove('All steps');
  await heldPlace('as the run opened');
  await lineUnder('All steps');
  await page.screenshot({ path: `${out}/rungraph-6-table-${scheme}.png` });
  await page.reload();
  await page.locator('.view:not([hidden]) .pipeline-run tr[data-row$="/fourth"]').waitFor();
  await page.locator('.view:not([hidden]) .pipeline-run [role="tablist"]').getByRole('tab', { name: 'Graph' }).click();
  const again = await until((now) => now.nodes.length === 4 && now.fitted, 'the graph again, as it was');
  expect(`the same four nodes and edges as before, got ${JSON.stringify(again)}`, JSON.stringify(again.nodes.map((one) => one.key)) === JSON.stringify(four.nodes.map((one) => one.key)) && JSON.stringify(again.edges) === JSON.stringify(four.edges));
  await pathAbove('Graph, after a reload');
  await heldPlace('as it was read again');
  await lineUnder('Graph');
  // Its Layout offers the ways a view is laid out, and nothing of the graph it stands in for that this one would not use.
  await page.locator('.view:not([hidden]) .run-steps-head').getByRole('button', { name: /^Layout/ }).click();
  const panel = page.getByRole('dialog', { name: 'Layout' });
  await panel.getByRole('radiogroup', { name: 'Laid out as' }).waitFor();
  expect(`Graph and Table among its ways and no Group by, got ${await panel.innerText()}`, (await panel.getByRole('radio', { name: /Graph/ }).count()) === 1 && (await panel.getByRole('radio', { name: /Table/ }).count()) === 1 && (await panel.getByLabel('Group by').count()) === 0);
  await page.screenshot({ path: `${out}/rungraph-8-layout-${scheme}.png` });
  await page.keyboard.press('Escape');
  await panel.waitFor({ state: 'detached' });
  await page.screenshot({ path: `${out}/rungraph-7-graph-${scheme}.png` });
  // A view of their own, as + makes one, kept as this browser keeps a list's views: what it leaves out is left out of the graph.
  await page.evaluate(() => {
    const widths = { title: 160, status: 100, action: 120, desired: 220, track: 100, started: 110, took: 80, made: 300 };
    const views = [
      { name: 'Graph', kind: 'graph', by: null },
      { name: 'All steps', kind: 'table', by: null, widths },
      { name: 'Between', kind: 'graph', by: null, saved: true, filter: [{ field: 'title', is: 'lacks', value: 'f' }] },
    ];
    localStorage.setItem('client.listviews.@.@steps', JSON.stringify(views));
  });
  await page.reload();
  await page.locator('.view:not([hidden]) .pipeline-run [role="tablist"]').getByRole('tab', { name: 'Between' }).click();
  const between = await until((now) => now.nodes.length === 2, 'the two steps the view shows');
  expect(`the second and third steps and the edge between them, got ${JSON.stringify(between)}`, JSON.stringify(between.nodes.map((one) => one.key)) === '["second","third"]' && JSON.stringify(between.edges) === '["second>third"]');
  await page.locator('.view:not([hidden]) .pipeline-run [role="tablist"]').getByRole('tab', { name: 'Graph' }).click();
  await until((now) => now.nodes.length === 4, 'all four again in Graph');

  // ── A failed run: its failed node plain to see ─────────────────────────
  await page.goto(`${url}/run/${failing.run}`);
  const fell = await until((now) => now.nodes.length === 4 && now.nodes.at(-1).lit === 'failed', "the failed run's fourth node failed");
  expect(`the three before it ended, got ${JSON.stringify(fell.nodes.map((one) => one.lit))}`, fell.nodes.slice(0, 3).every((one) => one.lit === 'ok'));
  await page.screenshot({ path: `${out}/rungraph-3-failed-${scheme}.png` });

  // ── A run under way: it goes on on the page, with no reload ────────────
  await page.goto(`${url}/run/${waiting.run}`);
  await until((now) => now.nodes.find((one) => one.key === 'held')?.lit === 'running' && now.nodes.find((one) => one.key === 'first')?.lit === 'ok', 'the wait running after its first step');
  await page.screenshot({ path: `${out}/rungraph-4-waiting-${scheme}.png` });
  const loadsBefore = loads;
  await cli('emit', 'waiting.go');
  const went = await until((now) => now.nodes.find((one) => one.key === 'last')?.lit === 'ok', 'the last step ended once the word is said');
  expect(`the wait ended, and the page not read again, got ${JSON.stringify(went.nodes.map((one) => [one.key, one.lit]))}, ${loads - loadsBefore} loads`, went.nodes.find((one) => one.key === 'held').lit === 'ok' && loads === loadsBefore);
  await page.screenshot({ path: `${out}/rungraph-5-went-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/rungraph-failed-${nth}.png` }).catch(() => undefined);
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
