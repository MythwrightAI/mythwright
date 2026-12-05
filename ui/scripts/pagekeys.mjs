// Ctrl and Shift with J or K move the page in the pane that has the keyboard down or up, wherever the keyboard is,
// a box being typed in too; a letter by itself moves nothing (a modal editor's keys are a package's to add).
// Checked by where the page is scrolled.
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
const data = join(out, 'pagekeys-data');
const home = join(out, 'pagekeys-home');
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
  const body = Array.from({ length: 80 }, (_, n) => `## Part ${n + 1}\n\nA paragraph that is long enough to take a line or two of the page, so that the page has a long way to scroll.`).join('\n\n');
  await cli('page', 'make', '--discussion', 'A long page', '--body', body);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: 'dark' })).newPage();
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await page.getByRole('navigation', { name: 'Pages', exact: true }).getByText('A long page').click();
  await page.getByRole('heading', { name: 'Part 80' }).first().waitFor({ state: 'attached' });
  // The page as it is written in, which comes a moment after its headings are on the page: until it is, the page is not yet long.
  await page.locator('.ProseMirror').first().waitFor();
  // Where the page in the pane with the keyboard is scrolled: what scrolls up and down there, the tallest of them.
  const scrolled = () =>
    page.evaluate(() => {
      const pane = document.querySelector('.view[data-focused="true"]') ?? document.querySelector('.view');
      let best = null;
      for (const one of [pane, ...pane.querySelectorAll('*')]) {
        if (one.scrollHeight <= one.clientHeight + 1 || !/(auto|scroll)/.test(getComputedStyle(one).overflowY)) continue;
        if (!best || one.clientHeight > best.clientHeight) best = one;
      }
      return best ? { top: Math.round(best.scrollTop), most: best.scrollHeight - best.clientHeight } : null;
    });
  const until = async (what, ok) => {
    for (let n = 0; n < 60; n += 1) {
      const now = await scrolled();
      if (now && ok(now)) return now;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    }
    throw new Error(`expected ${what}, the page at ${JSON.stringify(await scrolled())}`);
  };
  // The keyboard on the page, nothing typed into: the pointer pressed on the page's empty margin.
  await page.mouse.click(1200, 400);
  const start = await scrolled();
  expect(`a page long enough to scroll, got ${JSON.stringify(start)}`, start && start.most > 2000 && start.top === 0);
  await page.keyboard.press('Control+Shift+J');
  const down = await until('Ctrl, Shift and J to move the page down', (now) => now.top > 0);
  await page.keyboard.press('Control+Shift+K');
  const up = await until('Ctrl, Shift and K to move it back up', (now) => now.top < down.top);
  // A letter by itself moves nothing: j is a j, or a modal editor package's to take.
  await page.keyboard.press('j');
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const still = await scrolled();
  expect(`j by itself to leave the page where it was, at ${up.top}, got ${JSON.stringify(still)}`, still.top === up.top);
  // Typed into a box, the keys still move the page, and the box keeps what was typed.
  const box = page.getByPlaceholder('Search these pages');
  await box.click();
  await page.keyboard.type('jk');
  await page.keyboard.press('Control+Shift+J');
  await until('Ctrl, Shift and J to move the page with a box being typed in', (now) => now.top > up.top);
  expect(`the box to hold what was typed and nothing of the keys, got ${await box.inputValue()}`, (await box.inputValue()) === 'jk');
  // The client's furniture is never selected as text: a selection begun in the page stops at the page.
  const furniture = await page.evaluate(() => ['.rail', '.sidebar', '.tabs'].map((one) => getComputedStyle(document.querySelector(one)).userSelect));
  expect(`the rail, the side panel and the tabs not to be selected as text, got ${furniture}`, furniture.every((one) => one === 'none'));
  await page.keyboard.press('Control+a');
  const chosen = await page.evaluate(() => window.getSelection()?.toString() ?? '');
  expect(`a selection of everything not to take the side panel's names, got ${JSON.stringify(chosen.slice(0, 80))}`, !chosen.includes('A long page\n') && !/Search these topics/.test(chosen));
  await page.screenshot({ path: `${out}/pagekeys-1.png` });
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('pagekeys: Ctrl, Shift and J or K move the page wherever the keyboard is, and a letter by itself does not');
