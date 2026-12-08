// A table gathered by a text column's words (card 1094): the insights
// example's Build times filled by builds said with their branch, two on
// main, one on another and one on none, and over a hundred with a run each.
// Held here:
//
//   - the table's Group offers Branch and Run, text columns, and not the
//     Title a row is called by;
//   - gathered by Branch, a band for each branch in order and the builds
//     of none last, under `No Branch`, each band counting its rows;
//   - gathered by Run, a hundred bands drawn and the rest counted at the
//     foot, `and 5 more groups`, with the band of no run still drawn;
//   - and the page at 1280 and a phone's 390 (`groupedtext-*.png`).
//
//   DAEMON=../target/debug/factory node scripts/groupedtext.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { closeTools, openGroup } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'groupedtext-data');
const home = join(out, 'groupedtext-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
let key = '';
const said = (topic, body) => run(binary, ['emit', topic, '--from', 'gate.sh', '--data', JSON.stringify(body), '--token', key, '--url', url], { cwd: repo, env });

let failed = null;
let last = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:build.ran', '--json')).stdout).token;
  const build = (more) => said('build.ran', { kind: 'build', built: 'cli', seconds: 20, result: 'passed', worktree: 'w1', ...more });
  for (const branch of ['main', 'main', 'dates1093', '']) await build(branch ? { branch } : {});
  for (let n = 1; n <= 105; n += 1) await build({ run: `r-${String(n).padStart(3, '0')}` });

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'en-US' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  last = page;
  await page.goto(`${url}/#/table/shop/build-times`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.grid-count', { hasText: '109' }).first().waitFor();

  /** The heads of the bands drawn, each its words, as the table draws them now. */
  const heads = () =>
    page.locator('table.grid tr.grid-gathered .bands-head').evaluateAll((all) =>
      all.map((one) => [...one.children].filter((part) => !part.matches('.bands-fold')).map((part) => part.textContent.trim()).join(' ')),
    );
  const groupBy = async (label) => {
    const panel = await openGroup(page);
    const offered = await panel.getByRole('radio').allInnerTexts();
    await panel.getByRole('radio', { name: label, exact: true }).click();
    await closeTools(page);
    return offered.map((one) => one.trim());
  };

  // ── Group offers the text columns, and not the title a row is called by ──
  const offered = await groupBy('Branch');
  expect(`Group to offer Branch and Run and not Title, got ${offered.join(' | ')}`, offered.includes('Branch') && offered.includes('Run') && !offered.includes('Title'));

  // ── By Branch: a band for each, those of none last as No Branch ──
  await page.waitForFunction(() => document.querySelectorAll('table.grid tr.grid-gathered').length === 3);
  const byBranch = await heads();
  expect(`the bands to be dates1093, main and No Branch with their counts, got ${JSON.stringify(byBranch)}`, JSON.stringify(byBranch) === JSON.stringify(['dates1093 1', 'main 2', 'No Branch 106']));
  await page.screenshot({ path: `${out}/groupedtext-1280.png` });

  // ── By Run: a hundred bands and the rest counted at the foot ──
  await groupBy('Run');
  const more = page.locator('.grid-more-bands');
  await more.waitFor();
  expect(`the foot to count the bands not drawn, got "${await more.innerText()}"`, (await more.innerText()).trim() === 'and 5 more groups');
  const first = (await heads())[0];
  expect(`the first band to be r-001, got ${first}`, first === 'r-001 1');
  await page.screenshot({ path: `${out}/groupedtext-runs-1280.png` });

  // ── A phone's width: the bands by Branch, nothing past the screen ──
  await groupBy('Branch');
  await page.waitForFunction(() => document.querySelectorAll('table.grid tr.grid-gathered').length === 3);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await page.screenshot({ path: `${out}/groupedtext-390.png` });
  const past = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(`nothing to scroll the page sideways at a phone's width, and it went past by ${past}`, past <= 1);
  expect(`no error on the page, and there were: ${problems.join('; ')}`, problems.length === 0);
  console.log('groupedtext: a table is gathered by a text column, a band for each of its words, a hundred at most drawn');
} catch (error) {
  failed = error;
  if (last) await last.screenshot({ path: `${out}/groupedtext-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
