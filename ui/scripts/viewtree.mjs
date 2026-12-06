// A table in the side panel unfolds into its views, and a view into its rows (`views/viewrows.tsx`, `viewlines.ts`,
// card 929).
//
//   DAEMON=../target/debug/factory node scripts/viewtree.mjs [out-dir]
//
// Shop has a table of 80 builds (`builds`, each with its seconds and a result, every fifth failed) and three views of
// it: All (the one std/table declares), Failed (held to the failed) and Slowest (by its seconds, the most first); and a table of notes
// with no view of its own. Unfolded in the Resources panel, builds holds its three views, each with its layout's mark
// and its name, and no row. Slowest unfolded holds its rows in its own order (build 80 first), as many as a window
// reads (25) and More… at the end, which reads the next window (50, still in order). Failed unfolded holds the failed
// alone. Pressing Failed opens the table on that view. The notes table, with one view, has its row straight under it.
// What was unfolded is unfolded after the page is read again (`viewtree-*-<scheme>.png`). The environment variables
// are those of walkthrough.mjs.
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
const own = `viewtree-${process.pid}`;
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
const BUILDS = 80;

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/table', '--project', 'shop', '--key', 'table-builds', '--param', 'name=builds');
  await cli('apply', 'std/table', '--project', 'shop', '--key', 'table-notes', '--param', 'name=notes');
  const key = JSON.parse((await cli('key', 'writer', '--scope', 'projects', '--scope', 'records', '--scope', 'columns', '--json')).stdout).token;
  const api = async (method, path, body) => {
    const answer = await fetch(`${url}/api${path}`, { method, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: body && JSON.stringify(body) });
    const read = await answer.json();
    if (!answer.ok) throw new Error(`${method} ${path}: ${JSON.stringify(read)}`);
    return read;
  };
  await api('POST', '/collections/shop/builds/fields', { label: 'Seconds', kind: 'number' });
  await api('POST', '/collections/shop/builds/fields', { label: 'Result', kind: 'text' });
  for (let from = 1; from <= BUILDS; from += 10)
    await Promise.all(
      Array.from({ length: 10 }, (_, at) => from + at).map((n) => api('POST', '/collections/shop/builds/records', { fields: { title: `build ${n}`, seconds: n, result: n % 5 === 0 ? 'failed' : 'passed' } })),
    );
  await api('POST', '/collections/shop/builds/views', { name: 'Failed', kind: 'list', filter: [{ field: 'result', is: 'is', value: 'failed' }] });
  await api('POST', '/collections/shop/builds/views', { name: 'Slowest', kind: 'table', sorts: [{ field: 'seconds', down: true }] });
  await api('POST', '/collections/shop/notes/records', { fields: { title: 'Kept' } });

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 1000 }, colorScheme: scheme });
  pages.push(page);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  // The side panel's tree walked by the words of its lines: a section is a line and what is under it.
  await page.addInitScript(() => {
    window.sectionAt = (names) => {
      let at = document.querySelector('.nav [data-project="shop"]');
      for (const name of names) {
        const tree = at?.querySelector(':scope > .tree');
        at = tree && [...tree.children].find((one) => {
          const item = one.querySelector(':scope > .nav-row > .nav-item');
          return item && (item.dataset.view === name || item.querySelector('.truncate')?.textContent === name);
        });
      }
      return at ?? null;
    };
    window.under = (names) => {
      const at = window.sectionAt(names);
      const items = at ? [...at.querySelectorAll(':scope > .tree > div > .nav-row > .nav-item')] : [];
      return {
        views: items.filter((one) => one.dataset.view).map((one) => one.dataset.view),
        rows: items.filter((one) => one.dataset.row).map((one) => one.querySelector('.truncate')?.textContent.trim() ?? ''),
        more: items.some((one) => 'more' in one.dataset),
        marks: items.filter((one) => one.dataset.view).map((one) => !!one.querySelector('.glyph svg')),
        note: at?.querySelector(':scope > .tree > .nav-note')?.textContent ?? null,
        open: at?.querySelector(':scope > .nav-row > .nav-twist')?.getAttribute('aria-expanded') === 'true',
      };
    };
  });
  await page.reload();
  await page.locator('.rail').waitFor();
  const under = (names) => page.evaluate((names) => window.under(names), names);
  /** Waits until what is under a line comes to what `ok` asks, by what the page shows; says what it was where it does not. */
  const until = async (names, ok, what) => {
    for (let frames = 0; frames < 600; frames += 1) {
      const now = await under(names);
      if (ok(now)) return now;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
    throw new Error(`expected ${what}, got ${JSON.stringify(await under(names))}`);
  };
  const unfold = async (names) => {
    await page.waitForFunction((names) => window.sectionAt(names), names, { timeout: 10000 });
    await page.evaluate((names) => {
      const twist = window.sectionAt(names).querySelector(':scope > .nav-row > .nav-twist');
      if (twist.getAttribute('aria-expanded') !== 'true') twist.click();
    }, names);
  };
  await page.waitForFunction(() => window.sectionAt([]) !== null, null, { timeout: 10000 });
  if (!(await under([])).open) await unfold([]);

  // ── The table unfolded: its views, and no row ──────────────────────────
  await unfold(['Builds']);
  const views = await until(['Builds'], (now) => now.views.length === 3, "the table's three views under it");
  expect(`its three views in order, got ${JSON.stringify(views)}`, JSON.stringify(views.views) === JSON.stringify(['all', 'Failed', 'Slowest']));
  expect(`each view with its layout's mark, got ${JSON.stringify(views.marks)}`, views.marks.every(Boolean));
  expect(`no row under the table itself, got ${JSON.stringify(views.rows)}`, views.rows.length === 0);
  await page.screenshot({ path: `${out}/viewtree-1-views-${scheme}.png` });

  // ── A view unfolded: its rows in its own order, a window at a time ─────
  await unfold(['Builds', 'Slowest']);
  const first = await until(['Builds', 'Slowest'], (now) => now.rows.length > 0, "Slowest's rows");
  expect(`Slowest's rows in its order, a window of 25 and More…, got ${first.rows.length}: ${first.rows.slice(0, 3)}`, first.rows.length === 25 && first.rows[0] === 'build 80' && first.rows[24] === 'build 56' && first.more);
  await page.screenshot({ path: `${out}/viewtree-2-rows-${scheme}.png` });
  await page.evaluate(() => window.sectionAt(['Builds', 'Slowest']).querySelector(':scope > .tree [data-more]').click());
  const more = await until(['Builds', 'Slowest'], (now) => now.rows.length > 25, 'More… to read the next window');
  expect(`the next window in order, got ${more.rows.length}: ${more.rows.slice(24, 27)}`, more.rows.length === 50 && more.rows[25] === 'build 55' && more.rows[49] === 'build 31');

  // ── Another view: held to its filter ───────────────────────────────────
  await unfold(['Builds', 'Failed']);
  const held = await until(['Builds', 'Failed'], (now) => now.rows.length > 0, "Failed's rows");
  expect(`Failed holding the failed alone, got ${held.rows.length}: ${held.rows.slice(0, 3)}`, held.rows.length === BUILDS / 5 && held.rows.every((one) => Number(one.split(' ')[1]) % 5 === 0) && !held.more);

  // ── A table with one view: its row straight under it ───────────────────
  await unfold(['Notes']);
  const notes = await until(['Notes'], (now) => now.rows.length > 0, "the notes table's row");
  expect(`no view line under a table with one view, its row under it, got ${JSON.stringify(notes)}`, notes.views.length === 0 && notes.rows.join() === 'Kept');

  // ── Pressing a view opens the table on it ──────────────────────────────
  await page.locator('.nav [data-view="Failed"]').click();
  await page.locator('.view:not([hidden]) [role="tab"].view-tab[aria-selected="true"]', { hasText: 'Failed' }).waitFor({ timeout: 10000 });
  await page.screenshot({ path: `${out}/viewtree-3-opened-${scheme}.png` });

  // ── Kept unfolded after the page is read again ─────────────────────────
  await page.reload();
  await page.locator('.rail').waitFor();
  const again = await until(['Builds', 'Slowest'], (now) => now.rows.length > 0, 'Slowest unfolded after the page is read again');
  expect(`Slowest unfolded again with its first window, got ${again.rows.length}`, again.open && again.rows[0] === 'build 80');
  expect('Failed unfolded again, as it was left', (await under(['Builds', 'Failed'])).open);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/viewtree-failed-${nth}.png` }).catch(() => undefined);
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
