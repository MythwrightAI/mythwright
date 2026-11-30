// The side panel's edge dragged beside a board of a few hundred cards laid
// out in columns, where every width the panel is drawn at lays out the cards
// in sight again (`views/sideedge.tsx`, paced by `held.ts`). Where the
// browser keeps up, the drag is live: the panel and the board follow the
// pointer frame by frame, each frame to the budget `sideedge.mjs` holds,
// with next to nothing done in scripts at each. Where it does not (the
// browser slowed ten times over, a stand-in for the desktop window's WebKit
// drawn without a GPU), the drag sees its frames run long and goes on as a
// preview: only the edge's line moves, by a transform, with the width beside
// the pointer, following it within a pixel each frame; nothing of the page
// is laid out on the way (a column of the board is never at another width,
// and the browser says how long it spent laying out); and let go, the panel
// is laid out once, at the width it was let go at, with the edge where it
// ends. The next drag is a preview from its first frame; called off it
// leaves the panel as it was; the keyboard and pressing twice still lay it
// out at once. A picture of the preview is `sideslow-1-preview.png`.
//
//   DAEMON=../target/debug/factory node scripts/sideslow.mjs [out-dir]
//
// `CARDS=<n>` says how many cards the board has (three hundred), `THROTTLE=<n>`
// how many times slower the slow browser is (ten). `MEASURE=1` only says what
// a drag costs, as fast as the browser goes and slowed, for a build from
// before a change (`UI=<folder>` serves that build). The other environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'sideslow-data');
const home = join(out, 'sideslow-home');
const CARDS = Number(process.env.CARDS ?? 300);
const THROTTLE = Number(process.env.THROTTLE ?? 10);
/** How wide the panel usually is (`side.ts`). */
const USUAL = 252;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // A board and nothing that works it: no fleet takes a card while it is measured.
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');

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
  const page = await browser.newPage({ viewport: { width: 1920, height: 1000 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // The cards, in twenties at a time, spread over the board's columns, with words enough to wrap as a column narrows.
  await page.evaluate(
    async ({ cards }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      const columns = (await (await fetch('/api/board/shop', { headers: mine })).json()).columns;
      const labels = ['ui', 'board', 'tables', 'docs', 'fleet'];
      for (let at = 0; at < cards; at += 20)
        await Promise.all(
          Array.from({ length: Math.min(20, cards - at) }, async (_, one) => {
            const nth = at + one;
            const sent = await fetch('/api/board/shop/items', {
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

  // The board, in columns, beside the side panel.
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  await page.waitForFunction((cards) => document.querySelectorAll('.board .card').length >= cards, CARDS);
  await sideSettled(page);

  const edge = page.getByRole('separator', { name: 'Make the side panel wider or narrower' });
  /** How wide the panel is drawn, after the next frame is drawn. */
  const across = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(() => drawn(document.querySelector('.shell > .sidebar').getBoundingClientRect().width)))));
  /** Where the edge's line is drawn and where the panel ends, after the next frame is drawn. */
  const where = () =>
    page.evaluate(
      () =>
        new Promise((drawn) =>
          requestAnimationFrame(() =>
            requestAnimationFrame(() => {
              const box = document.querySelector('.side-edge').getBoundingClientRect();
              drawn({ line: box.left + box.width / 2, right: document.querySelector('.shell > .sidebar').getBoundingClientRect().right });
            }),
          ),
        ),
    );
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Performance.enable');
  const slowed = (rate) => cdp.send('Emulation.setCPUThrottlingRate', { rate });
  const spent = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map((one) => [one.name, one.value]));

  /** From here on, each frame's time, whether the edge was a preview at it, and every width the panel was laid out at. */
  const watch = () =>
    page.evaluate(async () => {
      const seen = { gaps: [], previewed: [], widths: [], columns: [], going: true, last: performance.now() };
      window.__seen = seen;
      // What an observer says first is where each stands as it begins, which is waited for before anything is done.
      const [panel, column] = [document.querySelector('.shell > .sidebar'), document.querySelector('.board > .column')];
      let begun = 2;
      let began;
      const begins = new Promise((told) => (began = told));
      seen.sized = new ResizeObserver((entries) => {
        for (const entry of entries) {
          if (begun > 0 && --begun === 0) began();
          else if (begun <= 0) (entry.target === panel ? seen.widths : seen.columns).push(Math.round(entry.borderBoxSize[0].inlineSize));
        }
      });
      seen.sized.observe(panel);
      seen.sized.observe(column);
      await begins;
      const tick = (now) => {
        seen.gaps.push(now - seen.last);
        seen.last = now;
        seen.previewed.push(document.querySelector('.side-edge')?.classList.contains('previewing') ?? false);
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
  const watched = () =>
    page.evaluate(() => {
      const seen = window.__seen;
      seen.going = false;
      seen.sized.disconnect();
      const gaps = seen.gaps.slice(1);
      const sorted = [...gaps].sort((a, b) => a - b);
      const from = seen.previewed.indexOf(true);
      return {
        frames: gaps.length,
        middle: Math.round(sorted[Math.floor(sorted.length / 2)] ?? 0),
        slowest: Math.round(sorted.at(-1) ?? 0),
        slow: gaps.filter((gap) => gap > 34).length,
        // The frame at which the preview began, and what the frames after it took.
        previewFrom: from,
        after: from < 0 ? null : (() => { const later = gaps.slice(from + 1).sort((a, b) => a - b); return { frames: later.length, middle: Math.round(later[Math.floor(later.length / 2)] ?? 0), slowest: Math.round(later.at(-1) ?? 0) }; })(),
        widths: seen.widths,
        columns: seen.columns,
        held: window.__held?.frames?.map((one) => Math.round(one)) ?? [],
      };
    });
  /** The edge dragged `by` across in `steps` quick moves from where it is, still held at the end; what it cost. */
  const drag = async (by, steps) => {
    const grip = await edge.boundingBox();
    const [x, y] = [grip.x + grip.width / 2, grip.y + 400];
    await page.mouse.move(x, y);
    await watch();
    const from = await spent();
    await page.mouse.down();
    await page.mouse.move(x + by, y, { steps });
    await where();
    const cost = await watched();
    const to = await spent();
    cost.layout = Math.round((to.LayoutDuration - from.LayoutDuration) * 1000);
    cost.layouts = to.LayoutCount - from.LayoutCount;
    cost.styles = Math.round((to.RecalcStyleDuration - from.RecalcStyleDuration) * 1000);
    cost.script = Math.round((to.ScriptDuration - from.ScriptDuration) * 1000);
    return { cost, x, y };
  };
  const said = (what, cost) =>
    console.log(
      `${what}: ${cost.frames} frames, the middle one ${cost.middle} ms, the slowest ${cost.slowest} ms, ${cost.slow} over 34 ms; ${cost.layout} ms laying out (${cost.layouts} times), ${cost.styles} ms working out styles and ${cost.script} ms in scripts; the panel laid out at ${cost.widths.length} widths and a column of the board at ${cost.columns.length}; ` +
        (cost.previewFrom < 0 ? 'live all the way' : `a preview from frame ${cost.previewFrom}, the frames after it ${cost.after.middle} ms in the middle and ${cost.after.slowest} ms at the slowest`) +
        (cost.held.length ? `; the frames the edge measured: ${cost.held.join(' ')}` : ''),
    );

  // ---- as fast as the browser goes: live, as before ------------------------------------------------------------------
  const quick = await drag(300, 60);
  said(`as fast as it goes, 300 across in 60 steps beside ${CARDS} cards`, quick.cost);
  await page.mouse.up();
  const quickLeft = await across();
  // ---- slowed: it goes on as a preview ------------------------------------------------------------------------------
  await slowed(THROTTLE);
  const slow = await drag(-200, 40);
  said(`slowed ${THROTTLE} times, 200 back in 40 steps`, slow.cost);
  if (process.env.MEASURE) {
    await page.mouse.up();
    throw new Error('measured only');
  }
  expect(`the drag live where the browser keeps up, got a preview from frame ${quick.cost.previewFrom}`, quick.cost.previewFrom < 0);
  expect(`the panel and the board to follow the pointer where the browser keeps up, at ${quick.cost.widths.length} and ${quick.cost.columns.length} widths`, quick.cost.widths.length > 10 && quick.cost.columns.length > 10);
  expect(`the panel where the pointer was let go, ${USUAL + 300}, got ${quickLeft}`, Math.abs(quickLeft - (USUAL + 300)) <= 1);
  // Nothing on the page works at each width (an observer told of a size, an effect measuring): what a frame costs is the browser's.
  expect(`next to nothing done in scripts at each frame of the drag, got ${quick.cost.script} ms over ${quick.cost.frames} frames`, quick.cost.script <= 3 * quick.cost.frames);
  expect(`the drag to keep to the screen's pace where the browser keeps up, its middle frame ${quick.cost.middle} ms (at most 25) and its slowest ${quick.cost.slowest} ms (at most 150)`, quick.cost.middle <= 25 && quick.cost.slowest <= 150);

  expect(`the drag to go on as a preview where the browser is slowed ${THROTTLE} times`, slow.cost.previewFrom >= 0);
  // What the preview's frames take is the slowed browser's own pace with nothing laid out: a frame of the screen, or two.
  expect(`the preview's frames to keep to the screen's pace slowed, the middle one ${slow.cost.after.middle} ms (at most 40)`, slow.cost.after.middle <= 40);
  const held = await where();
  expect(`the edge's line where the pointer is, ${slow.x - 200}, got ${held.line}`, Math.abs(held.line - (slow.x - 200)) <= 1);
  const panelHeld = await across();
  expect(`the panel not laid out at the pointer's width while it is a preview, got ${panelHeld}`, Math.abs(panelHeld - (USUAL + 300 - 200)) > 20);
  const saysHeld = await page.locator('.side-edge .edge-says').textContent();
  expect(`the width it would be said beside the pointer, ${USUAL + 100}, got ${saysHeld}`, saysHeld?.includes(String(USUAL + 100)));
  await page.screenshot({ path: `${out}/sideslow-1-preview.png`, clip: { x: Math.max(0, slow.x - 400), y: 60, width: 640, height: 600 } });
  // In small moves, a frame between each: the line within a pixel of the pointer every frame, the page not laid out.
  for (let nth = 1; nth <= 10; nth += 1) {
    await page.mouse.move(slow.x - 200 + nth * 5, slow.y);
    const now = await where();
    expect(`the line to follow the pointer within a pixel each frame, at ${slow.x - 200 + nth * 5} got ${now.line}`, Math.abs(now.line - (slow.x - 200 + nth * 5)) <= 1);
  }
  await page.mouse.move(slow.x - 200, slow.y);
  await page.mouse.up();
  const slowLeft = await across();
  expect(`the panel laid out at the width it was let go at, ${USUAL + 100}, got ${slowLeft}`, Math.abs(slowLeft - (USUAL + 100)) <= 1);
  const atRest = await where();
  expect(`the edge where the panel ends once let go, at ${atRest.line} with the panel ending at ${atRest.right}`, Math.abs(atRest.line - atRest.right) <= 3);
  expect(`the edge to say how wide it was left, got ${await edge.getAttribute('aria-valuenow')}`, Number(await edge.getAttribute('aria-valuenow')) === USUAL + 100);
  expect('the preview gone once let go', (await page.locator('.side-edge.previewing').count()) === 0);

  // ---- the next drag: a preview from the first frame, nothing of the page laid out on the way -------------------------
  const next = await drag(120, 30);
  said(`slowed, the next drag, 120 across in 30 steps`, next.cost);
  expect(`the next drag a preview from its first frame, the panel laid out at no width on the way, got ${next.cost.widths.join(' ')}`, next.cost.previewFrom >= 0 && next.cost.widths.length === 0);
  // What is laid out while it is a preview is the width said beside the pointer, a box of its own size, and nothing else.
  expect(`the board not laid out at another width while it is a preview, got a column at ${next.cost.columns.join(' ')}`, next.cost.columns.length === 0);
  // And what each layout costs, slowed ten times, is less than half of what one of the live drag cost as fast as the browser goes.
  const each = (cost) => cost.layout / Math.max(1, cost.layouts);
  expect(`next to nothing laid out while it is a preview, ${each(next.cost).toFixed(1)} ms a layout slowed against ${each(quick.cost).toFixed(1)} ms live as fast as it goes`, each(next.cost) * 2 < each(quick.cost));
  expect(`the next drag's frames to keep to the screen's pace slowed, the middle one ${next.cost.middle} ms (at most 40)`, next.cost.middle <= 40);
  await page.mouse.up();
  expect(`the panel laid out at the width it was let go at, ${USUAL + 220}, got ${await across()}`, Math.abs((await across()) - (USUAL + 220)) <= 1);
  const again = await where();
  expect(`the edge where the panel ends, at ${again.line} with the panel ending at ${again.right}`, Math.abs(again.line - again.right) <= 3);

  // ---- called off: as wide as when it was taken hold of -------------------------------------------------------------
  await drag(-60, 6);
  await page.evaluate(() => document.querySelector('.side-edge').dispatchEvent(new PointerEvent('pointercancel', { bubbles: true })));
  await page.mouse.up();
  const calledOff = await across();
  expect(`a drag called off to leave the panel as it was, ${USUAL + 220}, got ${calledOff}`, Math.abs(calledOff - (USUAL + 220)) <= 1 && (await page.locator('.side-edge.previewing').count()) === 0);

  // ---- the keyboard and pressing twice lay it out at once -----------------------------------------------------------
  await edge.focus();
  await page.keyboard.press('ArrowLeft');
  expect(`an arrow to make the panel a step narrower, ${USUAL + 196}, got ${await across()}`, Math.abs((await across()) - (USUAL + 196)) <= 1);
  const kept = await edge.boundingBox();
  await page.mouse.dblclick(kept.x + kept.width / 2, kept.y + 300);
  expect(`pressing the edge twice to make it as wide as it usually is, got ${await across()}`, Math.abs((await across()) - USUAL) <= 1);
  const usual = await where();
  expect(`the edge where the panel ends, at ${usual.line} with the panel ending at ${usual.right}`, Math.abs(usual.line - usual.right) <= 3);

  await slowed(1);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed && !(process.env.MEASURE && failed.message === 'measured only')) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
