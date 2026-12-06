// A table's view draws once (card 944; the owner, 2026-12-05: on the board's Table tab "the view changes after a brief
// second ... we shouldn't have that"): switching from the Board to the Table, the rows are drawn in the view's own
// order from their first frame, and no other order is ever seen.
//
//   DAEMON=../target/debug/factory node scripts/viewonce.mjs [out-dir]
//
// Shop's board has more cards in its backlog than a column's first window holds (`longcolumns.ts`): laid out as columns
// it is read a column's window at a time, the backlog's newest first, and its Table, in the order the cards are placed,
// begins with cards that reading never read. Drawn from what was in hand, the table showed those it had and then,
// a moment later, every card in its order. The Board is shown, and then its Table is pressed: every frame from the
// press for a second has its first rows' titles noted by the page itself, and every set of them seen is the view's
// order, or none while it is not drawn yet. Pictures are `viewonce-*.png`. The environment variables are those of
// walkthrough.mjs.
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
const own = `viewonce-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  // More cards in the backlog than a column's first window holds (50), three of them done.
  const titles = [];
  for (let nth = 1; nth <= 64; nth += 1) titles.push(`Card ${String(nth).padStart(3, '0')}`);
  for (const title of titles) await cli('board', 'add', 'shop', title);
  for (const nth of [3, 9, 17]) await cli('board', 'move', `shop-${nth}`, 'done');
  const views = JSON.parse((await cli('api', 'GET', '/api/collections/shop/board/views')).stdout).views;
  await cli('api', 'POST', '/api/collections/shop/board/views', '--body', JSON.stringify({ name: 'Table', kind: 'table' }));
  if (!views.length) throw new Error('expected the board to have its views');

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/shop/board`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.board [data-card]').first().waitFor();
  await page.screenshot({ path: `${out}/viewonce-1-board.png` });

  // From the press on, each frame notes the first rows' titles, as the page draws them.
  await page.evaluate(() => {
    window.orders = [];
    const began = performance.now();
    const frame = () => {
      const titles = [...document.querySelectorAll('.grid tbody tr')].slice(0, 6).map((row) => (row.cells[0]?.textContent ?? '').replace(/Open$/, '').trim());
      window.orders.push(titles.join(' | '));
      if (performance.now() - began < 1500) requestAnimationFrame(frame);
      else window.watched = true;
    };
    requestAnimationFrame(frame);
  });
  await page.getByRole('tablist', { name: 'Views' }).getByRole('tab', { name: 'Table', exact: true }).click();
  await page.waitForFunction(() => window.watched === true, null, { timeout: 20_000 });
  const orders = await page.evaluate(() => window.orders);
  const seen = [...new Set(orders.filter((one) => one !== ''))];
  await page.screenshot({ path: `${out}/viewonce-2-table.png` });
  expect(`the table drawn in the frames watched, got ${orders.length} frames`, seen.length > 0);
  expect(`one order of the table's rows from its first frame, got ${seen.length}:\n${seen.join('\n')}`, seen.length === 1);
  expect(`the view's own order, as placed, got ${seen[0]}`, seen[0].startsWith('Card 001 | Card 002 | Card 003'));

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a board's Table drawn once, in its view's order; pictures are in ${out}`);
