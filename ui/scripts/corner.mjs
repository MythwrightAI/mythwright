// The top right corner of the desktop app's window as the side panel's edge
// is dragged and the window is resized: the end of the first row of tabs
// (the tail: its right edge, where the mark and the bell stood until card
// 1255, and the + stays as the tabs scroll) stays where it is, against the room kept
// for the window's buttons (`.tabs-corner`, `titlebar.tsx`), never under the
// buttons, and nothing there moves by more than a pixel at any frame.
//
// While the edge is held the page beside the panel is moved across by a
// transform and laid out only when it is let go (`views/sideedge.tsx`); the
// window's buttons are not in the page, and stay where they are. The tail
// and the corner once moved with the page, and slid under the buttons as the
// panel was made wider (the owner's picture, 2026-12-01).
//
// The page is framed as the desktop window frames it where the client draws
// the window's buttons (`frame: 'page'`, as `window.mjs` does). At every frame
// of a slow drag out and back, of a quick one, and of the window made
// narrower and wider again, the boxes of the tail, the corner, the buttons
// and the row are read; and at rest the page beside the panel is within the
// window. All of it beside Start, and beside a board of several columns in a
// window not so wide, which scrolls in itself. Pictures are
// `corner-<start|board>-1-held.png` (mid drag, wider), `-2-narrower.png`
// (mid drag, narrower) and `-3-let-go.png`.
//
//   DAEMON=../target/debug/factory node scripts/corner.mjs [out-dir]
//
// `MEASURE=1` only says what it read, frame by frame. The other environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'corner-data');
const home = join(out, 'corner-home');
const MEASURE = process.env.MEASURE === '1';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);

let failed = null;
try {
  const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  for (const [title, status] of [['Sweep the yard', 'backlog'], ['Paint the fence', 'review']]) await cli('board', 'add', 'shop', title, '--status', status);
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const page = await browser.newPage({ viewport: { width: 1360, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  // As the desktop window says it to the page where the client draws the window's buttons.
  await page.addInitScript(() => {
    window.ipc = { postMessage: () => undefined };
    window.desktop = { frame: 'page' };
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await sideAtRest(page).waitFor();
  await page.locator('.panes > .tabs').first().waitFor();

  /** The boxes in the corner, as drawn now. */
  const boxes = () =>
    page.evaluate(() => {
      const of = (selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box ? { left: box.left, right: box.right, top: box.top } : null;
      };
      return { tail: of('.panes > .tabs'), corner: of('.tabs-corner'), buttons: of('.window-controls'), row: of('.panes > .tabs'), wide: innerWidth };
    });
  /** Starts reading the boxes at every frame; `watched` stops and hands them back. */
  const watch = () =>
    page.evaluate(() => {
      const seen = { rows: [], going: true };
      window.__corner = seen;
      const of = (selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box ? { left: box.left, right: box.right } : null;
      };
      const tick = () => {
        seen.rows.push({ tail: of('.panes > .tabs'), corner: of('.tabs-corner'), buttons: of('.window-controls'), row: of('.panes > .tabs'), wide: innerWidth });
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
  const watched = () =>
    page.evaluate(() => {
      window.__corner.going = false;
      return window.__corner.rows;
    });
  const r = (value) => Math.round(value * 10) / 10;
  /** What was read, held to what the corner must be at every frame: the tail against the corner and never under the buttons, nothing moved across. */
  const held = (what, rows, at) => {
    expect(`frames read while ${what}`, rows.length > 3);
    for (const [nth, row] of rows.entries()) {
      if (MEASURE) console.log(what, nth, `tail ${r(row.tail.left)}..${r(row.tail.right)}`, `corner ${r(row.corner.left)}..${r(row.corner.right)}`, `buttons ${r(row.buttons.left)}..${r(row.buttons.right)}`, `row ${r(row.row.left)}..${r(row.row.right)}`, `window ${row.wide}`);
      if (MEASURE) continue;
      const said = `at frame ${nth} of ${rows.length} while ${what}: tail ${r(row.tail.left)}..${r(row.tail.right)}, corner ${r(row.corner.left)}..${r(row.corner.right)}, buttons ${r(row.buttons.left)}..${r(row.buttons.right)}, window ${row.wide}`;
      expect(`the tail at or left of the corner ${said}`, row.tail.right <= row.corner.left + 0.5);
      expect(`the tail clear of the window's buttons ${said}`, row.tail.right <= row.buttons.left + 0.5);
      expect(`the corner reaching the window's right edge ${said}`, Math.abs(row.corner.right - row.wide) <= 1);
      expect(`the buttons at the window's right edge ${said}`, Math.abs(row.buttons.right - row.wide) <= 1);
      // Where the tail stands, from the window's right edge: the same at every frame, and as it was at rest.
      expect(`the tail not to move across (it was ${r(at)} from the right) ${said}`, Math.abs(row.wide - row.tail.right - at) <= 1);
    }
  };

  const edge = page.getByRole('separator', { name: 'Make the side panel wider or narrower' });
  /** A frame drawn, both of it: what was asked before is on the screen. */
  const frame = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
  /** The page beside the panel, and what is shown in it, within the window at rest. */
  const within = async (what) => {
    const right = await page.evaluate(() => ({ main: document.querySelector('.main').getBoundingClientRect().right, view: Math.max(...[...document.querySelectorAll('.panes > .view')].map((one) => one.getBoundingClientRect().right)), wide: innerWidth }));
    if (MEASURE) console.log(what, 'at rest', JSON.stringify(right));
    else expect(`the page within the window ${what}, got ${JSON.stringify(right)}`, right.main <= right.wide + 0.5 && right.view <= right.wide + 0.5);
  };

  /** The edge dragged slowly out and back, let go, dragged quickly, and the window resized, with `shown` beside the panel. */
  const dragged = async (shown, wide) => {
    await page.setViewportSize({ width: wide, height: 860 });
    await frame();
    await within(`beside ${shown}`);
    const before = await boxes();
    expect(`the tail against the corner at rest beside ${shown}, got ${JSON.stringify(before)}`, MEASURE || Math.abs(before.tail.right - before.corner.left) <= 1);
    const at = before.wide - before.tail.right;
    const grip = await edge.boundingBox();
    const [x0, y] = [grip.x + grip.width / 2, grip.y + 300];

    // Slowly out, a few pixels a frame, and back past where it began.
    await page.mouse.move(x0, y);
    await page.mouse.down();
    await watch();
    for (let x = x0; x <= x0 + 200; x += 4) {
      await page.mouse.move(x, y);
      await frame();
    }
    await page.screenshot({ path: `${out}/corner-${shown}-1-held.png` });
    for (let x = x0 + 200; x >= x0 - 60; x -= 4) {
      await page.mouse.move(x, y);
      await frame();
    }
    await page.screenshot({ path: `${out}/corner-${shown}-2-narrower.png` });
    held(`the edge is dragged slowly beside ${shown}`, await watched(), at);
    // Out again and let go there: the page is laid out at the room it has now, and the corner is as it was.
    await watch();
    for (let x = x0 - 60; x <= x0 + 160; x += 8) {
      await page.mouse.move(x, y);
      await frame();
    }
    await page.mouse.up();
    for (let nth = 0; nth < 4; nth += 1) await frame();
    held(`the edge is let go beside ${shown}`, await watched(), at);
    await within(`beside ${shown}, the panel wider`);
    await page.screenshot({ path: `${out}/corner-${shown}-3-let-go.png` });

    // Quickly, many moves a frame, out a long way and back, let go there.
    const from = (await edge.boundingBox()).x + grip.width / 2;
    await page.mouse.move(from, y);
    await page.mouse.down();
    await watch();
    await page.mouse.move(from + 280, y, { steps: 40 });
    await frame();
    await page.mouse.move(from - 160, y, { steps: 40 });
    await frame();
    await page.mouse.up();
    for (let nth = 0; nth < 4; nth += 1) await frame();
    held(`the edge is dragged quickly beside ${shown}`, await watched(), at);
    await within(`beside ${shown}, dragged quickly`);

    // The window made narrower and wider again, a little at a time as a window's edge is dragged.
    await watch();
    for (let now = wide; now >= wide - 260; now -= 20) {
      await page.setViewportSize({ width: now, height: 860 });
      await frame();
    }
    for (let now = wide - 260; now <= wide + 80; now += 20) {
      await page.setViewportSize({ width: now, height: 860 });
      await frame();
    }
    held(`the window is resized beside ${shown}`, await watched(), at);
    await within(`beside ${shown}, the window resized`);
    // As wide as it usually is again, for what comes next.
    await edge.dblclick();
    await frame();
  };

  await dragged('start', 1360);
  // A board of several columns, each as wide as it is, beside a panel made wide in a window not so wide: the board scrolls in itself.
  await page.evaluate(() => (location.hash = '#/board/shop'));
  await page.locator('.board [data-card]').first().waitFor();
  await dragged('board', 1100);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  console.log('corner ok');
  await browser.close();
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
