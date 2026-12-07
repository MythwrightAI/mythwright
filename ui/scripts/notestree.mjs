// A person's notes by period as one tree in the side panel: the five
// tables of `examples/period-notes/period-notes.js`, each naming the one it
// is in, drawn as one Notes line, a year opened into the quarters that name
// it and so on down to a day (`src/related.ts`, `src/views/relatedtree.tsx`).
// A week is written under a month from its line's `+`, naming the month
// without being told to; a day's page says the week it names among its
// properties, opens it from there, and is moved to another week by choosing
// it (`src/views/docprops.tsx`); and to a key that does not hold what the
// days are kept under, there is no table of days to draw.
//
//   DAEMON=../target/debug/factory node scripts/notestree.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { propsOf } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'notestree-data');
const home = join(out, 'notestree-home');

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
const shown = async (id) => JSON.parse((await cli('record', 'show', id, '--json')).stdout).data;

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Life');
  await cli('blueprint', 'load', join(repo, 'examples/period-notes/period-notes.js'));
  await cli('apply', 'period-notes', '--project', 'life');
  const add = (table, ...fields) => cli('record', 'add', 'life', table, ...fields);
  await add('years', 'title=2025', 'path=2025');
  await add('years', 'title=2026', 'path=2026');
  await add('quarters', 'title=2026 Q4', 'path=2026-q4', 'year=life-years:2026');
  await add('months', 'title=November 2026', 'path=2026-11', 'quarter=life-quarters:2026-q4');
  await add('weeks', 'title=Week 47', 'path=2026-w47', 'month=life-months:2026-11');
  await add('weeks', 'title=Week 48', 'path=2026-w48', 'month=life-months:2026-11');
  await add('days', 'title=Sunday', 'path=2026-11-29', 'day=2026-11-29', 'week=life-weeks:2026-w48');
  // Goals that name a month, beside the weeks that do (LifeOS's): a line of their own under each month, empty where a month
  // has none, and said linked among the tree's tables (card 1021).
  await add('months', 'title=December 2026', 'path=2026-12', 'quarter=life-quarters:2026-q4');
  await cli('apply', 'std/table', '--project', 'life', '--key', 'table-goals', '--param', 'name=goals');
  await cli('api', 'POST', '/api/collections/life/goals/fields', '--body', JSON.stringify({ label: 'Month', kind: 'record', of: ['months'] }));
  await add('goals', 'title=Ship the tree', 'month=life-months:2026-11');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const panel = resourcesOf(page);
  const project = panel.locator('.nav > .tree > [data-project]', { has: page.locator(':scope > .nav-row', { hasText: 'Life' }) });

  // One line for the five tables, called by the folder they are kept in together, and none of its own for each.
  const tree = project.locator('[data-related="years"]');
  await tree.waitFor();
  const lines = async () => (await project.locator(':scope > .tree > .nav-line > .nav-item .truncate, :scope > .tree > div > .nav-row > .nav-item .truncate, :scope > .tree > .nav-item .truncate').allTextContents()).map((one) => one.trim());
  // Its rows as written, not as laid out: a row out of sight is not laid out (`folding.css`), and reads as nothing.
  await project.locator('.nav-item', { hasText: 'Notes' }).first().waitFor({ state: 'attached' });
  const top = await lines();
  expect(`one Notes line under the project and no line of a period, got ${top}`, top.includes('Notes') && !top.some((one) => /Years|Quarters|Months|Weeks|Days/.test(one)));

  // Opened level by level, from the years down to a day: each a line under the one it names.
  await unfold(page, 'Notes');
  const row = (called) => tree.locator(`.related-node:has(> :is(.nav-row, .nav-line) > .nav-item:text-is("${called}")), .related-node:has(> :is(.nav-row, .nav-line) > .nav-item > .truncate:text-is("${called}"))`).first();
  await row('2026').waitFor();
  expect('both years under Notes', (await row('2025').count()) === 1);
  for (const called of ['2026', '2026 Q4', 'November 2026', 'Week 48']) {
    await unfold(page, called);
    await row(called).locator(':scope > .tree').waitFor();
  }
  const goalsOf = (month) => row(month).locator('.related-beside[data-related-table="goals"]').first();
  await goalsOf('November 2026').waitFor();
  const goalsLine = (await goalsOf('November 2026').locator(':scope > :is(.nav-row, .nav-line)').first().innerText()).trim();
  expect(`the month's goals a line called Goals, got ${goalsLine}`, /(^|\s)Goals$/.test(goalsLine.split('\n')[0].trim()) || goalsLine.split('\n').some((one) => one.trim() === 'Goals'));
  expect('nothing said of goals not there', (await tree.locator('.nav-note', { hasText: /goals/i }).count()) === 0);
  await unfold(page, goalsOf('November 2026').locator('button.nav-twist').first());
  await goalsOf('November 2026').locator('.related-node', { hasText: 'Ship the tree' }).waitFor();
  await unfold(page, 'December 2026');
  await goalsOf('December 2026').waitFor();
  expect('an empty Goals line under a month with none, nothing to unfold', (await goalsOf('December 2026').locator('button.nav-twist').count()) === 0 && (await goalsOf('December 2026').locator('.related-node').count()) === 0);
  await panel.screenshot({ path: `${out}/notestree-0-goals.png` }).catch(() => undefined);
  const sunday = row('Sunday');
  await sunday.waitFor();
  expect('the day to say the day it is of where it is pointed at', (await sunday.locator('.nav-item').getAttribute('title')) === 'Sunday · 2026-11-29');
  // Its toggle's room is kept, so that its mark and name stand under those of the lines over it, and there is nothing to press.
  expect('nothing to unfold under a day', (await sunday.locator('button.nav-twist').count()) === 0);

  // Each level is a step further in than the one it is under, and no line overlaps the next or leaves the panel.
  // Where each line's name begins, after its arrow or its mark.
  const box = async (called) => (await row(called).locator(':scope > :is(.nav-row, .nav-line) .nav-item .truncate').first().boundingBox());
  const steps = [];
  for (const called of ['2026', '2026 Q4', 'November 2026', 'Week 48', 'Sunday']) steps.push(await box(called));
  const side = await panel.boundingBox();
  for (let at = 1; at < steps.length; at++) {
    expect(`each level further in than the one it is under, got ${steps.map((one) => Math.round(one.x))}`, steps[at].x > steps[at - 1].x + 4);
    expect(`each line below the one before it, got ${steps.map((one) => Math.round(one.y))}`, steps[at].y >= steps[at - 1].y + steps[at - 1].height - 1);
  }
  for (const one of steps) expect(`every line inside the panel, got ${one.x + one.width} past ${side.x + side.width}`, one.x + one.width <= side.x + side.width + 1);
  await panel.screenshot({ path: `${out}/notestree-0-tree.png` });

  // A week written under its month from the month's `+`: it names the month without being told to.
  const november = row('November 2026');
  await november.locator(':scope > .nav-row').hover();
  await november.getByRole('button', { name: 'New week in November 2026', exact: true }).click();
  const field = november.getByLabel('What the new week is called');
  await field.waitFor();
  const plus = await november.getByRole('button', { name: 'New week in November 2026', exact: true }).boundingBox();
  const line = await november.locator(':scope > .nav-row').boundingBox();
  // It keeps no room after the name: it lies over the line's end, on a fade (`rowacts.css`, checked by rowacts.mjs).
  expect('the `+` at the end of the month\'s line', plus.x + plus.width <= line.x + line.width + 0.5 && plus.x + plus.width >= line.x + line.width - 8 && plus.x + plus.width <= side.x + side.width + 1);
  await field.fill('Week 49');
  await field.press('Enter');
  await row('Week 49').waitFor();
  const writtenBox = await box('Week 49');
  expect('the new week at the level of the other weeks', Math.abs(writtenBox.x - (await box('Week 48')).x) < 1);
  const weeks = JSON.parse((await cli('record', 'list', 'life', 'weeks', '--json')).stdout);
  const made = (weeks.records ?? weeks).find((one) => one.data.title === 'Week 49');
  expect(`the new week to name its month, got ${JSON.stringify(made)}`, made?.data.month === 'life-months:2026-11');
  await panel.screenshot({ path: `${out}/notestree-1-written.png` });

  // A line's name opens what it is: a document as its file, its properties at the top of its drawer's Details (card 840)
  // saying the week it names.
  await sunday.locator('.nav-item').first().click();
  await page.locator('.tab', { hasText: '2026-11-29.md' }).first().waitFor();
  await propsOf(page);
  const props = page.getByRole('definition').filter({ has: page.getByRole('button', { name: 'Open Week 48', exact: true }) });
  await props.waitFor();
  await page.screenshot({ path: `${out}/notestree-2-day.png` });
  // Moved to another week by choosing it, typing some of what it is called.
  await page.getByRole('button', { name: 'Change Week', exact: true }).click();
  const picker = page.locator('.doc-prop-pick input');
  await picker.waitFor();
  await picker.fill('47');
  // One week is one press, written at once.
  await page.getByRole('option', { name: 'Week 47', exact: true }).click();
  await page.getByRole('button', { name: 'Open Week 47', exact: true }).waitFor();
  expect('the day to name the week chosen', (await shown('life-days:2026-11-29')).week === 'life-weeks:2026-w47');
  // And the tree follows: the day is under the week it now names.
  await unfold(page, 'Week 47');
  await row('Week 47').locator('.related-node', { hasText: 'Sunday' }).waitFor();
  await page.getByRole('button', { name: 'Open Week 47', exact: true }).click();
  await page.locator('.tab', { hasText: '2026-w47.md' }).first().waitFor();

  // The year opened in its table, from the tree's own tables.
  await unfold(page, tree.getByRole('button', { name: 'Tables', exact: true }));
  await tree.getByRole('button', { name: 'Goals (linked)' }).waitFor();
  expect('the levels of the tree not said linked', (await tree.getByRole('button', { name: /^(Life )?(years|quarters|months|weeks|days) \(linked\)$/i }).count()) === 0);
  await tree.getByRole('button', { name: /Years$/ }).click();
  await page.getByRole('heading', { name: 'Life years', level: 1 }).waitFor();
  await page.getByRole('button', { name: 'Open what is in 2026', exact: true }).click();
  await page.locator('tr.grid-within .within-name', { hasText: '2026 Q4' }).waitFor();
  await page.screenshot({ path: `${out}/notestree-3-year.png` });

  // To a key that holds what an agent holds, there is no table of days, so nothing of them in the tree.
  const helper = (await cli('key', 'helper', '--scope', 'projects', '--scope', 'records', '--scope', 'search')).stdout.match(/key_[A-Za-z0-9]+/)?.[0];
  expect('a key to have been made', Boolean(helper));
  const asked = async (path) => {
    const answer = await fetch(`${url}${path}`, { headers: { authorization: `Bearer ${helper}` } });
    return [answer.status, await answer.json()];
  };
  const [, tables] = await asked('/api/collections?project=life');
  const names = tables.collections.map((table) => table.name).sort().join();
  expect(`the days not to be among the tables the tree is drawn from, got ${names}`, names === 'goals,months,quarters,weeks,years');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/notestree-failed.png` }).catch(() => undefined);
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
