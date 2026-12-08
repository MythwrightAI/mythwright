// Merge-trains keeps when each train landed as a date with its time (card
// 1093): the insights example's Merge trains set from a terminal, three
// trains said by a script, two on one day and one a week before. Held here:
//
//   - the table opens newest first, by Landed, as its contract's view says;
//   - each Landed reads as a date with its time in the reader's zone
//     (`Dec 7, 2026, 6:17 PM`), and its title says when in words;
//   - sorted by Landed up, the oldest is first: by when, not by the words
//     (`Nov 30` sorted after `Dec 7` while they were words);
//   - and the page at 1280 and a phone's 390 (`trainsdated-*.png`).
//
//   DAEMON=../target/debug/factory node scripts/trainsdated.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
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
const data = join(out, 'trainsdated-data');
const home = join(out, 'trainsdated-home');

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
  await cli('pipeline', 'set', 'shop', 'examples/insights/merge-trains.toml');
  key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:train.landed', '--json')).stdout).token;
  await said('train.landed', { release: 'aaaaaaa1', landed: '2026-11-30T23:10:00+01:00', commits: 4 });
  await said('train.landed', { release: 'bbbbbbb2', landed: '2026-12-07T18:17:00+01:00', commits: 2 });
  await said('train.landed', { release: 'ccccccc3', landed: '2026-12-07T09:05:00+01:00', commits: 1 });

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
  // The reader is where the trains were said, so each time reads as it was said there.
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'en-US', timezoneId: 'Europe/Zagreb' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  last = page;
  await page.goto(`${url}/#/table/shop/merge-trains`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();

  /** What the cells of `column` say, top to bottom, as its head stands over them. */
  const column = (name) =>
    page.evaluate((name) => {
      const th = document.querySelector(`table.grid thead th[data-column="${name}"]`);
      if (!th) return [];
      const nth = [...th.parentElement.children].indexOf(th);
      return [...th.closest('table').querySelectorAll('tbody tr[data-row]')].map((tr) => (tr.children[nth]?.textContent ?? '').trim());
    }, name);
  const columnSays = async (name, words) => {
    try {
      await page.waitForFunction(
        ([name, words]) => {
          const th = document.querySelector(`table.grid thead th[data-column="${name}"]`);
          if (!th) return false;
          const nth = [...th.parentElement.children].indexOf(th);
          const said = [...th.closest('table').querySelectorAll('tbody tr[data-row]')].map((tr) => (tr.children[nth]?.textContent ?? '').trim());
          return JSON.stringify(said) === JSON.stringify(words);
        },
        [name, words],
      );
    } catch {
      throw new Error(`expected ${name} to say ${JSON.stringify(words)}, and it said ${JSON.stringify(await column(name))}`);
    }
  };

  // ── Newest first, each a date with its time ──
  const newest = ['Dec 7, 2026, 6:17 PM', 'Dec 7, 2026, 9:05 AM', 'Nov 30, 2026, 11:10 PM'];
  await columnSays('landed', newest);
  // The title's cell says Open after it, to open the row's page.
  const titles = (await column('title')).map((one) => one.replace(/Open$/, ''));
  expect(`each title to say when in words, got ${JSON.stringify(titles)}`, JSON.stringify(titles) === JSON.stringify(['Train landed Dec 7, 6:17 PM', 'Train landed Dec 7, 9:05 AM', 'Train landed Nov 30, 11:10 PM']));
  await page.screenshot({ path: `${out}/trainsdated-1280.png` });

  // ── Sorted up by its head, the oldest first: by when, not by the words ──
  const head = page.locator('table.grid thead th[data-column="landed"]');
  await head.locator('.grid-head').click();
  const menu = page.locator('.headmenu:not(.colform)');
  await menu.getByRole('menuitem', { name: 'Sort ascending' }).or(menu.getByRole('menuitemradio', { name: 'Sort ascending' })).or(menu.getByRole('menuitemcheckbox', { name: 'Sort ascending' })).click();
  await page.waitForFunction(() => document.querySelector('table.grid thead th[data-column="landed"]')?.getAttribute('aria-sort') === 'ascending');
  if (await menu.count()) await page.keyboard.press('Escape');
  await columnSays('landed', [...newest].reverse());
  await page.screenshot({ path: `${out}/trainsdated-sorted-1280.png` });

  // ── A phone's width: the same times, nothing past the screen ──
  await page.setViewportSize({ width: 390, height: 844 });
  await columnSays('landed', [...newest].reverse());
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await page.screenshot({ path: `${out}/trainsdated-390.png` });
  const past = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(`nothing to scroll the page sideways at a phone's width, and it went past by ${past}`, past <= 1);
  expect(`no error on the page, and there were: ${problems.join('; ')}`, problems.length === 0);
  console.log('trainsdated: Merge-trains keeps when each train landed as a date with its time, sorted by when');
} catch (error) {
  failed = error;
  if (last) await last.screenshot({ path: `${out}/trainsdated-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
