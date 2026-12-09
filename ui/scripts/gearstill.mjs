// A page's gear and Aa hold still as its Details drawer opens and closes (card 1166; the owner, 2026-12-08: with the
// drawer open both sat a few pixels left of and a little above where they were, so the gear pressed to close it again
// was not under the pointer).
//
//   DAEMON=../target/debug/factory node scripts/gearstill.mjs [out-dir]
//
// Ada has two pages: Handbook, short, and Ledger, long enough that the page scrolls, its scrollbar drawn (a headless
// browser hides them unless told). Each is opened at 1280 and at 390
// wide; its gear (Details, comments and history) and its Aa are measured with the drawer closed, then open (opened by
// the gear), then closed again (by the gear, where the pointer still is): each box within 0.5 px of where it was
// closed. Pictures are `gearstill-<width>-<page>-<closed|open>.png`. The environment variables are those of
// walkthrough.mjs; several may run at once.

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
const own = `gearstill-${process.pid}`;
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

/** The gear's box and Aa's, of the page showing, where they are drawn now (in its top row, or over the drawer). */
const boxes = (page) =>
  page.evaluate(() => {
    const at = (el) => {
      if (!el) return null;
      const r = el.getBoundingClientRect();
      return { left: r.left, top: r.top, width: r.width, height: r.height };
    };
    return { gear: at(document.querySelector('.topic-drawer-open')), aa: at(document.querySelector('.appearance-button')) };
  });

/** The boxes once they have come to rest: the same two frames running, the drawer's slide done. */
const settled = async (page) => {
  let was = null;
  let now = await boxes(page);
  for (let tries = 0; tries < 120 && JSON.stringify(was) !== JSON.stringify(now); tries += 1) {
    was = now;
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    now = await boxes(page);
  }
  return now;
};

const moved = (a, b) => Math.max(...['left', 'top', 'width', 'height'].map((side) => Math.abs(a[side] - b[side])));

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  const long = Array.from({ length: 80 }, (_, n) => `Line ${n + 1} of the ledger, which runs on past the window's foot.`).join('\n\n');
  await cli('page', 'make', 'Ledger', '--body', long);
  const listed = JSON.parse((await cli('api', 'GET', '/api/pages')).stdout);
  const idOf = (title) => (listed.pages ?? listed).find((one) => (one.title ?? one.data?.title) === title)?.id;

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    // Scrollbars drawn, as a desktop browser draws them (a headless one hides them): the Ledger's takes room at its edge.
    ignoreDefaultArgs: ['--hide-scrollbars'],
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  // What the boxes miss is gathered, so that every width and page is pictured before the check fails.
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
    for (const title of ['Handbook', 'Ledger']) {
      const id = idOf(title);
      expect(`the page ${title}`, id);
      await page.goto(`${url}/page/${id}`);
      const gear = page.locator('.topic-drawer-open');
      await gear.waitFor();
      await page.locator('.topic-post .ProseMirror').first().waitFor();
      if (title === 'Ledger') {
        // What the page's text is in that scrolls, up from its text.
        const scrolls = await page.evaluate(() => {
          for (let el = document.querySelector('.view:not([data-away]) .topic-post'); el; el = el.parentElement) {
            if (el.scrollHeight > el.clientHeight + 1 && /(auto|scroll)/.test(getComputedStyle(el).overflowY)) return true;
          }
          return false;
        });
        expect(`the Ledger's page to scroll at ${width}`, scrolls);
      }
      const name = `${width}-${title.toLowerCase()}`;
      const closed = await settled(page);
      expect(`the gear and Aa on ${title} at ${width}, got ${JSON.stringify(closed)}`, closed.gear && closed.aa);
      await page.screenshot({ path: `${out}/gearstill-${name}-closed.png` });
      // Pressed where it is, as a person would, and pressed again there to put the drawer away.
      const middle = { x: closed.gear.left + closed.gear.width / 2, y: closed.gear.top + closed.gear.height / 2 };
      await page.mouse.click(middle.x, middle.y);
      await page.locator('aside.drawer').waitFor();
      const open = await settled(page);
      await page.screenshot({ path: `${out}/gearstill-${name}-open.png` });
      const said = `on ${title} at ${width}, closed ${JSON.stringify(closed)}, open ${JSON.stringify(open)}`;
      if (!open.gear || moved(open.gear, closed.gear) > 0.5) missed.push(`the gear's box within 0.5 px with the drawer open, ${said}`);
      if (!open.aa || moved(open.aa, closed.aa) > 0.5) missed.push(`Aa's box within 0.5 px with the drawer open, ${said}`);
      // The drawer lies over the page on a phone: put away by Escape there, as a person does, and by the gear on a wide window.
      if (phone) await page.keyboard.press('Escape');
      else await page.mouse.click(middle.x, middle.y);
      await page.locator('aside.drawer').waitFor({ state: 'detached' });
      const again = await settled(page);
      if (moved(again.gear, closed.gear) > 0.5 || moved(again.aa, closed.aa) > 0.5) missed.push(`the gear and Aa back where they were once the drawer is put away, on ${title} at ${width}, got ${JSON.stringify(again)}`);
    }
    expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
    await context.close();
  }
  expect(missed.join('; and '), missed.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/gearstill-failed.png` }).catch(() => {});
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
console.log(`gearstill: all good; pictures in ${out}`);
