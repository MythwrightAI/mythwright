// Why a closed card was closed (card 36), as issue trackers keep it.
//
//   DAEMON=../target/debug/factory node scripts/cardclosed.mjs [out-dir]
//
// Two cards are moved to Done from the terminal; the board and the first card's form are pictured at 1280 and at 390
// wide. In a done card's form Closed as offers Completed, Not planned and Duplicate; Not planned chosen and saved, the
// terminal reads it and the card's face says Not planned. Another closed from the terminal as a duplicate of the bell
// says Duplicate of shop-3 on its face without the page being read again. Opened again from the terminal, the first
// card's face says nothing of it, and a card that is open has no Closed as in its form. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'cardclosed-data');
const home = join(out, 'cardclosed-home');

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
  await cli('board', 'add', 'shop', 'A cart');
  await cli('board', 'add', 'shop', 'A cart, again');
  await cli('board', 'add', 'shop', 'A bell');
  await cli('board', 'move', 'shop-1', 'done');
  await cli('board', 'move', 'shop-2', 'done');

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
  const face = (title) => page.locator('.board .card', { has: page.locator('.card-name', { hasText: new RegExp(`^${title}$`) }) });
  const closedAs = (drawer) => drawer.getByLabel(/^Closed as/);

  // As it stands: two cards in Done, pictured with the first one's form, at 1280 and at 390 wide.
  // Where a card's form is open, with its Closed as in sight where it has one; else the board, Done in sight on a phone.
  const picture = async (name, inForm = false) => {
    const sight = async () => {
      const field = closedAs(drawerAtRest(page));
      if (inForm && (await field.count())) await field.scrollIntoViewIfNeeded();
      if (!inForm) await face('A cart, again').scrollIntoViewIfNeeded();
    };
    await sight();
    await page.screenshot({ path: `${out}/cardclosed-${name}-1280.png`, animations: 'disabled' });
    await page.setViewportSize({ width: 390, height: 844 });
    await page.locator('.board .card').first().waitFor();
    await sight();
    await page.screenshot({ path: `${out}/cardclosed-${name}-390.png`, animations: 'disabled' });
    await page.setViewportSize({ width: 1280, height: 900 });
  };
  await picture('0-board');
  await face('A cart').click();
  let drawer = drawerAtRest(page);
  await drawer.getByLabel('Title', { exact: true }).waitFor();
  await drawer.getByRole('combobox', { name: 'Part of', exact: true }).waitFor();
  await picture('1-form', true);

  // In a done card's form, Closed as: Not planned chosen and saved, the terminal reads it and its face says it.
  await closedAs(drawer).waitFor({ timeout: 10_000 });
  const offered = await closedAs(drawer).locator('option').allInnerTexts();
  expect(`Closed as to offer Completed, Not planned and Duplicate, got ${offered.join()}`, ['Completed', 'Not planned', 'Duplicate'].every((one) => offered.includes(one)));
  await closedAs(drawer).selectOption('not-planned');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.waitFor({ state: 'detached' });
  const { stdout: cart } = await cli('record', 'show', 'shop-1', '--json');
  expect(`the cart to be closed as not planned, got ${cart}`, JSON.parse(cart).data.closed_as === 'not-planned');
  await face('A cart').locator('.card-closed', { hasText: 'Not planned' }).waitFor();

  // Closed from the terminal as a duplicate of the bell, the other says so without the board being read again.
  await page.evaluate(() => (window.asItWas = true));
  await cli('board', 'move', 'shop-2', 'done', '--duplicate-of', 'shop-3');
  await face('A cart, again').locator('.card-closed', { hasText: 'Duplicate of shop-3' }).waitFor();
  expect('the board not to have been read again whole', await page.evaluate(() => window.asItWas === true));
  await picture('2-closed');

  // Opened again, the cart says nothing of it; an open card's form asks no reason.
  await cli('board', 'move', 'shop-1', 'doing');
  await page.waitForFunction(() => ![...document.querySelectorAll('.board .card .card-closed')].some((one) => one.textContent.includes('Not planned')));
  const { stdout: opened } = await cli('record', 'show', 'shop-1', '--json');
  expect(`the cart opened again to say no reason, got ${opened}`, !JSON.parse(opened).data.closed_as);
  await face('A bell').click();
  drawer = drawerAtRest(page);
  await drawer.getByLabel('Title', { exact: true }).waitFor();
  await drawer.getByRole('combobox', { name: 'Part of', exact: true }).waitFor();
  expect('an open card to have no Closed as', (await closedAs(drawer).count()) === 0);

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
