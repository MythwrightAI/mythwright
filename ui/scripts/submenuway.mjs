// A menu's submenu stays open while the pointer travels to it slowly (card
// 1085; the owner, 2026-12-07: "when i extend to click on Folder, table,
// etc the dropdown disappears before I can click it").
//
//   DAEMON=../target/debug/factory node scripts/submenuway.mjs [out-dir]
//
// The page's clock is the check's (`page.clock`): Shop's menu in the side
// panel opened, New… rested on, its menu opens beside it; the pointer then
// goes from New… down across the lines under it to Table from a file… in
// eight moves, the clock let run 400 ms after each, as a slow hand or a
// window whose moves come late would; the menu beside is still there, and
// Table… in it is pressed. And a pointer that stops on another line, going
// nowhere near it, has it put away. The environment variables are those of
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
const own = `submenuway-${process.pid}`;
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

let failed = null;
let browser = null;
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
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  await resources.waitFor();
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  const panel = page.locator('nav.sidebar[aria-label="Resources"]');
  await panel.getByRole('button', { name: 'More for Shop', exact: true }).waitFor();
  // From here the page's timers are the check's: a moment passes only as it is let run.
  await page.clock.install();
  const menu = page.locator('.row-menu:not(.row-beside)');
  const beside = page.locator('.row-menu.row-beside');
  const middle = async (locator) => {
    const box = await locator.boundingBox();
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };
  /** Opens Shop's menu and rests on New… until its menu is beside it. */
  const besideOpen = async () => {
    await panel.getByRole('button', { name: 'More for Shop', exact: true }).click();
    await menu.waitFor();
    const at = await middle(menu.getByRole('menuitem', { name: 'New…', exact: true }));
    await page.mouse.move(at.x - 20, at.y);
    await page.mouse.move(at.x, at.y, { steps: 2 });
    await page.clock.runFor(200);
    await beside.waitFor();
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.row-beside')).visibility !== 'hidden');
    return at;
  };

  // ── Slowly across to it: it stays ──
  const from = await besideOpen();
  const to = await middle(beside.getByRole('menuitem', { name: 'Table from a file…', exact: true }));
  const crossed = [];
  for (let step = 1; step <= 8; step += 1) {
    const x = from.x + ((to.x - from.x) * step) / 8;
    const y = from.y + ((to.y - from.y) * step) / 8;
    await page.mouse.move(x, y);
    crossed.push(await page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.closest('[role="menuitem"]')?.textContent?.trim() ?? '', [x, y]));
    await page.clock.runFor(400);
  }
  expect(`the way to cross a line of the menu under New…, got ${crossed.join(' | ')}`, crossed.some((one) => one && !/New|Table from a file/.test(one)));
  expect('the menu beside still open after a slow way across to it', (await beside.count()) === 1 && (await beside.isVisible()));
  await page.screenshot({ path: `${out}/submenuway-slow-${scheme}.png` });
  await beside.getByRole('menuitem', { name: 'Table…', exact: true }).click();
  await page.locator('.modal').waitFor();
  await page.keyboard.press('Escape');
  await page.locator('.modal').waitFor({ state: 'detached' });

  // ── Stopped on another line, nowhere near it: it goes ──
  const again = await besideOpen();
  const rename = await middle(menu.getByRole('menuitem', { name: 'Rename…', exact: true }));
  await page.mouse.move(again.x - 60, rename.y, { steps: 3 });
  await page.clock.runFor(1200);
  expect('the menu beside put away once the pointer stopped on another line away from it', (await beside.count()) === 0);
  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
  await context.close();
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
