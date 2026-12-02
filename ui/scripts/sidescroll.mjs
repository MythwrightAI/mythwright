// The side panel's tree scrolled quickly, frame by frame, and no line of it
// ever drawn empty. A line out of sight used to be left undrawn
// (`content-visibility: auto`, `folding.css`) and drawn only once it had
// come into sight, a frame after it got there: scrolling a long tree showed
// lines as empty patches, black in the desktop window's WebKit. Now it is
// so only while an edge is held, when nothing scrolls.
//
// A tree of a few hundred topics, in the dark and in the light, is scrolled
// two ways: by the wheel, quickly, and a long way at a frame, as the
// scrollbar's thumb is dragged. Every frame the browser draws meanwhile is
// taken (`Page.startScreencast`) and read: within the panel's list, no band
// with no words in it is taller than a line and the room round its words,
// which is what a line drawn empty leaves. And the list is moved a long way
// at once, six times, and the frame drawn next is taken whole and read line
// by line: each line wholly in sight has its words drawn at its box. That
// is where headless Chromium showed the fault: in the frame after a jump,
// 27 of the 28 lines in sight were drawn empty. While nothing is held no
// line of the panel says `content-visibility: auto`.
//
//   DAEMON=../target/debug/factory node scripts/sidescroll.mjs [out-dir]
//
// `TOPICS=<n>` says how many topics the tree has (two hundred and sixty).
// The other environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { litAs } from './lit.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'sidescroll-data');
const home = join(out, 'sidescroll-home');
const TOPICS = Number(process.env.TOPICS ?? 260);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 26 });

/**
 * Of pictures as PNG (base64), read by a page: for each, the tallest band of the box `within` (in the page's pixels)
 * with no words in it, and where it is. A row of pixels has words in it where its lightest and darkest pixels are far
 * apart; a line pointed at or chosen is one colour across, and so is a line drawn empty.
 */
async function bareBands(reader, pictures, within) {
  return reader.evaluate(
    async ({ pictures, within }) => {
      const found = [];
      for (const picture of pictures) {
        const bytes = Uint8Array.from(atob(picture.data), (c) => c.charCodeAt(0));
        const image = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
        const canvas = new OffscreenCanvas(image.width, image.height);
        const drawn = canvas.getContext('2d', { willReadFrequently: true });
        drawn.drawImage(image, 0, 0);
        const scale = image.width / picture.wide;
        const [x0, x1] = [Math.round(within.left * scale), Math.round(within.right * scale)];
        const [y0, y1] = [Math.round(within.top * scale), Math.round(within.bottom * scale)];
        const pixels = drawn.getImageData(x0, y0, x1 - x0, y1 - y0).data;
        const wide = x1 - x0;
        let [run, most, at] = [0, 0, 0];
        for (let y = 0; y < y1 - y0; y += 1) {
          let [low, high] = [255, 0];
          for (let x = 0; x < wide; x += 1) {
            const p = (y * wide + x) * 4;
            const light = 0.299 * pixels[p] + 0.587 * pixels[p + 1] + 0.114 * pixels[p + 2];
            if (light < low) low = light;
            if (light > high) high = light;
          }
          run = high - low > 48 ? 0 : run + 1;
          if (run > most) [most, at] = [run, y - run + 1];
        }
        found.push({ most: most / scale, at: (at + y0) / scale });
      }
      return found;
    },
    { pictures, within },
  );
}

/** Of one picture (PNG, base64) taken of the page's whole window: each line's box (in the page's pixels) that has no words drawn in it. */
async function emptyLines(reader, picture, lines) {
  return reader.evaluate(
    async ({ picture, lines }) => {
      const bytes = Uint8Array.from(atob(picture.data), (c) => c.charCodeAt(0));
      const image = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
      const canvas = new OffscreenCanvas(image.width, image.height);
      const drawn = canvas.getContext('2d', { willReadFrequently: true });
      drawn.drawImage(image, 0, 0);
      const scale = image.width / picture.wide;
      return lines.filter((line) => {
        const [x, y] = [Math.round(line.left * scale), Math.round(line.top * scale)];
        const [w, h] = [Math.max(1, Math.round(line.width * scale)), Math.max(1, Math.round(line.height * scale))];
        const pixels = drawn.getImageData(x, y, w, h).data;
        let [low, high] = [255, 0];
        for (let p = 0; p < pixels.length; p += 4) {
          const light = 0.299 * pixels[p] + 0.587 * pixels[p + 1] + 0.114 * pixels[p + 2];
          if (light < low) low = light;
          if (light > high) high = light;
        }
        return high - low <= 48;
      });
    },
    { picture, lines },
  );
}

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // Topics enough that the panel's tree is many times as tall as the panel, each a line with words in it.
  for (let at = 0; at < TOPICS; at += 10) await Promise.all(Array.from({ length: Math.min(10, TOPICS - at) }, (_, one) => cli('page', 'make', '--discussion', `A topic in a long tree, number ${at + one}`)));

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
  const [WIDE, HIGH] = [1440, 900];
  const page = await browser.newPage({ viewport: { width: WIDE, height: HIGH }, colorScheme: 'dark' });
  page.setDefaultTimeout(60_000);
  page.on('pageerror', (err) => problems.push(err.message));
  // What reads the pictures: a page of its own, so that reading them draws nothing in the one scrolled.
  const reader = await browser.newPage();
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const topics = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
  if ((await topics.getAttribute('aria-pressed')) !== 'true') await topics.click();
  const side = page.getByRole('navigation', { name: 'Pages', exact: true });
  const list = side.locator(':scope > .nav');
  await page.waitForFunction((topics) => document.querySelectorAll('nav.sidebar[aria-label="Pages"] .topic-line').length >= topics, TOPICS);
  await sideSettled(page);

  const cdp = await page.context().newCDPSession(page);
  /** Every frame drawn while `what` is done, as PNG (base64), with the window's width it was drawn at. */
  const framesOf = async (what) => {
    const frames = [];
    const taken = ({ data, sessionId }) => {
      frames.push({ data, wide: WIDE });
      void cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {});
    };
    cdp.on('Page.screencastFrame', taken);
    await cdp.send('Page.startScreencast', { format: 'png', everyNthFrame: 1 });
    try {
      await what();
      // The frame drawn last is taken before the pictures stop.
      await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
    } finally {
      await cdp.send('Page.stopScreencast');
      cdp.off('Page.screencastFrame', taken);
    }
    return frames;
  };
  /** The box of the panel's list within which every band has words, a little in from its edges and its foot's room. */
  const inside = () =>
    list.evaluate((nav) => {
      const box = nav.getBoundingClientRect();
      const line = nav.querySelector('.topic-line .nav-item').getBoundingClientRect();
      return { left: line.left + 4, right: Math.min(box.right, line.right) - 4, top: box.top + 2, bottom: box.bottom - 14 };
    });
  /** How tall a line of the tree is, and how far apart the words of two lines are at the most as they stand still. */
  const lineHigh = () => list.evaluate((nav) => nav.querySelector('.topic-line .nav-row, .topic-line .nav-line').getBoundingClientRect().height);

  for (const scheme of ['dark', 'light']) {
    await litAs(page, scheme);
    await list.evaluate((nav) => (nav.scrollTop = 0));
    await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
    // No line of the panel is left out of being drawn while nothing is held.
    const left = await list.evaluate((nav) => [...nav.querySelectorAll('.nav-row, .nav-line')].filter((one) => getComputedStyle(one).contentVisibility !== 'visible').length);
    expect(`no line of the side panel left out of being drawn while nothing is held, in the ${scheme}, got ${left}`, left === 0);
    const within = await inside();
    const high = await lineHigh();
    // At rest, as the words of two lines stand apart: what is measured against.
    const [still] = await bareBands(reader, [{ data: (await page.screenshot({ type: 'png' })).toString('base64'), wide: WIDE }], within);
    expect(`a tree of ${TOPICS} topics taller than its panel, got ${await list.evaluate((nav) => nav.scrollHeight)}`, (await list.evaluate((nav) => nav.scrollHeight - nav.clientHeight)) > 5 * (within.bottom - within.top));
    const most = Math.max(high * 1.4, (still?.most ?? 0) + 6);

    // ---- by the wheel: down quickly, and back up -------------------------------------------------------------------
    await page.mouse.move((within.left + within.right) / 2, (within.top + within.bottom) / 2);
    const wheeled = await framesOf(async () => {
      for (let step = 0; step < 30; step += 1) await page.mouse.wheel(0, 360);
      for (let step = 0; step < 30; step += 1) await page.mouse.wheel(0, -360);
    });
    const byWheel = await bareBands(reader, wheeled, within);
    const worstWheel = byWheel.reduce((worst, one, nth) => (one.most > worst.most ? { ...one, nth } : worst), { most: 0, at: 0, nth: -1 });
    console.log(`${scheme}, by the wheel: ${wheeled.length} frames, the tallest band with no words ${Math.round(worstWheel.most)} px (a line is ${Math.round(high)}; at rest ${Math.round(still?.most ?? 0)})`);
    expect(`frames taken as the tree was scrolled by the wheel in the ${scheme}, got ${wheeled.length}`, wheeled.length >= 5);
    if (worstWheel.most > most) {
      const shot = Buffer.from(wheeled[worstWheel.nth].data, 'base64');
      await import('node:fs/promises').then((fs) => fs.writeFile(`${out}/sidescroll-empty-${scheme}-wheel.png`, shot));
    }
    expect(`no line drawn empty in any frame as the tree was scrolled by the wheel in the ${scheme}: a band of ${Math.round(worstWheel.most)} px with no words at ${Math.round(worstWheel.at)}, where a line is ${Math.round(high)}`, worstWheel.most <= most);

    // ---- as the scrollbar's thumb is dragged: a long way at each frame, down and back -------------------------------
    const dragged = await framesOf(() =>
      list.evaluate(
        (nav) =>
          new Promise((done) => {
            const end = nav.scrollHeight - nav.clientHeight;
            const stops = [...Array.from({ length: 24 }, (_, nth) => ((nth + 1) / 24) * end), ...Array.from({ length: 24 }, (_, nth) => ((23 - nth) / 24) * end)];
            const step = () => {
              if (stops.length === 0) return done();
              nav.scrollTop = stops.shift();
              requestAnimationFrame(step);
            };
            requestAnimationFrame(step);
          }),
      ),
    );
    const byDrag = await bareBands(reader, dragged, within);
    const worstDrag = byDrag.reduce((worst, one, nth) => (one.most > worst.most ? { ...one, nth } : worst), { most: 0, at: 0, nth: -1 });
    console.log(`${scheme}, as the scrollbar is dragged: ${dragged.length} frames, the tallest band with no words ${Math.round(worstDrag.most)} px`);
    expect(`frames taken as the scrollbar was dragged in the ${scheme}, got ${dragged.length}`, dragged.length >= 10);
    if (worstDrag.most > most) {
      const shot = Buffer.from(dragged[worstDrag.nth].data, 'base64');
      await import('node:fs/promises').then((fs) => fs.writeFile(`${out}/sidescroll-empty-${scheme}-drag.png`, shot));
    }
    expect(`no line drawn empty in any frame as the scrollbar was dragged in the ${scheme}: a band of ${Math.round(worstDrag.most)} px with no words at ${Math.round(worstDrag.at)}, where a line is ${Math.round(high)}`, worstDrag.most <= most);

    // ---- and line by line: the frame after each jump, each line wholly in sight with its words at its box ----------
    let lines = 0;
    for (const part of [0.2, 0.55, 0.9, 0.35, 0.7, 0.05]) {
      await list.evaluate((nav, part) => (nav.scrollTop = part * (nav.scrollHeight - nav.clientHeight)), part);
      const picture = { data: (await page.screenshot({ type: 'png' })).toString('base64'), wide: WIDE };
      const seen = await list.evaluate((nav) => {
        const box = nav.getBoundingClientRect();
        return [...nav.querySelectorAll('.topic-line .nav-item')]
          .map((one) => ({ box: one.getBoundingClientRect(), words: one.textContent.trim() }))
          .filter((one) => one.box.top >= box.top && one.box.bottom <= box.bottom && one.box.height > 0)
          .map((one) => ({ left: one.box.left, top: one.box.top, width: Math.min(one.box.width, box.right - one.box.left), height: one.box.height, words: one.words }));
      });
      lines += seen.length;
      const empty = await emptyLines(reader, picture, seen);
      expect(`every line in sight drawn with its words the frame after the list was moved to ${part * 100}% in the ${scheme}, ${empty.length} of ${seen.length} drawn empty: ${empty.map((one) => one.words).slice(0, 4).join('; ')}`, empty.length === 0);
    }
    console.log(`${scheme}, six jumps: ${lines} lines in sight, each drawn with its words`);
    await page.screenshot({ path: `${out}/sidescroll-${scheme}.png` });
  }

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
console.log(`sidescroll: the side panel's tree scrolled by the wheel and the scrollbar, no line drawn empty; pictures in ${out}`);
