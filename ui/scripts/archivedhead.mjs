// An archived channel's and an archived conversation's page head (card 1457; the owner, 2026-12-14, with a picture of
// "Test: the 20-minute run alarm": the Archived mark and Unarchive sat visibly off the title's line): the mark, Unarchive
// and the title's words share one centre line: by their boxes within half a pixel, and by the letters drawn (read from a
// picture of the head at twice the size) within one, where Unarchive's stood two pixels above the title's.
//
//   DAEMON=../target/debug/factory node scripts/archivedhead.mjs [out-dir]
//
// Ada has a channel, `kilnhall`, and a conversation with Nell, "Test: the 20-minute run alarm"; both are archived. Each
// page is opened at 1280 in dark and in light, at the densities Compact, Balanced and Roomy (each put on the page as a
// theme saying it would put it), and the centre of the title's words (the box of their text, not the heading's), of the
// mark and of Unarchive are measured, by box and by letter. Pictures are `archivedhead-<which>-<scheme>-<density>.png`. The environment
// variables are those of walkthrough.mjs; several may run at once.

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
const own = `archivedhead-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const hers = join(out, `${own}-home-nell`);

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

/** How many of the picture's pixels to a CSS pixel: a half pixel is told apart. */
const SCALE = 2;

/** The densities a theme may say, as the measure each puts on the page (`src/looks.ts`). */
const DENSITIES = [
  ['compact', '0.8'],
  ['balanced', null],
  ['roomy', '1.25'],
];

/** The centres of the title's words, the mark and Unarchive in the head, by their boxes: run in the page. */
function CENTRES() {
  const head = document.querySelector('.channel > .split > .view-head');
  const title = head?.querySelector('h1');
  const mark = head?.querySelector('.archived-mark');
  const button = head?.querySelector('.archived-head button');
  if (!title || !mark || !button) return { missing: [!title && 'the title', !mark && 'the mark', !button && 'Unarchive'].filter(Boolean).join(', ') };
  // The words themselves, as the text is laid out: the heading's own box may be taller than its line.
  const walker = document.createTreeWalker(title, NodeFilter.SHOW_TEXT, { acceptNode: (node) => (node.textContent.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP) });
  // The last of its words: a channel's `#` stands before its name as a word of its own.
  let words = null;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) words = node;
  const range = document.createRange();
  range.selectNodeContents(words);
  const line = range.getBoundingClientRect();
  const centre = (box) => box.top + box.height / 2;
  const plain = (box) => ({ left: box.left, top: box.top, right: box.right, bottom: box.bottom });
  const word = mark.querySelector('.archived-word') ?? mark;
  return {
    words: centre(line),
    mark: centre(mark.getBoundingClientRect()),
    button: centre(button.getBoundingClientRect()),
    said: words.textContent.trim(),
    // Where the letters of each are, for what is drawn of them to be read (`INKED`).
    boxes: { words: plain(line), mark: plain(word.getBoundingClientRect()), button: plain(button.getBoundingClientRect()) },
    head: plain(head.getBoundingClientRect()),
  };
}

/**
 * The middle of what is drawn of each set of letters, top of its tallest letter to its foot, from a picture of the head
 * (a PNG, as base64, of `head` at `scale`), read in the page: the line the eye reads them on. None of the words measured
 * has a letter that goes below the line (the title is the owner's, "Test: the 20-minute run alarm"), so each is from the
 * top of its capitals and tall letters to its baseline. What is drawn is what differs from the colour most of the box is.
 */
function INKED({ png, scale, head, boxes }) {
  return new Promise((done, failed) => {
    const picture = new Image();
    picture.onerror = () => failed(new Error('the picture of the head could not be read'));
    picture.onload = () => {
      const canvas = document.createElement('canvas');
      [canvas.width, canvas.height] = [picture.width, picture.height];
      const drawing = canvas.getContext('2d');
      drawing.drawImage(picture, 0, 0);
      const { data } = drawing.getImageData(0, 0, canvas.width, canvas.height);
      const middles = {};
      for (const [name, box] of Object.entries(boxes)) {
        const [x0, x1] = [Math.max(0, Math.round((box.left - head.left) * scale)), Math.min(canvas.width, Math.round((box.right - head.left) * scale))];
        const [y0, y1] = [Math.max(0, Math.round((box.top - head.top) * scale)), Math.min(canvas.height, Math.round((box.bottom - head.top) * scale))];
        const counted = new Map();
        for (let y = y0; y < y1; y += 1) for (let x = x0; x < x1; x += 1) {
          const at = (y * canvas.width + x) * 4;
          const colour = `${data[at]},${data[at + 1]},${data[at + 2]}`;
          counted.set(colour, (counted.get(colour) ?? 0) + 1);
        }
        const ground = [...counted.entries()].sort((one, other) => other[1] - one[1])[0][0].split(',').map(Number);
        let [top, bottom] = [null, null];
        for (let y = y0; y < y1; y += 1) for (let x = x0; x < x1; x += 1) {
          const at = (y * canvas.width + x) * 4;
          if (Math.abs(data[at] - ground[0]) + Math.abs(data[at + 1] - ground[1]) + Math.abs(data[at + 2] - ground[2]) <= 90) continue;
          top ??= y;
          bottom = y + 1;
        }
        middles[name] = top === null ? null : head.top + (top + bottom) / 2 / scale;
      }
      done(middles);
    };
    picture.src = `data:image/png;base64,${png}`;
  });
}

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'kilnhall');
  await cli('to', '@nell', '--subject', 'Test: the 20-minute run alarm', 'the', 'kiln', 'run', 'went', 'long');
  const listed = JSON.parse((await cli('api', 'GET', '/api/channels')).stdout).channels;
  const hall = listed.find((one) => one.name === 'kilnhall');
  const talk = listed.find((one) => one.conversation);
  if (!hall || !talk) throw new Error(`expected kilnhall and the conversation, got ${JSON.stringify(listed).slice(0, 400)}`);
  for (const one of [hall, talk]) await cli('api', 'POST', `/api/channels/${one.id}/archive`, '--body', '{}');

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
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, deviceScaleFactor: SCALE, colorScheme: scheme });
    const page = await context.newPage();
    last = page;
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    for (const [which, channel] of [
      ['channel', hall],
      ['conversation', talk],
    ]) {
      await page.goto(`${url}/channels/${channel.id}`);
      await page.locator('.channel > .split > .view-head .archived-head button').waitFor();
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
        await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
        const at = await page.evaluate(CENTRES);
        if (at.missing) throw new Error(`expected ${at.missing} in the head of the archived ${which}`);
        const off = Math.max(Math.abs(at.mark - at.words), Math.abs(at.button - at.words));
        const png = (await page.screenshot({ clip: { x: at.head.left, y: at.head.top, width: at.head.right - at.head.left, height: at.head.bottom - at.head.top } })).toString('base64');
        const ink = await page.evaluate(INKED, { png, scale: SCALE, head: at.head, boxes: at.boxes });
        const inkOff = Math.max(Math.abs(ink.mark - ink.words), Math.abs(ink.button - ink.words));
        measured.push(`${which} ${scheme} ${density}: boxes: words ${at.words.toFixed(2)}, mark ${at.mark.toFixed(2)}, Unarchive ${at.button.toFixed(2)}; letters: words ${ink.words?.toFixed(2)}, mark ${ink.mark?.toFixed(2)}, Unarchive ${ink.button?.toFixed(2)}`);
        if (off > 0.5) missed.push(`the archived ${which}'s mark and Unarchive on the centre line of "${at.said}" within 0.5 px (${scheme}, ${density}), got the words' box at ${at.words.toFixed(2)}, the mark's at ${at.mark.toFixed(2)} and Unarchive's at ${at.button.toFixed(2)}`);
        // Letters are drawn from whole pixels, each line's foot put on one, so that letters of other sizes at other heights may stand
        // a pixel apart however their boxes stand: held to a pixel, where Unarchive's stood two above the title's.
        if (!(inkOff <= 1)) missed.push(`the letters of the archived ${which}'s mark and Unarchive on the line of "${at.said}"'s within 1 px (${scheme}, ${density}), got their middles at ${ink.words?.toFixed(2)}, ${ink.mark?.toFixed(2)} and ${ink.button?.toFixed(2)}`);
        await page.locator('.channel > .split > .view-head').screenshot({ path: `${out}/archivedhead-${which}-${scheme}-${density}.png` });
      }
    }
    if (problems.length > 0) missed.push(`no errors on the page, got ${problems.join(' | ')}`);
    await context.close();
  }
  console.log(measured.join('\n'));
  if (missed.length > 0) throw new Error(`expected ${missed.join('; and ')}`);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/archivedhead-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`archivedhead: all good; pictures in ${out}`);
