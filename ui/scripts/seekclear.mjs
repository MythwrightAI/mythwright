// A side panel's search box clears from its end (card 1458; the owner, 2026-12-14, with a picture of the Inbox's box
// with 5.1 typed in it: its clear × stood far inside the box, well short of its right end). The × is the browser's own,
// drawn inside the box where its words end, so it has no element of its own to measure: the box is photographed and
// what is drawn in it is read, pixel by pixel, as the boxes of what is drawn.
//
//   DAEMON=../target/debug/factory node scripts/seekclear.mjs [out-dir]
//
// Ada, at 1280, in dark and in light, at the densities Compact, Balanced and Roomy, with the side panel at its least,
// its usual and a wide width: in the Inbox, Pages, Resources and Channels panels' boxes, 5.1 is typed, and the last
// thing drawn in the box (the ×) stands within the box's last 28 px, with its middle within a pixel of the box's
// middle. Pictures are `seekclear-<panel>-<scheme>-<density>-<width>.png`. The environment variables are those of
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
const own = `seekclear-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** The densities a theme may say, as the measure each puts on the page (`src/looks.ts`). */
const DENSITIES = [
  ['compact', '0.8'],
  ['balanced', null],
  ['roomy', '1.25'],
];
/** The side panel's least width, its usual one and a wide one (`src/side.ts`). */
const WIDTHS = [180, 252, 420];
/** The panels whose boxes are held, by the rail's button and the panel's name. */
const PANELS = ['Inbox', 'Pages', 'Resources', 'Channels'];
/** How far from the box's right end the × may stand, at most. */
const WITHIN = 28;

/**
 * What is drawn inside a box, from its picture (a PNG, as base64) `width` by `height` CSS pixels at `scale`, read in
 * the page: each run of columns with something drawn in it, left to right, with the rows its drawing spans, in CSS
 * pixels from the box's left and top. The box's border, `inset` pixels, is left out at its sides, and its rows are
 * those of its middle half; its ground is what is drawn just inside its left edge.
 */
function DRAWN({ png, width, height, scale, inset }) {
  return new Promise((done, failed) => {
    const picture = new Image();
    picture.onerror = () => failed(new Error('the picture of the box could not be read'));
    picture.onload = () => {
      const canvas = document.createElement('canvas');
      [canvas.width, canvas.height] = [picture.width, picture.height];
      const drawing = canvas.getContext('2d');
      drawing.drawImage(picture, 0, 0);
      const { data } = drawing.getImageData(0, 0, canvas.width, canvas.height);
      const at = (x, y) => (y * canvas.width + x) * 4;
      const [x0, x1] = [Math.ceil(inset * scale), Math.floor((width - inset) * scale)];
      // Rows of its middle half alone: the box's rounded corners are drawn above and below them, and what is typed and the × within them.
      const [y0, y1] = [Math.floor(height * 0.25 * scale), Math.ceil(height * 0.75 * scale)];
      const ground = at(x0 + 1, Math.floor(canvas.height / 2));
      const inked = (x, y) => {
        const one = at(x, y);
        return Math.abs(data[one] - data[ground]) + Math.abs(data[one + 1] - data[ground + 1]) + Math.abs(data[one + 2] - data[ground + 2]) > 60;
      };
      const runs = [];
      let open = null;
      let gap = 0;
      for (let x = x0; x < x1; x += 1) {
        let top = null;
        let bottom = null;
        for (let y = y0; y < y1; y += 1) {
          if (!inked(x, y)) continue;
          top ??= y;
          bottom = y;
        }
        if (top === null) {
          gap += 1;
          // Four pixels with nothing drawn end a run: the letters of one word stand closer than that.
          if (open && gap >= 4 * scale) {
            runs.push(open);
            open = null;
          }
          continue;
        }
        gap = 0;
        if (!open) open = { left: x, right: x + 1, top, bottom: bottom + 1 };
        else Object.assign(open, { right: x + 1, top: Math.min(open.top, top), bottom: Math.max(open.bottom, bottom + 1) });
      }
      if (open) runs.push(open);
      done(runs.map((one) => ({ left: one.left / scale, right: one.right / scale, top: one.top / scale, bottom: one.bottom / scale })));
    };
    picture.src = `data:image/png;base64,${png}`;
  });
}

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop');
  await cli('page', 'make', 'Handbook', '--body', 'Release 5.1 notes.');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const missed = [];
  const measured = [];
  for (const scheme of ['dark', 'light']) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, deviceScaleFactor: 2, colorScheme: scheme });
    const page = await context.newPage();
    last = page;
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    for (const side of WIDTHS) {
      // The width the edge keeps when it is let go of, read as the page is read again.
      await page.evaluate((side) => localStorage.setItem('client.side.width', String(side)), side);
      await page.reload();
      await page.locator('.rail').waitFor({ state: 'attached' });
      for (const panel of PANELS) {
        const button = panel === 'Inbox' ? page.locator('.rail .rail-inbox') : page.locator('.rail').getByRole('button', { name: panel, exact: true });
        const nav = page.getByRole('navigation', { name: panel, exact: true });
        // Pressed while its panel is shown, a rail's button folds the panel away.
        if ((await nav.count()) === 0) await button.click();
        const box = nav.locator('.panel-seek input[type="search"]').first();
        await box.waitFor();
        await box.fill('5.1');
        for (const [density, value] of DENSITIES) {
          // The density as a theme saying it puts it on the page, over whatever the page put there.
          await page.evaluate((value) => {
            document.querySelector('style[data-dense]')?.remove();
            if (!value) return;
            const style = document.createElement('style');
            style.dataset.dense = '';
            style.textContent = `:root { --density: ${value} !important; }`;
            document.documentElement.append(style);
          }, value);
          // The pointer away at the window's far corner, so that no tip of the rail's lies over the box.
          await page.mouse.move(1270, 850);
          await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
          const laid = await box.evaluate((input) => {
            const at = input.getBoundingClientRect();
            const style = getComputedStyle(input);
            return { left: at.left, top: at.top, width: at.width, height: at.height, inset: Math.max(parseFloat(style.borderRightWidth), parseFloat(style.borderTopWidth)) + 1 };
          });
          const where = `the ${panel} panel's box (${scheme}, ${density}, the panel ${side} px wide)`;
          const png = (await page.screenshot({ clip: { x: laid.left, y: laid.top, width: laid.width, height: laid.height } })).toString('base64');
          await page.screenshot({ path: `${out}/seekclear-${panel.toLowerCase()}-${scheme}-${density}-${side}.png`, clip: { x: Math.max(0, laid.left - 12), y: Math.max(0, laid.top - 8), width: laid.width + 24, height: laid.height + 16 } });
          const runs = await page.evaluate(DRAWN, { png, width: laid.width, height: laid.height, scale: 2, inset: laid.inset });
          if (runs.length < 2) {
            missed.push(`what was typed and the × drawn in ${where}, got ${runs.length} thing(s) drawn`);
            continue;
          }
          const cross = runs.at(-1);
          const fromEnd = laid.width - cross.right;
          const middle = (cross.top + cross.bottom) / 2 - laid.height / 2;
          measured.push(`${panel} ${scheme} ${density} ${side}: the box ${laid.width.toFixed(1)} wide, the × from ${cross.left.toFixed(1)} to ${cross.right.toFixed(1)} (${fromEnd.toFixed(1)} px from the end), its middle ${middle.toFixed(2)} px from the box's`);
          if (laid.width - cross.left > WITHIN) missed.push(`the × within the last ${WITHIN} px of ${where}, got it ${(laid.width - cross.left).toFixed(1)} px from the end at its left`);
          if (Math.abs(middle) > 1) missed.push(`the × centred on the line of ${where}, got its middle ${middle.toFixed(2)} px off the box's`);
        }
        await box.fill('');
      }
    }
    if (problems.length > 0) missed.push(`no errors on the page, got ${problems.join(' | ')}`);
    await context.close();
  }
  console.log(measured.join('\n'));
  if (missed.length > 0) throw new Error(`expected ${missed.join('; and ')}`);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/seekclear-failed.png` }).catch(() => {});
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
console.log(`seekclear: all good; pictures in ${out}`);
