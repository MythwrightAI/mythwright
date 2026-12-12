// A row a pipeline fills, read in its drawer as what happened and said to
// be the factory's (`typed::through` in the daemon; `views/readfield.tsx`,
// `stamps.ts`, `journey.ts` here), beside a row a person writes.
//
//   DAEMON=../target/debug/factory node scripts/credited.mjs [out-dir]
//
// The insights example's Build times set from a terminal, and a build said
// by a script (`--from gate.sh`) with a long command and the address of its
// log; beside it a table of notes people write, with a note. Held here, by
// what the page shows:
//
//   - the build's row of Build times shows Created by and Last edited by as
//     the factory's bot for the pipeline (`conductor · Build times`), in its
//     cells (turned on in Property visibility, as anybody looking may) and at
//     the foot of its drawer, and never the person who set the pipeline up;
//   - its drawer reads every field as words: a choice as its chip, the log's
//     address as a link to it, the long command as text, wrapped, with no
//     box to write in, no toolbar, no Save and no Remove, and the note that
//     says why under them; its history says the bot added it for the
//     pipeline (`conductor (Build times)`); something said on it is kept;
//   - the note's drawer is a form as it always was: boxes to write in, Save
//     and Remove, and Created by its writer;
//   - nothing in the drawer lies over anything else or past the window, at
//     1280 and on a phone, and nothing on a page throws.
//
// The environment variables are those of walkthrough.mjs, and `SCHEME`
// (`dark` or `light`).
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 824) a row of Build times a pipeline filled says Created by and Last
// edited by `conductor · Build times` in its cells and its drawer's foot, never
// who set the pipeline up; its drawer reads every field as words (a choice its
// chip, the log's address a link, the long command as wrapped text) with
// nothing to write in or press, no toolbar, Save or Remove; its history says
// `conductor (Build times)`, and something said on it is kept; a note of a
// table people write has values changed in place, Remove and no Save (card
// 1131); a phone (`credited-*.png`, `SCHEME` dark or light).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { closeTools, openProperties } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
// A check run several at once is given a folder of its own, and keeps its factory there.
const data = join(out, 'credited-data');
const home = join(out, 'credited-home');
const scheme = process.env.SCHEME ?? 'dark';

const NOTES = blueprint({
  name: 'notes',
  description: 'A table of notes people write in.',
  holds: ['projects'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'done'] } } } }],
});
const COMMAND = 'CARGO_BUILD_JOBS=4 taskset -c 0-3 cargo xtask check --changed --skip-walks --and-then-say-how-long-it-took';
const LOG = 'https://ci.example.com/shop/runs/4';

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

let failed = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  await loaded(cli, home, NOTES);
  await cli('apply', 'notes', '--project', 'shop');
  await cli('record', 'add', 'shop', 'notes', 'title=Shelving', 'status=todo');
  const key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:build.ran', '--json')).stdout).token;
  const build = { kind: 'check', built: 'gate', worktree: 'w1', seconds: 201, result: 'passed', command: COMMAND, log: LOG, project: 'shop' };
  await run(binary, ['emit', 'build.ran', '--from', 'gate.sh', '--data', JSON.stringify(build), '--token', key, '--url', url], { cwd: repo, env });
  // The build's title, as the project's shaping makes it: what it was and where it ran (`examples/insights/shaping.js`).
  const title = 'check gate · w1';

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
  const crowdedAt = async (page, where, within) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing ${where} over anything else or past the window: ${wrong.join('; ')}`, wrong.length === 0);
  };
  /** A page signed in, showing a table of the shop's. */
  const opened = async (context, table, touch = false) => {
    const page = await context.newPage();
    last = page;
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    const signIn = page.getByRole('button', { name: 'Sign in', exact: true }).last();
    await (touch ? signIn.tap() : signIn.click());
    await page.locator('.panes').waitFor();
    await page.evaluate((name) => (location.hash = `/table/shop/${name}`), table);
    // A row the pipeline writes is shown once its round is over, with the page not read again.
    await page.locator('.view:not([hidden]) table.grid tbody tr[data-row]').first().waitFor();
    return page;
  };
  const grid = (page) => page.locator('.view:not([hidden]) table.grid').first();
  /** Opens the row called `called` in the drawer, and hands the drawer back once it is at rest. */
  const openRow = async (page, called, touch = false) => {
    const open = grid(page).getByRole('button', { name: `Open ${called}`, exact: true });
    if (!touch) await grid(page).locator('tbody tr[data-row]', { hasText: called }).hover();
    await (touch ? open.tap() : open.click());
    const drawer = drawerAtRest(page);
    await drawer.locator('.stamps-details').waitFor();
    return drawer;
  };
  /** What the foot of a row's form says of who made and last edited it. */
  const stamped = (drawer, stamp) => drawer.locator(`.stamps-line[data-stamp="${stamp}"] dd`).innerText();

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context, 'build-times');

  // ── The row's cells: Created by and Last edited by, shown as columns by whoever looks ──
  const credited = 'conductor · Build times';
  const shown = (await openProperties(page)).getByRole('group', { name: 'Columns shown' });
  for (const column of ['Created by', 'Last edited by']) await shown.getByRole('switch', { name: column, exact: true }).check();
  await page.waitForFunction(() => ['created_by', 'edited_by'].every((one) => document.querySelector(`.view:not([hidden]) table.grid thead th[data-column="${one}"]`)));
  await closeTools(page);
  const cells = await grid(page).locator('tbody td .cell-who').allInnerTexts();
  expect(`the factory's bot for the pipeline in both cells, got ${cells.join(', ')}`, cells.length === 2 && cells.every((one) => one.trim() === credited));
  await page.locator('.view:not([hidden]) .grid-scroll').first().evaluate((box) => (box.scrollLeft = box.scrollWidth));
  await page.screenshot({ path: `${out}/credited-0-cells-${scheme}.png` });

  // ── Its drawer: what happened, read ──
  const drawer = await openRow(page, title);
  expect(`Created by ${credited}, got ${await stamped(drawer, 'created_by')}`, (await stamped(drawer, 'created_by')).trim() === credited);
  expect(`Last edited by ${credited}, got ${await stamped(drawer, 'edited_by')}`, (await stamped(drawer, 'edited_by')).trim() === credited);
  expect('nobody who set the pipeline up said to have made it', !(await drawer.locator('.stamps-details').innerText()).includes('Ada'));
  // Its properties (card 1131), each read as words.
  await drawer.locator('.row-props').waitFor();
  const fields = await drawer.locator('.row-props .doc-prop-read').count();
  expect(`every property read as words, got ${fields}`, fields >= 10);
  expect('nothing to write in or press', (await drawer.locator('.row-props :is(input, select, textarea, [contenteditable="true"], fieldset, .doc-prop-value, .doc-prop-change)').count()) === 0);
  expect('no toolbar to write with', (await drawer.locator('.row-props :is([role="toolbar"], .write-tools, .writebox), .form :is([role="toolbar"], .write-tools, .writebox)').count()) === 0);
  expect('no Save', (await drawer.getByRole('button', { name: 'Save', exact: true }).count()) === 0);
  expect('no Remove', (await drawer.getByRole('button', { name: /^Remove this/ }).count()) === 0);
  expect('why, under the form', /commands and blueprints that keep it/.test(await drawer.locator('.row-closed').innerText()));
  const value = (field) => drawer.locator(`.row-props [data-prop="${field}"] .doc-prop-read`);
  expect('its result as its chip', (await value('result').locator('.tag').innerText()).trim() === 'passed');
  expect('the log\'s address as a link to it', (await value('log').locator(`a[href="${LOG}"]`).count()) === 1);
  expect(`the long command as text, got ${await value('command').innerText()}`, (await value('command').locator('.field-read-long').innerText()).trim() === COMMAND);
  // Wrapped where the drawer is narrower than it, never scrolled across.
  const command = await value('command').evaluate((one) => ({ width: one.scrollWidth, room: one.clientWidth, lines: Math.round(one.getBoundingClientRect().height / parseFloat(getComputedStyle(one).lineHeight || '16')) }));
  expect(`the command wrapped in the drawer, got ${JSON.stringify(command)}`, command.width <= command.room + 1);
  await crowdedAt(page, 'of the drawer', '.drawer');
  await page.screenshot({ path: `${out}/credited-1-row-${scheme}.png` });

  // Its history: the bot added it, for the pipeline.
  await drawer.getByRole('tab', { name: /^History/ }).click();
  const history = drawer.getByText(/conductor \(Build times\)/).first();
  await history.waitFor();
  await page.screenshot({ path: `${out}/credited-2-history-${scheme}.png` });
  // Something said on it is kept, as on any row: what happened is talked about.
  await drawer.getByRole('tab', { name: /^Comments/ }).click();
  await drawer.getByLabel(/^Say something on this/).click();
  await page.keyboard.type('Slower than yesterday.');
  await drawer.getByRole('button', { name: 'Say', exact: true }).click();
  await drawer.locator('.journey-spoken', { hasText: 'Slower than yesterday.' }).waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });
  await page.screenshot({ path: `${out}/credited-2-said-${scheme}.png` });
  await drawer.getByRole('button', { name: 'Close', exact: true }).first().click();
  await drawer.waitFor({ state: 'hidden' });

  // ── A note: written by hand, each property changed in place (card 1131) ──
  await page.evaluate(() => (location.hash = '/table/shop/notes'));
  await grid(page).locator('tbody tr[data-row]', { hasText: 'Shelving' }).waitFor();
  const note = await openRow(page, 'Shelving');
  await note.locator('.row-props').waitFor();
  expect('values to change a note by', (await note.locator('.row-props .doc-prop-value').count()) >= 2 && (await note.locator('.row-props .doc-prop-read').count()) === 0);
  expect('Remove and no Save for a note', (await note.getByRole('button', { name: 'Save', exact: true }).count()) === 0 && (await note.getByRole('button', { name: 'Remove this note', exact: true }).count()) === 1);
  expect(`a note made by its writer, got ${await stamped(note, 'created_by')}`, (await stamped(note, 'created_by')).trim() === 'Ada');
  await page.screenshot({ path: `${out}/credited-3-note-${scheme}.png` });
  await context.close();

  // ── On a phone, touched ──
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const touched = await opened(phone, 'build-times', true);
  const small = await openRow(touched, title, true);
  expect('the command as text on a phone', (await small.locator('.row-props [data-prop="command"] .field-read-long').count()) === 1);
  const across = await touched.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways on a phone, by ${across}`, across <= 0);
  await crowdedAt(touched, 'of the drawer on a phone', '.drawer');
  await touched.screenshot({ path: `${out}/credited-4-phone-${scheme}.png` });
  await phone.close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/credited-failed-${scheme}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('credited: ok');
