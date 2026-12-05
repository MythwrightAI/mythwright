// The Tools panel beside a channel has no line across under its row of tabs (card 837; the owner, 2026-12-03: "remove
// this bottom border for the channel tool window"); the tab chosen keeps its line under it, in the accent.
//
//   DAEMON=../target/debug/factory node scripts/toolsruled.mjs [out-dir]
//
// Ada has Shop, with its channel and its board. The channel is opened with its Tools panel, at its Board, in every theme
// that ships (Grid Iron, Rosé Pine, Tokyo Midnight), dark and light: nothing in the panel's row of tabs draws a line
// across it (no border or inset shadow under the row, its list or what is beside it, as wide as half the row or wider),
// and the tab chosen has its line (the row's sliding mark) under it, as wide as the tab, in the accent. Pictures are
// `toolsruled-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideAtRest, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `toolsruled-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const THEMES = ['grid-iron', 'rose-pine', 'tokyo-midnight'];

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
  await cli('project', 'create', 'Shop');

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
  const page = await browser.newPage({ viewport: { width: 1400, height: 860 } });
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await sideAtRest(page).waitFor();

  /** Whatever in the panel's row of tabs draws a line across it, said; and the chosen tab's line. */
  const lines = () =>
    page.evaluate(() => {
      const row = document.querySelector('.context .context-tabs');
      const across = row.getBoundingClientRect();
      const drawn = [];
      for (const one of [row, ...row.querySelectorAll('*')]) {
        const style = getComputedStyle(one);
        const box = one.getBoundingClientRect();
        if (box.width < across.width / 2) continue;
        const name = `${one.tagName.toLowerCase()}.${String(one.className).replace(/\s+/g, '.')}`;
        if (parseFloat(style.borderBottomWidth) > 0 && style.borderBottomStyle !== 'none') drawn.push(`${name} border ${style.borderBottomWidth} ${style.borderBottomColor}`);
        if (style.boxShadow !== 'none' && /inset/.test(style.boxShadow)) drawn.push(`${name} shadow ${style.boxShadow}`);
      }
      const probe = document.createElement('span');
      probe.style.color = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).color;
      probe.remove();
      const chosen = row.querySelector('[role="tab"][aria-selected="true"]')?.getBoundingClientRect();
      const mark = row.querySelector('.slide-mark');
      const marked = mark ? mark.getBoundingClientRect() : null;
      return {
        drawn,
        theme: document.documentElement.dataset.theme,
        chosen: chosen && { left: chosen.left, right: chosen.right, bottom: chosen.bottom },
        mark: marked && { left: marked.left, right: marked.right, top: marked.top, bottom: marked.bottom, colour: getComputedStyle(mark).backgroundColor, shown: getComputedStyle(mark).display !== 'none' },
        accent,
      };
    });

  for (const theme of THEMES) {
    for (const scheme of ['dark', 'light']) {
      await page.evaluate((theme) => fetch('/api/themes/chosen', { method: 'PUT', headers: { 'content-type': 'application/json', 'x-page-key': localStorage.getItem('page-key') ?? '' }, body: JSON.stringify({ theme }) }), theme);
      await page.emulateMedia({ colorScheme: scheme });
      await page.reload();
      await page.waitForFunction((theme) => document.documentElement.dataset.theme === theme, theme);
      await sideAtRest(page).waitFor();
      const channels = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
      if ((await channels.getAttribute('aria-pressed')) !== 'true') await channels.click();
      await unfoldChannels(page);
      if ((await page.locator('.channel .view-head h1', { hasText: 'shop' }).count()) === 0) await page.locator('.nav').getByText('shop', { exact: true }).click();
      await page.locator('.channel .view-head h1', { hasText: 'shop' }).waitFor();
      const panel = page.getByRole('complementary', { name: 'Tools' });
      if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
      await toolsAtRest(page).waitFor();
      const board = panel.getByRole('tab', { name: /^Board/ });
      if ((await board.getAttribute('aria-selected')) !== 'true') await board.click();
      await page.waitForFunction(() => {
        const mark = document.querySelector('.context .context-tabs .slide-mark');
        const chosen = document.querySelector('.context .context-tabs [role="tab"][aria-selected="true"]');
        if (!mark || !chosen || getComputedStyle(mark).display === 'none') return false;
        const [at, under] = [mark.getBoundingClientRect(), chosen.getBoundingClientRect()];
        return Math.abs(at.left - under.left) < 1 && Math.abs(at.right - under.right) < 1;
      });
      await page.mouse.move(600, 600);
      const seen = await lines();
      const where = `${theme} ${scheme}`;
      expect(`the theme ${theme} worn, got ${seen.theme}`, seen.theme === theme);
      expect(`no line across under the Tools panel's tabs (${where}), got ${seen.drawn.join('; ')}`, seen.drawn.length === 0);
      expect(`the chosen tab's line under it in the accent (${where}), got ${JSON.stringify(seen)}`, seen.mark?.shown && seen.mark.colour === seen.accent && Math.abs(seen.mark.bottom - seen.chosen.bottom) <= 1.5);
      const box = await panel.locator('.context-tabs').boundingBox();
      await page.screenshot({ path: `${out}/toolsruled-${theme}-${scheme}.png`, clip: { x: box.x - 8, y: Math.max(0, box.y - 8), width: box.width + 16, height: box.height + 60 } });
    }
  }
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
console.log(`the Tools panel's row of tabs has no line across under it in any theme, and the chosen tab keeps its line; pictures are in ${out}`);
