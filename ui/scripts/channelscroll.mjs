// A long channel scrolled quickly, frame by frame, and no message of it
// ever drawn empty. All but the newest fifty messages were left undrawn
// while out of sight (`content-visibility: auto`, `style.css`) and drawn
// only once they had come into sight, a frame after they got there:
// scrolling back through a long channel showed messages as empty patches,
// black in the desktop window's WebKit. Now that is so only while an edge
// is held, when nothing scrolls (as for the side panel, `sidescroll.mjs`).
//
// A channel of a few hundred messages, some of a line and some of several,
// in the dark and in the light, is scrolled two ways: by the wheel, quickly,
// and a long way at a frame, as the scrollbar's thumb is dragged. Every
// frame the browser draws meanwhile is taken (`Page.startScreencast`) and
// read: within the channel, no band with no words in it is taller than a
// message and the room round its words, which is what a message drawn
// empty leaves. And the channel is moved back a long way at once, six
// times, and the frame drawn next is taken whole and read message by
// message: each wholly in sight has its words drawn in its box. While
// nothing is held no message says `content-visibility: auto`; while an
// edge is held those out of sight do, as they did.
//
//   DAEMON=../target/debug/factory node scripts/channelscroll.mjs [out-dir]
//
// `SAID=<n>` says how many messages the channel has (three hundred, of which
// the newest two hundred are read as it is opened).
// The other environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { litAs } from './lit.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'channelscroll-data');
const home = join(out, 'channelscroll-home');
const SAID = Number(process.env.SAID ?? 300);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 26 });

/** What the nth message says: of one line, or of several, so that the channel's messages are of many heights. */
const saying = (nth) =>
  nth % 7 === 3
    ? `Message ${nth}, a longer one: ${Array.from({ length: 6 }, (_, at) => `a sentence ${at} of it, with words enough that it goes on past the width of the channel and wraps`).join('; ')}.`
    : `Message ${nth} of a long channel, said in a line.`;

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
  await cli('channel', 'create', 'general');
  const general = JSON.parse((await cli('channel', 'list', '--json')).stdout).channels.find((one) => one.name === 'general').id;
  // In tens at a time: it is how much is in the channel that is read, not how it came.
  for (let at = 0; at < SAID; at += 10) await Promise.all(Array.from({ length: Math.min(10, SAID - at) }, (_, one) => cli('post', 'general', saying(at + one))));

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
  await page.goto(`${url}/channels/${encodeURIComponent(general)}`);
  const list = page.locator('.channel > .split .messages');
  // A channel is read its newest two hundred at a time (`api.messages`).
  const DRAWN = Math.min(SAID, 200);
  await page.waitForFunction((drawn) => document.querySelectorAll('.channel > .split .messages > .message').length >= drawn, DRAWN);
  // At its newest message, as a channel is opened: the list's last message, the line saying who is typing under it (card 1176).
  await page.waitForFunction(() => {
    const box = document.querySelector('.channel > .split .messages');
    return box && box.scrollHeight - box.scrollTop - box.clientHeight < 2 && [...box.querySelectorAll(':scope > .message')].at(-1)?.textContent.includes(`Message`);
  });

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
  /** The box of the channel within which every band has words: from where a message's words begin to its right, a little in from its edges. */
  const inside = () =>
    list.evaluate((box) => {
      const whole = box.getBoundingClientRect();
      const message = box.querySelector(':scope > .message').getBoundingClientRect();
      return { left: message.left + 4, right: Math.min(whole.right, message.right) - 4, top: whole.top + 2, bottom: whole.bottom - 2 };
    });
  /** How tall the shortest message is: what one drawn empty leaves at the least. */
  const lowest = () => list.evaluate((box) => Math.min(...[...box.querySelectorAll(':scope > .message')].map((one) => one.getBoundingClientRect().height).filter((high) => high > 0)));
  const settled = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));

  for (const scheme of ['dark', 'light']) {
    await litAs(page, scheme);
    await list.evaluate((box) => (box.scrollTop = box.scrollHeight));
    await settled();
    // No message of the channel is left out of being drawn while nothing is held.
    const left = await list.evaluate((box) => [...box.querySelectorAll(':scope > .message')].filter((one) => getComputedStyle(one).contentVisibility !== 'visible').length);
    expect(`no message of the channel left out of being drawn while nothing is held, in the ${scheme}, got ${left}`, left === 0);
    const within = await inside();
    const high = await lowest();
    // At rest, as the words of two messages stand apart: what is measured against.
    const [still] = await bareBands(reader, [{ data: (await page.screenshot({ type: 'png' })).toString('base64'), wide: WIDE }], within);
    expect(`a channel of ${DRAWN} messages drawn many times taller than its view, got ${await list.evaluate((box) => box.scrollHeight)}`, (await list.evaluate((box) => box.scrollHeight - box.clientHeight)) > 5 * (within.bottom - within.top));
    const most = Math.max(high * 1.2, (still?.most ?? 0) + 6);

    // ---- by the wheel: back up quickly, and down again -----------------------------------------------------------
    await page.mouse.move((within.left + within.right) / 2, (within.top + within.bottom) / 2);
    const wheeled = await framesOf(async () => {
      for (let step = 0; step < 30; step += 1) await page.mouse.wheel(0, -480);
      for (let step = 0; step < 30; step += 1) await page.mouse.wheel(0, 480);
    });
    await page.mouse.move(2, HIGH - 2);
    const byWheel = await bareBands(reader, wheeled, within);
    const worstWheel = byWheel.reduce((worst, one, nth) => (one.most > worst.most ? { ...one, nth } : worst), { most: 0, at: 0, nth: -1 });
    console.log(`${scheme}, by the wheel: ${wheeled.length} frames, the tallest band with no words ${Math.round(worstWheel.most)} px (the shortest message is ${Math.round(high)}; at rest ${Math.round(still?.most ?? 0)})`);
    expect(`frames taken as the channel was scrolled by the wheel in the ${scheme}, got ${wheeled.length}`, wheeled.length >= 5);
    if (worstWheel.most > most) await writeFile(`${out}/channelscroll-empty-${scheme}-wheel.png`, Buffer.from(wheeled[worstWheel.nth].data, 'base64'));
    expect(`no message drawn empty in any frame as the channel was scrolled by the wheel in the ${scheme}: a band of ${Math.round(worstWheel.most)} px with no words at ${Math.round(worstWheel.at)}, where the shortest message is ${Math.round(high)}`, worstWheel.most <= most);

    // ---- as the scrollbar's thumb is dragged: a long way at each frame, back to the first and down again ------------
    const dragged = await framesOf(() =>
      list.evaluate(
        (box) =>
          new Promise((done) => {
            const end = box.scrollHeight - box.clientHeight;
            const stops = [...Array.from({ length: 24 }, (_, nth) => ((23 - nth) / 24) * end), ...Array.from({ length: 24 }, (_, nth) => ((nth + 1) / 24) * end)];
            const step = () => {
              if (stops.length === 0) return done();
              box.scrollTop = stops.shift();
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
    if (worstDrag.most > most) await writeFile(`${out}/channelscroll-empty-${scheme}-drag.png`, Buffer.from(dragged[worstDrag.nth].data, 'base64'));
    expect(`no message drawn empty in any frame as the scrollbar was dragged in the ${scheme}: a band of ${Math.round(worstDrag.most)} px with no words at ${Math.round(worstDrag.at)}, where the shortest message is ${Math.round(high)}`, worstDrag.most <= most);

    // ---- and message by message: the frame after each jump back, each wholly in sight with its words in its box -----
    let seenAll = 0;
    for (const part of [0.8, 0.45, 0.1, 0.65, 0.3, 0.02]) {
      await list.evaluate((box, part) => (box.scrollTop = part * (box.scrollHeight - box.clientHeight)), part);
      const picture = { data: (await page.screenshot({ type: 'png' })).toString('base64'), wide: WIDE };
      const seen = await list.evaluate((box) => {
        const whole = box.getBoundingClientRect();
        return [...box.querySelectorAll(':scope > .message')]
          .map((one) => ({ box: one.getBoundingClientRect(), words: one.textContent.trim().slice(0, 60) }))
          .filter((one) => one.box.top >= whole.top && one.box.bottom <= whole.bottom && one.box.height > 0)
          .map((one) => ({ left: one.box.left, top: one.box.top, width: Math.min(one.box.width, whole.right - one.box.left), height: one.box.height, words: one.words }));
      });
      expect(`messages wholly in sight at ${part * 100}% in the ${scheme}, got ${seen.length}`, seen.length >= 3);
      seenAll += seen.length;
      const empty = await emptyLines(reader, picture, seen);
      if (empty.length) await writeFile(`${out}/channelscroll-empty-${scheme}-jump.png`, Buffer.from(picture.data, 'base64'));
      expect(`every message in sight drawn with its words the frame after the channel was moved to ${part * 100}% in the ${scheme}, ${empty.length} of ${seen.length} drawn empty: ${empty.map((one) => one.words).slice(0, 4).join('; ')}`, empty.length === 0);
    }
    console.log(`${scheme}, six jumps back: ${seenAll} messages in sight, each drawn with its words`);
    await page.screenshot({ path: `${out}/channelscroll-${scheme}.png` });
  }

  // While an edge is held, what is said out of sight is still left out of being laid out, as a drag of it needs.
  await list.evaluate((box) => (box.scrollTop = box.scrollHeight));
  await settled();
  await page.evaluate(() => document.documentElement.classList.add('edge-held'));
  const skipped = await list.evaluate((box) => [...box.querySelectorAll(':scope > .message.said-far')].filter((one) => getComputedStyle(one).contentVisibility === 'auto').length);
  await page.evaluate(() => document.documentElement.classList.remove('edge-held'));
  console.log(`while an edge is held, ${skipped} of the older messages are laid out only in sight`);
  expect(`the older messages laid out only in sight while an edge is held, got ${skipped} of ${DRAWN - 50}`, skipped >= DRAWN - 60);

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
console.log(`channelscroll: a channel of ${SAID} messages scrolled by the wheel and the scrollbar and jumped back through, no message drawn empty; pictures in ${out}`);
