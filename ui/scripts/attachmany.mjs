// Many files pasted into a channel's composer at once (card 1184; `views/attachmany.tsx`, `views/attaching.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/attachmany.mjs [out-dir]
//
// Ada pastes 23 small pictures (tall, wide and square) and 2 over the most the daemon takes into #general's box,
// with every send of a file held where the check says (`page.route`), so that what waits can be seen waiting. The two
// large are named in one line, once, and never sent. The question "Attach 23 files?" is asked first; Escape (Cancel)
// attaches nothing and sends nothing. Pasted again and Enter (Attach): 23 tiles at once, each waiting greyed with its
// progress, and the line "Attaching 1 of 23"; Send not to be pressed. The last tile's x takes it out of the queue,
// and it is never sent; the one being sent taken out stops its send, and the next goes. Two let through, the line
// says "Attaching 4 of 21". Every tile is one size, a picture fitted inside it. Remove all empties the strip and stops
// the send in flight, and nothing more goes. Pasted again, Attach, and the channel left while one is on its way: that
// send is stopped, and back in #general what arrived is waiting and nothing more. Twelve let through and sent go as
// two messages, of ten and two (a message carries ten at most). With Settings' *Ask before attaching* at Never,
// twelve are attached with nothing asked. At 390 wide the question and the queue, all in the window. Pictures
// `attachmany-{pasted,dialog,queue,removed}-{1280,390}.png`, `attachmany-arriving-1280.png`. The environment variables are those of walkthrough.mjs.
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
const own = `attachmany-${process.pid}`;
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

const LARGE = ['hamlet_on_mountainous_ground.png', 'survey-scan.png'];
const ATTACHING = /\/api\/channels\/[^/?]+\/attachments(\?|$)/;
const nameOf = (address) => new URL(address).searchParams.get('name');

/**
 * Says a paste into `area` of `small` pictures made in the page (`pic-01.png` on, a third tall, a third wide, a third
 * square) and, with `large`, the two files over the most, 41 and 37 MB.
 */
async function paste(area, small, large = false) {
  await area.evaluate(
    async (box, { small, large, names }) => {
      const copied = new DataTransfer();
      for (let nth = 1; nth <= small; nth++) {
        const [width, height] = [
          [24, 240],
          [240, 24],
          [96, 96],
        ][nth % 3];
        const canvas = new OffscreenCanvas(width, height);
        const drawing = canvas.getContext('2d');
        drawing.fillStyle = `hsl(${nth * 37} 60% 55%)`;
        drawing.fillRect(0, 0, width, height);
        const blob = await canvas.convertToBlob({ type: 'image/png' });
        copied.items.add(new File([blob], `pic-${String(nth).padStart(2, '0')}.png`, { type: 'image/png' }));
      }
      if (large) {
        copied.items.add(new File([new Uint8Array(41 * 1024 * 1024)], names[0], { type: 'image/png' }));
        copied.items.add(new File([new Uint8Array(37 * 1024 * 1024)], names[1], { type: 'image/png' }));
      }
      box.focus();
      box.dispatchEvent(new ClipboardEvent('paste', { clipboardData: copied, bubbles: true, cancelable: true }));
    },
    { small, large, names: LARGE },
  );
}

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('channel', 'create', 'random');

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

  /** A page signed in as Ada on #general at `width`, every send of a file to the route seen and, while `holding`, held. */
  async function opened(width) {
    // Signed in and on #general at a desk's width, then drawn at `width`: at a phone's the side panel is put away.
    const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    const seen = { names: [], held: [], failed: [], holding: true };
    page.on('requestfailed', (request) => ATTACHING.test(request.url()) && seen.failed.push(nameOf(request.url())));
    await page.route(ATTACHING, async (route) => {
      seen.names.push(nameOf(route.request().url()));
      if (seen.holding) seen.held.push(route);
      else await route.continue().catch(() => undefined);
    });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await page.locator('.sidebar .nav-item', { hasText: 'general' }).first().click();
    await page.getByRole('heading', { name: '# general' }).waitFor();
    if (width !== 1280) await page.setViewportSize({ width, height: 800 });
    await page.locator('.channel > .split .composer').getByLabel('Message').waitFor();
    return { page, seen };
  }
  /** Lets the first send held go on. */
  const release = async (seen) => {
    const route = seen.held.shift();
    await route?.continue().catch(() => undefined);
  };

  // What came of the paste at each width, drawn first: the question, or (before card 1184) what began to be sent at once.
  const opens = {};
  for (const width of [1280, 390]) {
    opens[width] = await opened(width);
    const { page } = opens[width];
    const composer = page.locator('.channel > .split .composer');
    await paste(composer.getByLabel('Message'), 23, true);
    await page.getByRole('alertdialog').or(composer.locator('.attaching')).first().waitFor();
    await page.screenshot({ path: `${out}/attachmany-pasted-${width}.png` });
  }
  for (const width of [1280, 390]) {
    const { page, seen } = opens[width];
    await page.bringToFront();
    const composer = page.locator('.channel > .split .composer');
    const area = composer.getByLabel('Message');
    const dialog = page.getByRole('alertdialog');
    const strip = composer.locator('.attaching');
    expect(`the question asked first at ${width}, got none`, await dialog.isVisible());
    expect(`it to say how many, got ${await dialog.innerText()}`, (await dialog.innerText()).includes('Attach 23 files?'));
    const large = page.locator('.toasts .toast', { hasText: 'the most is 32 MB' });
    await large.first().waitFor();
    expect(`the two large named in one line, got ${await large.allInnerTexts()}`, (await large.count()) === 1);
    const line = await large.first().innerText();
    expect(`the line to name both with their sizes, got ${line}`, line.includes(`${LARGE[0]} is 41 MB`) && line.includes(`${LARGE[1]} is 37 MB`));
    if (width === 1280) {
      // ── Cancel by Escape: nothing attached, nothing sent ─────────────────
      await page.keyboard.press('Escape');
      await dialog.waitFor({ state: 'detached' });
      expect(`nothing waiting after Cancel, got ${await composer.locator('.attaching-item').count()}`, (await composer.locator('.attaching-item').count()) === 0);
      expect(`nothing sent after Cancel, got ${seen.names}`, seen.names.length === 0);
      await paste(area, 23, true);
      await dialog.waitFor();
    }
    await page.screenshot({ path: `${out}/attachmany-dialog-${width}.png` });
    if (width === 390) {
      const box = await dialog.boundingBox();
      expect(`the question inside the window at 390, got ${JSON.stringify(box)}`, box.x >= 0 && box.x + box.width <= 390.5);
    }

    // ── Attach by Enter: 23 tiles at once, waiting, with progress ──────────
    await page.keyboard.press('Enter');
    await dialog.waitFor({ state: 'detached' });
    const items = composer.locator('.attaching-item');
    await items.nth(22).waitFor();
    expect(`23 tiles at once, got ${await items.count()}`, (await items.count()) === 23);
    const said = composer.locator('.attaching-said');
    await said.filter({ hasText: 'Attaching 1 of 23' }).waitFor();
    const waiting = composer.locator('.attaching-item.attaching-waiting');
    expect(`those not arrived greyed with their progress, got ${await waiting.count()} and ${await waiting.locator('progress').count()}`, (await waiting.count()) === 23 && (await waiting.locator('progress').count()) === 23);
    expect('Send not to be pressed while files are on their way', await composer.getByRole('button', { name: 'Send' }).isDisabled());
    await page.screenshot({ path: `${out}/attachmany-queue-${width}.png` });

    if (width === 1280) {
      // ── A waiting one taken out is never sent; the one going, taken out, is stopped ──
      await composer.getByRole('button', { name: 'Remove pic-23.png' }).click();
      await said.filter({ hasText: 'of 22' }).waitFor();
      expect(`the first sent first, got ${seen.names}`, seen.names[0] === 'pic-01.png');
      const stopped = page.waitForEvent('requestfailed', (request) => nameOf(request.url()) === 'pic-01.png');
      await composer.getByRole('button', { name: 'Remove pic-01.png' }).click();
      await stopped;
      seen.held.shift();
      await said.filter({ hasText: 'Attaching 1 of 21' }).waitFor();
      await release(seen);
      await said.filter({ hasText: 'Attaching 2 of 21' }).waitFor();
      await release(seen);
      await said.filter({ hasText: 'Attaching 3 of 21' }).waitFor();
      await release(seen);
      await said.filter({ hasText: 'Attaching 4 of 21' }).waitFor();
      expect(`what was sent so far, got ${seen.names}`, seen.names.join() === 'pic-01.png,pic-02.png,pic-03.png,pic-04.png,pic-05.png');
      await composer.locator('.attaching-item:not(.attaching-waiting) img').nth(2).waitFor();

      await page.screenshot({ path: `${out}/attachmany-arriving-${width}.png` });
      // ── Every tile one size, a picture inside it ──────────────────────────
      const tiles = await composer.locator('.attaching-tile').evaluateAll((all) =>
        all.map((tile) => {
          const box = tile.getBoundingClientRect();
          const picture = tile.querySelector('img')?.getBoundingClientRect();
          return { width: box.width, height: box.height, inside: !picture || (picture.left >= box.left - 0.5 && picture.right <= box.right + 0.5 && picture.top >= box.top - 0.5 && picture.bottom <= box.bottom + 0.5) };
        }),
      );
      expect(`every tile one size with its picture inside, got ${JSON.stringify(tiles.filter((one) => one.width !== tiles[0].width || one.height !== tiles[0].height || !one.inside))}`, tiles.every((one) => one.width === tiles[0].width && one.height === tiles[0].height && one.inside));

      // ── Remove all: empty, the send in flight stopped, nothing more ───────
      const inFlight = seen.names.at(-1);
      const stoppedAll = page.waitForEvent('requestfailed', (request) => nameOf(request.url()) === inFlight);
      await composer.getByRole('button', { name: 'Remove all' }).click();
      await stoppedAll;
      seen.held.length = 0;
      await strip.waitFor({ state: 'detached' });
      await page.screenshot({ path: `${out}/attachmany-removed-${width}.png` });
      expect(`no large one ever sent, nor the one taken out waiting, got ${seen.names}`, !seen.names.some((name) => LARGE.includes(name) || name === 'pic-23.png'));

      // ── Leaving the channel stops what is on its way ─────────────────────
      await paste(area, 12);
      await dialog.waitFor();
      await dialog.getByRole('button', { name: 'Attach' }).click();
      await said.filter({ hasText: 'Attaching 1 of 12' }).waitFor();
      await release(seen);
      await said.filter({ hasText: 'Attaching 2 of 12' }).waitFor();
      const before = seen.names.length;
      const left = page.waitForEvent('requestfailed', (request) => nameOf(request.url()) === 'pic-02.png');
      await page.locator('.sidebar .nav-item', { hasText: 'random' }).first().click();
      await page.getByRole('heading', { name: '# random' }).waitFor();
      await left;
      seen.held.length = 0;
      seen.holding = false;
      // Something attached in #random goes at once, and is the only send since.
      const random = page.locator('.channel > .split .composer');
      await paste(random.getByLabel('Message'), 1);
      await random.locator('.attaching-item:not(.attaching-waiting) img').waitFor();
      expect(`nothing more of #general's sent once it was left, got ${seen.names.slice(before)}`, seen.names.slice(before).join() === 'pic-01.png');
      await page.locator('.sidebar .nav-item', { hasText: 'general' }).first().click();
      await page.getByRole('heading', { name: '# general' }).waitFor();
      await composer.locator('.attaching-item').first().waitFor();
      expect(`what arrived waiting in #general and nothing more, got ${await items.count()}`, (await items.count()) === 1 && (await composer.locator('.attaching-waiting').count()) === 0);
      await composer.getByRole('button', { name: 'Remove pic-01.png' }).click();
      await strip.waitFor({ state: 'detached' });

      // ── Twelve sent go as two messages, of ten and two ───────────────────
      await paste(area, 12);
      await dialog.getByRole('button', { name: 'Attach' }).click();
      await composer.locator('.attaching-item:not(.attaching-waiting)').nth(11).waitFor();
      await area.fill('Twelve of them');
      await composer.getByRole('button', { name: 'Send' }).click();
      // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
      await page.locator('.message.sending').waitFor({ state: 'detached', timeout: 10000 });
      const mine = page.locator('.channel > .split .message .attached');
      await mine.nth(1).waitFor();
      const counts = await mine.evaluateAll((all) => all.map((one) => one.querySelectorAll('.attached-picture').length));
      expect(`two messages of ten and two, got ${JSON.stringify(counts)}`, counts.join() === '10,2');
      await strip.waitFor({ state: 'detached' });

      // ── With Never asked, twelve are attached with nothing asked ─────────
      await cli('api', 'PUT', '/api/appearance', '--body', JSON.stringify({ attaching: 'off' }));
      await page.waitForFunction(() => JSON.parse(localStorage.getItem('client.appearance') ?? '{}').attaching === 'off');
      await paste(area, 12);
      await composer.locator('.attaching-item').nth(11).waitFor();
      expect('nothing asked with the setting at Never', !(await dialog.isVisible()));
      await composer.getByRole('button', { name: 'Remove all' }).click();
      await strip.waitFor({ state: 'detached' });
    } else {
      const strip390 = await strip.boundingBox();
      expect(`the queue inside the window at 390, got ${JSON.stringify(strip390)}`, strip390.x >= 0 && strip390.x + strip390.width <= 390.5);
      const stopped = page.waitForEvent('requestfailed', (request) => ATTACHING.test(request.url()));
      await composer.getByRole('button', { name: 'Remove all' }).click();
      await stopped;
      await strip.waitFor({ state: 'detached' });
      await page.screenshot({ path: `${out}/attachmany-removed-${width}.png` });
      expect(`no large one ever sent at 390, got ${seen.names}`, !seen.names.some((name) => LARGE.includes(name)));
    }
  }
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/attachmany-failed-${nth}.png` }).catch(() => undefined);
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
console.log(`pictures are in ${out}`);
