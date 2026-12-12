// A table's column edge taken hold of and dragged in a browser slowed several
// times (a stand-in for the desktop window's WebKit drawn without a GPU), as
// `sideslow.mjs` does for the side panel's edge (card 1314). The page is framed
// as the desktop window frames it, its last tabs kept drawn while away
// (decision 0007). Held, by what the page shows at each frame and by what the
// browser's own trace counts:
//
//   - the frame it is taken hold in, nothing else open: few elements' style
//     worked out again and little laid out (`.edge-held *`, which restyles the
//     whole document, is the panel edges' alone), and the first move's frame;
//   - the frames of a drag on a wide table read a window at a time (four
//     hundred rows): the column's head where the pointer asks at every frame,
//     no row or table drawn again, no tip shown and no `title` taken or put
//     back on the way (`tips.ts` asks nothing of the page while a button is
//     down), and what each frame works out of style held to a figure;
//   - a column the view says nothing of made narrower on that table scrolled
//     to its end: its width and its edge follow the pointer at every frame
//     (the table is held as wide as it was while the edge is held, the empty
//     column at its end taking what the column gives up), and let go nothing
//     moves;
//   - frozen columns: their frames, and the one after the column held still
//     against it once the drag is still;
//   - a narrow table of five columns, narrower than the room it is in (the
//     empty column at its end taking the rest): the column's right edge
//     under the pointer at every frame, out and back;
//   - the wide table with every cell's words wrapped, its rows growing taller
//     as its title is made narrower: held as the others are, so a line drawn
//     over the table and the width put on once let go is not needed;
//   - the same grab and drag with a board of three hundred cards, a topic of
//     six hundred items and a channel of two hundred messages open in tabs
//     kept drawn while away: under a tenth of the page's elements restyled
//     at the grab, as with nothing else open.
//
// Frame times are time as the machine gives it, held where the stretch was
// quiet (`machine.mjs`) and said otherwise; counts are held always.
//
//   DAEMON=../target/debug/factory node scripts/widthslow.mjs [out-dir]
//
// `ROWS=<n>` rows of the wide table (four hundred), `CARDS`, `ITEMS`, `SAID`
// for the tabs beside it (three hundred, six hundred, two hundred),
// `THROTTLE=<n>` how many times slower (eight). `MEASURE=1` only says what
// each case cost, for a build from before a change (`UI=<folder>` serves that
// build). The other environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { between, mark, renderers } from './machine.mjs';
import { sendsAgain } from './networked.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'widthslow-data');
const home = join(out, 'widthslow-home');
const ROWS = Number(process.env.ROWS ?? 400);
const CARDS = Number(process.env.CARDS ?? 300);
const ITEMS = Number(process.env.ITEMS ?? 600);
const SAID = Number(process.env.SAID ?? 200);
const THROTTLE = Number(process.env.THROTTLE ?? 8);
const MEASURE = Boolean(process.env.MEASURE);

/**
 * The figures held, from what the change was measured at (card 1314), with room. Counts: elements whose style is
 * worked out again, held always. Times in ms, slowed eight times, held where the machine was quiet.
 */
const BUDGET = {
  /**
   * Elements restyled in the frame it is taken hold in: 161 to 324 on the wide table and 102 to 310 on the narrow one,
   * as the cover laid over the page takes the pointer from what it was over (2,761 and 834 before, `.edge-held *`
   * restyling the whole page); and objects laid out in it (21 and 22, the cover among them; 37 and 38 before).
   */
  grabStyled: 600,
  grabLaidOut: 80,
  /** In its first move's frame, the column's width written and the table held as wide (16, card 1315; 56 and 18 by a rule over the column's cells). */
  firstStyled: 300,
  /**
   * A frame of a drag, on average: 2 on every table but with frozen columns, where the cells that stay after the column
   * are moved too (15), and with words wrapped (13); card 1315, from 19, 6 and 34 by a rule over the column's cells, with
   * every row drawn again at each frame with frozen columns.
   */
  dragStyled: 100,
  /** Pixels between where the pointer asks and where the column's head or edge is drawn, at any frame. */
  near: 2,
  /**
   * The frame it is taken hold in and the first move's, the middle and slowest frames of a drag, slowed eight times,
   * in ms: 189, 195, 17 and 167 on the wide table at a load of 25 (483, 164, 17 and 167 before); 105, 98, 17 and 117
   * at a load of 15 laid out by its columns' widths (card 1315), and 17 in the middle with words wrapped.
   */
  grabMs: 250,
  firstMs: 250,
  middleMs: 50,
  slowestMs: 300,
};

const TABLES = blueprint({
  name: 'widthslow',
  description: 'A wide table read a window at a time, under a heading two of its columns share, and a narrow one.',
  holds: ['projects', 'board'],
  steps: [
    { key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] }, points: { type: 'number' }, aisle: { type: 'text' }, shelf: { type: 'text' }, maker: { type: 'text' }, note: { type: 'text' }, zone: { type: 'text' }, bin: { type: 'text' } }, groups: [{ Where: ['aisle', 'shelf'] }] } },
    { key: 'few', do: 'collection.ensure', with: { name: 'few', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] }, points: { type: 'number' }, maker: { type: 'text' }, note: { type: 'text' } } } },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 26 });

let failed = null;
let browser = null;
const misses = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'widthslow', '--project', 'shop');
  const list = Array.from({ length: ITEMS }, (_, nth) => `- An item of the list, number ${nth}, with a few words more so that it wraps where the page is narrow`);
  await cli('page', 'make', '--discussion', 'A long list', '--body', ['## What there is', ...list].join('\n'));
  await cli('channel', 'create', 'general');
  const general = JSON.parse((await cli('channel', 'list', '--json')).stdout).channels.find((one) => one.name === 'general').id;
  for (let at = 0; at < SAID; at += 10) await Promise.all(Array.from({ length: Math.min(10, SAID - at) }, (_, one) => cli('post', 'general', `Message ${at + one}: a few words said in the channel, enough to wrap onto a second line where the channel is narrow`)));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  /** Held always: what the page does whatever the machine. */
  const expect = (what, ok) => {
    if (ok) return;
    if (MEASURE) return misses.push(what);
    throw new Error(`expected ${what}`);
  };
  const page = await browser.newPage({ viewport: { width: 1600, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(60_000);
  page.on('pageerror', (err) => problems.push(err.message));
  // Framed as the desktop window frames it: its own tabs, the last few kept drawn while away (`awake.ts`).
  await page.addInitScript(() => {
    window.ipc = { postMessage: () => undefined };
    window.desktop = { frame: 'page' };
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // The rows and the cards, twenty at a time, each sent once more where the browser dropped it (`networked.mjs`).
  await sendsAgain(page);
  const added = await page.evaluate(
    async ({ rows, cards }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      const send = async (path, body) => {
        const sent = await window.sentAgain(path, { method: 'POST', headers: mine, body: JSON.stringify(body) });
        if (!sent.ok) throw new Error(`${sent.status} ${await sent.text()}`);
      };
      const each = async (count, one) => {
        for (let at = 0; at < count; at += 20) await Promise.all(Array.from({ length: Math.min(20, count - at) }, (_, nth) => one(at + nth + 1)));
      };
      await each(rows, (nth) => send('/api/collections/shop/stock/records', { fields: { title: `Item ${String(nth).padStart(3, '0')} with a name long enough to be cut short`, status: ['todo', 'doing', 'done'][nth % 3], points: nth, aisle: `A${nth}`, shelf: `S${nth % 5}`, maker: `Maker ${nth}`, note: `Note ${nth}`, zone: `Z${nth}`, bin: `B${nth}` } }));
      await each(12, (nth) => send('/api/collections/shop/few/records', { fields: { title: `Thing ${nth}`, status: ['todo', 'doing', 'done'][nth % 3], points: nth, maker: `Maker ${nth}`, note: `Note ${nth}` } }));
      const columns = (await (await window.sentAgain('/api/board/shop', { headers: mine })).json()).columns;
      await each(cards, (nth) => send('/api/board/shop/items', { title: `A card on the board, number ${nth}, with a few words more so that it wraps`, status: columns[nth % columns.length] }));
      return 'ok';
    },
    { rows: ROWS, cards: CARDS },
  );
  expect(`the rows and cards to be added, got ${added}`, added === 'ok');

  const cdp = await page.context().newCDPSession(page);
  const slowed = (rate) => cdp.send('Emulation.setCPUThrottlingRate', { rate });
  const settle = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));

  /** Opens a table at its address, in a tab of its own, its rows drawn; and what watches the page made again. */
  const table = async (name) => {
    await page.goto(`${url}/shop/${name}`);
    await page.locator('.view:not([data-away]) table.grid tbody tr[data-row]').first().waitFor();
    await watching();
  };
  /**
   * What watches the page: at every frame, where the pointer was as it began and the column's head as the frame before
   * drew it; how long from a press or a move to the frame that drew it (a message posted from the frame's callbacks is
   * taken once the frame is drawn); and every `title` taken or put back and every tip shown.
   */
  const watching = () =>
    page.evaluate(() => {
      const w = { rows: [], going: false, x: null, column: null, after: null, lat: [], churn: 0, tips: 0, moved: 0 };
      window.__w = w;
      const told = new MessageChannel();
      told.port1.onmessage = (said) => w.lat.push({ kind: said.data.kind, took: performance.now() - said.data.at });
      const timed = (kind) => {
        const at = performance.now();
        requestAnimationFrame(() => told.port2.postMessage({ kind, at }));
      };
      window.addEventListener('pointerdown', () => w.going && timed('grab'), true);
      window.addEventListener(
        'pointermove',
        (event) => {
          w.x = event.clientX;
          if (!w.going) return;
          w.moved += 1;
          timed(w.moved === 1 ? 'first' : 'move');
        },
        true,
      );
      new MutationObserver((records) => {
        if (!w.going) return;
        for (const one of records) {
          if (one.type === 'attributes') w.churn += 1;
          else for (const node of one.addedNodes) if (node instanceof Element && node.classList.contains('tip-said')) w.tips += 1;
        }
      }).observe(document.body, { subtree: true, attributes: true, attributeFilter: ['title', 'data-title'], childList: true });
    });
  /** Begins watching: the column held, and the one after it to be read beside it. */
  const watch = (column, after = null) =>
    page.evaluate(
      ({ column, after }) => {
        const w = window.__w;
        Object.assign(w, { rows: [], going: true, column, after, lat: [], churn: 0, tips: 0, moved: 0, drawn: { ...window.__drawn } });
        const head = (name) => document.querySelector(`.view:not([data-away]) table.grid thead th[data-column="${name}"]`)?.getBoundingClientRect();
        const tick = (now) => {
          const box = head(column);
          w.rows.push({ at: now, x: w.x, right: box?.right, width: box?.width, after: after ? head(after)?.left : null });
          if (w.going) requestAnimationFrame(tick);
        };
        requestAnimationFrame(tick);
      },
      { column, after },
    );
  /** Ends watching: each frame's time, where the column was drawn against the pointer, what was drawn again, said. */
  const watched = (from, x0) =>
    page.evaluate(
      ({ from, x0 }) => {
        const w = window.__w;
        w.going = false;
        const rows = w.rows;
        const frames = rows.slice(1).map((row, nth) => ({ took: row.at - rows[nth].at, x: rows[nth].x, right: row.right, width: row.width, after: row.after })).filter((one) => one.x !== null && one.x !== x0);
        const sorted = (values) => [...values].sort((a, b) => a - b);
        const middle = (values) => Math.round(sorted(values)[Math.floor(values.length / 2)] ?? 0);
        const most = (values) => Math.round((sorted(values).at(-1) ?? 0) * 10) / 10;
        const took = frames.map((one) => one.took);
        const drawn = Object.fromEntries(['row', 'table'].map((what) => [what, (window.__drawn[what] ?? 0) - (w.drawn[what] ?? 0)]));
        const latOf = (kind) => w.lat.filter((one) => one.kind === kind).map((one) => Math.round(one.took));
        return {
          frames: frames.length,
          middle: middle(took),
          slowest: Math.round(most(took)),
          // How far the head's width and its right edge are from where the pointer asks, at each frame (what it may be: never under the narrowest).
          wide: frames.map((one) => Math.abs(one.width - Math.max(from.least, from.width + one.x - x0))),
          right: frames.map((one) => Math.abs(one.right - Math.max(from.right - from.width + from.least, from.right + one.x - x0))),
          gaps: frames.filter((one) => one.after !== null).map((one) => Math.abs(one.after - one.right)),
          grab: latOf('grab'),
          first: latOf('first'),
          churn: w.churn,
          tips: w.tips,
          drawn,
        };
      },
      { from, x0 },
    );
  /** What the browser did over `does`, from its own trace: elements restyled, layouts and the objects laid out, and its thread's time on each. */
  const traced = async (name, does) => {
    const path = join(out, `widthslow-${name}.json`);
    await browser.startTracing(page, { path, screenshots: false, categories: ['devtools.timeline', 'disabled-by-default-devtools.timeline'] });
    await does();
    await settle();
    await browser.stopTracing();
    const events = JSON.parse(await readFile(path, 'utf8')).traceEvents;
    await rm(path, { force: true });
    const main = events.find((one) => one.name === 'thread_name' && one.args?.name === 'CrRendererMain');
    const ours = events.filter((one) => one.pid === main?.pid && one.tid === main?.tid && one.ph === 'X');
    const styles = ours.filter((one) => one.name === 'UpdateLayoutTree');
    const layouts = ours.filter((one) => one.name === 'Layout');
    const ms = (these) => Math.round(these.reduce((all, one) => all + (one.tdur ?? one.dur), 0) / 100) / 10;
    return {
      styled: styles.reduce((all, one) => all + (one.args?.elementCount ?? 0), 0),
      styles: styles.length,
      styleMs: ms(styles),
      layouts: layouts.length,
      laidOut: layouts.reduce((all, one) => all + (one.args?.beginData?.dirtyObjects ?? 0), 0),
      layoutMs: ms(layouts),
      long: ours.filter((one) => one.name === 'RunTask' && one.dur > 50_000).length,
    };
  };
  /** Waits for the column's width to be saved and drawn as the view's: with `MEASURE=1`, a build that never saves it is said and gone on from. */
  const saved = (column) =>
    page.waitForFunction((column) => document.querySelector(`.view:not([data-away]) table.grid thead th[data-column="${column}"]`)?.classList.contains('sized'), column, { timeout: MEASURE ? 10_000 : 60_000 }).catch((err) => {
      if (!MEASURE) throw err;
      misses.push(`${column}'s width to be saved once let go`);
    });
  const head = (column) => page.locator(`.view:not([data-away]) table.grid thead th[data-column="${column}"]`);
  const edge = (column) => page.locator('.view:not([data-away]) table.grid thead').getByRole('separator', { name: new RegExp(`^Resize ${column}$`, 'i') });
  const boxOf = async (locator) => {
    const box = await locator.boundingBox();
    if (!box) throw new Error('expected something that is drawn to have a place');
    return box;
  };
  const sizeOf = () => page.evaluate(() => parseFloat(getComputedStyle(document.querySelector('.view:not([data-away]) table.grid')).getPropertyValue('--size')) || 1);
  const rendering = await renderers();
  /** What a case cost, said in one line, and held: counts always, times where the machine was quiet. */
  const said = (name, cost) => {
    const parts = [`${name}:`];
    if (cost.grab) parts.push(`taken hold of in ${cost.grab.ms ?? '?'} ms, ${cost.grab.styled} elements restyled (${cost.grab.styleMs} ms) and ${cost.grab.laidOut} objects laid out in ${cost.grab.layouts} layouts (${cost.grab.layoutMs} ms);`);
    if (cost.first) parts.push(`its first move drawn in ${cost.first.ms ?? '?'} ms, ${cost.first.styled} restyled (${cost.first.styleMs} ms), ${cost.first.laidOut} laid out (${cost.first.layoutMs} ms);`);
    if (cost.drag) {
      const d = cost.drag;
      parts.push(`${d.frames} frames, the middle ${d.middle} ms, the slowest ${d.slowest} ms; ${d.styled} restyled (${d.perFrame} a frame, ${d.styleMs} ms) and ${d.laidOut} laid out (${d.layoutMs} ms) in all;`);
      parts.push(`the head's width from the pointer's ${d.wideMost} px and its edge ${d.rightMost} px at the most${d.gapMost === null ? '' : `, the column after it ${d.gapMost} px from it`}; ${d.drawn.row} rows and ${d.drawn.table} tables drawn again, ${d.churn} titles taken or put back, ${d.tips} tips shown;`);
    }
    parts.push(`the machine: ${cost.machine.said}`);
    console.log(parts.join(' '));
  };
  /** A time held where the stretch was quiet, said otherwise. */
  const timely = (what, value, most, machine) => {
    if (value === undefined || value <= most) return;
    if (machine.quiet && !MEASURE) throw new Error(`expected ${what} within ${most} ms, got ${value} (${machine.said})`);
    console.log(`over: expected ${what} within ${most} ms, got ${value}; ${machine.said}`);
  };

  /**
   * Takes hold of `column`'s edge (its frame and its first move's measured each alone), drags it `by` across in `steps`,
   * and then each of `more` (`[by, steps]`) still held; what each cost, said and held. Let go at the end unless `keep`.
   */
  const dragCase = async (name, column, by, steps, { more = [], after = null, keep = false, grabbed = true } = {}) => {
    await slowed(1);
    const size = await sizeOf();
    // Brought into sight first: a wide table's last columns are past the window's edge until it is scrolled sideways.
    await edge(column).scrollIntoViewIfNeeded();
    await settle();
    const grip = await boxOf(edge(column));
    const start = await boxOf(head(column));
    const [x, y] = [grip.x + grip.width / 2, grip.y + grip.height / 2];
    await page.mouse.move(x, y);
    await settle();
    await slowed(THROTTLE);
    const machineWas = await mark(rendering);
    const cost = {};
    const sign = Math.sign(by) || 1;
    if (grabbed) {
      await watch(column);
      cost.grab = await traced(`${name}-grab`, () => page.mouse.down());
      cost.grab.ms = (await watched({ width: start.width, right: start.x + start.width, least: 60 * size }, x)).grab[0];
      await watch(column);
      cost.first = await traced(`${name}-first`, () => page.mouse.move(x + 2 * sign, y));
      cost.first.ms = (await watched({ width: start.width, right: start.x + start.width, least: 60 * size }, x)).first[0];
    } else {
      await page.mouse.down();
      await page.mouse.move(x + 2 * sign, y);
    }
    const pressed = await page.evaluate(
      ([column, x, y]) => {
        const under = document.elementFromPoint(x, y);
        const edges = [...document.querySelectorAll('.view:not([data-away]) table.grid .width-edge')].filter((one) => one.getAttribute('aria-label')?.toLowerCase() === `resize ${column}`);
        return { held: edges.some((one) => one.classList.contains('held')), edges: edges.length, under: `${under?.tagName} ${under?.className} ${under?.getAttribute('aria-label') ?? ''}` };
      },
      [column, x, y],
    );
    expect(`${name}: the edge held once pressed, got ${JSON.stringify(pressed)}`, pressed.held);
    // From where it is after the first move, each stretch of the drag, still held.
    let at = x + 2 * sign;
    const legs = [[by - 2 * sign, steps], ...more];
    const drags = [];
    for (const [leg, legSteps] of legs) {
      const now = await boxOf(head(column));
      await watch(column, after);
      const trace = await traced(`${name}-drag`, () => page.mouse.move(at + leg, y, { steps: legSteps }));
      const frames = await watched({ width: now.width, right: now.x + now.width, least: 60 * size }, at);
      drags.push({ ...frames, ...trace });
      at += leg;
    }
    const sum = (key) => drags.reduce((all, one) => all + one[key], 0);
    const all = (key) => drags.flatMap((one) => one[key]);
    const most = (values) => Math.round(Math.max(0, ...values) * 10) / 10;
    cost.drag = {
      frames: sum('frames'),
      middle: Math.max(...drags.map((one) => one.middle)),
      slowest: Math.max(...drags.map((one) => one.slowest)),
      styled: sum('styled'),
      perFrame: Math.round(sum('styled') / Math.max(1, sum('frames'))),
      styleMs: Math.round(sum('styleMs')),
      laidOut: sum('laidOut'),
      layoutMs: Math.round(sum('layoutMs')),
      wideMost: most(all('wide')),
      rightMost: most(all('right')),
      gapMost: after ? most(all('gaps').slice(-1)) : null,
      drawn: { row: drags.reduce((n, one) => n + one.drawn.row, 0), table: drags.reduce((n, one) => n + one.drawn.table, 0) },
      churn: sum('churn'),
      tips: sum('tips'),
    };
    cost.machine = between(machineWas, await mark(rendering));
    await slowed(1);
    if (!keep) await page.mouse.up();
    said(name, cost);
    return { cost, x, y, at, start };
  };

  // ---- the wide table, nothing else open -----------------------------------------------------------------------------
  await table('stock');
  // Read a window at a time: fewer rows drawn than it has.
  const drawnRows = await page.locator('.view:not([data-away]) table.grid tbody tr[data-row]').count();
  expect(`the wide table read a window at a time, ${drawnRows} of ${ROWS} rows drawn`, drawnRows < ROWS);
  const size = await sizeOf();

  // Taken hold of and dragged wider: the frame it is taken in and every frame after.
  const light = await dragCase('the wide table, nothing else open, maker 240 wider', 'maker', 240, 48);
  const held = (name, cost) => {
    expect(`${name}: at most ${BUDGET.grabStyled} elements restyled in the frame it is taken hold in, got ${cost.grab?.styled}`, !cost.grab || cost.grab.styled <= BUDGET.grabStyled);
    expect(`${name}: at most ${BUDGET.grabLaidOut} objects laid out in the frame it is taken hold in, got ${cost.grab?.laidOut}`, !cost.grab || cost.grab.laidOut <= BUDGET.grabLaidOut);
    expect(`${name}: at most ${BUDGET.firstStyled} elements restyled in its first move's frame, got ${cost.first?.styled}`, !cost.first || cost.first.styled <= BUDGET.firstStyled);
    expect(`${name}: no tip shown and no title taken or put back while it is dragged, got ${cost.drag.tips} and ${cost.drag.churn}`, cost.drag.tips === 0 && cost.drag.churn === 0);
    expect(`${name}: at most ${BUDGET.dragStyled} elements restyled a frame, got ${cost.drag.perFrame}`, cost.drag.perFrame <= BUDGET.dragStyled);
    expect(`${name}: no row or table drawn again while it is dragged, got ${JSON.stringify(cost.drag.drawn)}`, cost.drag.drawn.row === 0 && cost.drag.drawn.table === 0);
    timely(`${name}: the frame it is taken hold in`, cost.grab?.ms, BUDGET.grabMs, cost.machine);
    timely(`${name}: its first move's frame`, cost.first?.ms, BUDGET.firstMs, cost.machine);
    timely(`${name}: the middle frame of the drag`, cost.drag.middle, BUDGET.middleMs, cost.machine);
    timely(`${name}: the slowest frame of the drag`, cost.drag.slowest, BUDGET.slowestMs, cost.machine);
  };
  held('the wide table', light.cost);
  expect(`the head's width where the pointer asks at every frame of the drag, ${light.cost.drag.wideMost} px from it at the most`, light.cost.drag.wideMost <= BUDGET.near);
  expect(`the head's right edge under the pointer at every frame of the drag, ${light.cost.drag.rightMost} px from it at the most`, light.cost.drag.rightMost <= BUDGET.near);
  await saved('maker');
  expect(`nothing selected by the drag, got "${await page.evaluate(() => String(getSelection()))}"`, (await page.evaluate(() => String(getSelection()))) === '');
  await page.screenshot({ path: `${out}/widthslow-1-dragged.png` });

  // A column the view says nothing of, made narrower: it follows at every frame, and is saved as narrow.
  const before = (await boxOf(head('note'))).width;
  expect(`the note column to be one the view says nothing of`, !(await head('note').evaluate((th) => th.classList.contains('sized'))));
  // Scrolled to the table's end first, where the room scrolled would shrink under a column made narrower.
  const scroller = () => page.locator('.view:not([data-away]) .grid-scroll');
  const ended = await scroller().evaluate((box) => {
    box.scrollLeft = box.scrollWidth;
    return { left: box.scrollLeft, end: box.scrollWidth - box.clientWidth };
  });
  expect(`the wide table scrolled to its end, got ${JSON.stringify(ended)}`, ended.left > 0 && Math.abs(ended.left - ended.end) <= 1);
  const shrunk = await dragCase('the wide table scrolled to its end, note 60 narrower', 'note', -60, 20, { grabbed: false, keep: true });
  const leftHeld = await scroller().evaluate((box) => box.scrollLeft);
  await page.mouse.up();
  expect(`a column the view says nothing of to follow the pointer narrower at every frame, ${shrunk.cost.drag.wideMost} px from it at the most`, shrunk.cost.drag.wideMost <= BUDGET.near);
  // Scrolled to the table's end, its edge too: the table is held as wide as it was while the edge is held.
  expect(`its edge under the pointer at every frame, the table scrolled to its end, ${shrunk.cost.drag.rightMost} px from it at the most`, shrunk.cost.drag.rightMost <= BUDGET.near);
  await saved('note');
  await settle();
  // Let go, nothing moves: the table stays as wide until there is room at the right to give up as it is scrolled back.
  const leftLet = await scroller().evaluate((box) => box.scrollLeft);
  expect(`the table where it was scrolled once let go, ${leftHeld} px, got ${leftLet}`, Math.abs(leftLet - leftHeld) <= 1);
  const after = (await boxOf(head('note'))).width;
  expect(`it saved as narrow as it was let go, ${Math.round(before - 60)}, got ${Math.round(after)}`, Math.abs(after - Math.max(60 * size, before - 60)) <= 1.5);

  // Frozen up to status: title dragged wider and back narrower, status beside it once still.
  await head('status').locator('.grid-head').click();
  const menu = page.locator('.headmenu');
  await menu.waitFor();
  await menu.getByRole('menuitem', { name: 'Freeze up to here' }).or(menu.getByRole('menuitemcheckbox', { name: 'Freeze up to here' })).click();
  await page.waitForFunction(() => document.querySelectorAll('.view:not([data-away]) table.grid thead th[data-column].frozen').length === 2);
  const frozen = await dragCase('frozen columns, title 100 wider and 80 back', 'title', 100, 20, { more: [[-80, 16]], after: 'status', keep: true, grabbed: false });
  held('frozen columns', frozen.cost);
  const beside = await page.evaluate(() => {
    const box = (name) => document.querySelector(`.view:not([data-away]) table.grid thead th[data-column="${name}"]`).getBoundingClientRect();
    return Math.abs(box('title').right - box('status').left);
  });
  expect(`the frozen column after the one held against it once the drag is still, ${beside} px from it`, beside <= 1);
  await page.mouse.up();
  await saved('title');

  // ---- a narrow table, as wide as the room it is in --------------------------------------------------------------------
  await table('few');
  const narrow = await dragCase('a narrow table, points 150 wider and 100 back', 'points', 150, 30, { more: [[-100, 20]] });
  held('a narrow table', narrow.cost);
  expect(`the column's edge under the pointer at every frame on a narrow table, ${narrow.cost.drag.rightMost} px from it at the most`, narrow.cost.drag.rightMost <= BUDGET.near);
  await page.screenshot({ path: `${out}/widthslow-2-narrow.png` });

  // ---- the wide table, every cell's words wrapped: its rows grow taller as a column is made narrower ------------------
  // The table that costs most to lay out again at each frame, where a line drawn over it while held and the width put on
  // once let go would be the way left (card 1315): held as the others are, it is not needed.
  await page.evaluate(() => localStorage.setItem('client.table.wrap', 'yes'));
  await table('stock');
  expect(`the wide table's words wrapped`, (await page.locator('.view:not([data-away]) table.grid.wrapped').count()) === 1);
  const wrapped = await dragCase('the wide table wrapped, title 200 narrower and 100 back', 'title', -200, 40, { more: [[100, 20]] });
  held('the wide table wrapped', wrapped.cost);
  expect(`the column's edge under the pointer at every frame with its words wrapped, ${wrapped.cost.drag.rightMost} px from it at the most`, wrapped.cost.drag.rightMost <= BUDGET.near);
  await saved('title');
  await page.evaluate(() => localStorage.removeItem('client.table.wrap'));

  // ---- the wide table with heavy tabs kept drawn beside it -------------------------------------------------------------
  for (const [address, drawnThere] of [
    ['/shop/board', '.board .card'],
    [`/topic/${encodeURIComponent('A long list')}`, '.topic-post [role="listitem"]'],
    [`/channels/${encodeURIComponent(general)}`, '.messages > .message'],
  ]) {
    await page.goto(`${url}${address}`);
    await page.locator(`.view:not([data-away]) ${drawnThere}`).first().waitFor();
  }
  await table('stock');
  // Each shown once in this page, so that each is drawn and kept drawn while away, the table last.
  const keys = await page.locator('.panes > .tabs .tab').evaluateAll((all) => all.map((one) => one.dataset.key));
  const shown = keys.filter((key) => /board|topic|channel/.test(key));
  for (const key of [...shown, keys.find((one) => one.includes('stock'))]) {
    await page.locator(`.panes > .tabs .tab[data-key="${key}"]`).click();
    await page.waitForFunction((key) => document.querySelector(`.view[data-tab="${CSS.escape(key)}"]:not([data-away])`)?.querySelectorAll('*').length > 200, key);
  }
  const awake = await page.evaluate(() => ({ away: document.querySelectorAll('.view[data-away]').length, nodes: document.getElementsByTagName('*').length }));
  console.log(`tabs kept drawn while away: ${awake.away}, ${awake.nodes} elements in the page`);
  expect(`a board, a topic and a channel kept drawn while away, got ${awake.away} views away`, awake.away >= 3);
  const heavy = await dragCase(`the wide table beside ${awake.away} tabs kept drawn (${awake.nodes} elements), zone 200 wider`, 'zone', 200, 40);
  held('the wide table beside tabs kept drawn', heavy.cost);
  // Not the page: what is restyled moves with what the pointer was over (161 to 324 alone), never with the tabs away.
  expect(`under a tenth of the page's ${awake.nodes} elements restyled at the grab beside tabs kept drawn, got ${heavy.cost.grab.styled} (${light.cost.grab.styled} with nothing else open)`, heavy.cost.grab.styled < awake.nodes / 10);
  await page.screenshot({ path: `${out}/widthslow-3-beside-tabs.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (misses.length) console.log(`missed (MEASURE=1, said and not held):\n  ${misses.join('\n  ')}`);
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
