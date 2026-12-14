// What waits to go sits just over the box, and who is typing is the next line of what was said (card 1176), by boxes.
//
//   DAEMON=../target/debug/factory node scripts/composerstrip.mjs [out-dir]
//
// Ada and Nell are in `general`, which holds a dozen messages and a thread. At 1280, and at a phone's 390 by touch:
// a picture pasted into the box waits as a small square in the strip between what was said and the box, its box wholly
// above the composer's top edge (where its tools and what is written begin) and nowhere among what was said. Nell
// typing is said in the list, its box under the last message's box and in sight with the list at its end, and not in
// the strip. Nothing jumps: as the picture comes and goes the box stays where it was and the list, made shorter, at its
// end, its last message whole; as Nell begins and stops the last message and the box stay where they were. At 1280 the same in a thread beside the channel: its
// picture over its box, Nell's typing under its last reply. The thread is shorter than its panel, so its box is just
// under its last reply and the strip comes between them: there the box moves down by the strip, and its replies stay.
// Pictures: composerstrip-1280.png, composerstrip-390.png, composerstrip-thread-1280.png. The environment variables
// are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { DOT, paste } from './attaching.mjs';
import { sideSettled, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'composerstrip-data');
const home = join(out, 'composerstrip-home');
const hers = join(out, 'composerstrip-home-nell');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
// Nell writing, as her page says it while there is something in her box: again every two seconds until she stops.
let writingNow = null;
const stops = () => {
  clearInterval(writingNow);
  writingNow = null;
};

let failed = null;
let browser = null;
try {
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'add', 'general', 'Nell');
  for (let nth = 1; nth <= 12; nth++) await cli('post', 'general', `Message number ${nth}: what we said about the shop.`);
  const read = JSON.parse((await cli('read', 'general', '--json')).stdout);
  const root = read.messages.find((one) => one.body.startsWith('Message number 12')).id;
  await cli('post', 'general', '--thread', root, 'A first reply in the thread.');
  await cli('post', 'general', '--thread', root, 'A second reply in the thread.');
  const listed = JSON.parse((await cli('channel', 'list', '--json')).stdout);
  const id = (listed.channels ?? listed).find((one) => one.name === 'general').id;
  const writes = (thread = null) => {
    stops();
    const say = () => nell('api', 'POST', `/api/channels/${id}/typing`, '--body', JSON.stringify(thread ? { thread } : {})).catch(() => undefined);
    void say();
    writingNow = setInterval(say, 2000);
  };

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];

  /**
   * Where things are in `scope` (the channel's own part, or the thread): the composer's top edge (the first of its
   * tools and what is written), the box one writes in, the squares waiting and the strip they are in, the line of who
   * is typing and what holds it, the list and its last message, and whether the list is at its end.
   */
  const placed = (page, scope) =>
    page.evaluate((scope) => {
      const at = (one) => {
        if (!one) return null;
        const box = one.getBoundingClientRect();
        return { x: box.left, y: box.top, right: box.right, bottom: box.bottom, height: box.height };
      };
      const area = document.querySelector(`${scope} .composer-box textarea`);
      const foot = document.querySelector(`${scope} .composer-box .composer-foot`);
      const list = document.querySelector(`${scope} .messages`);
      const said = [...list.querySelectorAll(':scope > .message')];
      const line = document.querySelector(`${scope} .typing-line`);
      const tiles = [...document.querySelectorAll(`${scope} .composer .attaching-tile`)].map(at);
      return {
        top: Math.min(at(area).y, at(foot).y),
        written: at(area),
        strip: at(document.querySelector(`${scope} .composer-strip`)),
        tiles,
        line: at(line),
        lineSays: line?.textContent.trim() ?? null,
        lineIn: line ? (list.contains(line) ? 'list' : line.closest('.composer-strip') ? 'strip' : line.closest('.composer') ? 'composer' : 'elsewhere') : null,
        list: at(list),
        last: at(said.at(-1)),
        atEnd: list.scrollHeight - list.scrollTop - list.clientHeight < 2,
      };
    }, scope);
  const near = (a, b) => Math.abs(a - b) <= 0.5;

  /** The steps of the card in `scope`, in the box `box` (a locator), `what` saying where. */
  const steps = async (page, scope, box, thread, what) => {
    const quiet = await placed(page, scope);
    expect(`${what}: nobody to be said to be typing yet, got "${quiet.lineSays}"`, quiet.lineSays === '');
    expect(`${what}: the line's room to be in the list, under the last message, got ${quiet.lineIn}`, quiet.lineIn === 'list' && quiet.line.y >= quiet.last.bottom - 0.5);
    expect(`${what}: the list to be at its end`, quiet.atEnd);

    // A picture pasted waits just over the composer.
    await paste(box, { files: [{ name: 'image.png', type: 'image/png', base64: DOT }] });
    await page.locator(`${scope} .composer .attaching-picture`).waitFor();
    const waiting = await placed(page, scope);
    const tile = waiting.tiles[0];
    expect(`${what}: the square waiting to be above the composer's top edge, got ${JSON.stringify(tile)} over ${waiting.top}`, !!tile && tile.bottom <= waiting.top + 0.5);
    expect(`${what}: the square to be under what was said, got ${JSON.stringify(tile)} under ${JSON.stringify(waiting.list)}`, tile.y >= waiting.list.bottom - 0.5);
    // Under the channel the box keeps its place and the list, made shorter, its end. A thread shorter than its panel has
    // its box just under its last reply, which the strip comes between: there what was said keeps its place.
    if (thread) expect(`${what}: the last reply to keep its place as the picture came, was at ${quiet.last.y}, is at ${waiting.last.y}`, near(quiet.last.y, waiting.last.y));
    expect(`${what}: what is written to be as tall as it was, was ${quiet.written.height}, is ${waiting.written.height}`, near(quiet.written.height, waiting.written.height));
    if (!thread) expect(`${what}: the box not to move as the picture came, was ${JSON.stringify(quiet.written)}, is ${JSON.stringify(waiting.written)}`, near(quiet.written.y, waiting.written.y));
    expect(`${what}: the list to stay at its end, its last message whole, as the picture came`, waiting.atEnd && waiting.last.bottom <= waiting.list.bottom + 0.5);

    // Nell typing is the next line of what was said, not in the strip.
    writes(thread);
    await page.waitForFunction((scope) => /is typing/.test(document.querySelector(`${scope} .typing-line`)?.textContent ?? ''), scope, { timeout: 20000 });
    const typing = await placed(page, scope);
    expect(`${what}: the line to say who is typing, got "${typing.lineSays}"`, typing.lineSays === 'Nell is typing…');
    expect(`${what}: who is typing to be in the list and not in the strip, got ${typing.lineIn}`, typing.lineIn === 'list');
    expect(`${what}: who is typing to be under the last message, got ${JSON.stringify(typing.line)} under ${JSON.stringify(typing.last)}`, typing.line.y >= typing.last.bottom - 0.5);
    expect(`${what}: who is typing to be in sight, got ${JSON.stringify(typing.line)} in ${JSON.stringify(typing.list)}`, typing.line.bottom <= typing.list.bottom + 0.5 && typing.line.y >= typing.list.y - 0.5);
    expect(`${what}: who is typing to be clear of the strip, got ${JSON.stringify(typing.line)} over ${JSON.stringify(typing.strip)}`, typing.line.bottom <= typing.strip.y + 0.5);
    expect(
      `${what}: nothing to jump as Nell began: the last message was at ${waiting.last.y}, is at ${typing.last.y}; the box was at ${waiting.written.y}, is at ${typing.written.y}`,
      near(waiting.last.y, typing.last.y) && near(waiting.written.y, typing.written.y) && typing.atEnd,
    );
    await page.screenshot({ path: `${out}/composerstrip-${what}.png` });

    // The picture taken off: the box stays, the list keeps its end.
    await page.locator(`${scope} .composer`).getByRole('button', { name: /^Remove pasted-/ }).click();
    await page.locator(`${scope} .composer .attaching`).waitFor({ state: 'detached' });
    const off = await placed(page, scope);
    if (thread) expect(`${what}: the last reply to keep its place as the picture went, was at ${typing.last.y}, is at ${off.last.y}`, near(typing.last.y, off.last.y));
    if (!thread) expect(`${what}: the box not to move as the picture went, was ${typing.written.y}, is ${off.written.y}`, near(typing.written.y, off.written.y));
    expect(`${what}: the list to stay at its end as the picture went`, off.atEnd && off.last.bottom <= off.list.bottom + 0.5);

    // Nell stopped: forgotten a moment after, and nothing moves.
    stops();
    await page.waitForFunction((scope) => (document.querySelector(`${scope} .typing-line`)?.textContent ?? '').trim() === '', scope, { timeout: 20000 });
    const after = await placed(page, scope);
    expect(`${what}: nothing to jump as Nell stopped: the last message was at ${off.last.y}, is at ${after.last.y}`, near(off.last.y, after.last.y) && near(off.written.y, after.written.y) && after.atEnd);
  };

  const opened = async (how, phone) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    if (phone) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
      await page.locator('.sidebar .nav-item', { hasText: 'general' }).first().tap();
      const away = page.getByRole('button', { name: 'Collapse the side panel', exact: true });
      if ((await away.count()) > 0) await away.first().tap();
      await page.locator('.shell > .sidebar').waitFor({ state: 'detached' });
      await sideSettled(page);
    } else {
      const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
      if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
      await page.locator('.sidebar .nav-item', { hasText: 'general' }).first().click();
    }
    await page.getByRole('heading', { name: '# general' }).waitFor();
    await page.locator('.channel > .split .messages .message', { hasText: 'Message number 12' }).waitFor();
    return page;
  };

  // ── At a desk: the channel, then a thread beside it ─────────────────────────────
  const desk = await opened({ viewport: { width: 1280, height: 800 } }, false);
  await steps(desk, '.channel > .split', desk.getByLabel('Message'), null, '1280');
  await desk.locator('.channel > .split .message', { hasText: 'Message number 12' }).getByRole('button', { name: /repl/ }).first().click();
  await toolsAtRest(desk).waitFor();
  await desk.locator('.thread .messages .message', { hasText: 'A second reply' }).waitFor();
  await steps(desk, '.thread', desk.locator('.thread').getByLabel('Reply'), root, 'thread-1280');
  await desk.context().close();

  // ── On a phone ───────────────────────────────────────────────────────────────────
  const phone = await opened({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, true);
  await steps(phone, '.channel > .split', phone.getByLabel('Message'), null, '390');
  await phone.context().close();

  expect(`no errors on the page, got ${problems.join('; ')}`, problems.length === 0);
  console.log(`composerstrip: what waits sits over the box, who is typing under the last message, nothing jumps (${out})`);
} catch (error) {
  failed = error;
} finally {
  stops();
  await browser?.close().catch(() => undefined);
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
