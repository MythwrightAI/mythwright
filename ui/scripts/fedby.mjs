// A project's pipelines that fill a table, on its Pipelines page and in
// the table's Automations (`views/fills.tsx`, `views/rowsource.tsx` over
// `ui/src/fills.ts`).
//
//   DAEMON=../target/debug/factory node scripts/fedby.mjs [out-dir]
//
// The insights example's Build times and Merge trains set from a terminal,
// a build and two moves of a train said by a script (`--from gate.sh`).
// Held here, on one page that is never read again:
//
//   - the Pipelines page lists both as rows of one table: what it does
//     (`build.ran → Build times`, card 901), its
//     source saying the event, the key that said it, the script and the
//     device, the table it fills, On, how many today and its contract's
//     version; a row opened, the drawer has its four steps: Source with
//     when it last came and how many today; Reads; Shapes with the
//     contract's version and fields; Writes with what was added and
//     changed; no Sync now for an event;
//   - Merge trains' Diff › shows the latest round: its row changed, each
//     field with what it was and is now; Runs lists both rounds, the first
//     opening what it added;
//   - Pause says Paused in the drawer and the row, a build said meanwhile
//     writes nothing; Resume;
//   - Edit opens its contract, a wrong one is refused in a sentence in the
//     drawer and nothing changes, Save of a right one makes version 2,
//     which its row says;
//   - Build-times' Automations names the process that fills it first, Build
//     times, and nothing else, nor anything of other tables; pressed, it
//     opens that process's page on its runs (card 904), its tab called
//     Build times and nothing of its blueprint or key, its Triggers naming
//     build.ran (no `${params.topic}`) and its path Shop › Build times ›
//     Build times (card 928);
//   - and nothing over anything else nor scrolling sideways at three widths
//     and a phone's.
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 805) a project's pipelines that fill a table: the insights example's
// Build times and Merge trains set from a terminal and filled by a script
// (`--from gate.sh`); the Pipelines page listing both as rows of its table
// (what each does, `build.ran → Build times`, source with the event, the key,
// the script and the device, what it fills, On, today, the contract's version),
// a row opened in the drawer with its four steps (the event, the key, the
// script and the device; reads; the contract's version and fields; rows added
// and changed), no Sync now for an event; Merge trains' Diff › with each
// field's was and now, Runs listing both rounds and the first's diff; Pause
// (said in the drawer and the row; a build said meanwhile writes nothing) and
// Resume; Edit refused in a sentence, then saved as version 2, which the row
// says; the table's Automations naming the process that fills it, Build times,
// and nothing else nor of other tables (card 904), pressed to open that
// process's page on its Runs (in the table's place, `sametab.mjs` holds the
// path), its tab called Build times and nothing of its blueprint or key, its
// Steps tab saying each step laid out by what it does, its Triggers naming
// `build.ran` and no hole and its path `Shop › Build times › Build times` (card
// 928), a run of what it heard drawn with its steps as boxes as std/fill lays
// them out (one not run hollow) and its row step opened to what it Received;
// the page never read again; its boxes at three widths and a phone's
// (`fedby-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { openPart, partOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'fedby-data');
const home = join(out, 'fedby-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
let key = '';
/** Something said by a script outside, with a key that may say it; answered once it is said, not once it is filled. */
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
  key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:build.ran', '--scope', 'emit:train.landed', '--json')).stdout).token;
  await said('build.ran', { kind: 'check', built: 'gate', worktree: 'w1', seconds: 201, result: 'passed' });
  await said('train.landed', { release: 'abcdef0123', landed: '2026-12-01T17:00:00+01:00', on_main: 'no', commits: 3 });
  await said('train.landed', { release: 'abcdef01', on_main: 'yes', to_main_seconds: 90000 });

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
  const context = await browser.newContext({ viewport: { width: 1360, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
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

  // ── The Pipelines page: one table, a row each, and each opened in the drawer with its steps ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const list = page.locator('.pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  const row = (name) => list.locator(`tr[data-row="fill:${name}"]`);
  /** What the cell of `column` says in the row of `name`, as its head stands over it (`pipelinetable.mjs` reads cells so too). */
  const cellIn = ([id, column]) => {
    const heads = [...document.querySelectorAll('.view:not([hidden]) .pipelines-page table.grid thead tr:last-child th')];
    const nth = heads.findIndex((th) => th.dataset.column === column);
    const tr = document.querySelector(`.view:not([hidden]) .pipelines-page tr[data-row="${CSS.escape(id)}"]`);
    return nth < 0 || !tr ? null : (tr.children[nth]?.textContent ?? '').trim();
  };
  const cell = (name, column) => page.evaluate(cellIn, [`fill:${name}`, column]);
  /** Waits until that cell says `words`: the table follows what the daemon says. */
  const cellSays = (name, column, words) =>
    page.waitForFunction(
      ([id, column, words]) => {
        const heads = [...document.querySelectorAll('.view:not([hidden]) .pipelines-page table.grid thead tr:last-child th')];
        const nth = heads.findIndex((th) => th.dataset.column === column);
        const tr = document.querySelector(`.view:not([hidden]) .pipelines-page tr[data-row="${CSS.escape(id)}"]`);
        return nth >= 0 && !!tr && (tr.children[nth]?.textContent ?? '').trim() === words;
      },
      [`fill:${name}`, column, words],
    );
  // What the script said is filled as its rounds end, and the table follows them as they do.
  await row('Merge trains').waitFor();
  await cellSays('Build times', 'today', '1');
  expect(`what it does, got "${await cell('Build times', 'does')}"`, (await cell('Build times', 'does')) === 'build.ran → Build times');
  expect(`what it fills, got "${await cell('Build times', 'fills')}"`, (await cell('Build times', 'fills')) === 'Build times');
  expect(`that it is on, got "${await cell('Build times', 'state')}"`, (await cell('Build times', 'state')) === 'On');
  expect(`its contract's version, got "${await cell('Build times', 'contract')}"`, (await cell('Build times', 'contract')) === '1');
  const source = await cell('Build times', 'source');
  expect(`its source to say the event, the key, the script and the device, got "${source}"`, /build\.ran, said by the key ci, from gate\.sh on .+/.test(source ?? ''));
  await page.screenshot({ path: `${out}/fedby-1-page.png` });
  const drawn = page.locator('.drawer');
  const about = drawn.locator('.pipeline-about');
  const step = (which) => about.locator(`.pipeline-step[data-step="${which}"]`);
  const open = async (name) => {
    await row(name).locator('.cell-opens').click();
    await drawn.locator(`.pipeline-about[data-fill="${name}"]`).waitFor();
  };
  await open('Build times');
  await step('Writes').filter({ hasText: '+1 added' }).waitFor();
  const sourceStep = await step('Source').innerText();
  expect(`its source step to say the event, the key, the script and the device, got "${sourceStep}"`, /Event build\.ran, said by the key ci, from gate\.sh on .+ · Last .+ · 1 today/.test(sourceStep));
  expect(`its reads, got "${await step('Reads').innerText()}"`, (await step('Reads').innerText()).includes('1 event · 0 values refused'));
  // As many fields as the contract set has: the example grows (warmth, card 1095), and the drawer is to follow it.
  const fields = (await readFile(join(repo, 'examples/insights/build-times.toml'), 'utf8')).match(/^\[\[fields\]\]$/gm).length;
  expect(`its shapes, its ${fields} fields, got "${await step('Shapes').innerText()}"`, (await step('Shapes').innerText()).includes(`Contract v1 · ${fields} fields · shaped by insights-shaping`));
  expect('no Sync now for an event', (await about.getByRole('button', { name: 'Sync now' }).count()) === 0);
  await drawerAtRest(page).waitFor();
  await page.screenshot({ path: `${out}/fedby-1-drawer.png` });

  // ── A round's diff, and its rounds ──
  await open('Merge trains');
  await step('Writes').filter({ hasText: '+1 added  ~1 changed  −0 removed' }).waitFor();
  await step('Writes').getByRole('button', { name: 'Diff ›' }).click();
  await drawn.locator('[data-diff="changed"]').waitFor();
  const changed = await drawn.locator('[data-diff="changed"]').innerText();
  expect(`the train's row changed, each field with was and now, got "${changed}"`, /on_main\s*no → yes/.test(changed) && /to_main\s*not yet on main → 1 d 1 h/.test(changed));
  await drawerAtRest(page).waitFor();
  await page.screenshot({ path: `${out}/fedby-2-diff.png` });
  const shut = async () => {
    await drawn.getByRole('button', { name: 'Close', exact: true }).first().click();
    await drawn.waitFor({ state: 'hidden' });
  };
  await shut();
  await open('Merge trains');
  await about.getByRole('button', { name: 'Runs', exact: true }).click();
  // Its Runs, a table of what each round wrote (card 1099): the row each round wrote, the latest first.
  const rounds = drawn.locator('.pipeline-runs tbody tr[data-row]');
  await rounds.nth(1).waitFor();
  const wrote = await rounds.allInnerTexts();
  expect(`both rounds, the latest first, got ${JSON.stringify(wrote)}`, (await rounds.count()) === 2 && (await rounds.first().innerText()).includes('Changed') && (await rounds.nth(1).innerText()).includes('Added'));
  await rounds.nth(1).getByRole('button', { name: /^Diff/ }).click();
  await drawn.locator('[data-diff="added"]').filter({ hasText: 'Train landed Dec 1, 5:00 PM' }).waitFor();
  await shut();

  // ── Paused, nothing is filled; resumed ──
  await open('Build times');
  await about.getByRole('button', { name: 'Pause', exact: true }).click();
  await about.locator('[data-state="paused"]').waitFor();
  await cellSays('Build times', 'state', 'Paused');
  await said('build.ran', { kind: 'check', built: 'gate', worktree: 'w2', seconds: 30, result: 'passed' });
  await about.getByRole('button', { name: 'Resume', exact: true }).click();
  await about.locator('[data-state="on"]').waitFor();
  const rows = JSON.parse((await cli('record', 'list', 'shop', 'build-times', '--json')).stdout);
  expect(`one build kept, the one said while paused not, got ${JSON.stringify(rows).slice(0, 200)}`, (rows.records ?? rows).length === 1);

  // ── Edit: refused in a sentence, then its next version ──
  await about.getByRole('button', { name: 'Edit', exact: true }).click();
  // The contract opens on its Form (card 1292); its TOML is under Text.
  await drawn.getByRole('tab', { name: 'Text', exact: true }).click();
  const text = drawn.getByLabel('Contract', { exact: true });
  await text.waitFor();
  const contract = await text.inputValue();
  expect('its contract as it was set', contract === (await readFile(join(repo, 'examples/insights/build-times.toml'), 'utf8')));
  await text.fill(contract.replace('when = "each"', 'when = "every 1h"'));
  await drawn.getByRole('button', { name: 'Save', exact: true }).click();
  await drawn.getByRole('alert').filter({ hasText: 'not yet: a pipeline is filled as each event comes' }).waitFor();
  await page.screenshot({ path: `${out}/fedby-3-refused.png` });
  await text.fill(contract.replace('change = "first:200"', 'change = "first:100"'));
  await drawn.getByRole('button', { name: 'Save', exact: true }).click();
  await drawn.waitFor({ state: 'hidden' });
  await cellSays('Build times', 'contract', '2');

  // ── The table's Automations: Fed by first, and nothing of other tables ──
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Build times', exact: true }).first().click();
  await page.getByText('check gate · w1', { exact: true }).first().waitFor();
  await openPart(page, 'Automations');
  const part = partOf(page).locator('.rows-source');
  const fed = part.locator('[data-fed="Build times"]');
  await fed.waitFor();
  const panel = await part.innerText();
  // The process that fills it, by its name and nothing else (card 904): what it hears, when it last ran and what it
  // wrote are read on its page, which the line opens on its runs.
  expect(`the process that fills it first, by its name alone, got "${panel}"`, panel.trim().split('\n')[0]?.trim() === 'Build times');
  expect(`nothing of what it hears or how it last ran, got "${panel}"`, !/Hears|said by|added/.test(panel));
  expect(`nothing of what fills other tables, got "${panel}"`, !panel.includes('train.landed') && !panel.includes('release.installed'));
  await page.screenshot({ path: `${out}/fedby-4-fed.png` });
  await fed.click();
  const fedPage = page.locator('.view:not([hidden]) .blueprint-page[data-blueprint="std/fill"]');
  await fedPage.locator('[data-process-tab="runs"][aria-selected="true"]').waitFor();
  await fedPage.locator('.process-runs tbody tr[data-row]').first().waitFor();
  // Its tab says what it is called, as its page's title does, and nothing of its blueprint or key.
  const shownTab = page.locator('.panes > .tabs [role="tab"][aria-selected="true"], .placebar-shown').first();
  await page.waitForFunction(() => /Build times/.test(document.querySelector('.panes > .tabs [role="tab"][aria-selected="true"], .placebar-shown')?.textContent ?? ''), null, { timeout: 10000 }).catch(async () => {
    throw new Error(`expected the process's tab to be called Build times, got "${await shownTab.innerText()}"`);
  });
  expect(`its tab nothing of its blueprint or key, got "${await shownTab.innerText()}"`, !/std\/fill|fill-shop/.test(await shownTab.innerText()));
  await page.screenshot({ path: `${out}/fedby-4-process.png` });
  // Its steps laid out, as its blueprint says them: each event heard, step by step.
  await fedPage.locator('[data-process-tab="steps"]').click();
  const laid = fedPage.locator('.process-steps tbody tr[data-row="heard/contract"]');
  await laid.waitFor();
  expect(`the step that reads the contract said by what it does, got "${await laid.innerText()}"`, (await laid.innerText()).includes('read the contract'));
  await page.screenshot({ path: `${out}/fedby-4-steps.png` });
  // What it hears, as its own settings fill what its blueprint writes for it (card 928): the event, never the hole.
  await fedPage.locator('[data-process-tab="triggers"]').click();
  const heard = await fedPage.locator('.process-triggers li').first();
  await heard.waitFor();
  const triggers = await fedPage.locator('.process-triggers').innerText();
  expect(`its Triggers to name build.ran and no hole, got "${triggers}"`, triggers.trim() === 'build.ran' && !triggers.includes('${'));
  // Where it was opened from: its project first, then the table it fills by what people call it.
  const path = (await page.locator('.view:not([data-away]) .sametab-trail').innerText()).replace(/\s+/g, ' ').trim();
  expect(`its path to begin with its project and the table, got "${path}"`, path === 'Shop › Build times › Build times');
  await page.screenshot({ path: `${out}/fedby-4-triggers.png` });
  // A run of it: its steps laid out over its table, each lit by how the run came to it, and a step's data in and out. An
  // event of one build is one row: the step that writes many items of one event together is laid out, and not run
  // (card 1029, O3).
  await fedPage.locator('[data-process-tab="runs"]').click();
  // A run of what it heard (its own steps' run, which makes the table, is its housekeeping).
  // Its steps in their view All steps, a table, under the row of boxes (the graph is `rungraph.mjs`'s).
  await page.evaluate(() => localStorage.setItem('client.view.@.@steps', 'All steps'));
  await fedPage.locator('.process-runs tbody tr[data-row]', { hasText: 'heard: build.ran' }).first().locator('.cell-opens').click();
  const run = page.locator('.view:not([hidden]) .pipeline-run');
  await run.locator('.run-boxes [data-box="had"]').waitFor();
  const boxes = await run.locator('.run-boxes [data-box]').evaluateAll((all) => all.map((one) => `${one.dataset.box}:${one.dataset.lit}`));
  const keys = boxes.map((one) => one.split(':')[0]);
  expect(`the run's boxes as the blueprint lays them out, got ${JSON.stringify(boxes)}`, JSON.stringify(keys) === JSON.stringify(['contract', 'shaped-by', 'shaped', 'had', 'row', 'items']) && boxes[0] === 'contract:ok' && boxes.includes('had:not run') && boxes.includes('row:ok') && boxes.at(-1) === 'items:not run');
  const rowStep = run.locator('tr[data-row$="/row"]');
  // What writing the row was meant to reach, as std/fill says it, and that it reached it (card 904).
  const meant = await rowStep.innerText();
  expect(`the row step's desired state and track, got "${meant}"`, /a row of build-times/.test(meant) && /\breached\b/.test(meant));
  await rowStep.locator('button.grid-turn').click();
  const inside = run.locator('.step-inside[data-step="row"]');
  await inside.locator('.step-part-received .step-received').waitFor();
  expect(`what the row step received, got "${await inside.innerText()}"`, (await inside.locator('.step-received').innerText()).includes('collection'));
  // What it received reaches nearly to the foot of the window, not 260 px (card 1083).
  const reach = await inside.locator('.step-received').evaluate((box) => ({ most: parseFloat(getComputedStyle(box).maxHeight), window: innerHeight }));
  expect(`what a step received allowed nearly the window's height, got ${JSON.stringify(reach)}`, reach.most >= reach.window - 240 && reach.most > 260);
  await page.screenshot({ path: `${out}/fedby-4-run.png` });
  await page.goBack();

  // ── Its boxes ──
  for (const [width, height] of [
    [1280, 860],
    [1000, 860],
    [820, 860],
    [390, 800],
  ]) {
    await page.setViewportSize({ width, height });
    const crowded = await pageCrowded(page, '.view:not([hidden])');
    expect(`nothing over anything else at ${width} wide: ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing scrolling sideways at ${width} wide, by ${sideways}`, sideways <= 0);
  }
  await page.screenshot({ path: `${out}/fedby-5-phone.png` });

  expect(`the page never read again, got ${loads} loads`, loads === 0);
  expect(`no error on a page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log("fedby: ok");
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/fedby-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
