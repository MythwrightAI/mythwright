// A view's filter written as a line, in the syntax people know from issue trackers' search (card 36).
//
//   DAEMON=../target/debug/factory node scripts/queryline.mjs [out-dir]
//
// A board of three cards (a cart labelled ui and given to Ada, a wheel labelled ui and ops, a bell labelled ops and
// done). In the board's search `is:open label:ui` is typed and Enter pressed: the line is read by the daemon into the
// view's filter, a chip each (Status, Labels), the search left empty, the cart and the wheel alone shown, and the
// reader's own until saved (the draft's bar). `assignee:@me cart` then holds it to the cart, the word kept in the
// search. A line naming a column the board has not is said back as not read, and holds nothing back. Pictured at 1280
// and 390 wide as typed and as read. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'queryline-data');
const home = join(out, 'queryline-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'docs');
  await cli('board', 'add', 'shop', 'A cart', '--label', 'ui');
  await cli('board', 'add', 'shop', 'A wheel', '--label', 'ui', '--label', 'ops');
  await cli('board', 'add', 'shop', 'A bell', '--label', 'ops');
  await cli('board', 'move', 'shop-3', 'done');
  await cli('board', 'give', 'shop-1', 'ada@example.com');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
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
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }).click();
  await page.locator('.board .card').first().waitFor();
  const shown = () => page.locator('.board .card .card-name').allInnerTexts();
  const picture = async (name) => {
    await page.screenshot({ path: `${out}/queryline-${name}-1280.png`, animations: 'disabled' });
    await page.setViewportSize({ width: 390, height: 844 });
    await page.locator('.view-find-box').waitFor();
    await page.screenshot({ path: `${out}/queryline-${name}-390.png`, animations: 'disabled' });
    await page.setViewportSize({ width: 1280, height: 900 });
  };

  // Typed in the board's search, as an issue tracker's search is.
  await page.locator('.view .view-find-button').first().click();
  const box = page.locator('.view-find-box');
  await box.fill('is:open label:ui');
  await picture('0-typed');
  await box.press('Enter');
  await page.locator('.view-chip[data-chip="labels"]').waitFor({ timeout: 10_000 }).catch(() => {});
  await picture('1-read');
  await page.locator('.view-chip[data-chip="labels"]').waitFor();
  await page.locator('.view-chip[data-chip="status"]').waitFor();
  expect(`the search to be left empty, got ${await box.inputValue()}`, (await box.inputValue()) === '');
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 2);
  expect(`the cart and the wheel alone, got ${(await shown()).join()}`, (await shown()).sort().join() === 'A cart,A wheel');
  await page.getByText('Only you see these changes').first().waitFor();

  // Held to whoever reads it, the word kept in the search.
  await box.fill('assignee:@me cart');
  await box.press('Enter');
  await page.locator('.view-chip[data-chip="assignee"]').waitFor();
  expect(`the word to stay in the search, got ${await box.inputValue()}`, (await box.inputValue()) === 'cart');
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 1);
  expect(`the cart alone, got ${(await shown()).join()}`, (await shown()).join() === 'A cart');

  // A column the board has not is said back, and holds nothing back.
  await box.fill('flavour:mint');
  await box.press('Enter');
  const unread = page.locator('.view-find-unread');
  await unread.waitFor();
  expect(`what was not read to be said, got ${await unread.innerText()}`, (await unread.innerText()).includes('flavour:mint') && (await unread.innerText()).includes('no column'));
  await picture('2-unread');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
