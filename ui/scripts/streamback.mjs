// What was said while the event stream was away shows once it comes back, with no reload (card 1140; found by card 1136:
// the owner's #lifeos opened with an empty or stale list right after the daemon was started again).
//
//   DAEMON=../target/debug/factory node scripts/streamback.mjs [out-dir]
//
// The page reaches the daemon through something in front of it, which can refuse the event stream (`/api/events`)
// while everything else goes through, and stand for a daemon that is away. Ada has two channels, general and kitchen,
// each with something said in it; she opens general, then kitchen, so general is read and kept in a tab of its own.
// Twice the stream goes away under the page and comes back, and each time something is said in both channels while it
// is away, through the command line: once with the daemon still running (the connection alone cut), and once with the
// daemon stopped and started again on the same data, the stream coming back only after something was said there. Each
// time the page is the screen over it for a daemon away, then itself again, and both what is said in kitchen, which
// shows, and what is said in general, opened again from its tab, are there without the page being read again, each
// once. Pictures at 1280 and 390 wide are `streamback-*.png`.
// The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { createServer, request } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `streamback-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
/** A daemon on the check's data, and where it answers. */
const started = async () => {
  const one = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(one);
  return { one, at: new URL(await saysWhere(one)) };
};
const stopped = async (one) => {
  if (one.exitCode !== null || one.signalCode !== null) return;
  const gone = new Promise((ended) => one.on('exit', ended));
  one.kill('SIGTERM');
  await gone;
};
let daemon = await started();
const cli = (...args) => run(binary, [...args, '--url', daemon.at.origin], { cwd: repo, env, maxBuffer: 1 << 24 });

// In front of the daemon: everything goes through but the event stream while `cut`, which is refused as a daemon that
// is away refuses it; and while `away`, or there is no daemon, everything is. Each stream asked for and refused is
// counted, so that the check knows the page has tried and been refused, and each one opened is kept, to be cut. And each
// reading of a channel's messages that reached the daemon is counted, by the channel.
let cut = false;
let away = false;
let refused = 0;
let loads = 0;
const streams = new Set();
const reads = new Map();
const readsOf = (id) => reads.get(id) ?? 0;
const onward = (asked, answer) => {
  if (!daemon.at) return void asked.socket.destroy();
  const going = request({ host: daemon.at.hostname, port: daemon.at.port, path: asked.url, method: asked.method, headers: asked.headers }, (came) => {
    answer.writeHead(came.statusCode ?? 502, came.headers);
    came.pipe(answer);
  });
  going.on('error', () => answer.destroy());
  asked.pipe(going);
};
const front = createServer((asked, answer) => {
  if (asked.url?.startsWith('/api/events')) {
    if (cut || away || !daemon.at) {
      refused += 1;
      return void asked.socket.destroy();
    }
    streams.add(asked.socket);
    asked.socket.on('close', () => streams.delete(asked.socket));
  }
  // The page read whole again is its document asked for again.
  if (asked.headers['sec-fetch-dest'] === 'document') loads += 1;
  if (away) return void asked.socket.destroy();
  const read = /^\/api\/channels\/([^/?]+)\/messages\?limit=/.exec(asked.url ?? '');
  if (read && asked.method === 'GET' && daemon.at) reads.set(decodeURIComponent(read[1]), readsOf(decodeURIComponent(read[1])) + 1);
  onward(asked, answer);
});
await new Promise((listening) => front.listen(0, '127.0.0.1', listening));
const pageAt = `http://127.0.0.1:${front.address().port}`;

let failure = null;
let browser = null;
let shownPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('project', 'create', '--bare', 'Kitchen');
  await cli('channel', 'create', 'kitchen', '--project', 'kitchen');
  await cli('post', 'general', 'the quince ledger');
  await cli('post', 'kitchen', 'the kettle is on');
  await cli('channel', 'create', 'garden');
  await cli('post', 'garden', 'the beans are sown');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  shownPage = page;
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** What shows: its tab's key and what its messages say. */
  const shown = () => {
    const view = document.querySelector('.view:not([data-away])');
    const said = [...(view?.querySelectorAll('.messages [data-id]') ?? [])].map((one) => one.textContent ?? '');
    return { tab: view?.getAttribute('data-tab') ?? null, said, away: document.querySelector('.booting-again') !== null };
  };
  /** Waits, a frame at a time, for `test` in the page to be true; says `what`, and what shows, where it never is. */
  const until = async (what, test, arg) => {
    try {
      await page.waitForFunction(test, arg, { timeout: 20_000, polling: 'raf' });
    } catch (err) {
      throw new Error(`expected ${what} (${err.message.split('\n')[0]}), showing ${JSON.stringify(await page.evaluate(shown))}`);
    }
  };
  /** Channel `id` shows, and each of `has` is said in it exactly once. */
  const showing = (what, id, has) =>
    until(
      what,
      ([id, has]) => {
        const view = document.querySelector('.view:not([data-away])');
        const said = [...(view?.querySelectorAll('.messages [data-id]') ?? [])].map((one) => one.textContent ?? '');
        return view?.getAttribute('data-tab') === `channel:${id}` && has.every((one) => said.filter((line) => line.includes(one)).length === 1);
      },
      [id, has],
    );
  /** Waits in node for what the front saw to be `so`, turn by turn, and says `what` where it never comes. */
  const heard = async (what, so) => {
    const until = Date.now() + 20_000;
    while (!so()) {
      if (Date.now() > until) throw new Error(`expected ${what}`);
      await new Promise((next) => setImmediate(next));
    }
  };
  /** Waits, by what the front saw and not by a time, for the page to have asked for its stream and been refused. */
  const refusedOnce = async () => {
    const was = refused;
    await page.waitForFunction(() => document.querySelector('.booting-again') !== null, null, { timeout: 20_000, polling: 'raf' });
    // The browser asks again by itself; one refused after the page knew it was away is the page still trying.
    await heard('the page asking for its stream again and refused', () => refused > was);
  };
  const pictured = async (name) => {
    await page.mouse.move(900, 600);
    await page.screenshot({ path: `${out}/streamback-${name}-1280.png` });
    await page.setViewportSize({ width: 390, height: 844 });
    await page.screenshot({ path: `${out}/streamback-${name}-390.png` });
    await page.setViewportSize({ width: 1280, height: 860 });
  };

  await page.goto(pageAt);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const ids = await page.evaluate(async () => {
    const asked = await fetch('/api/channels', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } });
    return Object.fromEntries((await asked.json()).channels.map((one) => [one.name, one.id]));
  });
  const panel = page.getByRole('navigation', { name: 'Channels' });
  const named = (name) => panel.getByRole('button', { name: new RegExp(`^\\W*${name}$`) });
  const open = (name) => named(name).click();
  /** Shows channel `name` again from its tab. */
  const toTab = (name) => page.locator(`.panes > .tabs .tab[data-key="channel:${ids[name]}"]`).click();

  await unfoldChannels(page);
  await open('general');
  await showing('general open with what was said in it', ids.general, ['the quince ledger']);
  await open('kitchen');
  await showing('kitchen open with what was said in it', ids.kitchen, ['the kettle is on']);
  const loadsAtStart = loads;
  expect(`each channel read once as it was opened: ${JSON.stringify([...reads])}`, readsOf(ids.general) === 1 && readsOf(ids.kitchen) === 1);
  /** Waits in node for channel `id` to have been read `many` times in all, and says where it was read more. */
  const readTimes = async (what, id, many) => {
    await heard(`${what} read ${many} times, read ${readsOf(id)}`, () => readsOf(id) >= many);
    expect(`${what} read ${many} times in all, read ${readsOf(id)}`, readsOf(id) === many);
  };

  // ── The page cut off from the daemon, a channel opened meanwhile ───────
  // As the daemon is started again, or the machine is asleep: garden, opened then, could not be read, and says so.
  away = true;
  for (const socket of streams) socket.destroy();
  await refusedOnce();
  // Pressed under the screen over the page, as somebody does in the moment before it comes.
  await named('garden').evaluate((one) => one.click());
  await until('garden saying what was said there could not be read', (id) => {
    const view = document.querySelector('.view:not([data-away])');
    return view?.getAttribute('data-tab') === `channel:${id}` && view.textContent?.includes('What was said here could not be read');
  }, ids.garden);
  await cli('post', 'garden', 'the beans are up');
  await pictured('1-cutoff');
  away = false;
  await until('the page itself again once the daemon answers it', () => document.querySelector('.booting-again') === null);
  // Read once as it came back, with nothing pressed: what was said before and while it was away.
  await showing('garden with what was said there, with Try again never pressed', ids.garden, ['the beans are sown', 'the beans are up']);
  await pictured('2-read');
  await readTimes('garden, read as the stream came back', ids.garden, 1);
  await readTimes('kitchen, read as it was opened and as the stream came back', ids.kitchen, 2);
  await readTimes('general, read as it was opened and as the stream came back', ids.general, 2);

  // ── The connection cut, the daemon running on ──────────────────────────
  await toTab('kitchen');
  await showing('kitchen shown again', ids.kitchen, ['the kettle is on']);
  cut = true;
  for (const socket of streams) socket.destroy();
  await refusedOnce();
  await cli('post', 'general', 'the plum order is in');
  await cli('post', 'kitchen', 'the bread has risen');
  await pictured('3-away');
  cut = false;
  await until('the page itself again once the stream is back', () => document.querySelector('.booting-again') === null);
  await showing('kitchen with what was said while the stream was away', ids.kitchen, ['the kettle is on', 'the bread has risen']);
  await pictured('4-back');
  await toTab('general');
  await showing('general, opened again, with what was said while the stream was away', ids.general, ['the quince ledger', 'the plum order is in']);

  // ── The daemon started again on the same data ──────────────────────────
  await toTab('kitchen');
  await showing('kitchen shown again', ids.kitchen, ['the bread has risen']);
  cut = true;
  const was = daemon;
  daemon = { one: was.one, at: null };
  for (const socket of streams) socket.destroy();
  await stopped(was.one);
  await refusedOnce();
  daemon = await started();
  // At another address, where the command line's session is not: it signs in there.
  await cli('login', '--email', 'ada@example.com', '--password', 'correct horse');
  await refusedOnce();
  await cli('post', 'general', 'the figs came in a crate');
  await cli('post', 'kitchen', 'the oven is warm');
  cut = false;
  await until('the page itself again once the daemon is back', () => document.querySelector('.booting-again') === null);
  await showing('kitchen with what was said while the daemon was started again', ids.kitchen, ['the kettle is on', 'the bread has risen', 'the oven is warm']);
  await pictured('5-restarted');
  await toTab('general');
  await showing('general, opened again, with what was said while the daemon was started again', ids.general, ['the quince ledger', 'the plum order is in', 'the figs came in a crate']);
  await pictured('6-general');
  // Once for each of the three returns, and once as each was first read: never again and again.
  await readTimes('kitchen in all', ids.kitchen, 4);
  await readTimes('general in all', ids.general, 4);
  await readTimes('garden in all', ids.garden, 3);

  expect(`the page never to have been read whole again, was ${loads - loadsAtStart} times`, loads === loadsAtStart);
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  console.log(`streamback: what was said while the stream was away shows once it is back, a channel whose reading failed meanwhile read with nothing pressed, the daemon running on and started again, with no reload; each channel read once a return (${JSON.stringify(Object.fromEntries(Object.entries(ids).map(([name, id]) => [name, readsOf(id)])))})`);
} catch (err) {
  failure = err;
  if (shownPage) await shownPage.screenshot({ path: `${out}/streamback-failed.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  front.close();
  await stopped(daemon.one);
}
if (failure) {
  console.error(failure.stack ?? failure);
  process.exit(1);
}
