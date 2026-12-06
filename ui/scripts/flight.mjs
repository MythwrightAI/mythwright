// A card that goes to another column is flown only within what is in sight
// of the board (card 1034; `src/views/cardslide.ts`, `flight` in
// `src/slid.ts`), on a board whose columns scroll:
//
//   DAEMON=../target/debug/factory node scripts/flight.mjs [out-dir]
//
// Backlog and Doing hold more cards than they show, Ready a few. Backlog is
// scrolled half way, a card of it just out of sight above what it shows;
// Doing is scrolled so that a card coming to its foot is just out of sight
// below. Moved from a terminal: from out of sight in Backlog into Ready in
// sight, it enters at Backlog's edge; from Ready in sight to the foot of
// Doing out of sight, it leaves at Doing's edge; from out of sight in
// Backlog to out of sight in Doing, nothing flies. Where the copy is drawn is
// read every frame as it plays (nothing held): its box never reaches above
// or below what is in sight of the board, and what of it is drawn (its box
// within the frame that cuts it off, or the window) never reaches past the
// board's sides. At 1280 wide and at a phone's 390, there with Ready the
// column in sight and its neighbours cut off at the sides. Then each flight
// once more, held half way for its picture (`flight-*.png`). Every fault is
// gathered and said at the end, so the pictures are taken however it goes.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'flight-data');
const home = join(out, 'flight-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
const faults = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  // Backlog 1-30, Ready 31-36, Doing 37-66: two columns longer than a screen, one short.
  for (let n = 1; n <= 66; n += 1) await cli('board', 'add', 'shop', `Card number ${n}`, '--status', n <= 30 ? 'backlog' : n <= 36 ? 'ready' : 'doing');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }).click();
  const column = (name) => page.locator(`.board [data-column="${name}"]`);
  await page.locator('.board [data-card="shop-36"]').waitFor();

  // Every frame, where each copy flying is: its box, the box of the frame cutting it off (or the window), and what of
  // the board is in sight, as `window.frames`. Where `window.holding`, a copy is held half way as it comes, for a picture.
  await page.evaluate(() => {
    window.sampled = [];
    window.holding = false;
    const boxOf = (one) => {
      const { left, top, right, bottom } = one.getBoundingClientRect();
      return { left, top, right, bottom };
    };
    const step = () => {
      const board = document.querySelector('.board');
      if (board) {
        const b = boxOf(board);
        const sight = { left: Math.max(0, b.left), top: Math.max(0, b.top), right: Math.min(innerWidth, b.right), bottom: Math.min(innerHeight, b.bottom) };
        for (const copy of document.querySelectorAll('.card-flying')) {
          const cutBy = copy.closest('.card-flight');
          window.sampled.push({ of: copy.dataset.of, box: boxOf(copy), cut: cutBy ? boxOf(cutBy) : { left: 0, top: 0, right: innerWidth, bottom: innerHeight }, sight, opacity: Number(getComputedStyle(copy).opacity) });
        }
      }
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
    new MutationObserver(() => {
      if (!window.holding) return;
      for (const one of document.getAnimations()) {
        if (one.playState !== 'running' || !one.effect?.target?.classList?.contains('card-flying')) continue;
        one.pause();
        one.currentTime = one.effect.getComputedTiming().duration / 2;
      }
    }).observe(document.body, { subtree: true, childList: true });
  });

  /** Puts the board as each case asks: at a phone's width Ready the column in sight; `above` just out of sight over what Backlog shows; Doing's foot just under what it shows. */
  const arrange = (above, phone) =>
    page.evaluate(
      ({ above, phone }) => {
        const board = document.querySelector('.board');
        const list = (name) => board.querySelector(`[data-column="${name}"] .cards`);
        if (phone) {
          const ready = board.querySelector('[data-column="ready"]').getBoundingClientRect();
          board.scrollLeft += ready.left - board.getBoundingClientRect().left - 12;
        } else board.scrollLeft = 0;
        const backlog = list('backlog');
        backlog.scrollTop = 0;
        const card = backlog.querySelector(`[data-card="${above}"]`);
        backlog.scrollTop = card.getBoundingClientRect().bottom - backlog.getBoundingClientRect().top + 6;
        const doing = list('doing');
        doing.scrollTop = doing.scrollHeight - doing.clientHeight - 8;
      },
      { above, phone },
    );
  /** The cards of `name` as drawn now, in order. */
  const cardsOf = (name) => page.evaluate((name) => [...document.querySelectorAll(`.board [data-column="${name}"] [data-card]`)].map((one) => one.dataset.card), name);
  const settled = (id, to) =>
    page.waitForFunction(
      ({ id, to }) => document.querySelector(`.board [data-column="${to}"] [data-card="${id}"]`) && !document.querySelector('.card-flying, .card-landing, .card-sliding'),
      { id, to },
    );
  const twoFrames = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));

  /** Moves `id` to `to` from a terminal, and reads every frame of its copy until it is at rest. */
  const flown = async (id, to) => {
    await page.evaluate(() => (window.sampled = []));
    await cli('board', 'move', id, to);
    await settled(id, to);
    await twoFrames();
    return page.evaluate((id) => window.sampled.filter((one) => one.of === id), id);
  };
  const judge = (what, frames, { drawn }) => {
    if (drawn && frames.length === 0) faults.push(`${what}: expected a flight to be drawn, and none was`);
    if (!drawn && frames.length > 0) faults.push(`${what}: expected no flight with neither end in sight, and a copy was drawn in ${frames.length} frames, first at ${JSON.stringify(frames[0].box)}`);
    for (const { box, cut, sight } of frames) {
      const shown = { left: Math.max(box.left, cut.left), right: Math.min(box.right, cut.right) };
      const outside = box.top < sight.top - 1 || box.bottom > sight.bottom + 1 || (shown.right > shown.left && (shown.left < sight.left - 1 || shown.right > sight.right + 1));
      if (outside) {
        faults.push(`${what}: the copy reached outside what is in sight of the board ${JSON.stringify(sight)}, at ${JSON.stringify(box)} cut by ${JSON.stringify(cut)}`);
        break;
      }
    }
  };

  for (const [width, height, phone] of [
    [1280, 900, false],
    [390, 844, true],
  ]) {
    await page.setViewportSize({ width, height });
    await page.mouse.move(1, height - 1);
    for (const shoot of [false, true]) {
      await page.evaluate((shoot) => (window.holding = shoot), shoot);
      const tag = `${width}${shoot ? ' (held for its picture)' : ''}`;
      // Into sight: from just above what Backlog shows, to the foot of Ready.
      let backlog = await cardsOf('backlog');
      const into = backlog[Math.floor(backlog.length / 2)];
      await arrange(into, phone);
      await twoFrames();
      if (shoot) {
        await page.evaluate(() => (window.sampled = []));
        await cli('board', 'move', into, 'ready');
        await page.waitForFunction(() => document.querySelector('.card-flying') || document.querySelector('.board [data-column="ready"] .cards')?.children.length > 0);
        await twoFrames();
        await page.screenshot({ path: `${out}/flight-1-into-sight-${width}.png` });
        await page.evaluate(() => document.getAnimations().forEach((one) => one.finish()));
        await settled(into, 'ready');
      } else judge(`at ${tag}, ${into} from out of sight in Backlog into Ready`, await flown(into, 'ready'), { drawn: true });

      // Out of sight: from Ready in sight to the foot of Doing, just under what it shows.
      backlog = await cardsOf('backlog');
      await arrange(backlog[Math.floor(backlog.length / 2)], phone);
      const ready = await cardsOf('ready');
      const away = ready[0];
      await twoFrames();
      if (shoot) {
        await page.evaluate(() => (window.sampled = []));
        await cli('board', 'move', away, 'doing');
        await page.waitForFunction((id) => document.querySelector(`.board [data-column="doing"] [data-card="${id}"]`), away);
        await twoFrames();
        await page.screenshot({ path: `${out}/flight-2-out-of-sight-${width}.png` });
        await page.evaluate(() => document.getAnimations().forEach((one) => one.finish()));
        await settled(away, 'doing');
      } else judge(`at ${tag}, ${away} from Ready to out of sight at the foot of Doing`, await flown(away, 'doing'), { drawn: true });

      // Neither in sight: from above what Backlog shows to under what Doing shows.
      if (!shoot) {
        backlog = await cardsOf('backlog');
        const neither = backlog[Math.floor(backlog.length / 2)];
        await arrange(neither, phone);
        await twoFrames();
        judge(`at ${tag}, ${neither} from out of sight in Backlog to out of sight in Doing`, await flown(neither, 'doing'), { drawn: false });
      }
    }
    await page.screenshot({ path: `${out}/flight-3-at-rest-${width}.png` });
  }

  await browser.close();
  if (problems.length) faults.push(`errors in the page:\n${problems.join('\n')}`);
  if (faults.length) throw new Error(`expected every flight within what is in sight of the board:\n${faults.join('\n')}`);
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
