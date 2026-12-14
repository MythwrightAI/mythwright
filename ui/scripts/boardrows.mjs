// The board's table with thousands of cards (`views/windowed.tsx`), drawn
// a window at a time: scrolled by the wheel, along its scrollbar and pointed
// at down its rows, with what each frame took said and held to a budget, no
// frame with a band of the table that no row lies over (read from element
// boxes at every frame), the table not drawn again and nothing laid out as
// the pointer moves, and the row under the pointer lit the frame after it
// got there. Then, at rest anywhere and at the very end, its rows drawn;
// End and Home from a cell, the keyboard staying in the table; sorted, the
// whole of it in order; gathered in bands, folded and opened; a cell
// changed where it is; a card opened by its row's Open. And the same cards
// as a list and as a gallery, to the same budget. A picture of a row
// pointed at is `boardrows-1-pointed.png`.
//
//   DAEMON=../target/debug/factory node scripts/boardrows.mjs [out-dir]
//
// `CARDS=<n>` says how many cards the board has (three thousand), and
// `STEPS=<n>` how many steps of the wheel it is scrolled each way (120).
// `MEASURE=1` only says what scrolling and pointing cost, for a build from
// before a change (`UI=<folder>` serves that build); `THROTTLE=<n>` has the
// browser go n times slower; `TRACE=<file>` keeps the browser's trace. The
// other environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// the board's table with three thousand cards, drawn a window at a time: the
// wheel down and up, jumps along the scrollbar and the pointer down a hundred
// rows, each frame to a budget, no frame with a band of the table bare, the
// table not drawn again and nothing laid out as the pointer moves, the row
// under it lit the next frame; at rest anywhere, at the end, after End and Home
// from a cell, sorted, in bands (folded and opened), a cell changed in place
// and a card opened by its row's Open; and the same cards as a list and as a
// gallery, to the same budget. Its frames, longest tasks and times laid out are
// held where the machine was quiet (`machine.mjs`) and on a busy machine said
// with why; bare bands, the table drawn again, layouts and the row lit the
// frame after are held always (card 986).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { sendsAgain } from './networked.mjs';
import { saysWhere } from './where.ts';
import { unpaged } from './unpaged.mjs';
import { between, mark, renderers } from './machine.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'boardrows-data');
const home = join(out, 'boardrows-home');
const CARDS = Number(process.env.CARDS ?? 3000);
/** How many steps of the wheel each way. */
const STEPS = Number(process.env.STEPS ?? 120);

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
  await unpaged(url, cli);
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
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // The cards, in twenties at a time, spread over the board's columns and labelled, so that what a row draws is what a
  // board's does; each sent once more where the browser dropped it as the network changed (`networked.mjs`).
  await sendsAgain(page);
  const columns = await page.evaluate(
    async ({ cards }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      const board = await (await window.sentAgain('/api/board/shop', { headers: mine })).json();
      const columns = board.columns;
      const labels = ['ui', 'board', 'tables', 'docs', 'fleet'];
      for (let at = 0; at < cards; at += 20)
        await Promise.all(
          Array.from({ length: Math.min(20, cards - at) }, async (_, one) => {
            const nth = at + one;
            const sent = await window.sentAgain('/api/board/shop/items', {
              method: 'POST',
              headers: mine,
              body: JSON.stringify({ title: `A card on the board, number ${nth}, with a few words more`, status: columns[nth % columns.length], labels: [labels[nth % labels.length], labels[(nth * 3) % labels.length]] }),
            });
            if (!sent.ok) throw new Error(await sent.text());
          }),
        );
      return columns;
    },
    { cards: CARDS },
  );

  // The board, laid out as a table.
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  await page.locator('.board .card').first().waitFor();
  await page.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^Table/ }).click();
  await page.getByRole('tablist', { name: 'Views' }).getByRole('tab', { name: 'Table', exact: true, selected: true }).waitFor();
  await page.waitForFunction((cards) => document.querySelector('.grid-count')?.textContent?.includes(cards.toLocaleString('en-US')), CARDS);
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  const scroller = page.locator('.grid-scroll');
  const box = await scroller.boundingBox();

  /** Two frames drawn: what was asked before them has been drawn. */
  const settle = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
  // What the browser itself spent working out styles, laying out and painting, from its own counts.
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Performance.enable');
  if (process.env.THROTTLE) await cdp.send('Emulation.setCPUThrottlingRate', { rate: Number(process.env.THROTTLE) });
  const spent = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map((one) => [one.name, one.value]));

  // Where a band of the table under its heads is bare, at the top of it, or nothing where every part of it has a row
  // (or a band's head) over it: read from element boxes.
  await page.evaluate(() => {
    window.__bare = () => {
      const scroll = document.querySelector('.grid-scroll');
      if (!scroll?.isConnected || !scroll.querySelector('thead')) return null;
      const room = scroll.getBoundingClientRect();
      // The heads stay at the top as the rows scroll under them (their cells are sticky; the head itself scrolls away).
      const head = Math.max(room.top, scroll.querySelector('thead tr:last-child th').getBoundingClientRect().bottom);
      const foot = Math.min(room.bottom, scroll.querySelector('tfoot').getBoundingClientRect().top);
      const lines = [...scroll.querySelectorAll('tbody > tr[data-row], tbody > tr.grid-gathered')].map((row) => row.getBoundingClientRect()).filter((one) => one.bottom > head && one.top < foot).sort((a, b) => a.top - b.top);
      let y = head;
      for (const one of lines) {
        if (one.top - y > 8) return Math.round(y - room.top);
        y = Math.max(y, one.bottom);
      }
      return foot - y > 8 ? Math.round(y - room.top) : null;
    };
  });
  /** Counts from here on each frame's time, the longest task, the table drawn again, and the frames with a bare band. */
  const watch = () =>
    page.evaluate(() => {
      const seen = { gaps: [], longest: 0, going: true, last: performance.now(), blank: 0, blankAt: [], frames: 0, drawn: window.__drawn?.table ?? 0 };
      window.__seen = seen;
      const tick = (now) => {
        seen.gaps.push(now - seen.last);
        seen.last = now;
        seen.frames += 1;
        const at = window.__bare();
        if (at !== null) {
          seen.blank += 1;
          if (seen.blankAt.length < 5) seen.blankAt.push(`${Math.round(document.querySelector('.grid-scroll').scrollTop)}:${at}`);
        }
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
      const gaps = seen.gaps.slice(1).sort((a, b) => a - b);
      return {
        frames: gaps.length,
        middle: Math.round(gaps[Math.floor(gaps.length / 2)] ?? 0),
        slowest: Math.round(gaps.at(-1) ?? 0),
        slow: gaps.filter((gap) => gap > 34).length,
        longest: Math.round(seen.longest),
        blank: seen.blank,
        blankAt: seen.blankAt,
        rows: document.querySelectorAll('table.grid tbody tr[data-row]').length,
        drawn: (window.__drawn?.table ?? 0) - seen.drawn,
      };
    });
  // The page's renderers, whose waiting for a processor says whether a stretch was the machine's (`machine.mjs`).
  let pages = null;
  const costed = async (does) => {
    await watch();
    pages ??= await renderers();
    const machineWas = await mark(pages);
    const from = await spent();
    const began = Date.now();
    await does();
    // Two frames more, so that what the last step asked for has been drawn.
    await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
    const to = await spent();
    const cost = await watched();
    cost.machine = between(machineWas, await mark(pages));
    cost.took = Date.now() - began;
    cost.styles = Math.round((to.RecalcStyleDuration - from.RecalcStyleDuration) * 1000);
    cost.layout = Math.round((to.LayoutDuration - from.LayoutDuration) * 1000);
    cost.script = Math.round((to.ScriptDuration - from.ScriptDuration) * 1000);
    cost.tasks = Math.round((to.TaskDuration - from.TaskDuration) * 1000);
    cost.restyled = to.RecalcStyleCount - from.RecalcStyleCount;
    cost.laidOut = to.LayoutCount - from.LayoutCount;
    return cost;
  };
  const said = (what, cost) =>
    `${what}: ${cost.took} ms, ${cost.frames} frames, the middle one ${cost.middle} ms, the slowest ${cost.slowest} ms, ${cost.slow} over 34 ms, the longest task ${cost.longest} ms; ${cost.styles} ms working out styles (${cost.restyled} times), ${cost.layout} ms laying out (${cost.laidOut} times), ${cost.script} ms of script, ${cost.tasks} ms of tasks; ${cost.rows} rows drawn, the table drawn ${cost.drawn} times, ${cost.blank} frames with a bare band${cost.blankAt.length ? ` (${cost.blankAt.join(' ')})` : ''}; the machine meanwhile ${cost.machine.quiet ? 'quiet' : 'busy'}`;

  /** What the wheel and the pointer cost on the board laid out as a list or a gallery: the same cards, in a view of that kind. */
  const otherLayout = async (kind) => {
    await page.getByRole('button', { name: 'Add a view' }).click();
    await page.getByRole('menuitem', { name: new RegExp(`^${kind}`) }).click();
    await page.getByRole('tablist', { name: 'Views' }).getByRole('tab', { name: kind, exact: true, selected: true }).waitFor();
    const lines = page.locator(kind === 'List' ? '.rows-list .rows-line' : '.rows-gallery .rows-card');
    await lines.first().waitFor();
    const where = await page.locator('.rows-page').boundingBox();
    await page.mouse.move(where.x + where.width / 2, where.y + where.height / 2);
    const wheeled = await costed(async () => {
      for (let step = 0; step < STEPS; step += 1) await page.mouse.wheel(0, 100);
    });
    const one = await lines.first().boundingBox();
    await page.locator('.rows-page').evaluate((box) => (box.scrollTop = 0));
    const moved = await costed(async () => {
      for (let nth = 0; nth < 100; nth += 1) await page.mouse.move(one.x + 40 + (kind === 'List' ? 0 : (nth % 4) * (one.width + 12)), one.y + one.height / 2 + (kind === 'List' ? (nth % 20) * one.height : Math.floor((nth % 20) / 4) * (one.height + 12)));
    });
    return { wheeled, moved, text: `${said(`as a ${kind.toLowerCase()}, the wheel down ${STEPS} steps`, wheeled)}\n${said(`as a ${kind.toLowerCase()}, the pointer over 100 cards`, moved)}` };
  };

  if (process.env.TRACE) await browser.startTracing(page, { path: resolve(process.env.TRACE), screenshots: false });
  // ---- scrolled by the wheel: down 120 steps of 100 pixels, as fast as they are sent, and back up ---------------------
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  const down = await costed(async () => {
    for (let step = 0; step < STEPS; step += 1) await page.mouse.wheel(0, 100);
  });
  console.log(said(`${CARDS} cards, the wheel down ${STEPS} steps of 100 pixels`, down));
  const up = await costed(async () => {
    for (let step = 0; step < STEPS; step += 1) await page.mouse.wheel(0, -100);
  });
  console.log(said('the wheel back up', up));
  // ---- a long way at once, as the scrollbar dragged, and the rows there drawn ----------------------------------------
  const jump = await costed(async () => {
    for (const to of [0.25, 0.5, 0.75, 0.6, 0.1]) await scroller.evaluate((one, part) => (one.scrollTop = part * (one.scrollHeight - one.clientHeight)), to);
  });
  console.log(said('five jumps along the scrollbar', jump));

  // ---- pointed at down 100 rows, one row a move --------------------------------------------------------------------
  await scroller.evaluate((one) => (one.scrollTop = 0));
  await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
  const first = await page.locator('table.grid tbody tr[data-row]').first().boundingBox();
  const x = first.x + 400;
  let scrolledDrawn = 0;
  const pointed = await costed(async () => {
    // The table is scrolled along under the pointer as it goes, so that it is always over a row.
    for (let nth = 0; nth < 100; nth += 1) {
      const y = first.y + first.height / 2 + (nth % 20) * first.height;
      if (nth > 0 && nth % 20 === 0) {
        // What scrolling it draws is the wheel's, measured above: it is not counted as the pointer's.
        const was = await page.evaluate(() => window.__drawn?.table ?? 0);
        await scroller.evaluate((one, by) => (one.scrollTop += by), 20 * first.height);
        await settle();
        scrolledDrawn += (await page.evaluate(() => window.__drawn?.table ?? 0)) - was;
      }
      await page.mouse.move(x, y);
    }
  });
  pointed.drawn -= scrolledDrawn;
  console.log(said('the pointer down 100 rows', pointed));
  // And with a frame between each move: the row under the pointer lit at the frame after it got there, and no other.
  await scroller.evaluate((one) => (one.scrollTop = 0));
  pointed.lagged = 0;
  for (let nth = 0; nth < 20; nth += 1) {
    const y = first.y + first.height / 2 + nth * first.height;
    await page.mouse.move(x, y);
    const lit = await page.evaluate(
      ([x, y]) =>
        new Promise((drawn) =>
          requestAnimationFrame(() => {
            const under = document.elementFromPoint(x, y)?.closest('tr');
            const hovered = [...document.querySelectorAll('table.grid tbody tr:hover')];
            const ground = (row) => getComputedStyle(row.cells[1]).backgroundColor;
            const others = [...document.querySelectorAll('table.grid tbody tr[data-row]')].filter((row) => row !== under).slice(0, 3).map(ground);
            drawn(hovered.length === 1 && hovered[0] === under && others.every((one) => one !== ground(under)));
          }),
        ),
      [x, y],
    );
    if (!lit) pointed.lagged += 1;
  }
  if (process.env.TRACE) await browser.stopTracing();
  if (process.env.MEASURE) {
    for (const kind of ['List', 'Gallery']) console.log((await otherLayout(kind)).text);
    throw new Error('measured only');
  }
  // ---- held to a budget: a window of the cards drawn, every frame on time, nothing bare --------------------------------
  expect(`a window of the ${CARDS} cards drawn and not all of them, got ${down.rows}`, down.rows > 0 && down.rows <= 200);
  for (const [what, cost] of [['the wheel down', down], ['the wheel up', up], ['the jumps', jump], ['the pointer', pointed]])
    expect(`no frame with a band of the table that no row lies over, ${what}: got ${cost.blank} (${cost.blankAt.join(' ')})`, cost.blank === 0);
  // Budgets as the side panel's edge is held to (`sideedge.mjs`), in a browser that draws with no GPU: the middle frame on
  // time, and the page's own work no task long enough to be seen. A frame is late now and then on a machine busy with other
  // work, and a fifth of them were under a heavy load; drawn whole, nine frames in ten were late, the middle one 180 to
  // 270 ms, and the longest task was over half a second.
  // Each is time as the machine gives it, and is held where the stretch was quiet (`machine.mjs`); on a busy machine (a
  // train's walk beside its builds had a gallery's wheel's longest task at 195 ms) it is said with why, and what the page
  // did is held by what it is, here and below: no bare band, the table not drawn again, nothing laid out for pointing,
  // every move lit the frame after (card 986).
  const heldIfQuiet = (said, ok, cost) => {
    if (ok) return;
    if (cost.machine.quiet) expect(said, false);
    console.log(`over: expected ${said}; ${cost.machine.said}`);
  };
  const onTime = (what, cost) =>
    heldIfQuiet(`${what} to keep to the screen's pace: its middle frame ${cost.middle} ms (at most 25), its longest task ${cost.longest} ms (at most 150), ${cost.slow} of ${cost.frames} frames over 34 ms (at most one in three)`, cost.middle <= 25 && cost.longest <= 150 && cost.slow * 3 <= cost.frames, cost);
  onTime('the wheel down', down);
  onTime('the wheel up', up);
  onTime('the pointer down the rows', pointed);
  // A jump draws a window of rows it had not: under a heavy load that took 233 ms, and drawn whole each took over 300.
  heldIfQuiet(`a jump along the scrollbar drawn within a task of 300 ms, the longest ${jump.longest} ms`, jump.longest <= 300, jump);
  // Pointing lays nothing out and draws nothing again: what is pointed at is shown by the style sheet alone.
  expect(`the table not drawn again while the pointer moves down it, and it was ${pointed.drawn} times`, pointed.drawn === 0);
  expect(`nothing laid out for pointing but the moves along the table (5), got ${pointed.laidOut} layouts in ${pointed.layout} ms`, pointed.laidOut <= 10);
  heldIfQuiet(`the layouts for pointing within 100 ms, they took ${pointed.layout} ms`, pointed.layout <= 100, pointed);
  expect(`what was pointed at lit at the frame after each move, and it lagged ${pointed.lagged} times`, pointed.lagged === 0);

  // ---- where a scroll comes to rest, the rows there are drawn -------------------------------------------------------
  const bareNow = () => page.evaluate(() => window.__bare());
  for (const part of [0.95, 0.33, 0, 0.5, 1]) {
    await scroller.evaluate((one, part) => (one.scrollTop = part * (one.scrollHeight - one.clientHeight)), part);
    await settle();
    expect(`the rows drawn wherever the table is scrolled to, at ${part} of it bare at ${await bareNow()}`, (await bareNow()) === null);
  }
  const ranked = () => page.locator('table.grid tbody tr[data-row]').evaluateAll((rows) => rows.map((row) => row.dataset.row));
  const all = () => page.evaluate(async () => (await (await fetch('/api/board/shop', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json()).items);
  // Scrolled to the very end the last card is drawn, and at the start the first.
  const cards = await all();
  const byNumber = [...cards].sort((a, b) => a.number - b.number).map((one) => one.id);
  expect(`the last card drawn at the end, ${byNumber.at(-1)}, got ${(await ranked()).at(-1)}`, (await ranked()).at(-1) === byNumber.at(-1));

  // ---- the keys that scroll: End and Home, from a cell that is pressed and from what scrolls ------------------------
  await scroller.evaluate((one) => (one.scrollTop = 0));
  await settle();
  const firstCell = page.locator('table.grid tbody tr[data-row] td.grid-title button.cell').first();
  await firstCell.focus();
  await page.keyboard.press('Tab');
  const tabbed = await page.evaluate(() => document.activeElement?.closest('td')?.previousElementSibling?.classList.contains('grid-title') ?? false);
  expect('Tab from a row\'s title to go to the cell beside it', tabbed);
  await page.keyboard.press('End');
  await page.waitForFunction((last) => [...document.querySelectorAll('table.grid tbody tr[data-row]')].at(-1)?.dataset.row === last, byNumber.at(-1));
  await settle();
  expect(`the rows drawn at the end that End went to, bare at ${await bareNow()}`, (await bareNow()) === null);
  const keyed = await page.evaluate(() => document.activeElement?.classList.contains('grid-scroll') || document.activeElement?.closest('.grid-scroll') !== null);
  expect('the keyboard still in the table once the cell that had it is no longer drawn', keyed);
  await page.keyboard.press('Home');
  await page.waitForFunction((first) => document.querySelector('table.grid tbody tr[data-row]')?.dataset.row === first, byNumber[0]);

  // ---- sorted: by what a card is called, the other way, the whole of it in order -------------------------------------
  const grid = page.locator('table.grid');
  const headOf = (name) => grid.locator('thead th[data-column]', { has: page.locator('.grid-head .truncate', { hasText: new RegExp(`^${name}$`) }) }).locator('.grid-head');
  const menu = page.locator('.headmenu');
  const choose = async (column, name) => {
    await headOf(column).click();
    await menu.waitFor();
    await menu.getByRole('menuitem', { name }).or(menu.getByRole('menuitemcheckbox', { name })).or(menu.getByRole('menuitemradio', { name })).click();
    await menu.waitFor({ state: 'detached' });
  };
  await choose('Title', 'Sort descending');
  const down_ = [...cards].sort((a, b) => b.title.toLowerCase().localeCompare(a.title.toLowerCase()) || a.number - b.number).map((one) => one.id);
  await page.waitForFunction((first) => document.querySelector('table.grid tbody tr[data-row]')?.dataset.row === first, down_[0]);
  await scroller.evaluate((one) => (one.scrollTop = one.scrollHeight));
  await page.waitForFunction((last) => [...document.querySelectorAll('table.grid tbody tr[data-row]')].at(-1)?.dataset.row === last, down_.at(-1));
  const tail = await ranked();
  expect(`the cards drawn at the end in the order sorted, got ${tail.slice(-5).join(' ')}`, tail.join(' ') === down_.slice(-tail.length).join(' '));
  await choose('Title', 'Sort descending');
  await scroller.evaluate((one) => (one.scrollTop = 0));
  await page.waitForFunction((first) => document.querySelector('table.grid tbody tr[data-row]')?.dataset.row === first, byNumber[0]);

  // ---- gathered in bands by status: a head for each, windowed with the rows, folded and opened ----------------------
  await choose('Status', 'Group');
  await page.locator('table.grid tr.grid-gathered').first().waitFor();
  const heads = () => page.locator('table.grid tr.grid-gathered').allInnerTexts().then((all) => all.map((one) => one.replace(/[▾▸\s]+/g, ' ').trim()));
  const each = CARDS / columns.length;
  expect(`the first band's head to say ${columns[0]} and its ${each} cards, got ${(await heads())[0]}`, (await heads())[0] === `${columns[0]} ${each}`);
  await scroller.evaluate((one) => (one.scrollTop = one.scrollHeight));
  // At the end, the last card of the last band: the cards of the last column, in the order they were made.
  const lastOfLast = cards.filter((one) => one.status === columns.at(-1)).sort((a, b) => a.number - b.number).at(-1).id;
  await page.waitForFunction((last) => [...document.querySelectorAll('table.grid tbody tr[data-row]')].at(-1)?.dataset.row === last, lastOfLast);
  await settle();
  expect(`the last band's rows drawn at the end with no bare band, bare at ${await bareNow()}`, (await bareNow()) === null);
  await scroller.evaluate((one) => (one.scrollTop = 0));
  await settle();
  await page.locator('table.grid tr.grid-gathered').first().getByRole('button').click();
  await page.waitForFunction((second) => document.querySelectorAll('table.grid tr.grid-gathered')[1]?.textContent.includes(second), columns[1]);
  const folded = await page.evaluate(() => {
    const [a, b] = document.querySelectorAll('table.grid tr.grid-gathered');
    return a.nextElementSibling === b;
  });
  expect('a folded band to have nothing between its head and the next', folded);
  expect(`the rows of the band under it drawn, bare at ${await bareNow()}`, (await bareNow()) === null);
  await page.locator('table.grid tr.grid-gathered').first().getByRole('button').click();
  await choose('Status', 'Ungroup');
  await page.waitForFunction(() => document.querySelectorAll('table.grid tr.grid-gathered').length === 0);

  // ---- a cell changed where it is, and a card opened by its row's Open ------------------------------------------------
  await scroller.evaluate((one) => (one.scrollTop = 0));
  await settle();
  const second = cards.find((one) => one.id === byNumber[1]);
  await page.getByRole('button', { name: `Title of ${second.title}`, exact: true }).click();
  const input = grid.locator('td.editing input');
  await input.fill('Renamed where it is');
  await input.press('Enter');
  await grid.locator(`tr[data-row="${second.id}"] td.grid-title`).getByText('Renamed where it is').waitFor();
  expect('the card itself renamed', (await all()).find((one) => one.id === second.id)?.title === 'Renamed where it is');
  const row = grid.locator(`tr[data-row="${second.id}"]`);
  await row.hover();
  await page.screenshot({ path: `${out}/boardrows-1-pointed.png` });
  await row.getByRole('button', { name: 'Open Renamed where it is' }).click();
  // The card in the drawer, its title where it is changed.
  await page.waitForFunction(() => {
    const drawer = document.querySelector('.drawer[data-rest]');
    return !!drawer && ([...drawer.querySelectorAll('input, textarea')].some((one) => one.value === 'Renamed where it is') || drawer.textContent.includes('Renamed where it is'));
  });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ---- the same cards as a list and as a gallery, which lay out only what is on the screen's way: to the same budget --
  for (const kind of ['List', 'Gallery']) {
    const { wheeled, moved, text } = await otherLayout(kind);
    console.log(text);
    onTime(`as a ${kind.toLowerCase()}, the wheel`, wheeled);
    onTime(`as a ${kind.toLowerCase()}, the pointer`, moved);
  }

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
