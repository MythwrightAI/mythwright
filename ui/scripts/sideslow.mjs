// The side panel's edge dragged beside pages that cost a good deal to lay
// out, in a browser slowed several times (a stand-in for the desktop
// window's WebKit drawn without a GPU): a board of a few hundred cards in
// columns, and a topic that is a long list (`views/sideedge.tsx`). The
// panel itself follows the pointer: at each frame its edge is within a few
// pixels of where the pointer was as that frame was drawn, the edge's line
// is where the panel ends, and the panel is drawn over the page beside,
// which stays where it was until the edge is let go (card 1055: the page
// is never shown pushed off the window); the page beside is not laid out on the way
// (an observer is told of no size of it, nor of a column of the board or
// of the topic); what a layout on the way costs, and laying the page out
// once as the edge is let go, are said;
// let go, the page is laid out once at the width it was let go at, with
// nothing left moved, and called off it is as it was. The keyboard and
// pressing twice lay it out at once.
//
//   DAEMON=../target/debug/factory node scripts/sideslow.mjs [out-dir]
//
// `CARDS=<n>` says how many cards the board has (three hundred), `ITEMS=<n>`
// how long the topic's list is (six hundred), `TOPICS=<n>` how many other
// topics the side panel lists beside it (two hundred), `THROTTLE=<n>` how many times
// slower the browser is (eight). `MEASURE=1` only says what each drag cost,
// frame by frame, for a build from before a change (`UI=<folder>` serves that
// build). The other environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// the side panel's edge with the browser slowed eight times
// (`Emulation.setCPUThrottlingRate`, `THROTTLE=<n>`) beside a board of three hundred
// cards in columns and beside a topic that is a list of six hundred, two hundred
// topics in the panel's tree: out, back and narrower than it was, the panel's edge
// within 3 px of the pointer at every frame, the line at the panel's edge, the page
// beside against it (the room it has not taken drawn as its ground) and never laid
// out at another width; let go, laid out once with nothing left moved; called off,
// as it was; the keyboard and pressing twice. Says what each drag cost, frame by
// frame with `FRAMES=1`; `MEASURE=1` only says (`UI=<folder>` for another build).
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

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'sideslow-data');
const home = join(out, 'sideslow-home');
const CARDS = Number(process.env.CARDS ?? 300);
const ITEMS = Number(process.env.ITEMS ?? 600);
const TOPICS = Number(process.env.TOPICS ?? 200);
const THROTTLE = Number(process.env.THROTTLE ?? 8);
const MEASURE = Boolean(process.env.MEASURE);
/** How wide the panel usually is (`side.ts`), and how far from the pointer its edge may be at a frame. */
const [USUAL, NEAR] = [252, 3];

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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // A board and nothing that works it: no fleet takes a card while it is measured.
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  // A topic that is a long list, its items long enough to wrap where the page is narrow.
  const list = Array.from({ length: ITEMS }, (_, nth) => `- An item of the list, number ${nth}, with a few words more so that it wraps where the page is narrow`);
  await cli('page', 'make', '--discussion', 'A long list', '--body', ['## What there is', ...list].join('\n'));
  // And topics enough that the side panel's own tree is long, each with a name long enough to be cut off at its end.
  for (let at = 0; at < TOPICS; at += 10) await Promise.all(Array.from({ length: Math.min(10, TOPICS - at) }, (_, one) => cli('page', 'make', '--discussion', `Another topic, number ${at + one}, with a name long enough to be cut off`)));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok && !MEASURE) throw new Error(`expected ${what}`);
  };
  const page = await browser.newPage({ viewport: { width: 1920, height: 1000 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(60_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // The cards, in twenties at a time, spread over the board's columns, with words enough to wrap as a column narrows;
  // each sent once more where the browser dropped it as the network changed (`networked.mjs`).
  await sendsAgain(page);
  await page.evaluate(
    async ({ cards }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      const columns = (await (await window.sentAgain('/api/board/shop', { headers: mine })).json()).columns;
      const labels = ['ui', 'board', 'tables', 'docs', 'fleet'];
      for (let at = 0; at < cards; at += 20)
        await Promise.all(
          Array.from({ length: Math.min(20, cards - at) }, async (_, one) => {
            const nth = at + one;
            const sent = await window.sentAgain('/api/board/shop/items', {
              method: 'POST',
              headers: mine,
              body: JSON.stringify({ title: `A card on the board, number ${nth}, with a few words more so that it wraps`, status: columns[nth % columns.length], labels: [labels[nth % labels.length], labels[(nth * 3) % labels.length]] }),
            });
            if (!sent.ok) throw new Error(await sent.text());
          }),
        );
    },
    { cards: CARDS },
  );

  const edge = page.getByRole('separator', { name: 'Make the side panel wider or narrower' });
  /** How wide the panel is drawn, after the next frame is drawn. */
  const across = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(() => drawn(document.querySelector('.shell > .sidebar').getBoundingClientRect().width)))));
  /** After the next frame is drawn: where the edge's line is, where the panel ends, where the page beside begins and how wide it is laid out. */
  const where = () =>
    page.evaluate(
      () =>
        new Promise((drawn) =>
          requestAnimationFrame(() =>
            requestAnimationFrame(() => {
              const box = document.querySelector('.side-edge').getBoundingClientRect();
              const main = document.querySelector('.main');
              drawn({ line: box.left + box.width / 2, right: document.querySelector('.shell > .sidebar').getBoundingClientRect().right, begins: main.getBoundingClientRect().left, laid: main.offsetWidth, moved: getComputedStyle(main).transform });
            }),
          ),
        ),
    );
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Performance.enable');
  const slowed = (rate) => cdp.send('Emulation.setCPUThrottlingRate', { rate });
  const spent = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map((one) => [one.name, one.value]));

  /**
   * From here on, at each frame: how long it took, where the pointer was as it began, and where the panel's edge,
   * the edge's line and the page beside were drawn in it (read as the next begins, when nothing is waiting to be laid
   * out); and every size an observer is told of the page beside, `beside` being what in it to watch besides.
   */
  const watch = (beside) =>
    page.evaluate(async (beside) => {
      const seen = { rows: [], resized: [], going: true, x: null };
      window.__seen = seen;
      seen.pointed = (event) => (seen.x = event.clientX);
      window.addEventListener('pointermove', seen.pointed, true);
      const [panel, line, main] = [document.querySelector('.shell > .sidebar'), document.querySelector('.side-edge'), document.querySelector('.main')];
      const watched = [main, document.querySelector(beside)];
      // What an observer says first is where each stands as it begins, which is waited for before anything is done.
      let first = watched.length;
      let began;
      const begins = new Promise((told) => (began = told));
      seen.sized = new ResizeObserver((entries) => {
        for (const entry of entries) {
          if (first > 0) {
            if (--first === 0) began();
          } else seen.resized.push(`${entry.target.className.split(' ')[0]} ${Math.round(entry.borderBoxSize[0].inlineSize)}`);
        }
      });
      for (const one of watched) seen.sized.observe(one);
      await begins;
      const tick = (now) => {
        const box = line.getBoundingClientRect();
        seen.rows.push({ at: now, x: seen.x, right: panel.getBoundingClientRect().right, line: box.left + box.width / 2, begins: main.getBoundingClientRect().left });
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    }, beside);
  const watched = () =>
    page.evaluate(() => {
      const seen = window.__seen;
      seen.going = false;
      seen.sized.disconnect();
      window.removeEventListener('pointermove', seen.pointed, true);
      // What frame n drew is read as frame n + 1 begins; the pointer, as frame n began. Frames before the pointer moved are left out.
      const rows = seen.rows;
      const frames = rows.slice(1).map((row, nth) => ({ took: row.at - rows[nth].at, x: rows[nth].x, right: row.right, line: row.line, begins: row.begins })).filter((one) => one.x !== null);
      const sorted = (values) => [...values].sort((a, b) => a - b);
      const middle = (values) => Math.round(sorted(values)[Math.floor(values.length / 2)] ?? 0);
      const most = (values) => Math.round(sorted(values).at(-1) ?? 0);
      const away = frames.slice(1).map((one) => Math.abs(one.right - one.x));
      const loose = frames.map((one) => Math.abs(one.line - one.right));
      const gap = frames.map((one) => Math.abs(one.begins - one.right));
      const took = frames.slice(1).map((one) => one.took);
      return { frames: frames.length, middle: middle(took), slowest: most(took), away: { middle: middle(away), most: most(away), all: away.map(Math.round) }, loose: most(loose), gap: most(gap), resized: seen.resized };
    });
  /** The edge dragged `by` across in `steps` quick moves from `x`, taken hold of there unless it is held already, still held at the end; what it cost. */
  const drag = async (beside, by, steps, x, y, held = false) => {
    if (!held) await page.mouse.move(x, y);
    await watch(beside);
    const from = await spent();
    if (!held) await page.mouse.down();
    await page.mouse.move(x + by, y, { steps });
    await where();
    const cost = await watched();
    const to = await spent();
    cost.layout = Math.round((to.LayoutDuration - from.LayoutDuration) * 1000);
    cost.layouts = to.LayoutCount - from.LayoutCount;
    cost.styles = Math.round((to.RecalcStyleDuration - from.RecalcStyleDuration) * 1000);
    return cost;
  };
  const said = (what, cost) =>
    console.log(
      `${what}: ${cost.frames} frames, the middle one ${cost.middle} ms, the slowest ${cost.slowest} ms; the panel's edge from the pointer ${cost.away.middle} px in the middle frame and ${cost.away.most} at the most, ` +
        `the line from the panel's edge ${Math.round(cost.loose)} px and the page beside from it ${Math.round(cost.gap)} px at the most; ${cost.layout} ms laying out (${cost.layouts} times) and ${cost.styles} ms working out styles; ` +
        `the page beside resized ${cost.resized.length} times` +
        (process.env.FRAMES ? `\n  from the pointer, frame by frame: ${cost.away.all.join(' ')}` : ''),
    );

  /** The edge dragged out and back beside a page, slowed, frame by frame; let go, called off, the keyboard and pressing twice. */
  const besideOf = async (name, beside) => {
    await slowed(THROTTLE);
    const grip = await edge.boundingBox();
    const [x, y] = [grip.x + grip.width / 2, grip.y + 400];
    const from = await across();
    const wider = await drag(beside, 300, 60, x, y);
    said(`beside ${name}, slowed ${THROTTLE} times, 300 across in 60 steps`, wider);
    // Held, the panel lies over the page beside, which has not moved (card 1055).
    expect(`the panel drawn over the page beside ${name} while its edge is held`, await page.evaluate(() => document.querySelector('.shell > .sidebar')?.classList.contains('side-over') === true));
    const back = await drag(beside, -200, 40, x + 300, y, true);
    said(`and 200 back in 40 steps`, back);
    const narrower = await drag(beside, -150, 30, x + 100, y, true);
    said(`and 150 further, narrower than it was, in 30 steps`, narrower);
    for (const [cost, how] of [[wider, 'wider'], [back, 'back'], [narrower, 'narrower than it was']]) {
      expect(`the panel's edge within ${NEAR} px of the pointer at every frame of the drag ${how} beside ${name}, got ${cost.away.all.join(' ')}`, cost.away.most <= NEAR);
      expect(`the edge's line where the panel ends at every frame ${how} beside ${name}, ${Math.round(cost.loose)} px from it at the most`, cost.loose <= 1);
      expect(`the page beside ${name} not laid out at another width on the way ${how}, got ${cost.resized.join(', ')}`, cost.resized.length === 0);
    }
    const held = await where();
    expect(`the page beside laid out at the width it had while the edge is held, ${1920 - 44 - from}, got ${held.laid}`, Math.abs(held.laid - (1920 - 44 - from)) <= 1);
    await page.screenshot({ path: `${out}/sideslow-${name.split(' ').at(-1)}-held.png` });
    const before = await spent();
    await page.mouse.up();
    const left = await where();
    const after = await spent();
    // What laying the page beside out once costs, against what a layout cost at each frame of the drag (the panel's own): said, not
    // held to anything, as a topic in its reading column costs next to nothing to lay out at another width in Chromium.
    const once = Math.round((after.LayoutDuration - before.LayoutDuration) * 1000);
    const each = (cost) => cost.layout / Math.max(1, cost.layouts);
    console.log(`let go beside ${name}: ${once} ms laying out, against ${[wider, back, narrower].map((one) => each(one).toFixed(1)).join(', ')} ms a layout on the way`);
    expect(`beside ${name}, the panel laid out at the width it was let go at, ${from - 50}, got ${left.right - 44}`, Math.abs(left.right - 44 - (from - 50)) <= 1);
    expect(`and the page beside laid out at the room left it, ${1920 - 44 - from + 50}, got ${left.laid} and nothing left moved (${left.moved})`, Math.abs(left.laid - (1920 - 44 - from + 50)) <= 1 && left.moved === 'none' && Math.abs(left.begins - left.right) <= 1);
    expect(`the edge where the panel ends once let go, at ${left.line} with the panel ending at ${left.right}`, Math.abs(left.line - left.right) <= 1);
    expect(`the edge to say how wide it was left, got ${await edge.getAttribute('aria-valuenow')}`, Number(await edge.getAttribute('aria-valuenow')) === from - 50);
    // Called off, as wide as when it was taken hold of, the page beside as it was.
    await page.mouse.move(left.line, y);
    await page.mouse.down();
    await page.mouse.move(left.line + 60, y, { steps: 6 });
    await where();
    await page.evaluate(() => document.querySelector('.side-edge').dispatchEvent(new PointerEvent('pointercancel', { bubbles: true })));
    await page.mouse.up();
    const calledOff = await where();
    expect(`a drag called off to leave the panel as it was, ${from - 50}, got ${calledOff.right - 44}, and the page beside (${calledOff.laid}, moved ${calledOff.moved})`, Math.abs(calledOff.right - 44 - (from - 50)) <= 1 && calledOff.moved === 'none' && Math.abs(calledOff.begins - calledOff.right) <= 1);
    // The keyboard and pressing twice lay it out at once.
    await edge.focus();
    await page.keyboard.press('ArrowRight');
    expect(`an arrow to make the panel a step wider, ${from - 26}, got ${await across()}`, Math.abs((await across()) - (from - 26)) <= 1);
    const kept = await edge.boundingBox();
    await page.mouse.dblclick(kept.x + kept.width / 2, kept.y + 300);
    const usual = await where();
    expect(`pressing the edge twice to make it as wide as it usually is, got ${usual.right - 44}, the edge at ${usual.line}`, Math.abs(usual.right - 44 - USUAL) <= 1 && Math.abs(usual.line - usual.right) <= 1);
    await slowed(1);
  };

  // ---- beside the board, in columns ---------------------------------------------------------------------------------
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  // Every card counted in the page's head, and each column's cards in sight drawn (a column draws only those, `boardcolumn.tsx`).
  await page.waitForFunction((cards) => document.querySelector('.view-head')?.textContent?.includes(`${cards} cards`) && document.querySelectorAll('.board .card').length > 0, CARDS);
  await sideSettled(page);
  await besideOf(`a board of ${CARDS} cards`, '.board > .column');

  // ---- beside a topic that is a long list ---------------------------------------------------------------------------
  // Read as anybody reads it, in its reading column: whoever may write a topic has it written in place, as the editor
  // (live editing), so the page is told whoever is signed in holds no `records:write`, as `reading.mjs` reads one.
  await page.route('**/api/me', async (route) => {
    const answer = await route.fetch();
    const me = await answer.json();
    if (!me.principal) return route.fulfill({ response: answer });
    me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read', 'themes:write', 'projects:read']);
    await route.fulfill({ response: answer, json: me });
  });
  // Read again, so that nothing the page learnt of the drag beside the board is carried to this one.
  await page.reload();
  await page.locator('.rail').waitFor();
  const topics = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
  if ((await topics.getAttribute('aria-pressed')) !== 'true') await topics.click();
  await page.getByRole('navigation', { name: 'Pages', exact: true }).locator('.topic-line .nav-item', { hasText: 'A long list' }).click();
  await page.waitForFunction((items) => document.querySelectorAll('.topic-post [role="listitem"]').length >= items, ITEMS);
  await sideSettled(page);
  await besideOf(`a topic of ${ITEMS} items`, '.topic-post');

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
