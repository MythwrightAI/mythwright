// The client's first load over a link like a remote one, held to what it may take (card 1296). The owner opened the
// client over a network between two machines and waited 5.8 s for 133 requests and 6.1 MB: nothing was compressed, the
// side panel read each project of every workspace two and three times before anything was drawn, and the start waited
// on every process and every page. This plays a factory of the size of one in use (`PROJECTS` projects across
// `WORKSPACES` workspaces), opens the client in a browser whose network is made a remote one (`LATENCY` ms to each
// answer, `DOWN` and `UP` kbit/s; Chromium's own emulation, with nothing cached), and counts, until the client is drawn
// (its rail, and the loading screen gone or going), the requests made, the bytes
// that came over the network for them (as sent, compressed where they were) and how long it took. Each is held to its
// line of `[firstload]` in `build-budget.toml`, which says why it is what it is. Requests and bytes are held always:
// they are the client's and the daemon's whatever runs beside them. The time is held only where the stretch was quiet
// (`machine.mjs`), and said otherwise.
//
//   DAEMON=../target/debug/factory node scripts/firstload.mjs [out-dir]
//
// `PROJECTS=<n>` (25), `WORKSPACES=<n>` (5), `LATENCY=<ms>` (50), `DOWN=<kbit/s>` (5000), `UP=<kbit/s>` (1000),
// `PATHS=/about,/` the addresses opened, each a cold load (both). `MEASURE=1` only says what it measured; `LIST=1` also
// says each request before the client was drawn, with its bytes. Each address is loaded `TIMES=<n>` times (3) and the
// middle one of each figure held.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { between, mark, renderers } from './machine.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'firstload-data');
const home = join(out, 'firstload-home');
const PROJECTS = Number(process.env.PROJECTS ?? 25);
const WORKSPACES = Number(process.env.WORKSPACES ?? 5);
const LATENCY = Number(process.env.LATENCY ?? 50);
const DOWN = Number(process.env.DOWN ?? 5000);
const UP = Number(process.env.UP ?? 1000);
const TIMES = Number(process.env.TIMES ?? 3);
const PATHS = (process.env.PATHS ?? '/about,/').split(',').filter(Boolean);

/** The figures a first load is held to: `[firstload]` of `build-budget.toml`, each a name and a number. */
async function budget() {
  const text = await readFile(join(repo, 'build-budget.toml'), 'utf8');
  const part = text.split(/^\[firstload\]\s*$/m)[1]?.split(/^\[/m)[0] ?? '';
  return Object.fromEntries([...part.matchAll(/^(\w+)\s*=\s*(\d+)\s*$/gm)].map((one) => [one[1], Number(one[2])]));
}
const middle = (values) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 64 << 20 });

/**
 * One cold load of `path` at the emulated link: each request the page made, by when it was asked, its address and the
 * bytes that came for it; when the client was drawn; and when the network was last busy.
 */
async function load(context, path) {
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send('Network.enable');
  await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });
  await cdp.send('Network.emulateNetworkConditions', { offline: false, latency: LATENCY, downloadThroughput: (DOWN * 1000) / 8, uploadThroughput: (UP * 1000) / 8 });
  const asked = new Map();
  cdp.on('Network.requestWillBeSent', (one) => asked.set(one.requestId, { url: one.request.url, at: one.timestamp, bytes: 0, done: null, encoding: '' }));
  cdp.on('Network.responseReceived', (one) => {
    const said = asked.get(one.requestId);
    if (said) said.encoding = Object.entries(one.response.headers).find(([name]) => name.toLowerCase() === 'content-encoding')?.[1] ?? '';
  });
  if (process.env.FRAMES) cdp.on('Network.eventSourceMessageReceived', (one) => console.log(`  frame ${one.eventName}: ${one.data.slice(0, 160)}`));
  cdp.on('Network.loadingFinished', (one) => {
    const said = asked.get(one.requestId);
    if (said) Object.assign(said, { bytes: one.encodedDataLength, done: one.timestamp });
  });
  // When the client was drawn: its rail, with the loading screen gone or going (`booted`), by the page's own clock.
  await page.addInitScript(() => {
    const seen = () => {
      const screen = document.getElementById('booting');
      if (window.__firstDrawn || !document.querySelector('.rail') || (screen && !screen.classList.contains('booting-going'))) return;
      window.__firstDrawn = performance.now();
    };
    new MutationObserver(seen).observe(document, { childList: true, subtree: true });
  });
  const began = Date.now();
  // The browser's clock for the requests: the first one asked is the page itself.
  await page.goto(`${url}${path}`, { waitUntil: 'commit' });
  const drawnMs = await (await page.waitForFunction(() => window.__firstDrawn, null, { timeout: 120_000 })).jsonValue();
  // Then until the network is quiet for a second: what the rest of the start fetched.
  let last = asked.size;
  for (let still = 0; still < 10; ) {
    await new Promise((done) => setTimeout(done, 100));
    const busy = [...asked.values()].some((one) => one.done === null && !one.url.includes('/api/events'));
    if (busy || asked.size !== last) still = 0;
    else still += 1;
    last = asked.size;
  }
  const navStart = await page.evaluate(() => performance.timeOrigin);
  if (process.env.SHOTS) await page.screenshot({ path: join(out, `firstload${path.replace(/\W+/g, '-')}.png`) });
  await page.close();
  const all = [...asked.values()].filter((one) => one.url.startsWith(url)).sort((a, b) => a.at - b.at);
  const origin = all[0]?.at ?? 0;
  // The page's clock begins at its navigation, the network's at the first request: the same moment, near enough.
  const drawnAt = origin + drawnMs / 1000;
  const before = all.filter((one) => one.at <= drawnAt);
  const ends = all.filter((one) => !one.url.includes('/api/events')).map((one) => one.done ?? one.at);
  return {
    path,
    requests: before.length,
    kb: Math.round(before.reduce((sum, one) => sum + one.bytes, 0) / 1024),
    ms: Math.round(drawnMs),
    all_requests: all.length,
    all_kb: Math.round(all.reduce((sum, one) => sum + one.bytes, 0) / 1024),
    finish_ms: Math.round((Math.max(...ends) - origin) * 1000),
    before,
    origin,
    tookMs: Date.now() - began,
    navStart,
  };
}

let failed = null;
let figures = null;
let quiet = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const workspaces = [];
  for (let nth = 2; nth <= WORKSPACES; nth += 1) {
    await cli('workspace', 'create', `Area ${nth}`);
    workspaces.push(`Area ${nth}`);
  }
  for (let nth = 1; nth <= PROJECTS; nth += 1) {
    const where = nth % WORKSPACES === 0 || !workspaces.length ? [] : ['--workspace', workspaces[(nth % WORKSPACES) - 1]];
    await cli('project', 'create', `Shop ${nth}`, ...where);
  }
  console.log(`${PROJECTS} projects across ${WORKSPACES} workspaces; at ${LATENCY} ms to each answer, ${DOWN} kbit/s down and ${UP} up`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' });
  // Signed in once, at the full speed of the machine: what is measured is a page opened by somebody signed in.
  const first = await context.newPage();
  await first.goto(url);
  await first.getByLabel('Email').fill('ada@example.com');
  await first.getByLabel('Password').fill('correct horse');
  await first.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await first.locator('.rail').waitFor();
  await first.close();

  const each = [];
  const from = await mark([daemon.pid, ...(await renderers())]);
  for (const path of PATHS)
    for (let nth = 0; nth < TIMES; nth += 1) {
      const one = await load(context, path);
      each.push(one);
      console.log(`${path} #${nth + 1}: drawn in ${one.ms} ms after ${one.requests} requests and ${one.kb} kB; all told ${one.all_requests} requests, ${one.all_kb} kB, the network quiet from ${one.finish_ms} ms`);
      if (process.env.LIST && nth === 0)
        for (const asked of one.before)
          console.log(`  ${Math.round((asked.at - one.origin) * 1000)} ms  ${asked.bytes} B${asked.encoding ? ` ${asked.encoding}` : ''}  ${asked.url.slice(url.length)}`);
    }
  quiet = between(from, await mark([daemon.pid]));
  console.log(`the machine meanwhile: ${quiet.said}`);
  // The most of any address, each the middle of its loads.
  const of = (what) => Math.max(...PATHS.map((path) => middle(each.filter((one) => one.path === path).map((one) => one[what]))));
  figures = { firstload_requests: of('requests'), firstload_kb: of('kb'), firstload_ms: of('ms') };
  await browser.close();
} catch (err) {
  failed = err;
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`figures: ${JSON.stringify(figures)}`);
if (!process.env.MEASURE) {
  const held = await budget();
  const missing = Object.keys(figures).filter((name) => !(name in held));
  if (missing.length) {
    console.error(`build-budget.toml says nothing of ${missing.join(', ')} under [firstload]: say what each may be, and why`);
    process.exit(1);
  }
  const overAll = Object.entries(figures).filter(([name, value]) => value > held[name]);
  // The time over its line in a busy stretch is said, and holds nothing up; in a quiet one it fails.
  const busyOver = overAll.filter(([name]) => name === 'firstload_ms' && !quiet?.quiet);
  for (const [name, value] of busyOver) console.log(`${name} ${value}, over ${held[name]}, ${quiet?.said}: said and not held`);
  const over = overAll.filter((one) => !busyOver.includes(one));
  if (over.length) {
    console.error(`over what the client's first load may take (build-budget.toml, [firstload]): ${over.map(([name, value]) => `${name} ${value}, at most ${held[name]}`).join('; ')}`);
    process.exit(1);
  }
  console.log('firstload: the client\'s first load within build-budget.toml');
}
