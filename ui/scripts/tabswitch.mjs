// A tab shown again in the desktop window shows what it showed at once, never a loader (card 961; decision 0007).
//
//   DAEMON=../target/debug/factory node scripts/tabswitch.mjs [out-dir]
//
// Ada's window (`window.desktop`) holds thirty tabs: twenty-eight large pages (twelve sections each, lists and to-dos),
// a channel and Start. Held here, by what the page shows in each frame and by the boxes:
//
//   - a tab of the last few shown, pressed, is drawn in the frame of the press: its view there (not away), its words
//     drawn, and nothing that says it is reading or waiting in that frame or the frames after;
//   - it is scrolled where it was left;
//   - an older tab draws what it kept in its first frame: words, and no "Reading";
//   - a tab away does nothing: a page retitled while it is away keeps its old title in its hidden view, and says the
//     new one as it shows; and a page shown away says it is gone from its room's people;
//   - every tab pressed in turn, twice, leaves no more elements after the second round than after the first, and no
//     more than the hidden set may draw (`AWAKE_NODES`) with what shows, after the browser's own collecting; the
//     heap under 60 MB.
//
// Pictures are `tabswitch-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { AWAKE_NODES, KEPT_AWAKE } from '../src/awake.ts';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tabswitch-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const PAGES = 28;
/** What the window draws beside the hidden set: the view showing, the side panel, the rows of tabs. */
const SHOWN_NODES = 12_000;
const HEAP_MB = 60;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

/** A large page: twelve sections of ten paragraphs, each with a list and two things to do. */
const body = (n) => {
  const parts = [];
  for (let s = 1; s <= 12; s += 1) {
    parts.push(`## Part ${s} of page ${n}`);
    for (let p = 0; p < 10; p += 1) parts.push(`A ledger of quinces is kept by the season, each crate weighed as it comes in and again as it goes out, so that what was lost between the two is known by the week (${n}.${s}.${p}).`);
    parts.push('- [ ] Weigh the crates\n- [x] Write the week down\n- One more line of a list');
  }
  return `${parts.join('\n\n')}\n`;
};

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop');
  const pages = [];
  for (let n = 1; n <= PAGES; n += 1) pages.push(JSON.parse((await cli('page', 'make', '--discussion', `Big page ${String(n).padStart(2, '0')}`, '--body', body(n), '--json')).stdout).id);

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
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  // Framed as the desktop window frames it: its own tabs (`inplace.ts`).
  await page.addInitScript(() => {
    window.ipc = { postMessage: () => undefined };
    window.desktop = { frame: 'page' };
  });
  // `THROTTLE=<n>`: the browser that many times slower, as the desktop window's engine is slower than Chromium (card 955).
  if (Number(process.env.THROTTLE ?? 1) > 1) {
    const slow = await page.context().newCDPSession(page);
    await slow.send('Emulation.setCPUThrottlingRate', { rate: Number(process.env.THROTTLE) });
  }
  /** How long each press took to its first frame, by kind: said at the end, a figure to compare builds by. */
  const took = { recent: [], older: [] };
  // What a page says of who is in its room, as it is said.
  const told = [];
  page.on('request', (asked) => {
    if (asked.method() === 'POST' && asked.url().includes('/live/here')) told.push({ url: decodeURIComponent(asked.url()), body: asked.postData() ?? '' });
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes > .tabs .tab').first().waitFor();
  // Thirty tabs: each page and the channel opened at its address, as the window opens what it is given.
  for (const address of [...pages.map((id) => `/topic/${encodeURIComponent(id)}`), '/channels/shop']) {
    await page.goto(`${url}${address}`);
    await page.locator('.view:not([data-away])').first().waitFor();
  }
  const keys = await page.locator('.panes > .tabs .tab').evaluateAll((all) => all.map((one) => one.dataset.key));
  expect(`thirty tabs open, got ${keys.length}`, keys.length === PAGES + 2);
  const topics = keys.filter((key) => key.startsWith('topic:'));

  /**
   * Presses the tab of `key`, and says of each frame from the one it is pressed in, for `frames` of them: whether its
   * view shows, how many elements it draws, and anything in it that says it is reading or waiting.
   */
  const press = (key, frames = 8) =>
    page.evaluate(
      ({ key, frames }) =>
        new Promise((done) => {
          const seen = [];
          const pressed = performance.now();
          const look = () => {
            const view = document.querySelector(`.view[data-tab="${CSS.escape(key)}"]`);
            const waits = view ? [...view.querySelectorAll('[aria-busy="true"], .empty')].filter((one) => one.matches('[aria-busy="true"]') || /^(Reading|Loading)/.test(one.textContent.trim())).map((one) => one.textContent.trim().slice(0, 40) || one.className) : [];
            seen.push({ shown: Boolean(view && !view.hasAttribute('data-away')), words: view ? view.querySelectorAll('.topic-post p').length : 0, waits, at: performance.now() - pressed });
            if (seen.length >= frames) done(seen);
            else requestAnimationFrame(look);
          };
          document.querySelector(`.panes > .tabs .tab[data-key="${CSS.escape(key)}"]`).click();
          // The frame of the press: asked before it is painted.
          requestAnimationFrame(look);
        }),
      { key, frames },
    );
  const settled = (key) => page.waitForFunction((key) => document.querySelector(`.view[data-tab="${CSS.escape(key)}"]:not([data-away]) .topic-post .ProseMirror[contenteditable]`) !== null, key);

  // ── The last few shown, pressed again: in the frame of the press, with nothing waiting ──
  const recent = topics.slice(-KEPT_AWAKE);
  for (const key of recent) {
    await press(key);
    await settled(key);
  }
  for (const key of [...recent, ...recent]) {
    const frames = await press(key);
    took.recent.push(frames[0].at);
    expect(`${key}, among the last ${KEPT_AWAKE} shown, drawn in the frame of its press, got ${JSON.stringify(frames[0])}`, frames[0].shown && frames[0].words > 100);
    const waiting = frames.find((one) => one.waits.length > 0);
    expect(`${key} to say nothing of reading or waiting in any frame, got ${JSON.stringify(waiting?.waits)}`, waiting === undefined);
  }
  await page.screenshot({ path: `${out}/tabswitch-1-recent.png` });

  // ── Where it was scrolled, as it was left ──
  const [first, second] = recent;
  await press(first);
  const scroller = `.view[data-tab="${first}"]`;
  await page.evaluate((scroller) => document.querySelector(scroller).scrollTo(0, 2400), scroller);
  const left = await page.evaluate((scroller) => document.querySelector(scroller).scrollTop, scroller);
  await press(second);
  const back = await press(first, 2);
  const again = await page.evaluate((scroller) => document.querySelector(scroller).scrollTop, scroller);
  expect(`the page scrolled where it was left, ${left} px, got ${again} px`, left > 1000 && Math.abs(again - left) <= 1 && back[0].shown);

  // ── A tab away does nothing: retitled while away, it says its old title until it shows ──
  await press(second);
  const away = first.slice('topic:'.length);
  told.length = 0;
  await press(recent[2]);
  await cli('record', 'set', away, 'title=Retitled while away');
  await page.locator('.view:not([data-away]) .topic-page').first().waitFor();
  // The retitle heard by the window: the tab's own title in the row says it.
  await page.waitForFunction((key) => document.querySelector(`.panes > .tabs .tab[data-key="${CSS.escape(key)}"]`)?.textContent?.includes('Retitled while away'), first);
  const hiddenTitle = await page.evaluate((key) => document.querySelector(`.view[data-tab="${CSS.escape(key)}"][data-away] .topic-path-part.is-end`)?.textContent ?? null, first);
  expect(`the page away to keep its old title while away, got ${JSON.stringify(hiddenTitle)}`, hiddenTitle !== null && !hiddenTitle.includes('Retitled'));
  await press(first);
  await page.waitForFunction((key) => document.querySelector(`.view[data-tab="${CSS.escape(key)}"]:not([data-away]) .topic-path-part.is-end`)?.textContent?.includes('Retitled while away'), first);
  // ── And says it is gone from its room's people while away ──
  expect(`the page left to say it is gone from its room, got ${JSON.stringify(told)}`, told.some((one) => one.url.includes(recent[1].slice('topic:'.length)) && one.body.includes('"gone":true')));

  // ── An older tab draws what it kept in its first frame ──
  const older = topics[0];
  await press(older);
  await settled(older);
  for (const key of topics.slice(1, KEPT_AWAKE + 2)) {
    await press(key);
    await settled(key);
  }
  const old = await press(older);
  took.older.push(old[0].at);
  expect(`an older tab drawn from what it kept in its first frame, got ${JSON.stringify(old[0])}`, old[0].shown && old[0].words > 100);
  const reading = old.find((one) => one.waits.some((said) => /Reading/.test(said)));
  expect(`an older tab to say nothing of reading, got ${JSON.stringify(reading?.waits)}`, reading === undefined);
  await page.screenshot({ path: `${out}/tabswitch-2-older.png` });

  // ── Every tab pressed in turn, twice: nothing grows, and what stays is held to a figure ──
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Performance.enable');
  const measured = async () => {
    await page.waitForTimeout(300);
    await cdp.send('HeapProfiler.collectGarbage');
    const { metrics } = await cdp.send('Performance.getMetrics');
    const of = Object.fromEntries(metrics.map((one) => [one.name, one.value]));
    return { nodes: of.Nodes, heap: of.JSHeapUsedSize / 1e6 };
  };
  const round = async () => {
    for (const key of keys) {
      await press(key, 2);
      if (key.startsWith('topic:')) await settled(key);
    }
    return measured();
  };
  const once = await round();
  const twice = await round();
  console.log(`after one round ${JSON.stringify(once)}, after two ${JSON.stringify(twice)}`);
  const median = (all) => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];
  console.log(`press to its first frame${process.env.THROTTLE ? ` at ${process.env.THROTTLE}× slower` : ''}: one of the last ${KEPT_AWAKE}, median ${median(took.recent).toFixed(1)} ms, most ${Math.max(...took.recent).toFixed(1)} ms; an older one ${took.older.map((one) => one.toFixed(1)).join(', ')} ms`);
  expect(`no more elements after the second round than after the first, got ${once.nodes} then ${twice.nodes}`, twice.nodes <= once.nodes * 1.02);
  expect(`the elements no more than the hidden set may draw with what shows, ${AWAKE_NODES + SHOWN_NODES}, got ${twice.nodes}`, twice.nodes <= AWAKE_NODES + SHOWN_NODES);
  expect(`the heap under ${HEAP_MB} MB, got ${twice.heap.toFixed(1)} MB`, twice.heap < HEAP_MB);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a tab of the last few shown drawn in the frame of its press with nothing waiting, scrolled as it was, doing nothing while away; an older one drawn from what it kept; nothing growing; pictures are in ${out}`);
