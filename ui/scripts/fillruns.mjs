// A pipeline's Runs as one table of what each round wrote (card 1099, `views/fillruns.tsx`): the owner, 2026-12-07,
// "a table of the runs that were added with the values they emitted would be ideal". By what the page shows and by
// element boxes.
//
//   DAEMON=../target/debug/factory node scripts/fillruns.mjs [out-dir]
//
// Ada's shop has a pipeline, Builds, that fills a table from `build.ran`, a row for each build an event lists, each
// known by its name. A script says six builds in one event, then one of them again taking longer, then the same
// again. The pipeline's drawer's Runs is a table: the filled table's own columns first (Name, Result, Seconds, as the table has them), then
// When, Wrote, Source and Actions. The latest round is one quiet line, Nothing changed; the one before, the build
// that changed, Changed, saying what it took before to whoever points at it; the first a line of six rows with three
// of them under it and a line that says three more, which opened shows all six. A round's Diff opens what it wrote. A
// build said while the drawer is open comes in at the top. At a desk's width and a phone's, nothing over anything
// else (`fillruns-*-<width>-<scheme>.png`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `fillruns-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const CONTRACT = `name = "Builds"
fills = "builds"

[source]
kind = "event"
topic = "build.ran"
items = "items"

[sync]
when = "each"
key = "name"
history = true

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "secs"
to = "seconds"
kind = "number"

[[fields]]
from = "result"
to = "result"
kind = "choice"
of = ["passed", "failed"]
`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const contract = join(home, 'builds.toml');
  await writeFile(contract, CONTRACT);
  await cli('pipeline', 'set', 'shop', contract);
  const key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:build.ran', '--json')).stdout).token;
  /** Says builds as a script does: one round of the pipeline, its rounds taken in the order they are said. */
  const said = (items) => run(binary, ['emit', 'build.ran', '--from', 'build.sh', '--data', JSON.stringify({ items }), '--token', key, '--url', url], { cwd: repo, env });
  await said(['a', 'b', 'c', 'd', 'e', 'f'].map((name, at) => ({ name, secs: 10 + at, result: 'passed' })));
  await said([{ name: 'a', secs: 99, result: 'passed' }]);
  await said([{ name: 'a', secs: 99, result: 'passed' }]);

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/#/pipelines/shop`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  /** The drawer's Runs, opened from the pipeline's row as a person does: its Open, then Runs. */
  const runsOf = async (page) => {
    const row = page.locator('.view:not([hidden]) .pipelines-page tr[data-row="fill:Builds"]');
    await row.locator('td').first().hover();
    await row.getByRole('button', { name: /^Open/ }).first().click();
    await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Runs', exact: true }).click();
    const table = page.locator('.drawer[data-rest] .pipeline-runs table.grid');
    await table.locator('tbody tr[data-row]').first().waitFor();
    return table;
  };
  /** Each row as drawn: its name, what it wrote, how deep it is set in, and what its Seconds was before, said on pointing. */
  const drawn = (table) =>
    table.evaluate((grid) => {
      const heads = [...grid.querySelectorAll('thead tr:last-child th')].map((one) => one.dataset.column);
      return [...grid.querySelectorAll('tbody tr[data-row]')].map((row) => {
        const cells = [...row.children];
        const at = (name) => cells[heads.indexOf(name)];
        return { name: (at('name')?.innerText ?? '').split('\n')[0].trim(), wrote: at('round_wrote')?.innerText.trim() ?? '', depth: Number(at('name')?.dataset.depth ?? 0), was: at('seconds')?.querySelector('.run-changed')?.getAttribute('title') ?? null, from: at('round_from')?.innerText.trim() ?? '' };
      });
    });

  // ── A table of what each round wrote ──
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } });
  const table = await runsOf(desk);
  // The three rounds written: the latest, which changed nothing, is drawn first.
  await table.locator('tbody tr[data-row]', { hasText: 'Nothing changed' }).first().waitFor();
  const heads = await table.locator('thead th').evaluateAll((all) => all.map((one) => one.innerText.trim()).filter(Boolean));
  expect(`the filled table's own columns first, then the round's, got ${heads.join(' | ')}`, heads.join(' | ') === 'Name | Result | Seconds | When | Wrote | Source | Actions');
  let rows = await drawn(table);
  const seen = JSON.stringify(rows);
  expect(`the latest round one quiet line, got ${seen}`, rows[0].name === 'Nothing changed' && rows[0].wrote === 'Nothing');
  expect(`the build changed, saying what it was before, got ${seen}`, rows[1].name === 'a' && rows[1].wrote === 'Changed' && rows[1].was === 'Was 10');
  expect(`the six builds a line with three under it and the rest folded, got ${seen}`, rows[2].name === '6 rows' && rows.slice(3, 6).every((one) => one.depth === 1 && one.wrote === 'Added') && rows[6].name === '3 more rows of this round' && rows.length === 7);
  expect(`the source said, got ${seen}`, rows[1].from.includes('from build.sh'));
  await desk.mouse.move(0, 0);
  await desk.screenshot({ path: `${out}/fillruns-1-table-1280-${scheme}.png` });

  // ── The rest of a round opened ──
  const more = table.locator('tbody tr[data-row]', { hasText: '3 more rows of this round' });
  await more.locator('td').first().hover();
  await more.getByRole('button', { name: /^Open/ }).first().click();
  await desk.waitForFunction(() => document.querySelectorAll('.drawer[data-rest] .pipeline-runs tbody tr[data-row]').length === 9);
  rows = await drawn(table);
  expect(`all six under their round once opened, got ${JSON.stringify(rows)}`, rows.slice(3).map((one) => one.name).join('') === 'abcdef');

  // ── Diff of a round ──
  await table.locator('tbody tr[data-row]').nth(1).getByRole('button', { name: /^Diff/ }).click();
  await desk.locator('.drawer[data-rest] .round-diff [data-diff="changed"]').waitFor();
  await desk.screenshot({ path: `${out}/fillruns-2-diff-1280-${scheme}.png` });

  // ── A build said while it is open comes in at the top ──
  const again = await runsOf(desk);
  await said([{ name: 'g', secs: 5, result: 'failed' }]);
  await desk.waitForFunction(() => document.querySelector('.drawer[data-rest] .pipeline-runs tbody tr[data-row]')?.textContent?.includes('failed'));
  expect('the build said while it was open first', (await drawn(again))[0].name === 'g');

  // ── Laid out at a desk's width and a phone's ──
  for (const [how, width] of [
    [{ viewport: { width: 1280, height: 860 } }, 1280],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390],
  ]) {
    const page = width === 1280 ? desk : await signedIn(how);
    if (width !== 1280) await runsOf(page);
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing over anything else at ${width} wide: ${wrong.join('; ')}`, wrong.length === 0);
    await page.screenshot({ path: `${out}/fillruns-3-laid-${width}-${scheme}.png` });
  }

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/fillruns-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`fillruns: a pipeline's Runs a table of what each round wrote; pictures are in ${out}`);
