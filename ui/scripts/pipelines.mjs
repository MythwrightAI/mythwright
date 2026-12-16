// A run as a pipeline run, and a project's pipelines (`views/pipelinerun.tsx`
// over `ui/src/steprows.ts`; `views/pipelines.tsx` over `ui/src/pipelines.ts`).
//
//   DAEMON=../target/debug/factory node scripts/pipelines.mjs [out-dir]
//
// A project's own pipeline, a blueprint loaded for it: a build that prints
// three hundred lines, a command that fails and is let fail, two after it
// (one writing twenty thousand lines), and a `call` of another pipeline;
// and beside it something else applied for the project. Each run once
// from a terminal, its page (opened by its address) lists both pipelines
// as rows of its table, each opened in the drawer with Run and a mark of
// its run, and under them, folded, everything
// else that has run there; Run pressed, the run's page opened as a tab
// called what it is a run of, its steps one table (card 899) in the order
// of the graph's layers, each said by its key with its status, action,
// how long it took and what it made (why the failure let fail failed),
// a row with a log opened into it in place: every one of the three
// hundred lines of the build, the last five hundred of the twenty
// thousand drawn and no more with the window before them drawn by Show
// earlier, both streams of the failure; the call opened into its child's
// steps, a table of their own in its row; a row closed and opened, and
// the rows open as they were left when another tab was shown and it
// again; the pipeline's row then with a
// mark of that run, which opens its page; the run's address copied and
// opened in a second page by somebody signing in, the tab opened and the
// bar saying its address; a line told about the run with a link to its
// page, as the preview's is, the link opening the run here as a tab and no
// page of the browser's, and what it is about opening it too; the run's
// row on Activity opening it; the project's triggers kept (`std/pipeline`),
// Run asking them as whoever presses, the run they begin under the row's
// key opened as a tab, and one they refuse (a row handing a pipeline what
// it takes no param for) said why on the page and in the presser's inbox;
// Run pressed at one moment on two pages, each opening the run its own
// press began and not the other's (`asked` of `pipeline.asked`,
// `/api/pipelines/begun`); nothing of either page over anything else or
// scrolling sideways at three widths and a phone's, plainly and with
// `LOOK="size=largest density=compact"`. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pipelines-data');
const home = join(out, 'pipelines-home');

/**
 * What a pipeline is called: a blueprint of the project's own, which is
 * called by a name with no `/`, and is listed as one of its pipelines for
 * that. Everything below names one by this.
 */
const pipeline = (short) => short;
/** What a run of the check is called: its blueprint, by its name whatever version runs, and run. */
const ranTitle = new RegExp(`${pipeline('check')} run`);

/**
 * Builds the shop and checks it: a build that prints three hundred
 * lines, tests that fail and are let fail, two beside them, and a
 * call of the deploy. Written whole here, since its tests are let fail.
 */
const CHECK = `// Builds the shop and checks it.
var meta = ${JSON.stringify({ name: pipeline('check'), description: 'Builds the shop and checks it.', does: ['shell'], ends: ['done'] }, null, 2)};
var STEPS = [
  { key: "build", do: "shell", with: { cmd: ["seq", "1", "300"] }, must: true },
  { key: "tests", do: "shell", with: { cmd: ["sh", "-c", "echo running the tests; echo two of them broke >&2; exit 3"] } },
  { key: "lint", do: "shell", with: { cmd: ["echo", "lint ok"] }, must: true },
  { key: "bulk", do: "shell", with: { cmd: ["seq", "1", "20000"] }, must: true },
  { key: "deploy", do: "call", with: { blueprint: "${pipeline('deploy')}", as: "deploy" }, must: true },
];
function next(view) {
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  for (var at = 0; at < STEPS.length; at++) {
    var had = done[STEPS[at].key];
    if (!had || had.status === "in hand") return { do: STEPS.slice(0, at + 1) };
  }
  return { end: "done" };
}
`;
// Tells whoever applies it that a run ran, about the run and with a link to its page, as the preview's line does.
const TOLD = blueprint({
  name: 'told',
  holds: ['inbox'],
  takes: [
    { name: 'run', kind: 'text', sentence: 'The run it is about.' },
    { name: 'link', kind: 'text', sentence: "A link to the run's page." },
  ],
  steps: [{ key: 'tell', do: 'inbox.tell', with: ({ about }) => ({ to: 'applier', says: 'The check ran.', why: 'checked', about: about.run, parts: [{ kind: 'links', links: [about.link] }] }) }],
});
// A pipeline that says what it runs with, which whoever holds that may have the project's triggers run by hand.
const QUICK = blueprint({
  name: pipeline('quick'),
  description: 'A quick look.',
  holds: ['shell'],
  steps: [{ key: 'look', do: 'shell', with: { cmd: ['echo', 'looked'] } }],
});
const DEPLOY = blueprint({
  name: pipeline('deploy'),
  description: 'Ships what was built.',
  steps: [{ key: 'ship', do: 'shell', with: { cmd: ['echo', 'shipped'] } }],
});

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
const look = process.env.LOOK ? `-${process.env.LOOK.replace(/[^a-z]+/g, '-')}` : '';

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  // The project's own pipelines, loaded for it.
  for (const text of [CHECK, DEPLOY]) await loaded(cli, home, text, '--project', 'shop');
  // Something else that runs for the project, which is no pipeline of its own.
  await cli('apply', 'std/board', '--project', 'shop');
  // A pipeline is listed once it has run: each run once from a terminal.
  for (const name of ['deploy', 'check']) await cli('apply', pipeline(name), '--project', 'shop');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  // A run's steps in their view All steps, a table, which this check reads (the graph is `rungraph.mjs`'s).
  await context.addInitScript(() => localStorage.setItem('client.view.@.@steps', 'All steps'));
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url });
  page = await context.newPage();
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signIn = async (one) => {
    await one.getByLabel('Email').fill('ada@example.com');
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await one.locator('.rail').waitFor();
  };
  await page.goto(url);
  await signIn(page);
  // Resources, with what it has read unfolded, as everything there starts folded (`folded.mjs`).
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const shop = page.locator('[data-project="shop"]');

  // ---- the project's Pipelines page, opened by its address
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const list = page.locator('.pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  const row = (name) => list.locator(`tr[data-row="runs:${pipeline(name)}"]`);
  /** Opens a pipeline's row in the drawer, on `one` page: what it is, its latest runs and Run. */
  const openRow = async (name, one = page) => {
    await one.locator(`.view:not([hidden]) .pipelines-page tr[data-row="runs:${pipeline(name)}"] .cell-opens`).click();
    const about = one.locator(`.drawer .pipeline-about[data-pipeline="${pipeline(name)}"]`);
    await about.waitFor();
    return about;
  };
  for (const name of ['check', 'deploy']) {
    await row(name).waitFor();
    const about = await openRow(name);
    await about.locator('.pipeline-strip .run-mark').first().waitFor();
    expect(`a Run on ${name}`, (await about.getByRole('button', { name: 'Run', exact: true }).count()) === 1);
  }
  // What else runs here is the page's All processes view (card 858): the board's process among it, and no pipeline row
  // missing from it.
  const views = list.getByRole('tablist', { name: 'Views' });
  await views.getByRole('tab', { name: 'All processes', exact: true }).click();
  await list.locator('tbody tr[data-row]', { hasText: 'std/board' }).first().waitFor();
  await row('check').waitFor();
  await page.screenshot({ path: `${out}/pipelines-0-list${look}.png` });
  await views.getByRole('tab', { name: 'Pipelines', exact: true }).click();
  await list.locator('tbody tr[data-row]', { hasText: 'std/board' }).waitFor({ state: 'detached' });

  // ---- Run: the run's page, as a tab called what it is a run of
  await (await openRow('check')).getByRole('button', { name: 'Run', exact: true }).click();
  const runPage = page.locator('.pipeline-run');
  await runPage.waitFor();
  await runPage.locator('.pipeline-facts[data-status="ok"]').waitFor({ timeout: 30_000 });
  const tabTitle = await page.locator('.tabs .tab[aria-selected="true"], .tabs .tab.active').first().innerText().catch(() => '');
  expect(`the tab called what it is a run of, got "${tabTitle}"`, ranTitle.test(tabTitle));
  // Its steps, one table: a row each in the order of the graph's layers, how each stood, what it did, how long and what it made.
  const steps = runPage.locator('.run-steps').first();
  const ranId = await steps.getAttribute('data-run');
  const stepRow = (key, of = ranId) => page.locator(`tr[data-row="${of}/${key}"]`);
  const cellOf = async (key, nth, of) => (await stepRow(key, of).locator(':scope > td').nth(nth).innerText()).trim();
  const columns = await steps.locator('thead tr:last-child th[data-column]').evaluateAll((all) => all.map((one) => one.dataset.column));
  expect(`the columns step, status, action, desired, track, started, took and made, got ${JSON.stringify(columns)}`, JSON.stringify(columns) === JSON.stringify(['title', 'status', 'action', 'desired', 'track', 'started', 'took', 'made']));
  expect('Made headed so', (await steps.locator('thead th[data-column="made"]').innerText()).includes('Made'));
  const column = (name) => columns.indexOf(name);
  const keys = await page.evaluate((of) => [...document.querySelectorAll('tr[data-row]')].map((one) => one.dataset.row).filter((id) => id.startsWith(`${of}/`)).map((id) => id.slice(of.length + 1)), ranId);
  expect(`the steps in the order of the graph's layers, got ${JSON.stringify(keys)}`, JSON.stringify(keys) === JSON.stringify(['build', 'tests', 'lint', 'bulk', 'deploy']));
  const stood = [];
  for (const key of keys) stood.push(await cellOf(key, column('status')));
  expect(`each step how it came out, the failure let fail said so, got ${JSON.stringify(stood)}`, JSON.stringify(stood) === JSON.stringify(['ok', 'let fail', 'ok', 'ok', 'ok']));
  expect('a step said by its key', (await stepRow('build').locator('td.grid-title .cell-words').innerText()).trim() === 'build');
  const did = [await cellOf('build', column('action')), await cellOf('deploy', column('action'))];
  // A step that ended keeps what it was handed (card 904): a call says the blueprint it called.
  expect(`what each did, got ${JSON.stringify(did)}`, did[0] === 'shell' && did[1] === 'call deploy');
  expect('how long each took', /\d/.test(await cellOf('build', column('took'))));
  // What each was meant to reach, in the runner's own words where its blueprint says none, and where it stands (card 904).
  const meant = [await cellOf('build', column('desired')), await cellOf('deploy', column('desired'))];
  expect(`what each was meant to reach, got ${JSON.stringify(meant)}`, meant[0] === 'ended' && meant[1] === 'the called run ended');
  const tracks = [await cellOf('build', column('track')), await cellOf('tests', column('track'))];
  expect(`where each stands, got ${JSON.stringify(tracks)}`, tracks[0] === 'reached' && tracks[1] === 'failed');
  const why = await cellOf('tests', column('made'));
  expect(`why the failure let fail failed, in its row, got "${why}"`, why.startsWith('Let fail:') && why.includes('exited with code 3'));
  // A row opens where there is more to it than its line: the build, which wrote to its log, and every line it wrote.
  const opens = (key, of) => stepRow(key, of).locator('button.grid-turn');
  const inside = (key, of) => stepRow(key, of).locator('xpath=following-sibling::tr[1][contains(@class, "grid-within")]');
  await opens('build').click();
  const compiled = inside('build').locator('.step-log');
  await compiled.and(page.locator('[data-lines="300"]')).waitFor();
  const lines = await compiled.evaluate((one) => [...one.children].map((line) => line.textContent));
  expect(`all three hundred lines, the first and the last among them, got ${lines.length}`, lines.length === 300 && lines[0] === '1' && lines.at(-1) === '300');
  await opens('tests').click();
  await inside('tests').locator('.step-log[data-lines]').waitFor();
  const wrote = await inside('tests').locator('.step-log').innerText();
  expect(`what the failing command wrote, both streams, got "${wrote}"`, wrote.includes('running the tests') && wrote.includes('two of them broke'));
  // The call opens into its child's own steps, a table of their own in its row.
  await opens('deploy').click();
  const child = inside('deploy').locator('.child-run');
  await child.locator('.run-steps.inner').waitFor();
  const childRun = await child.locator('.run-steps.inner').getAttribute('data-run');
  expect('the child run said by its step', (await cellOf('ship', column('status'), childRun)) === 'ok' && (await stepRow('ship', childRun).locator('td.grid-title .cell-words').innerText()).trim() === 'ship');
  await opens('ship', childRun).click();
  await inside('ship', childRun).locator('.step-log', { hasText: 'shipped' }).waitFor();
  const runId = (await page.evaluate(() => [...document.querySelectorAll('.child-run a.run-page-link')].map((a) => a.getAttribute('href'))))[0];
  expect(`the child's run a link to its own page, got ${runId}`, typeof runId === 'string' && runId.startsWith('/run/run_'));
  // Twenty thousand lines drawn from their end a window at a time, and the window before by Show earlier.
  await opens('bulk').click();
  const bulk = inside('bulk').locator('.step-log');
  await bulk.and(page.locator('[data-lines="500"]')).waitFor();
  const window = await bulk.evaluate((one) => ({ first: one.dataset.first, drawn: one.querySelectorAll(':scope > div').length, last: one.lastElementChild?.textContent, earlier: one.querySelector('.step-log-earlier')?.textContent ?? '' }));
  expect(`the last five hundred of twenty thousand lines drawn and no more, with what came before offered, got ${JSON.stringify(window)}`, window.first === '19501' && window.drawn === 500 && window.last === '20000' && window.earlier.includes('19,000 lines before them'));
  const nodes = await runPage.evaluate((one) => one.querySelectorAll('*').length);
  expect(`the whole run's page a few thousand elements at most, got ${nodes}`, nodes < 5000);
  await bulk.locator('.step-log-earlier').click();
  await bulk.and(page.locator('[data-lines="1000"]')).waitFor();
  expect('the window before it drawn over it', (await bulk.getAttribute('data-first')) === '19001' && (await bulk.locator(':scope > div').first().innerText()) === '19001');
  await page.screenshot({ path: `${out}/pipelines-1-run${look}.png`, fullPage: true });

  // ---- closed again, and as it was left when another tab was shown and it again
  await opens('build').click();
  await inside('build').locator('.step-log').waitFor({ state: 'detached' });
  expect('a closed row saying so', (await opens('build').getAttribute('aria-expanded')) === 'false');
  await page.locator('.tabs .tab', { hasText: 'Shop pipelines' }).first().click();
  await list.waitFor();
  await page.locator('.tabs .tab', { hasText: ranTitle }).first().click();
  await runPage.waitFor();
  expect('no frame on the way back saying it reads the run', (await page.locator('.empty', { hasText: 'Reading the run' }).count()) === 0);
  expect('the build still closed and the bulk still open', (await opens('build').getAttribute('aria-expanded')) === 'false' && (await opens('bulk').getAttribute('aria-expanded')) === 'true');
  await opens('build').click();
  await inside('build').locator('.step-log').waitFor();

  // ---- by the boxes, at three widths and a phone's
  const boxes = async (where, within) => {
    const crowded = await pageCrowded(page, within);
    expect(`nothing over anything else ${where}: ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing scrolling sideways ${where}, by ${sideways}`, sideways <= 0);
  };
  const bands = async (where) => {
    const wrong = await page.evaluate(() => [...document.querySelectorAll('.pipeline-run .step-log')].filter((log) => log.scrollWidth > log.clientWidth + 1).map(() => 'a log scrolling sideways'));
    expect(`no log scrolling sideways ${where}: ${wrong.join('; ')}`, wrong.length === 0);
  };
  for (const [width, height] of [
    [1280, 860],
    [1000, 860],
    [820, 860],
    [390, 800],
  ]) {
    await page.setViewportSize({ width, height });
    const where = `at ${width} wide${look ? ` with ${process.env.LOOK}` : ''}`;
    await boxes(`on the run's page ${where}`, '.view:not([hidden])');
    await bands(where);
    if (width === 390) await page.screenshot({ path: `${out}/pipelines-3-phone${look}.png`, fullPage: true });
  }
  await page.setViewportSize({ width: 1280, height: 860 });

  // ---- the pipeline's row with a mark of that run, which opens its page
  await page.locator('.tabs .tab', { hasText: 'Shop pipelines' }).first().click();
  await row('check').waitFor();
  for (const [width, height] of [
    [1280, 860],
    [1000, 860],
    [820, 860],
    [390, 800],
  ]) {
    await page.setViewportSize({ width, height });
    await boxes(`on the Pipelines page at ${width} wide${look ? ` with ${process.env.LOOK}` : ''}`, '.view:not([hidden])');
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  const mark = (await openRow('check')).locator('a.run-mark').first();
  await mark.waitFor();
  const href = await mark.getAttribute('href');
  expect(`the mark leading to the run's page, got ${href}`, href?.startsWith('/run/run_'));
  await mark.click();
  await runPage.waitFor();
  await page.waitForFunction((to) => location.pathname === to, href);

  // ---- its address, copied and opened in a second page by somebody who signs in
  await runPage.getByRole('button', { name: 'Copy link', exact: true }).click();
  const address = await page.evaluate(() => navigator.clipboard.readText());
  expect(`the address to name the run by its path, got "${address}"`, address === `${url}${href}`);
  const second = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  await second.addInitScript(() => localStorage.setItem('client.view.@.@steps', 'All steps'));
  second.on('pageerror', (err) => problems.push(err.message));
  await second.goto(address);
  expect('the address to wait while nobody is signed in', second.url() === address);
  await signIn(second);
  await second.locator('.pipeline-run .pipeline-facts[data-status="ok"]').waitFor();
  await second.waitForFunction((to) => location.href === to, address);
  // Opened by its address, the rows opened here are its own to open: the deploy's, into its child's steps.
  await second.locator(`.pipeline-run tr[data-row$="/deploy"] button.grid-turn`).click();
  await second.locator('.pipeline-run .child-run .run-steps.inner tr[data-row$="/ship"]').waitFor();
  await second.screenshot({ path: `${out}/pipelines-4-address${look}.png` });

  // ---- one whose ending the journal does not take, as the daemon hands it (the CLI suite's `unwritten.rs` refuses one): said and why, at two widths
  await second.route(`**/api/runs/${href.slice('/run/'.length)}`, async (route) => {
    const answer = await route.fetch();
    const run = { ...(await answer.json()), status: 'running', finished: null, unwritten: { what: 'how it ended', why: 'database: the disk is full', since: Date.now() - 60_000 } };
    await route.fulfill({ response: answer, json: run });
  });
  await second.reload();
  const unwritten = second.locator('.pipeline-run .run-unwritten');
  await unwritten.waitFor();
  const waits = await unwritten.innerText();
  expect(`why the run still reads as running, got "${waits}"`, waits.startsWith('How it ended could not be written down (database: the disk is full).') && waits.includes('tried again since'));
  for (const width of [390, 1280]) {
    await second.setViewportSize({ width, height: 860 });
    const crowded = await pageCrowded(second, '.view:not([hidden])');
    expect(`nothing over anything else with that said at ${width} wide: ${crowded.join('; ')}`, crowded.length === 0);
    await second.screenshot({ path: `${out}/pipelines-5-unwritten-${width}${look}.png` });
  }
  await second.unroute(`**/api/runs/${href.slice('/run/'.length)}`);

  // ---- a run named elsewhere opens its page: a run of Activity, and a told line about it with a link to it, as the preview's is
  const ran = href.slice('/run/'.length);
  await loaded(cli, home, TOLD);
  await cli('apply', 'told', '--param', `run=${ran}`, '--param', `link=${url}${href}`);
  const told = JSON.parse((await cli('inbox', '--json')).stdout).lines[0].id;
  const pages = context.pages().length;
  const showing = page.locator('.tab[aria-selected="true"]');
  await page.evaluate((to) => (location.hash = to), `/inbox/${told}`);
  await page.locator('.told-links a.inbox-link').waitFor();
  await page.locator('.told-links a.inbox-link').click();
  await showing.and(page.locator(`[data-key="run:${ran}"]`)).waitFor();
  expect('the link opened here as a tab, and no page of the browser\'s', context.pages().length === pages);
  await page.locator('.tab', { hasText: 'The check ran.' }).first().click();
  const about = page.locator('.inbox-page-about .inbox-page-opens');
  await about.waitFor();
  expect('what it is about said as a run', ranTitle.test(await about.innerText()));
  await page.locator('.tab', { hasText: 'Start' }).first().click();
  await about.waitFor({ state: 'detached' });
  await page.evaluate((to) => (location.hash = to), `/inbox/${told}`);
  await about.click();
  await showing.and(page.locator(`[data-key="run:${ran}"]`)).waitFor();
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await page.locator('.nav').getByText('Activity', { exact: true }).click();
  // Its runs are a tab of their own.
  await page.getByRole('tab', { name: 'Recent runs', exact: true }).click();
  const fromActivity = page.locator(`.view tr[data-run="${ran}"]`);
  await fromActivity.waitFor();
  await page.locator(`.tab[data-key="run:${ran}"] .tab-close, .tab[data-key="run:${ran}"] button[aria-label^="Close"]`).first().click().catch(() => {});
  // Pressed, it is peeked at in the drawer (card 1103); the drawer's Open in new tab opens its page.
  await fromActivity.click();
  await page.locator('.drawer[data-rest] .run-peek').waitFor();
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Open in new tab', exact: true }).click();
  await showing.and(page.locator(`[data-key="run:${ran}"]`)).waitFor();
  await runPage.waitFor();

  // ---- the project's triggers kept: Run asks them, as whoever presses, and opens the run they begin, or says why not
  await loaded(cli, home, QUICK, '--project', 'shop');
  await cli('apply', 'std/pipeline', '--project', 'shop', '--param', 'project=shop');
  // A row that hands the deploy something it does not take, which the triggers refuse when it is asked for.
  await cli('record', 'add', 'shop', 'triggers', `pipeline=${pipeline('quick')}`, 'on=hand');
  await cli('record', 'add', 'shop', 'triggers', `pipeline=${pipeline('deploy')}`, 'on=hand', 'with=colour=blue');
  await page.reload();
  await page.locator('.rail').waitFor();
  await page.locator('.tabs .tab', { hasText: 'Shop pipelines' }).first().click();
  const quickAbout = await openRow('quick');
  await quickAbout.locator('.pipeline-strip', { hasText: 'never run' }).waitFor();
  const before = await page.locator('.tabs .tab[data-key^="run:"]').count();
  await quickAbout.getByRole('button', { name: 'Run', exact: true }).click();
  await page.locator('.toast', { hasText: 'Asked for a run of quick' }).waitFor();
  const asked = page.locator('.pipeline-run tr[data-row$="/look"]');
  await asked.waitFor({ timeout: 30_000 });
  expect('a tab of its own for the run the triggers began', (await page.locator('.tabs .tab[data-key^="run:"]').count()) === before + 1);
  const quick = JSON.parse((await cli('processes', '--all', '--json')).stdout).instances.find((one) => one.blueprint.split('@')[0] === pipeline('quick'));
  expect(`the run under the row's key, the pipeline's name, got ${JSON.stringify(quick)}`, quick?.key === pipeline('quick'));
  // The deploy's row hands it what it takes no param for, so the triggers refuse it: whoever pressed is told why, on the page and in their inbox.
  await page.locator('.tabs .tab', { hasText: 'Shop pipelines' }).first().click();
  await (await openRow('deploy')).getByRole('button', { name: 'Run', exact: true }).click();
  await page.locator('.toast.bad', { hasText: `${pipeline('deploy')} was not run: the row of ${pipeline('deploy')} says colour in with` }).waitFor();
  const inbox = JSON.parse((await cli('inbox', '--json')).stdout).lines.map((line) => line.says ?? '');
  expect(`whoever pressed told why in their inbox, got ${JSON.stringify(inbox)}`, inbox.some((says) => says.includes(`\`${pipeline('deploy')}\` was not run`) && says.includes('takes no param called that')));
  await page.screenshot({ path: `${out}/pipelines-5-asked${look}.png` });

  // ---- two presses of Run at one moment, from two pages: each opens the run its own press began and never the other's
  const other = await context.newPage();
  other.on('pageerror', (err) => problems.push(err.message));
  await other.goto(url);
  await other.locator('.rail').waitFor();
  const quickOf = (one) => one.locator(`.drawer .pipeline-about[data-pipeline="${pipeline('quick')}"]`);
  const runTabs = async (one) => one.locator('.tabs .tab[data-key^="run:"]').evaluateAll((tabs) => tabs.map((tab) => tab.dataset.key));
  const pressed = [];
  for (const one of [page, other]) {
    await one.locator('.tabs .tab', { hasText: 'Shop pipelines' }).first().click();
    await openRow('quick', one);
    await quickOf(one).getByRole('button', { name: 'Run', exact: true }).waitFor();
    pressed.push(await runTabs(one));
  }
  await Promise.all([page, other].map((one) => quickOf(one).getByRole('button', { name: 'Run', exact: true }).click()));
  const opened = [];
  for (const [at, one] of [page, other].entries()) {
    await one.waitForFunction((had) => [...document.querySelectorAll('.tabs .tab[data-key^="run:"]')].some((tab) => !had.includes(tab.dataset.key)), pressed[at], { timeout: 30_000 });
    const now = (await runTabs(one)).filter((key) => !pressed[at].includes(key));
    expect(`one run opened by each press, got ${JSON.stringify(now)}`, now.length === 1);
    opened.push(now[0]);
  }
  expect(`each press to open its own run, got ${JSON.stringify(opened)}`, opened[0] !== opened[1]);
  const of = await page.evaluate(async (keys) => {
    const read = async (path) => (await fetch(`/api${path}`, { headers: { 'x-page-key': localStorage['page-key'] } })).json();
    const all = [];
    for (const key of keys) {
      const ran = await read(`/runs/${key.slice('run:'.length)}`);
      all.push([ran.flow, (await read(`/processes/${ran.instance}`)).instance.blueprint]);
    }
    return all;
  }, opened);
  expect(`both runs to be runs of quick's steps, got ${JSON.stringify(of)}`, of.every(([flow, blueprint]) => flow === 'main' && blueprint.split('@')[0] === pipeline('quick')));
  await other.close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/pipelines-failed${look}.png`, fullPage: true }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
