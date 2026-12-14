// The client reloaded where everything of it is already in the browser's cache, held to what it may take (card 1318).
// The owner asked why a reload feels slow in the desktop window and on the web: the loading screen stayed up while the
// page waited on the slowest of its first reads, and the window's engine runs the client's script at a fraction of a
// desktop browser's speed. This plays a factory of the size of one in use (`PROJECTS` projects across `WORKSPACES`
// workspaces, and `AGENTS` idle agents of those projects, since what the page reads of each agent grows with them and
// with the projects), opens the client at `PATH_AT` once so that its files are cached, and reloads it `TIMES` times at
// each speed of `RATES`, Chromium's own slowing of the page's processor (1 as the machine is; 4 near what the desktop
// window's engine gives). Of each reload, by the page's own clock from its navigation: when the side panel's rail was
// drawn, when the loading screen was gone from the page (taken away, faded or never seen), the requests that reached
// the daemon until it was and until the network was quiet (card 1320: a read made twice came after; card 1321: what the
// browser answers from its own cache, the client's parts, reaches nothing and is said apart), and when the first request
// of the API was asked, which is how long the client's script took to be read and run.
// Each, the middle of its reloads, is held to its line of `[reload]` in `build-budget.toml`, which says why it is what
// it is. The requests are held always: they are the client's and the daemon's whatever runs beside them. The times only
// where the stretch was quiet (`machine.mjs`), and said otherwise.
//
//   DAEMON=../target/debug/factory node scripts/reload.mjs [out-dir]
//
// `PROJECTS=<n>` (25), `WORKSPACES=<n>` (5), `AGENTS=<n>` (20), `RATES=1,4`, `TIMES=<n>` (5), `PATH_AT=/` the address
// reloaded. `MEASURE=1` only says what it measured; `LIST=1` also says each request before the loading screen was
// gone, of the first reload at each speed, and `LIST=all` each until the network was quiet.
import { resolve } from 'node:path';
import { between, mark, renderers } from './machine.mjs';
import { holdTo, middle, seeded, signedIn } from './seeded.mjs';

const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const PROJECTS = Number(process.env.PROJECTS ?? 25);
const WORKSPACES = Number(process.env.WORKSPACES ?? 5);
const AGENTS = Number(process.env.AGENTS ?? 20);
const RATES = (process.env.RATES ?? '1,4').split(',').filter(Boolean).map(Number);
const TIMES = Number(process.env.TIMES ?? 5);
const PATH_AT = process.env.PATH_AT ?? '/';

const { daemon, url, cli } = await seeded({ out, name: 'reload', binary, projects: PROJECTS, workspaces: WORKSPACES, agents: AGENTS });

/** Until nothing but the event stream has been on its way for a second: what the start fetched after it was drawn. */
async function settled(asked) {
  let last = asked.size;
  for (let still = 0; still < 10; ) {
    await new Promise((done) => setTimeout(done, 100));
    const busy = [...asked.values()].some((one) => one.done === null && !one.url.includes('/api/events'));
    if (busy || asked.size !== last) still = 0;
    else still += 1;
    last = asked.size;
  }
}

let failed = null;
let figures = null;
let quiet = null;
try {
  const { agents } = JSON.parse((await cli('api', 'GET', '/api/agents')).stdout);
  console.log(`${PROJECTS} projects across ${WORKSPACES} workspaces, ${agents.length} agents; reloaded at ${PATH_AT}, cached, ${TIMES} times at each of ${RATES.map((rate) => `${rate}x`).join(' and ')}`);
  const { browser, context } = await signedIn(url);
  // When the rail was drawn, and when the loading screen was gone from the page, by the page's own clock: each reload is
  // a new document, and this is run at the start of each.
  await context.addInitScript(() => {
    const seen = () => {
      const now = performance.now();
      const screen = document.getElementById('booting');
      if (screen) window.__screen = true;
      if (!window.__rail && document.querySelector('.rail')) window.__rail = now;
      if (!window.__gone && window.__screen && !screen) window.__gone = now;
    };
    new MutationObserver(seen).observe(document, { childList: true, subtree: true });
  });
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send('Network.enable');
  let asked = new Map();
  cdp.on('Network.requestWillBeSent', (one) => asked.set(one.requestId, { url: one.request.url, at: one.timestamp, done: null, document: one.type === 'Document' }));
  // Answered from the browser's own cache, which reaches nothing (card 1321: the client's parts are many small files,
  // each a request the browser answers itself on a reload).
  cdp.on('Network.requestServedFromCache', (one) => {
    const said = asked.get(one.requestId);
    if (said) said.cached = true;
  });
  cdp.on('Network.responseReceived', (one) => {
    const said = asked.get(one.requestId);
    if (said && (one.response.fromDiskCache || one.response.fromPrefetchCache)) said.cached = true;
  });
  cdp.on('Network.loadingFinished', (one) => {
    const said = asked.get(one.requestId);
    if (said) said.done = one.timestamp;
  });
  cdp.on('Network.loadingFailed', (one) => {
    const said = asked.get(one.requestId);
    if (said) said.done = one.timestamp;
  });
  // Opened once, so that what the page loads is in the browser's cache.
  await page.goto(`${url}${PATH_AT}`);
  await page.waitForFunction(() => window.__gone, null, { timeout: 120_000 });
  await settled(asked);

  /** One reload: when it was drawn and gone, the requests until then, and when the API was first asked. */
  const reload = async () => {
    asked = new Map();
    await page.reload({ waitUntil: 'commit' });
    const [rail, gone] = await (await page.waitForFunction(() => window.__gone && window.__rail && [window.__rail, window.__gone], null, { timeout: 120_000 })).jsonValue();
    await settled(asked);
    const all = [...asked.values()].filter((one) => one.url.startsWith(url)).sort((a, b) => a.at - b.at);
    // The page's clock begins at its navigation, the network's at the document's request: the same moment, near enough.
    const origin = (all.find((one) => one.document) ?? all[0]).at;
    const before = all.filter((one) => one.at <= origin + gone / 1000);
    const api = all.find((one) => new URL(one.url).pathname.startsWith('/api/'));
    const reached = (some) => some.filter((one) => !one.cached).length;
    return { rail: Math.round(rail), gone: Math.round(gone), requests: reached(before), all_requests: reached(all), cached: all.length - reached(all), first_api: api ? Math.round((api.at - origin) * 1000) : null, before, all, origin };
  };

  figures = {};
  const from = await mark([daemon.pid, ...(await renderers())]);
  for (const rate of RATES) {
    await cdp.send('Emulation.setCPUThrottlingRate', { rate });
    // Once at this speed before any is counted: the engine's own caches of the script are warm at each.
    await reload();
    const each = [];
    for (let nth = 0; nth < TIMES; nth += 1) {
      const one = await reload();
      each.push(one);
      console.log(`${rate}x #${nth + 1}: the rail drawn at ${one.rail} ms, the loading screen gone at ${one.gone} ms after ${one.requests} requests that reached the daemon (${one.all_requests} all told, ${one.cached} more the browser answered from its cache), the API first asked at ${one.first_api} ms`);
      if (process.env.LIST && nth === 0)
        for (const one_asked of process.env.LIST === 'all' ? one.all : one.before) console.log(`  ${Math.round((one_asked.at - one.origin) * 1000)} ms  ${one_asked.cached ? 'cached' : one_asked.done === null ? 'not done' : `${Math.round((one_asked.done - one_asked.at) * 1000)} ms there and back`}  ${one_asked.url.slice(url.length, url.length + 120)}`);
    }
    const of = (what) => middle(each.map((one) => one[what]));
    Object.assign(figures, {
      [`reload_${rate}x_requests`]: of('requests'),
      [`reload_${rate}x_all_requests`]: of('all_requests'),
      [`reload_${rate}x_rail_ms`]: of('rail'),
      [`reload_${rate}x_gone_ms`]: of('gone'),
      [`reload_${rate}x_first_api_ms`]: of('first_api'),
    });
  }
  quiet = between(from, await mark([daemon.pid]));
  console.log(`the machine meanwhile: ${quiet.said}`);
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
  await holdTo('reload', figures, quiet, (name) => name.endsWith('_ms'), 'a cached reload of the client');
  console.log('reload: a cached reload of the client within build-budget.toml');
}
