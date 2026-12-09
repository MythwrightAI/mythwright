// Search this panel (card 1165; the owner, 2026-12-08: the Channels box said Ctrl K, which searches everything, and no
// key put the cursor in the box itself): Alt and / put the keyboard in the box of the side panel shown, showing the
// panel first where it is folded away, and the box says that key at its right; Ctrl K still searches everything.
//
//   DAEMON=../target/debug/factory node scripts/panelkey.mjs [out-dir]
//
// Ada has Shop, with its board, and a page, Handbook. At 1280: the Channels box says `Alt /`; from the page, the
// keyboard in its text, Alt and / put it in the Channels box; from Shop's board, the panel folded away, the same keys
// show the panel and put it in the Channels box; with Pages shown, in the Pages box; and Ctrl K, from the page, opens
// the search of everything. At 390, where the panel starts put away over the page: from the page and from the board,
// Alt and / show the panel and put the keyboard in the Channels box. Pictures are `panelkey-<width>-*.png`. The
// environment variables are those of walkthrough.mjs; several may run at once.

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
const own = `panelkey-${process.pid}`;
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

/** The box the keyboard is in, by what it says it looks in; `null` where the keyboard is in no box of a panel. */
const boxWithKeys = (page) =>
  page.evaluate(() => {
    const now = document.activeElement;
    return now instanceof HTMLInputElement && now.closest('.panel-seek') ? now.getAttribute('aria-label') : null;
  });

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop');
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  const handbook = JSON.parse((await cli('api', 'GET', '/api/pages')).stdout);
  const id = (handbook.pages ?? handbook).find((one) => (one.title ?? one.data?.title) === 'Handbook')?.id;
  if (!id) throw new Error(`expected the page Handbook, got ${JSON.stringify(handbook).slice(0, 300)}`);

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
  const missed = [];
  for (const [width, height] of [
    [1280, 860],
    [390, 844],
  ]) {
    const phone = width < 500;
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, ...(phone ? { hasTouch: true, isMobile: true } : {}) });
    const page = await context.newPage();
    last = page;
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    /** Alt and /, and the keyboard is then in the box called `called`. */
    const seeks = async (called, what) => {
      await page.keyboard.press('Alt+Slash');
      const until = Date.now() + 10000;
      let now = await boxWithKeys(page);
      while (now !== called) {
        if (Date.now() > until) throw new Error(`expected ${[...missed, ''].join('; and ')}${what}: the keyboard in the box "${called}", got ${now === null ? `${await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 160))}` : `"${now}"`}`);
        await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
        now = await boxWithKeys(page);
      }
      // The panel come to rest where it slides in to, for the picture: its box at the same place two frames running.
      let was = null;
      for (let tries = 0; tries < 120; tries += 1) {
        const at = await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => done(document.querySelector('.panel-seek')?.getBoundingClientRect().left ?? null))));
        if (at !== null && at === was && at >= 0) break;
        was = at;
      }
    };
    // ── From a page, the keyboard in its text ──
    await page.goto(`${url}/page/${id}`);
    const words = page.locator('.topic-post .ProseMirror p', { hasText: 'Where everything is.' }).first();
    await words.click();
    if (!phone) {
      const box = page.getByRole('navigation', { name: 'Channels' }).locator('.panel-seek');
      await box.waitFor();
      const said = (await box.locator('.panel-seek-keys').innerText()).trim();
      // Gathered, so that the keys are tried too before the check fails.
      if (said !== 'Alt /') missed.push(`the Channels box to say the key that puts the keyboard in it, Alt /, got "${said}"`);
    }
    await seeks('Search these channels', `from a page at ${width}`);
    await page.screenshot({ path: `${out}/panelkey-${width}-from-page.png` });
    // ── From a board, the panel folded away first on a wide window (on a phone it is put away by what is opened) ──
    await page.goto(`${url}/shop/board`);
    await page.locator('.view:not([data-away]) .column').first().waitFor();
    if (!phone && (await page.getByRole('navigation', { name: 'Channels' }).count()) > 0) await page.keyboard.press('Control+Backslash');
    await page.getByRole('navigation', { name: 'Channels' }).waitFor({ state: 'detached' });
    await page.locator('.view:not([data-away]) .column').first().click({ position: { x: 5, y: 5 } });
    await seeks('Search these channels', `from a board, the panel folded away, at ${width}`);
    await page.screenshot({ path: `${out}/panelkey-${width}-from-board.png` });
    if (!phone) {
      // ── With Pages shown, its own box ──
      await page.locator('.rail').getByRole('button', { name: 'Pages', exact: true }).click();
      await page.getByRole('navigation', { name: 'Pages', exact: true }).waitFor();
      await page.locator('.view:not([data-away]) .column').first().click({ position: { x: 5, y: 5 } });
      await seeks('Search these pages', 'with Pages shown');
      // ── Ctrl K, from the page, still searches everything ──
      await page.goto(`${url}/page/${id}`);
      await page.locator('.topic-post .ProseMirror p', { hasText: 'Where everything is.' }).first().click();
      await page.keyboard.press('Control+KeyK');
      await page.locator('.palette-input').waitFor();
      await page.keyboard.press('Escape');
    }
    expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
    await context.close();
  }
  expect(missed.join('; and '), missed.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/panelkey-failed.png` }).catch(() => {});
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
console.log(`panelkey: all good; pictures in ${out}`);
