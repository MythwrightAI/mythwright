// A channel and a thread scrolled to their newest message stay there as it
// grows (card 1273). An agent's 👍 and ⏳ came under what it was asked, the
// message grew taller, and its foot was cut off at the list's: the reader,
// at the bottom already, had to scroll to see what had come.
//
//   DAEMON=../target/debug/factory node scripts/atfoot.mjs [out-dir]
//
// Ada and Nell in `general`, which is long enough to scroll, with a thread
// long enough to scroll in the Tools panel. At 1280 and at a phone's 390,
// Ada opens the channel and sends a message from its composer; Nell, from a
// terminal (a session of her own), puts reactions on it one at a time, and
// after each the newest message's box ends within the list's (pictures 1).
// Ada scrolls up a way and Nell reacts to a message under what she reads:
// the list has not moved, by its scroll and by the box of a message in
// sight. The same in the thread: Ada replies from its box, Nell reacts to
// the reply (pictures 2), and scrolled up, the thread does not move. Each
// box is read once the reaction is drawn and the page has laid out what
// follows from it, two frames on; nothing waits longer.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'atfoot-data');
const home = join(out, 'atfoot-home');
const hers = join(out, 'atfoot-home-nell');
await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(hers, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const said = async (who, ...words) => JSON.parse((await who('post', 'general', ...words, '--json')).stdout).id;

// Each width's reactions, one at a time: enough that at a phone's width the row of them wraps.
const REACTIONS = ['👍', '⏳', '🎉', '🚀', '👀', '❤️', '🙏', '✅'];

let failed = null;
const pages = [];
const missed = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  for (let n = 1; n <= 30; n++) await said(n % 3 ? cli : nell, `Something said in the channel, ${n}.`);
  const root = await said(cli, 'Where does the till go?');
  for (let n = 1; n <= 24; n++) await (n % 2 ? cli : nell)('post', 'general', `By the door, perhaps, reply ${n}.`, '--thread', root);
  for (let n = 31; n <= 34; n++) await said(n % 2 ? cli : nell, `Something said in the channel, ${n}.`);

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
  // What the boxes say is gathered and said at the end, so that each width's pictures are taken whatever they show.
  const held = (what, ok) => {
    if (!ok) missed.push(what);
  };
  const until = async (what, got, wanted) => {
    const ends = Date.now() + 10_000;
    let now = await got();
    while (now !== wanted && Date.now() < ends) {
      await new Promise((later) => setTimeout(later, 50));
      now = await got();
    }
    expect(`${what} to be "${wanted}", got "${now}"`, now === wanted);
  };
  /** Two frames on: the browser has laid out what the last change came to, and told whoever follows sizes. */
  const laidOut = (one) => one.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
  /** Each reaction under `where` as `<emoji> <count>`. */
  const chips = (where) =>
    where.locator('.reaction').evaluateAll((all) => all.map((one) => `${one.querySelector('.reaction-emoji').textContent} ${one.querySelector('.reaction-count').textContent}`).join(' '));
  /** Where the list's room ends, and its newest message's box. */
  const feet = (one, list) =>
    one.evaluate((selector) => {
      const box = document.querySelector(selector);
      const last = [...box.querySelectorAll(':scope > .message')].at(-1);
      const room = box.getBoundingClientRect().top + box.clientTop + box.clientHeight;
      return { room, last: last.getBoundingClientRect().bottom, id: last.dataset.id, top: box.scrollTop, gap: box.scrollHeight - box.scrollTop - box.clientHeight };
    }, list);
  const signIn = async (one, email, tap) => {
    await one.goto(url);
    await one.getByLabel('Email').fill(email);
    await one.getByLabel('Password').fill('correct horse');
    const button = one.getByRole('button', { name: 'Sign in', exact: true }).last();
    await (tap ? button.tap() : button.click());
  };

  /**
   * Nell's reactions put on `message` one at a time from her terminal; after each, drawn, the newest message of `list`
   * ends within its room. Pictured after the first, where it was cut off.
   */
  const reactedAtFoot = async (one, list, message, where, picture) => {
    const wanted = [];
    for (const [at, emoji] of REACTIONS.entries()) {
      await nell('react', message, emoji);
      wanted.push(`${emoji} 1`);
      await until(`Nell's ${emoji} under the newest message ${where}`, () => chips(one.locator(`${list} > .message[data-id="${message}"]`)), wanted.join(' '));
      await laidOut(one);
      const now = await feet(one, list);
      if (at === 0) await one.screenshot({ path: picture });
      held(`${where}: the newest message to end within the list after Nell's ${emoji}, its foot at ${now.last} and the list's room at ${now.room}`, now.id === message && now.last <= now.room + 0.5);
    }
  };

  /** Scrolled up by `by`, a reaction on `message` (out of sight under what is read) moves nothing. */
  const leftWhereRead = async (one, list, message, where) => {
    await one.locator(list).evaluate((box, by) => box.scrollBy(0, -by), 360);
    await laidOut(one);
    const was = await one.locator(list).evaluate((box) => {
      const room = box.getBoundingClientRect();
      const read = [...box.querySelectorAll(':scope > .message')].find((m) => m.getBoundingClientRect().top >= room.top);
      return { top: box.scrollTop, gap: box.scrollHeight - box.scrollTop - box.clientHeight, read: read.dataset.id, at: read.getBoundingClientRect().top };
    });
    expect(`${where}: scrolled up from its foot, got ${was.gap}px from it`, was.gap > 100);
    await nell('react', message, '👀');
    await until(`Nell's 👀 under a message out of sight ${where}`, () => chips(one.locator(`${list} > .message[data-id="${message}"]`)), '👀 1');
    await laidOut(one);
    const now = await one.locator(list).evaluate((box, read) => ({ top: box.scrollTop, at: box.querySelector(`:scope > [data-id="${read}"]`).getBoundingClientRect().top }), was.read);
    held(`${where}: scrolled up, the list not to move as a reaction comes under what is read, was ${was.top} (a message at ${was.at}), now ${now.top} (at ${now.at})`, Math.abs(now.top - was.top) <= 1 && Math.abs(now.at - was.at) <= 1);
  };

  for (const [width, height, phone] of [
    [1280, 860, false],
    [390, 844, true],
  ]) {
    const context = await browser.newContext({ viewport: { width, height }, ...(phone ? { isMobile: true, hasTouch: true, deviceScaleFactor: 2 } : {}), colorScheme: process.env.SCHEME ?? 'dark' });
    const ada = await context.newPage();
    pages.push(ada);
    ada.setDefaultTimeout(20_000);
    ada.on('pageerror', (err) => problems.push(`ada at ${width}: ${err.message}`));
    const press = (locator) => (phone ? locator.tap() : locator.click());
    await signIn(ada, 'ada@example.com', phone);
    await ada.locator('.rail').waitFor({ state: 'attached' });
    if (phone) {
      await ada.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(ada);
    }
    const rail = ada.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await press(rail);
    await unfoldChannels(ada);
    const row = ada
      .getByRole('navigation', { name: 'Channels' })
      .locator('.grouped-channel', { has: ada.locator('.nav-item .truncate', { hasText: /^general$/ }) });
    await press(row.locator('.nav-item').first());
    if (phone) await sideSettled(ada);

    // ── The channel ──
    const list = '.channel > .split > .messages';
    await ada.locator(list).locator('.message', { hasText: 'Something said in the channel, 34.' }).waitFor();
    // What comes before Ada's message has no reactions yet, for one to come under it while she reads higher up.
    await said(nell, `Nell at ${width}: the groceries are in.`);
    await ada.locator(`${list} > .message`, { hasText: `Nell at ${width}: the groceries are in.` }).waitFor();
    const words = `Ada at ${width}: can you mark that as done?`;
    const composer = ada.locator('.channel > .split .composer');
    const box = composer.getByRole('textbox', { name: 'Message' });
    await press(box);
    await box.fill(words);
    // On a phone Enter is a new line, and Send sends.
    await press(composer.getByRole('button', { name: 'Send', exact: true }));
    const mine = ada.locator(`${list} > .message`, { hasText: words });
    await mine.waitFor();
    await laidOut(ada);
    const sent = await mine.getAttribute('data-id');
    const before = await feet(ada, list);
    expect(`at ${width}, the channel at its foot with what Ada sent, ${before.gap}px from it`, before.id === sent && before.gap <= 1);
    await reactedAtFoot(ada, list, sent, `in the channel at ${width}`, `${out}/atfoot-1-channel-${width}.png`);
    const previous = await ada.locator(`${list} > .message`).nth(-2).getAttribute('data-id');
    await leftWhereRead(ada, list, previous, `in the channel at ${width}`);

    // ── The thread ──
    const asked = ada.locator(`${list} > .message`, { hasText: 'Where does the till go?' });
    if (phone) await asked.locator('.body').tap();
    else await asked.hover();
    await press(asked.getByRole('button', { name: /repl/ }).first());
    const thread = '.thread .messages';
    await ada.locator(thread).locator('.message', { hasText: 'By the door, perhaps, reply 24.' }).waitFor();
    await toolsAtRest(ada).waitFor();
    await nell('post', 'general', `Nell at ${width}: or by the window?`, '--thread', root);
    await ada.locator(`${thread} > .message`, { hasText: `Nell at ${width}: or by the window?` }).waitFor();
    const reply = `Ada at ${width}: by the window, then.`;
    const replyBox = ada.locator('.thread').getByRole('textbox', { name: 'Reply' });
    await press(replyBox);
    await replyBox.fill(reply);
    await press(ada.locator('.thread .composer').getByRole('button', { name: 'Send', exact: true }));
    const replied = ada.locator(`${thread} > .message`, { hasText: reply });
    await replied.waitFor();
    await laidOut(ada);
    const answer = await replied.getAttribute('data-id');
    const atThread = await feet(ada, thread);
    expect(`at ${width}, the thread at its foot with Ada's reply, ${atThread.gap}px from it`, atThread.id === answer && atThread.gap <= 1);
    await reactedAtFoot(ada, thread, answer, `in the thread at ${width}`, `${out}/atfoot-2-thread-${width}.png`);
    const earlier = await ada.locator(`${thread} > .message`).nth(-2).getAttribute('data-id');
    await leftWhereRead(ada, thread, earlier, `in the thread at ${width}`);
    await context.close();
  }

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (missed.length) throw new Error(`expected:\n${missed.join('\n')}`);
  console.log('atfoot: a channel and a thread at their foot stayed there as reactions came, at 1280 and 390, and scrolled up did not move');
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/atfoot-failed-${index}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
