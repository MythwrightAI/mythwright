// Dialogs sit in the middle of the window (card 828; the owner, 2026-12-03: "move the modal higher + centered"), held
// by their boxes (`.scrim` in `src/style.css`).
//
//   DAEMON=../target/debug/factory node scripts/centred.mjs [out-dir]
//
// Ada has Shop, with its channel. Search everything, the palette of commands, the keyboard shortcuts, a new project and
// Add or invite channel member are each opened, in a window 1280 by 860 and one 1280 by 600, dark and light: each is as
// far from the window's left as from its right; a short one is a little above the middle, its top at the least of 12%
// of the window's height and where it would be centred; one as tall as the window allows is as far from the window's
// top as from its foot, 24 px from each, and scrolls inside, its foot in reach; none reaches past the window. At a
// phone's width (390 by 844) each is in the middle as it was, as far from the top as from the foot. Pictures are
// `centred-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { addingDialog, openAdding } from './adding.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `centred-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const MARGIN = 24;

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

  /** Where the dialog showing is, against the window: its box, the window's and whether it scrolls inside. */
  const placed = (page) =>
    page.evaluate(() => {
      const modal = document.querySelector('.scrim > .modal');
      if (!modal) return null;
      const box = modal.getBoundingClientRect();
      const foot = modal.querySelector('.modal-foot')?.getBoundingClientRect() ?? null;
      return { top: box.top, bottom: box.bottom, left: box.left, right: box.right, height: box.height, width: window.innerWidth, tall: window.innerHeight, scrolls: modal.scrollHeight > modal.clientHeight + 1, foot: foot && { top: foot.top, bottom: foot.bottom } };
    });

  /** Holds the dialog showing to where it is to be, said as `what`. */
  const held = async (page, what, phone) => {
    // Its box settled: the same two frames running.
    let was = null;
    let now = await placed(page);
    for (let tries = 0; tries < 40 && JSON.stringify(was) !== JSON.stringify(now); tries += 1) {
      was = now;
      await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
      now = await placed(page);
    }
    const at = now;
    expect(`${what}: a dialog showing`, at !== null);
    const said = JSON.stringify(at);
    const [above, below, left, right] = [at.top, at.tall - at.bottom, at.left, at.width - at.right];
    expect(`${what}: as far from the window's left as from its right, got ${said}`, Math.abs(left - right) <= 1);
    expect(`${what}: inside the window, got ${said}`, above >= -0.5 && below >= -0.5 && left >= -0.5 && right >= -0.5);
    if (at.foot) expect(`${what}: its foot in the window, got ${said}`, at.foot.bottom <= at.tall + 0.5);
    if (phone) {
      expect(`${what}: in the middle on a phone, as far from the top as from the foot, got ${said}`, Math.abs(above - below) <= 12);
      return at;
    }
    const tallest = at.tall - 2 * MARGIN;
    if (at.height >= tallest - 1) {
      expect(`${what}: as tall as the window allows, ${MARGIN} px from its top and its foot, got ${said}`, Math.abs(above - MARGIN) <= 1 && Math.abs(below - MARGIN) <= 1);
    } else {
      const wanted = Math.min(0.12 * at.tall, (at.tall - at.height) / 2);
      expect(`${what}: its top at ${wanted.toFixed(1)} (12% of the window or centred, whichever is higher), got ${said}`, Math.abs(above - wanted) <= 1);
    }
    return at;
  };

  const signIn = async (page) => {
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
  };
  const closed = async (page) => {
    await page.keyboard.press('Escape');
    await page.locator('.scrim').waitFor({ state: 'detached' });
  };

  for (const [width, height, phone] of [
    [1280, 860, false],
    [1280, 600, false],
    [390, 844, true],
  ]) {
    for (const scheme of phone ? ['dark'] : ['dark', 'light']) {
      const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, ...(phone ? { hasTouch: true, isMobile: true } : {}) });
      const page = await context.newPage();
      page.setDefaultTimeout(30_000);
      page.on('pageerror', (err) => problems.push(err.message));
      await signIn(page);
      const where = `${width} by ${height}, ${scheme}`;
      const shot = (name) => page.screenshot({ path: `${out}/centred-${name}-${width}x${height}-${scheme}.png` });

      // ---- Search everything, the palette and the shortcuts: wide ones, by their keys
      if (!phone) {
        await page.keyboard.press('Control+K');
        await page.locator('.scrim .search-dialog').waitFor();
        await held(page, `Search everything at ${where}`);
        await closed(page);
        await page.keyboard.press('Control+Shift+P');
        await page.locator('.scrim .commands-dialog').waitFor();
        await held(page, `the palette at ${where}`);
        await closed(page);
        await page.keyboard.press('Control+Shift+?');
        await page.locator('.scrim .modal').waitFor();
        await held(page, `the keyboard shortcuts at ${where}`);
        await shot('shortcuts');
        await closed(page);
      }

      // ---- a new project, from the + beside Resources
      const rail = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
      if (phone) await page.locator('.tabs-side, .placebar .tabs-side').first().click().catch(() => {});
      if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
      await page.locator('.sidebar').getByRole('button', { name: /^New resource group/ }).first().click();
      await page.locator('.scrim .modal').waitFor();
      await held(page, `New resource group at ${where}`, phone);
      await shot('newproject');
      await closed(page);

      // ---- Add or invite channel member, at an agent: as tall as it comes
      const channels = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
      if ((await channels.getAttribute('aria-pressed')) !== 'true') await channels.click();
      await unfoldChannels(page);
      await page.locator('.nav').getByText('shop', { exact: true }).click();
      await page.locator('.channel .view-head h1', { hasText: 'shop' }).waitFor();
      const dialog = await openAdding(page, { tap: phone });
      // Where it begins on a list of who it is, an agent this factory runs is chosen from it (card 829).
      const line = dialog.locator('.pick-line[data-line="runs"]');
      if (await line.count()) await line.click();
      await dialog.locator('form.add-agent').waitFor();
      // What is folded opened, so that it is as tall as it comes.
      const folded = dialog.locator('.fill-form:not([hidden]) details.add-folded:not([open]) > summary');
      while (await folded.count()) await folded.first().click();
      const tall = await held(page, `Add or invite channel member at ${where}`, phone);
      if (!phone && height === 600) expect(`Add or invite channel member to be as tall as the window allows at ${where} and scroll inside, got ${JSON.stringify(tall)}`, tall.scrolls && tall.height >= height - 2 * MARGIN - 1);
      await shot('addmember');
      await addingDialog(page).getByRole('button', { name: 'Cancel', exact: true }).click();
      await page.locator('.scrim').waitFor({ state: 'detached' });
      await context.close();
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
console.log(`every dialog sits in the middle of the window, a short one no lower than 12% of it, a tall one ${MARGIN} px from its top and foot and scrolling inside; pictures are in ${out}`);
