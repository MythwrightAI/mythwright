// A board of a thousand cards, eight hundred of them in Done, while ten
// changes a second come to its cards through the API: what a press on a
// card takes until its drawer is drawn, what the frames are while nothing
// is touched and while a card is carried across the board, and how often
// the whole board is read meanwhile. Each is said, and held to a budget:
// a press on a card to its drawer within `CLICK` ms in the middle and
// twice that at its slowest (the first, which reads the form's code,
// three times), no frame over `FRAME` ms and
// few over 50 ms, the board never read whole for a change of one card.
// Then what keeps it so: Done shows its newest cards and Show more at its
// foot, its head counting every card; Show more reads the next window and
// what is drawn of a column is what is in sight; a card moved into Done
// from elsewhere is drawn at its place; a card changed where it is not
// loaded is left alone; a card dragged onto Done lands there; and the
// board's search finds a card of Done that was never loaded. And Done,
// scrolled quickly down and back up a third of its height a frame, at
// this machine's pace and eight times slower, has every card in sight
// drawn at every frame: its title laid out, and no stretch of the list in
// sight without its card.
//
// What it keeps is bounded however long it runs: frame times in a buffer
// that does not grow, at most twenty changes on their way at once, the
// whole board's readings counted in the page and no object kept for any
// request, no picture kept but on disk; its own process and the page's
// script are each held under 2 GB, and it says the peak each process
// under it came to.
//
//   DAEMON=../target/debug/factory node scripts/boardspeed.mjs [out-dir]
//
// `CARDS=<n>` and `DONE=<n>` say how many cards there are and how many of
// them are in Done (a thousand and eight hundred); `RATE=<n>` how many
// changes a second (ten). The browser goes four times slower than it
// would here, as on a slower machine (`THROTTLE=<n>`, 1 for its own
// pace). `MEASURE=1` only says what it measures, for a build from
// before a change (`DAEMON=` that program, `UI=<folder>` its client);
// `PROFILE=<file>` keeps what the browser spent on the carry, as a
// profile of the browser's. The other environment variables are those
// of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a board of a thousand cards, eight hundred in Done, with ten changes of its
// cards a second coming through the API, the browser four times slower: a press
// on a card to its drawer within 100 ms (the first, which reads the form's
// code, 200), no frame over 100 ms and at most two over 50 at rest and while a
// card is carried onto Done, and the board never read whole for a change of one
// card; then Done counting every card with its newest fifty shown and Show more
// at its foot, Show more reading the next fifty with only what is in sight
// drawn, a card moved into Done from a terminal drawn at its top, a card
// changed where it was not read left out, and the board's search finding a card
// of Done that was never read; Done, with some two hundred and fifty cards
// read, scrolled down and back up a third of its height a frame, at the
// machine's pace and eight times slower, with every card in sight drawn at
// every frame (its title laid out, no stretch of the list in sight without its
// card). What it keeps is bounded (frame times in a buffer that does not grow,
// at most twenty changes on their way, its process and the page's script under
// 2 GB), and it says the peak memory of each process under it. Its times (a
// press to the drawer, frames at rest, carried and let go) are held where the
// machine was quiet (`machine.mjs`) and on a busy machine said with why; the
// board not read whole and every card in sight drawn are held always (card
// 986).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { between, mark, renderers } from './machine.mjs';
import { sendsAgain } from './networked.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'boardspeed-data');
const home = join(out, 'boardspeed-home');
const CARDS = Number(process.env.CARDS ?? 1000);
const DONE = Number(process.env.DONE ?? 800);
const RATE = Number(process.env.RATE ?? 10);
const MEASURE = process.env.MEASURE === '1';
/** How many times slower than this machine the browser goes: four, as a slower machine's does; `THROTTLE=1` for this one's own. */
const THROTTLE = Number(process.env.THROTTLE ?? 4);
/** The most a press on a card may take until its drawer is drawn, and the longest a frame may be. */
const CLICK = 100;
const FRAME = 100;

/** The most this check's own process, and the page's script, may hold: past it the check stops, as something kept growing. */
const MOST_HELD = 2 * 1024 ** 3;
setInterval(() => {
  const held = process.memoryUsage().rss;
  if (held <= MOST_HELD) return;
  console.error(`the check itself came to hold ${Math.round(held / 1024 ** 2)} MB, past ${MOST_HELD / 1024 ** 2}: stopped`);
  process.exit(2);
}, 1000).unref();

/** The most each process under this one held at its peak, by its name, in MB (`VmHWM`), Linux only: what the report says. */
async function peaks() {
  const parents = new Map();
  const names = new Map();
  for (const entry of await readdir('/proc').catch(() => [])) {
    if (!/^\d+$/.test(entry)) continue;
    const said = await readFile(`/proc/${entry}/status`, 'utf8').catch(() => '');
    const parent = /^PPid:\s+(\d+)/m.exec(said)?.[1];
    const peak = /^VmHWM:\s+(\d+) kB/m.exec(said)?.[1];
    if (!parent || !peak) continue;
    parents.set(entry, parent);
    names.set(entry, { name: /^Name:\s+(.+)$/m.exec(said)?.[1] ?? '?', peak: Number(peak) });
  }
  const mine = (pid) => {
    for (let at = pid, steps = 0; at && steps < 64; at = parents.get(at), steps += 1) if (at === String(process.pid)) return true;
    return false;
  };
  const by = {};
  for (const [pid, { name, peak }] of names) if (pid !== String(process.pid) && mine(pid)) by[name] = (by[name] ?? 0) + Math.round(peak / 1024);
  by.node = Math.round(process.resourceUsage().maxRSS / 1024);
  return by;
}

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // A board and nothing that works it: no fleet takes a card while it is measured.
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');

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
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  // The first few errors of the page: what is kept is bounded, however many come.
  page.on('pageerror', (err) => problems.length < 20 && problems.push(err.message));
  // Every reading of the whole board (`GET /api/board/shop`, with or without what it is asked), counted in the page by
  // a count and nothing more: a listener here would be handed an object for each of the page's requests, a dozen a
  // second, and kept with the page.
  await page.addInitScript(() => {
    window.__wholeReads = 0;
    const was = window.fetch;
    window.fetch = (asked, init) => {
      const path = new URL(typeof asked === 'string' ? asked : asked.url, location.href).pathname;
      if ((init?.method ?? 'GET') === 'GET' && path === '/api/board/shop') window.__wholeReads += 1;
      return was(asked, init);
    };
  });
  const wholeReadsNow = () => page.evaluate(() => window.__wholeReads);
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // The cards, twenty at a time: the first `DONE` in the board's last column, the rest spread over the others.
  // Each title has a word of its own (`k0042`), so that the search finds one card by it. Each is sent once more where the
  // browser dropped it as the network changed (`networked.mjs`).
  await sendsAgain(page);
  const columns = await page.evaluate(
    async ({ cards, done }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      const board = await (await window.sentAgain('/api/board/shop', { headers: mine })).json();
      const columns = board.columns;
      const labels = ['ui', 'board', 'tables', 'docs', 'fleet'];
      for (let at = 0; at < cards; at += 20)
        await Promise.all(
          Array.from({ length: Math.min(20, cards - at) }, async (_, one) => {
            const nth = at + one;
            const status = nth < done ? columns.at(-1) : columns[nth % (columns.length - 1)];
            const word = `k${String(nth + 1).padStart(4, '0')}`;
            const sent = await window.sentAgain('/api/board/shop/items', {
              method: 'POST',
              headers: mine,
              body: JSON.stringify({ title: `A card on the board, ${word}, with a few words more`, status, labels: [labels[nth % labels.length]] }),
            });
            if (!sent.ok) throw new Error(await sent.text());
          }),
        );
      return columns;
    },
    { cards: CARDS, done: DONE },
  );
  const last = columns.at(-1);
  const first = columns.find((one) => one !== last);

  // The board, laid out as a board.
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  const column = (name) => page.locator(`.board > .column[data-column="${name}"]`);
  await column(first).locator('[data-card]').first().waitFor();
  await page.waitForFunction((cards) => document.querySelector('.view-head')?.textContent?.includes(`${cards.toLocaleString('en-US')} cards`) || document.querySelector('.view-head')?.textContent?.includes(`${cards} cards`), CARDS);

  const cdp = await page.context().newCDPSession(page);
  if (THROTTLE !== 1) await cdp.send('Emulation.setCPUThrottlingRate', { rate: THROTTLE });
  await cdp.send('Performance.enable');
  // The page's script heap at each step, and its most: held to `MOST_HELD` too.
  let heapMost = 0;
  const heap = async (where) => {
    const used = (await cdp.send('Performance.getMetrics')).metrics.find((one) => one.name === 'JSHeapUsedSize')?.value ?? 0;
    heapMost = Math.max(heapMost, used);
    expect(`the page's script to hold less than ${MOST_HELD / 1024 ** 2} MB ${where}, it held ${Math.round(used / 1024 ** 2)}`, used < MOST_HELD);
  };
  await heap('with the board drawn');

  // ---- a stream of changes: `RATE` a second, each renaming a card somewhere on the board, through the API ----------
  // Run in the page, so that it is the page's own sign-in; a fetch costs the page next to nothing.
  await page.evaluate(
    ({ cards, rate }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      let nth = 0;
      let going = 0;
      window.__changes = 0;
      window.__stream = setInterval(() => {
        // No more than a few changes on their way at once: where the daemon falls behind, a change is left out, and
        // nothing piles up.
        if (going >= 20) return;
        // Spread over the whole board, Done and the rest, by a step that is prime to the number of cards.
        const card = ((nth * 37) % cards) + 1;
        nth += 1;
        going += 1;
        void fetch(`/api/board/items/shop-${card}`, { method: 'PATCH', headers: mine, body: JSON.stringify({ title: `A card on the board, k${String(card).padStart(4, '0')}, changed ${nth} times` }) })
          .then((answer) => answer.ok && (window.__changes += 1), () => undefined)
          .finally(() => (going -= 1));
      }, 1000 / rate);
    },
    { cards: CARDS, rate: RATE },
  );
  const stop = () => page.evaluate(() => clearInterval(window.__stream));

  /** Frames from here on: each frame's time and the longest task. */
  const watch = () =>
    page.evaluate(() => {
      // Each frame's time, the last `KEPT` of them in a buffer that does not grow.
      const KEPT = 2048;
      const seen = { gaps: new Float64Array(KEPT), frames: 0, longest: 0, going: true, last: performance.now() };
      window.__seen = seen;
      const tick = (now) => {
        seen.gaps[seen.frames % KEPT] = now - seen.last;
        seen.frames += 1;
        seen.last = now;
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
      seen.tasks = new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) seen.longest = Math.max(seen.longest, entry.duration);
      });
      seen.tasks.observe({ type: 'longtask', buffered: false });
    });
  const watched = () =>
    page.evaluate(() => {
      const seen = window.__seen;
      seen.going = false;
      seen.tasks.disconnect();
      // The first is from the asking to the first frame, and not a frame's.
      const gaps = [...seen.gaps.subarray(0, Math.min(seen.frames, seen.gaps.length))].slice(seen.frames > seen.gaps.length ? 0 : 1).sort((a, b) => a - b);
      return { frames: gaps.length, middle: Math.round(gaps[Math.floor(gaps.length / 2)] ?? 0), slowest: Math.round(gaps.at(-1) ?? 0), over50: gaps.filter((gap) => gap > 50).length, longest: Math.round(seen.longest) };
    });
  const framesSaid = (cost) => `${cost.frames} frames, middle ${cost.middle} ms, slowest ${cost.slowest} ms, ${cost.over50} over 50 ms, longest task ${cost.longest} ms`;

  // ---- at rest, the changes coming in ------------------------------------------------------------------------------------
  // A moment for the stream to be going, then three seconds of nothing touched.
  await page.waitForFunction(() => window.__changes >= 5);
  const readsBefore = await wholeReadsNow();
  const changesBefore = await page.evaluate(() => window.__changes);
  // The page's renderers, whose waiting for a processor says whether a stretch was the machine's (`machine.mjs`).
  const pages = await renderers();
  const machineAtRest = await mark(pages);
  await watch();
  await page.waitForFunction((from) => window.__changes >= from + 30, changesBefore, { timeout: 20_000 });
  const rest = await watched();
  rest.machine = between(machineAtRest, await mark(pages));
  const changed = (await page.evaluate(() => window.__changes)) - changesBefore;
  const reads = (await wholeReadsNow()) - readsBefore;
  console.log(`at rest, ${changed} changes of cards: ${framesSaid(rest)}; the whole board read ${reads} times`);
  await heap('after the changes at rest');

  // ---- a press on a card until its drawer is drawn: from the moment the browser had the press, to the frame it is in -------
  const clickToDrawer = async (id) => {
    if (await page.locator('.drawer').count()) {
      await page.locator('.drawer .drawer-fold').click();
      await page.locator('.drawer').waitFor({ state: 'detached' });
    }
    const card = page.locator(`.board [data-card="${id}"]`);
    await card.scrollIntoViewIfNeeded();
    await page.evaluate((id) => {
      window.__opened = new Promise((done) => {
        const heard = (event) => {
          if (!event.target.closest?.(`[data-card="${id}"]`)) return;
          document.removeEventListener('click', heard, true);
          const began = event.timeStamp;
          const look = () => {
            const head = document.querySelector('.drawer .drawer-head h2');
            if (head?.textContent === id && document.querySelector('.drawer .drawer-body')?.childElementCount) done(performance.now() - began);
            else requestAnimationFrame(look);
          };
          requestAnimationFrame(look);
        };
        document.addEventListener('click', heard, true);
      });
    }, id);
    await card.click();
    return Math.round(await page.evaluate(() => window.__opened));
  };
  const pressed = [];
  // Cards of the first column and of Done that are in sight, each pressed once, after one pressed first: the first
  // card opened on a page reads the form's code, which is said apart.
  const inSight = async (name, many) => (await column(name).locator('[data-card]').evaluateAll((all) => all.map((one) => one.dataset.card))).slice(0, many);
  const machinePressing = await mark(pages);
  const firstPress = await clickToDrawer((await inSight(first, 6))[5]);
  for (const id of [...(await inSight(first, 4)), ...(await inSight(last, 4))]) pressed.push(await clickToDrawer(id));
  const pressing = between(machinePressing, await mark(pages));
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const sorted = [...pressed].sort((a, b) => a - b);
  console.log(`a press on a card to its drawer: the first ${firstPress} ms, then ${pressed.join(', ')} ms (middle ${sorted[Math.floor(sorted.length / 2)]}, slowest ${sorted.at(-1)})`);

  // ---- a card carried from the first column onto Done, the changes still coming --------------------------------------
  const carried = (await inSight(first, 1))[0];
  const from = await page.locator(`.board [data-card="${carried}"]`).boundingBox();
  const onto = await column(last).locator('.cards').boundingBox();
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  if (process.env.PROFILE) {
    await cdp.send('Profiler.enable');
    await cdp.send('Profiler.setSamplingInterval', { interval: 200 });
    await cdp.send('Profiler.start');
  }
  const machineCarrying = await mark(pages);
  await watch();
  await page.mouse.down();
  await page.mouse.move(onto.x + onto.width / 2, onto.y + 60, { steps: 40 });
  // Over Done a while, as somebody looks for where to put it.
  for (let step = 0; step < 20; step += 1) await page.mouse.move(onto.x + onto.width / 2, onto.y + 60 + step * 12);
  const drag = await watched();
  // Let go: the board takes the card in where it was let go, and what the change answers and the words that follow.
  await watch();
  // The page's own move of the card, as it sends it: what the daemon is asked below is asked once this has been answered.
  // On a busy machine the board showed the card in Done well before the daemon had been told, and was read too soon (card 986).
  const movedOnto = page.waitForResponse((answer) => answer.request().method() === 'PATCH' && answer.url().endsWith(`/api/board/items/${carried}`) && (answer.request().postData() ?? '').includes('"status"'), { timeout: 60_000 });
  await page.mouse.up();
  await column(last).locator(`[data-card="${carried}"]`).waitFor({ state: 'attached' });
  const letGo = await watched();
  drag.machine = letGo.machine = between(machineCarrying, await mark(pages));
  if (process.env.PROFILE) await writeFile(process.env.PROFILE, JSON.stringify((await cdp.send('Profiler.stop')).profile));
  console.log(`a card carried onto Done: ${framesSaid(drag)}; let go there: ${framesSaid(letGo)}`);
  await heap('after a card was carried');
  await stop();

  if (!MEASURE) {
    // Each of these is time as the machine gives it, and is held where its stretch was quiet (`machine.mjs`); on a busy
    // machine (a walk beside a train's builds had a press take 119 ms) it is said with why (card 986). What the page did
    // is held by what it is: the board never read whole for a change of one card, and every card in sight drawn at every
    // frame (below).
    const problemsOf = [];
    const timed = (said, ok, machine) => {
      if (ok) return;
      if (machine.quiet) problemsOf.push(said);
      else console.log(`over: expected ${said}; ${machine.said}`);
    };
    const middle = sorted[Math.floor(sorted.length / 2)];
    timed(`a press on a card to its drawer within ${CLICK} ms in the middle, it took ${middle} ms`, middle <= CLICK, pressing);
    timed(`every press on a card to its drawer within ${2 * CLICK} ms, the slowest took ${sorted.at(-1)} ms`, sorted.at(-1) <= 2 * CLICK, pressing);
    timed(`the first press on a card, which reads the form's code, within ${3 * CLICK} ms, it took ${firstPress} ms`, firstPress <= 3 * CLICK, pressing);
    timed(`a card let go on Done taken in within a frame of ${2 * FRAME} ms, the slowest took ${letGo.slowest} ms`, letGo.slowest <= 2 * FRAME, letGo.machine);
    for (const [what, cost] of [['at rest', rest], ['while a card is carried', drag]]) {
      timed(`no frame over ${FRAME} ms ${what}, the slowest took ${cost.slowest} ms`, cost.slowest <= FRAME, cost.machine);
      timed(`at most two frames over 50 ms ${what}, ${cost.over50} were`, cost.over50 <= 2, cost.machine);
    }
    if (reads > 0) problemsOf.push(`the board not read whole for a change of one card, it was read ${reads} times`);
    expect(problemsOf.join('; '), problemsOf.length === 0);

    // ---- what keeps it so -----------------------------------------------------------------------------------------------
    // The carried card is in Done, and the daemon says so.
    await column(last).locator(`[data-card="${carried}"]`).waitFor();
    await movedOnto;
    const where = await page.evaluate(async (id) => (await (await fetch(`/api/board/items/${id}`, { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json()).status, carried);
    expect(`the carried card in ${last}, got ${where}`, where === last);
    const done = DONE + 1;
    // Done's head counts every card, shows its newest and says Show more at its foot; what is drawn of it is what is in sight.
    const head = await column(last).locator('.column-head').textContent();
    expect(`Done's head to count ${done}, got ${head}`, head.includes(String(done)));
    const shown = async () => Number(await column(last).locator('.cards').getAttribute('data-shown'));
    const drawn = () => column(last).locator('[data-card]').count();
    const firstShown = await shown();
    expect(`Done to show fifty or so of its ${done} cards, got ${firstShown}`, firstShown >= 50 && firstShown <= 60);
    // Let go a few cards down Done, it is drawn where it was let go, among the newest.
    const lands = (await column(last).locator('[data-card]').evaluateAll((all) => all.map((one) => one.dataset.card))).indexOf(carried);
    expect(`the carried card drawn a few cards down Done, where it was let go, got ${lands}`, lands >= 1 && lands <= 8);
    const more = column(last).getByRole('button', { name: 'Show more' });
    /** Show more pressed once more, and its window read. */
    const more_ = async (was) => {
      await more.scrollIntoViewIfNeeded();
      await more.click();
      await page.waitForFunction(({ name, was }) => Number(document.querySelector(`.board > .column[data-column="${name}"] .cards`)?.dataset.shown) > was, { name: last, was });
    };
    /** A column's list scrolled to its foot and back to its top, a third of its height each frame, looked at every frame. */
    const scrolled = (name) =>
      page.evaluate(async (name) => {
        const list = document.querySelector(`.board > .column[data-column="${name}"] .cards`);
        const step = Math.round(list.clientHeight / 3);
        const seen = { frames: 0, count: 0, bad: [] };
        const look = () => {
          const room = list.getBoundingClientRect();
          const wrong = [];
          for (const card of list.querySelectorAll(':scope > [data-card]')) {
            const box = card.getBoundingClientRect();
            if (box.bottom <= room.top || box.top >= room.bottom) continue;
            const title = card.querySelector('.card-name')?.getBoundingClientRect();
            if (!title || title.width === 0 || title.height === 0) wrong.push(`${card.dataset.card} with no title drawn`);
          }
          for (const stand of list.querySelectorAll(':scope > .cards-stand')) {
            const box = stand.getBoundingClientRect();
            if (box.height > 0 && box.bottom > room.top + 1 && box.top < room.bottom - 1) wrong.push(`${Math.round(Math.min(box.bottom, room.bottom) - Math.max(box.top, room.top))} px with no card at ${Math.round(list.scrollTop)}`);
          }
          seen.frames += 1;
          if (wrong.length === 0) return;
          seen.count += 1;
          if (seen.bad.length < 5) seen.bad.push(wrong.join(', '));
        };
        const go = (way) =>
          new Promise((done) => {
            const tick = () => {
              look();
              const was = list.scrollTop;
              list.scrollTop += way * step;
              if (list.scrollTop === was) return done();
              requestAnimationFrame(tick);
            };
            requestAnimationFrame(tick);
          });
        list.scrollTop = 0;
        await new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn)));
        await go(1);
        await go(-1);
        return seen;
      }, name);
    await more.scrollIntoViewIfNeeded();
    await more.click();
    await page.waitForFunction(({ name, was }) => Number(document.querySelector(`.board > .column[data-column="${name}"] .cards`)?.dataset.shown) > was, { name: last, was: firstShown });
    expect(`Show more to read the next window of Done, ${await shown()} shown`, (await shown()) >= firstShown + 50);
    const drawnNow = await drawn();
    expect(`only what is in sight of Done drawn, ${drawnNow} of ${await shown()}`, drawnNow < (await shown()) && drawnNow > 0);
    await page.screenshot({ path: `${out}/boardspeed-1-more.png` });

    // Scrolled quickly, a third of its height a frame, down Done and back up, at this machine's pace and eight times
    // slower: at every frame each card in sight has its title laid out, and no stretch of the list in sight is
    // without its cards (a spacer in sight is a card not drawn).
    for (let more = 0; more < 3; more += 1) {
      const was = await shown();
      await more_(was);
    }
    for (const rate of [1, 8]) {
      await cdp.send('Emulation.setCPUThrottlingRate', { rate });
      const seen = await scrolled(last);
      console.log(`Done scrolled down and up through ${await shown()} cards, ${rate === 1 ? 'at its own pace' : `${rate} times slower`}: ${seen.frames} frames, ${seen.count} with a card in sight not drawn${seen.count ? `: ${seen.bad.join('; ')}` : ''}`);
      expect(`every card in sight drawn at every frame, ${rate} times slower, got ${seen.count} frames that were not: ${seen.bad.join('; ')}`, seen.count === 0 && seen.frames > 10);
    }
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: THROTTLE });

    // A card moved into Done from a terminal is drawn at its place, its top, with nothing read whole.
    const readsNow = await wholeReadsNow();
    const mover = (await inSight(first, 1))[0];
    await cli('board', 'move', mover, last);
    // Done was scrolled to its foot for Show more: its top, where the card comes, is out of sight and not drawn.
    await column(last).locator('.cards').evaluate((list) => (list.scrollTop = 0));
    await page.waitForFunction(({ name, id }) => document.querySelector(`.board > .column[data-column="${name}"] [data-card]`)?.dataset.card === id, { name: last, id: mover });
    // A card of Done that is not loaded, changed: nothing is drawn for it, and the count stays.
    await cli('board', 'set', 'shop-3', 'title=Changed where it is not loaded');
    await cli('board', 'set', mover, 'title=Changed where it is in sight');
    await column(last).locator(`[data-card="${mover}"]`).getByText('Changed where it is in sight').waitFor();
    expect(`Done's head to count ${done + 1}, got ${await column(last).locator('.column-head').textContent()}`, (await column(last).locator('.column-head').textContent()).includes(String(done + 1)));
    expect('no card shown that was changed where it is not loaded', (await page.locator('.board [data-card="shop-3"]').count()) === 0);
    const readsAfter = await wholeReadsNow();
    expect(`the board not read whole for a move and a change of a card, it was read ${readsAfter - readsNow} times`, readsAfter === readsNow);

    // The board's search finds a card of Done that was never loaded, by asking the daemon.
    const hidden = 'quokka';
    await cli('board', 'set', 'shop-2', `title=A card of Done with a word of its own, ${hidden}`);
    expect('the card searched for not loaded before it is searched for', (await page.locator('.board [data-card="shop-2"]').count()) === 0);
    await page.keyboard.press('Control+f');
    await page.keyboard.type(hidden);
    await column(last).locator('[data-card="shop-2"]').waitFor();
    const found = await column(last).locator('.column-head').textContent();
    expect(`Done's head to say 1 of ${done + 1} while searching, got ${found}`, found.includes(`1 of ${done + 1}`));
    await page.screenshot({ path: `${out}/boardspeed-2-found.png` });
    await page.keyboard.press('Escape');
    await page.waitForFunction((name) => Number(document.querySelector(`.board > .column[data-column="${name}"] .cards`)?.dataset.shown) >= 50, last);
  }

  await heap('at the end');
  const most = await peaks();
  console.log(`at their peaks: the page's script ${Math.round(heapMost / 1024 ** 2)} MB; ${Object.entries(most).map(([name, mb]) => `${name} ${mb} MB`).join(', ')}`);
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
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
