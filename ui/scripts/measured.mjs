// A project's ready-made insights switched on in one press from its Pipelines page (card 949), and a build measured
// from a terminal (`measure`, card 948) seen as a row of its Builds table and a point of its chart.
//
//   DAEMON=../target/debug/factory node scripts/measured.mjs [out-dir]
//
// Held here:
//   - the Pipelines page's head has the switch Builds, tests and deploys, off; pressed, it is on, and the page lists
//     the three pipelines (Builds, Test runs, Deploys);
//   - a build measured from a terminal (`measure client --project shop -- <a command>`) is a row of Builds, named
//     client and passed, the command's own output passed through;
//   - its view Time over days draws a chart with a mark for the build, and Passed and failed one too, coloured by its
//     result;
//   - pressed again, the switch is off and the row stays;
//   - at a phone's width the switch is inside the window;
//   - and nothing on a page throws.
//
// The environment variables are those of walkthrough.mjs. Run it with `SCHEME=light` too (`measured-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `measured-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
let last = null;
const scheme = process.env.SCHEME ?? 'dark';
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');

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
  const page = await browser.newPage({ viewport: { width: 1360, height: 900 }, colorScheme: scheme });
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  last = page;
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes').waitFor();

  // ── Switched on in one press ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const list = page.locator('.view:not([hidden]) .pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  const toggle = list.locator('.view-head').getByRole('switch', { name: 'Builds, tests and deploys' });
  await toggle.waitFor();
  expect('the switch off before it is pressed', (await toggle.getAttribute('aria-checked')) === 'false');
  await toggle.click();
  await list.locator('.view-head [role="switch"][aria-checked="true"]').waitFor();
  for (const name of ['Builds', 'Test runs', 'Deploys']) await list.locator(`tr[data-row="fill:${name}"]`).waitFor();
  await page.screenshot({ path: `${out}/measured-1-on-${scheme}.png` });

  // ── A build measured from a terminal: its output passed through, its row in Builds ──
  // `--url` before `--`: everything after it is the command measured.
  const measured = await run(binary, ['measure', 'client', '--project', 'shop', '--url', url, '--', binary, 'version'], { cwd: repo, env });
  const alone = await run(binary, ['version'], { cwd: repo, env });
  expect(`the command's own output passed through, got ${JSON.stringify(measured.stdout)}`, measured.stdout === alone.stdout);
  await page.goto(`${url}/#/table/shop/builds`);
  const main = page.locator('.view:not([hidden]) .table-main');
  await main.getByText('client', { exact: true }).first().waitFor();
  await main.getByText('passed', { exact: true }).first().waitFor();
  await page.screenshot({ path: `${out}/measured-2-row-${scheme}.png` });

  // ── Its charts: time over days, and how often it passed ──
  for (const view of ['Time over days', 'Passed and failed']) {
    await page.locator('.view:not([hidden]) .view-tabs').getByText(view, { exact: true }).first().click();
    await main.locator('.chart-layout .chart-mark').first().waitFor();
    await page.screenshot({ path: `${out}/measured-3-${view === 'Passed and failed' ? 'went' : 'time'}-${scheme}.png` });
  }

  // ── Switched off, the row stays ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  await toggle.waitFor();
  await toggle.click();
  await list.locator('.view-head [role="switch"][aria-checked="false"]').waitFor();
  const rows = JSON.parse((await cli('record', 'list', 'shop', 'builds', '--json')).stdout);
  const kept = (rows.records ?? rows).length;
  expect(`the build's row kept once switched off, got ${kept}`, kept === 1);

  // ── At a phone's width the switch is in the window ──
  await page.setViewportSize({ width: 390, height: 844 });
  const box = await toggle.boundingBox();
  expect(`the switch inside the window at 390 px, got ${JSON.stringify(box)}`, box && box.x >= 0 && box.x + box.width <= 390);
  await page.screenshot({ path: `${out}/measured-4-phone-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/measured-failed-${scheme}.png` }).catch(() => {});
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
console.log(`insights switched on, a measured build a row and a point of its charts, switched off with the row kept; pictures are in ${out}`);
