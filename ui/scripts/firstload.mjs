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
// `PATHS=/about,/` the addresses opened, each a cold load (both); `QUIET_WITHIN=<s>` how long the network may take to
// fall quiet after the client is drawn (60). `MEASURE=1` only says what it measured; `LIST=1` also
// says each request before the client was drawn, with its bytes. Each address is loaded `TIMES=<n>` times (3) and the
// middle one of each figure held. Its factory and its signed-in browser are `seeded.mjs`, which `reload.mjs` shares.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// the client's first load over a remote link (card 1296): a factory of 25 projects across five workspaces, the client
// opened cold at `/about` and at `/` in a browser whose network is made a remote one (Chromium's emulation:
// `LATENCY=` 50 ms to each answer, `DOWN=` 5000 and `UP=` 1000 kbit/s), three times each: the requests made, the kB
// that came over the network for them as sent (gzipped where they were) and the ms until the client was drawn (its
// rail, the loading screen going), the middle of each held to `[firstload]` of `build-budget.toml`; the time only
// where the machine was quiet. `LIST=1` says each request before it was drawn with its bytes and encoding, `FRAMES=1`
// what the event stream said meanwhile, `SHOTS=1` keeps a picture of each address, `MEASURE=1` only says what it
// measured. Walked alone, as the resting-rate ones are.
import { join, resolve } from 'node:path';
import { between, mark, renderers } from './machine.mjs';
import { holdTo, middle, seeded, signedIn } from './seeded.mjs';

const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const PROJECTS = Number(process.env.PROJECTS ?? 25);
const WORKSPACES = Number(process.env.WORKSPACES ?? 5);
const LATENCY = Number(process.env.LATENCY ?? 50);
const DOWN = Number(process.env.DOWN ?? 5000);
const UP = Number(process.env.UP ?? 1000);
const TIMES = Number(process.env.TIMES ?? 3);
const PATHS = (process.env.PATHS ?? '/about,/').split(',').filter(Boolean);
const QUIET_WITHIN = Number(process.env.QUIET_WITHIN ?? 60);

const { daemon, url } = await seeded({ out, name: 'firstload', binary, projects: PROJECTS, workspaces: WORKSPACES });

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
  // A request the page gave up on (a read made stale, a stream closed as the page goes) is over too: it is never finished,
  // and waiting for it to be was a wait without end (card 1380).
  cdp.on('Network.loadingFailed', (one) => {
    const said = asked.get(one.requestId);
    if (said) Object.assign(said, { done: one.timestamp, failed: one.errorText || 'failed' });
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
  // Then until the network is quiet for a second: what the rest of the start fetched. Held to `QUIET_WITHIN` seconds
  // (60), and failing with what was still on its way where it never is.
  let last = asked.size;
  const quietBy = Date.now() + QUIET_WITHIN * 1000;
  for (let still = 0; still < 10; ) {
    await new Promise((done) => setTimeout(done, 100));
    const busy = [...asked.values()].filter((one) => one.done === null && !one.url.includes('/api/events'));
    if (busy.length > 0 || asked.size !== last) still = 0;
    else still += 1;
    last = asked.size;
    if (Date.now() > quietBy)
      throw new Error(`expected the network quiet within ${QUIET_WITHIN} s of ${path}, still on its way: ${busy.map((one) => one.url.slice(url.length)).join(', ') || `none, but ${asked.size} asked and more each moment`}`);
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
  console.log(`${PROJECTS} projects across ${WORKSPACES} workspaces; at ${LATENCY} ms to each answer, ${DOWN} kbit/s down and ${UP} up`);
  const { browser, context } = await signedIn(url);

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
  await holdTo('firstload', figures, quiet, (name) => name === 'firstload_ms', "the client's first load");
  console.log('firstload: the client\'s first load within build-budget.toml');
}
