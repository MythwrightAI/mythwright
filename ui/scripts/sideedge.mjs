// The side panel's right edge, dragged beside a channel with a good deal
// said in it (`views/sideedge.tsx`, paced by `held.ts`): its line lit where
// the pointer rests on it and not while it is held; held, it follows the pointer frame by frame
// within a pixel, in small moves with a frame between each and in many
// quick ones, never going back on the way nor past the pointer, and in
// one big move it is where the pointer is the next frame; never past what
// it may be however far the pointer goes, the pointer keeping its shape
// over the page and nothing selected, nothing of a frame (`iframe`) taking
// the pointer, its line unlit with nothing fading; at every frame of a
// quick drag the panel's own edge is within a few pixels of where the
// pointer was as the frame was drawn, the line where the panel ends and
// the page beside against it, the page beside never laid out at another
// width (an observer is told of no size of it or of the channel), the
// shell keeping its width until the edge is let go, the width handed
// down to nothing in the page, the channel drawn again not once while it
// is held, and what each frame took said and held to a budget; let go, it is kept
// as it was left, after a reload too; pressed twice it is as wide as it
// usually is; and with the keyboard the arrows move it a step, with Shift
// a bigger one, Home and End to either end, each saying how wide it is
// (`aria-valuenow`). A picture of the edge pointed at is
// `sideedge-1-pointed.png`.
//
//   DAEMON=../target/debug/factory node scripts/sideedge.mjs [out-dir]
//
// `SAID=<n>` says how many things are said in the channel (a thousand).
// `MEASURE=1` only says what the quick drag and letting go cost, for a
// build from before a change; `THROTTLE=<n>` has the browser go n times
// slower. The other environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { sendsAgain } from './networked.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'sideedge-data');
const home = join(out, 'sideedge-home');
const SAID = Number(process.env.SAID ?? 1000);
/** How wide the panel usually is, and the most and least it may be in this window (`side.ts`). */
const [USUAL, LEAST, MOST] = [252, 180, 560];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await cli('channel', 'create', 'pantry', '--project', 'shop');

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
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const channels = page.getByRole('button', { name: 'Channels', exact: true });
  if ((await channels.getAttribute('aria-pressed')) !== 'true') await channels.click();
  await unfoldChannels(page);
  await page.locator('.nav').getByText('pantry', { exact: true }).click();
  await page.getByRole('heading', { name: '# pantry' }).waitFor();
  await sideAtRest(page).waitFor();

  // A good deal said in the channel, so that what is beside the panel is a page that costs something to lay out; each
  // message sent once more where the browser dropped it as the network changed (`networked.mjs`).
  await sendsAgain(page);
  await page.evaluate(
    async ({ said }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      const channel = (await (await window.sentAgain('/api/channels', { headers: mine })).json()).channels.find((one) => one.name === 'pantry');
      for (let at = 0; at < said; at += 10)
        await Promise.all(
          Array.from({ length: Math.min(10, said - at) }, async (_, one) => {
            const sent = await window.sentAgain(`/api/channels/${channel.id}/messages`, { method: 'POST', headers: mine, body: JSON.stringify({ body: `Something said, number ${at + one}, with a few more words so that it wraps when the channel is narrow.` }) });
            if (!sent.ok) throw new Error(await sent.text());
          }),
        );
    },
    { said: SAID },
  );
  await page.waitForFunction((said) => document.querySelectorAll('.channel .messages > .message').length >= said, SAID, { timeout: 300_000 });
  // The channel is at rest before the edge is taken hold of: what was just said there has been drawn.
  for (let last = -1, still = 0, tries = 0; still < 3 && tries < 60; tries += 1) {
    const now = await page.evaluate(() => window.__drawn?.channel ?? 0);
    still = now === last ? still + 1 : 0;
    last = now;
    await page.waitForTimeout(200);
  }

  const edge = page.getByRole('separator', { name: 'Make the side panel wider or narrower' });
  /** How wide the panel is drawn, after the next frame is drawn. */
  const across = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(() => drawn(document.querySelector('.shell > .sidebar').getBoundingClientRect().width)))));
  const said = async () => Number(await edge.getAttribute('aria-valuenow'));
  const line = () => edge.evaluate((one) => getComputedStyle(one, '::after').backgroundColor);
  const unlit = (colour) => colour === 'rgba(0, 0, 0, 0)' || colour === 'transparent';
  expect(`the panel as wide as it usually is, got ${await across()}`, Math.abs((await across()) - USUAL) <= 1);
  const grip = await edge.boundingBox();
  const [x0, y] = [grip.x + grip.width / 2, grip.y + 400];

  /**
   * Counts what the panel is drawn as at each frame from here on, how long each frame took, and the channel drawn; and at
   * each frame where the pointer was as it began and where the panel's edge, the edge's line and the page beside were
   * drawn in it (read as the next begins, when nothing is waiting to be laid out), and every size an observer is told of
   * the page beside and of the channel in it.
   */
  const watch = () =>
    page.evaluate(async () => {
      const seen = { widths: [], gaps: [], rows: [], resized: [], longest: 0, going: true, last: performance.now(), drawn: window.__drawn?.channel ?? 0, x: null };
      window.__seen = seen;
      seen.pointed = (event) => (seen.x = event.clientX);
      window.addEventListener('pointermove', seen.pointed, true);
      const [panel, line, main] = [document.querySelector('.shell > .sidebar'), document.querySelector('.side-edge'), document.querySelector('.main')];
      // The first each observer says is where it stands as it begins, which is waited for before anything is done.
      let first = 3;
      let begun;
      const begins = new Promise((told) => (begun = told));
      const started = () => --first === 0 && begun();
      let panelFirst = true;
      seen.sized = new ResizeObserver((entries) => {
        if (panelFirst) return void ((panelFirst = false), started());
        for (const entry of entries) seen.widths.push(Math.round(entry.borderBoxSize[0].inlineSize * 10) / 10);
      });
      seen.sized.observe(panel);
      let besideFirst = 2;
      seen.beside = new ResizeObserver((entries) => {
        for (const entry of entries) {
          if (besideFirst > 0) {
            besideFirst -= 1;
            started();
          } else seen.resized.push(`${entry.target.className.split(' ')[0]} ${Math.round(entry.borderBoxSize[0].inlineSize)}`);
        }
      });
      seen.beside.observe(main);
      seen.beside.observe(document.querySelector('.channel > .split'));
      await begins;
      const tick = (now) => {
        seen.gaps.push(now - seen.last);
        seen.last = now;
        const box = line.getBoundingClientRect();
        seen.rows.push({ x: seen.x, right: panel.getBoundingClientRect().right, line: box.left + box.width / 2, begins: main.getBoundingClientRect().left });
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
      seen.sized.disconnect();
      seen.beside.disconnect();
      seen.tasks.disconnect();
      window.removeEventListener('pointermove', seen.pointed, true);
      const widths = seen.widths;
      const gaps = seen.gaps.slice(1).sort((a, b) => a - b);
      // What frame n drew is read as frame n + 1 begins; the pointer, as frame n began; frames before it moved left out.
      const rows = seen.rows;
      const frames = rows.slice(1).map((row, nth) => ({ x: rows[nth].x, right: row.right, line: row.line, begins: row.begins })).filter((one) => one.x !== null);
      const most = (values) => Math.round(Math.max(0, ...values));
      const away = frames.slice(1).map((one) => Math.round(Math.abs(one.right - one.x)));
      return {
        widths, frames: gaps.length, middle: Math.round(gaps[Math.floor(gaps.length / 2)] ?? 0), slowest: Math.round(gaps.at(-1) ?? 0), slow: gaps.filter((gap) => gap > 34).length, longest: Math.round(seen.longest), drawn: (window.__drawn?.channel ?? 0) - seen.drawn,
        away, loose: most(frames.map((one) => Math.abs(one.line - one.right))), gap: most(frames.map((one) => Math.abs(one.begins - frames[0].begins))), resized: seen.resized,
      };
    });

  // What the browser itself spent working out styles and laying out, from its own counts (`THROTTLE=<n>` slows it n times).
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Performance.enable');
  if (process.env.THROTTLE) await cdp.send('Emulation.setCPUThrottlingRate', { rate: Number(process.env.THROTTLE) });
  const spent = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map((one) => [one.name, one.value]));

  // ---- many quick moves: 300 across in 60 steps, as fast as they are sent ---------------------------------------------
  const quick = async () => {
    await page.mouse.move(x0, y);
    await watch();
    const from = await spent();
    await page.mouse.down();
    await page.mouse.move(x0 + 300, y, { steps: 60 });
    const there = await across();
    const to = await spent();
    const cost = await watched();
    cost.styles = Math.round((to.RecalcStyleDuration - from.RecalcStyleDuration) * 1000);
    cost.layout = Math.round((to.LayoutDuration - from.LayoutDuration) * 1000);
    cost.restyled = to.RecalcStyleCount - from.RecalcStyleCount;
    return { there, cost };
  };
  /** What letting go of the edge costs: the frames after it, and the channel drawn again. */
  const release = async () => {
    await watch();
    await page.mouse.up();
    await across();
    await page.waitForTimeout(300);
    return watched();
  };
  if (process.env.MEASURE) {
    const { there, cost } = await quick();
    const let_ = await release();
    console.log(`let go: the slowest frame ${let_.slowest} ms, the longest task ${let_.longest} ms, the channel drawn ${let_.drawn} times`);
    console.log(`measured: ${SAID} said, 300 across in 60 steps, to ${there}: ${cost.frames} frames, the middle one ${cost.middle} ms, the slowest ${cost.slowest} ms, ${cost.slow} over 34 ms, the longest task ${cost.longest} ms, the channel drawn ${cost.drawn} times; ${cost.styles} ms working out styles (${cost.restyled} times) and ${cost.layout} ms laying out`);
    throw new Error('measured only');
  }

  // ---- pointed at, its line is lit a moment later ---------------------------------------------------------------------
  expect(`the edge's line unlit where nothing points at it, got ${await line()}`, unlit(await line()));
  await page.mouse.move(x0, y);
  await page.waitForFunction(() => {
    const colour = getComputedStyle(document.querySelector('.side-edge'), '::after').backgroundColor;
    return colour !== 'rgba(0, 0, 0, 0)' && colour !== 'transparent';
  });
  // Lit in grey, never in the accent.
  const [litIn, accent] = await page.evaluate(() => {
    const probe = document.createElement('span');
    probe.style.background = 'var(--accent)';
    document.body.append(probe);
    const said = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return [getComputedStyle(document.querySelector('.side-edge'), '::after').backgroundColor, said];
  });
  expect(`the edge's line lit in grey, not the accent, got ${litIn} (the accent is ${accent})`, litIn !== accent);
  await page.screenshot({ path: `${out}/sideedge-1-pointed.png`, clip: { x: Math.max(0, x0 - 160), y: grip.y, width: 320, height: 420 } });
  const pointedCursor = await edge.evaluate((one) => getComputedStyle(one).cursor);
  expect(`the pointer to say the edge is dragged, got ${pointedCursor}`, pointedCursor === 'col-resize');

  const { there, cost } = await quick();
  expect(`the panel to be where the pointer is after many quick moves, ${USUAL + 300}, got ${there}`, Math.abs(there - (USUAL + 300)) <= 1);
  const back = cost.widths.filter((width, nth) => nth > 0 && width < cost.widths[nth - 1] - 0.5);
  expect(`the panel never to go back on the way while the pointer only went on, got ${cost.widths.join(' ')}`, back.length === 0);
  expect(`the panel never past the pointer on the way, got ${cost.widths.join(' ')}`, cost.widths.every((width) => width <= USUAL + 300 + 1));
  expect(`the channel not to be drawn again while the edge is held, and it was ${cost.drawn} times`, cost.drawn === 0);
  // The panel itself follows the pointer, its line at its edge and the page beside against it, and the page is not laid out on the way.
  expect(`the panel's edge within 3 px of where the pointer was at every frame, got ${cost.away.join(' ')}`, cost.away.length > 10 && Math.max(...cost.away) <= 3);
  expect(`the edge's line where the panel ends at every frame, ${cost.loose} px from it at the most`, cost.loose <= 1);
  // The panel is drawn over the page, which stays where it was (card 1055): nothing of it is moved past the window.
  expect(`the page beside where it was at every frame, ${cost.gap} px from it at the most`, cost.gap <= 1);
  expect(`the page beside not laid out at another width while the edge is held, got ${cost.resized.join(', ')}`, cost.resized.length === 0);
  console.log(`the edge dragged 300 across in 60 steps beside ${SAID} things said: drawn at ${cost.widths.length} widths over ${cost.frames} frames, the middle one ${cost.middle} ms, the slowest ${cost.slowest} ms, ${cost.slow} over 34 ms, the longest task ${cost.longest} ms; ${cost.styles} ms working out styles and ${cost.layout} ms laying out`);
  // Every frame to a budget, as the Tools panel's edge is held to (`tools.mjs`): what is left is the browser laying out the channel at each width.
  expect(`the drag to keep to the screen's pace, its middle frame ${cost.middle} ms (at most 25) and its slowest ${cost.slowest} ms (at most 150)`, cost.middle <= 25 && cost.slowest <= 150);

  // ---- held: what the page is while it is ---------------------------------------------------------------------------
  const whileHeld = await page.evaluate(() => {
    const frame = document.body.appendChild(document.createElement('iframe'));
    frame.className = 'sideedge-frame';
    const shown = {
      frame: getComputedStyle(frame).pointerEvents,
      selected: String(document.getSelection() ?? ''),
      line: getComputedStyle(document.querySelector('.side-edge'), '::after').transitionDuration,
      lit: getComputedStyle(document.querySelector('.side-edge'), '::after').backgroundColor,
      edge: (() => { const box = document.querySelector('.side-edge').getBoundingClientRect(); return box.left + box.width / 2; })(),
      right: document.querySelector('.shell > .sidebar').getBoundingClientRect().right,
      moving: document.querySelector('.shell > .sidebar').getAnimations().length,
      shell: getComputedStyle(document.querySelector('.shell')).getPropertyValue('--side-width').trim(),
      page: getComputedStyle(document.querySelector('.main')).getPropertyValue('--side-width').trim(),
      message: getComputedStyle(document.querySelector('.channel .message')).getPropertyValue('--side-width').trim(),
    };
    frame.remove();
    return shown;
  });
  expect(`a frame on the page not to take the pointer while the edge is held, got ${whileHeld.frame}`, whileHeld.frame === 'none');
  expect(`nothing selected on the way, got ${JSON.stringify(whileHeld.selected)}`, whileHeld.selected === '');
  expect(`the edge's line not lit while it is held, and nothing fading, got ${whileHeld.lit} ${whileHeld.line}`, unlit(whileHeld.lit) && whileHeld.line === '0s');
  expect(`the edge where the panel ends while it is held, at ${whileHeld.edge} with the panel ending at ${whileHeld.right}`, Math.abs(whileHeld.edge - whileHeld.right) <= 3);
  expect(`nothing moving the panel but the pointer, got ${whileHeld.moving} animations`, whileHeld.moving === 0);
  expect(`the shell to keep the width it had while the edge is held (${whileHeld.shell}), handed down to neither the page beside it (${whileHeld.page}) nor what is said there (${whileHeld.message})`, whileHeld.shell === `${USUAL}px` && whileHeld.page === `${USUAL}px` && whileHeld.message === `${USUAL}px`);
  expect(`the edge to say how wide it is while held, got ${await said()}`, (await said()) === USUAL + 300);

  // ---- in small moves, a frame between each: within a pixel of the pointer every frame, either way --------------------
  for (const [from, by, moves] of [
    [300, -3, 40],
    [180, 2, 30],
    [240, -7, 12],
  ]) {
    for (let nth = 1; nth <= moves; nth += 1) {
      const to = from + by * nth;
      await page.mouse.move(x0 + to, y);
      const width = await across();
      expect(`the panel to follow the pointer within a pixel after each frame, at ${USUAL + to} got ${width}`, Math.abs(width - (USUAL + to)) <= 1);
    }
  }

  // ---- one big move: where the pointer is the next frame, with nothing between --------------------------------------
  const before = await across();
  await watch();
  await page.mouse.move(x0 + 250, y);
  const big = await across();
  const jumped = await watched();
  expect(`the panel where the pointer is a frame after one big move, ${USUAL + 250}, got ${big}`, Math.abs(big - (USUAL + 250)) <= 1);
  expect(`one big move drawn at once, at no width between ${before} and ${big}, got ${jumped.widths.join(' ')}`, jumped.widths.length === 1);

  // ---- however far the pointer goes it is never past what it may be, and the pointer keeps its shape over the page ----
  await page.mouse.move(1300, y);
  expect(`the panel no wider than it may be, ${MOST}, got ${await across()}`, Math.abs((await across()) - MOST) <= 1);
  const overPage = await page.evaluate(([x, y]) => getComputedStyle(document.elementFromPoint(x, y)).cursor, [1300, y]);
  expect(`the pointer to keep the edge's shape over the page while it is held, got ${overPage}`, overPage === 'col-resize');
  await page.mouse.move(5, y);
  expect(`the panel no narrower than it may be, ${LEAST}, got ${await across()}`, Math.abs((await across()) - LEAST) <= 1);
  await page.mouse.move(x0 + 60, y);
  await page.mouse.up();
  expect(`the panel as wide as it was let go at, ${USUAL + 60}, got ${await across()}`, Math.abs((await across()) - (USUAL + 60)) <= 1);
  const afterCursor = await page.evaluate(([x, y]) => getComputedStyle(document.elementFromPoint(x, y)).cursor, [900, y]);
  expect(`the pointer to have the page's own shape again once the edge is let go, got ${afterCursor}`, afterCursor !== 'col-resize');
  expect(`the edge to say how wide it was left, got ${await said()}`, (await said()) === USUAL + 60);
  // Let go, the edge stands where the panel now ends, and is caught there again: a second drag from it moves the panel.
  const atRest = await page.evaluate(() => {
    const box = document.querySelector('.side-edge').getBoundingClientRect();
    return { edge: box.left + box.width / 2, right: document.querySelector('.shell > .sidebar').getBoundingClientRect().right };
  });
  expect(`the edge where the panel ends once let go, at ${atRest.edge} with the panel ending at ${atRest.right}`, Math.abs(atRest.edge - atRest.right) <= 3);
  await page.mouse.move(atRest.edge, y);
  await page.mouse.down();
  await page.mouse.move(atRest.edge - 30, y, { steps: 3 });
  await page.mouse.up();
  expect(`a second drag from where the edge was left to move the panel, ${USUAL + 30}, got ${await across()}`, Math.abs((await across()) - (USUAL + 30)) <= 1);
  await page.mouse.move(atRest.edge - 30, y);
  await page.mouse.down();
  await page.mouse.move(atRest.edge, y, { steps: 3 });
  await page.mouse.up();
  expect(`and back, ${USUAL + 60}, got ${await across()}`, Math.abs((await across()) - (USUAL + 60)) <= 1);
  await page.reload();
  await sideAtRest(page).waitFor();
  expect(`the panel as wide as it was left after a reload, got ${await across()}`, Math.abs((await across()) - (USUAL + 60)) <= 1);

  // ---- pressed twice, as wide as it usually is ------------------------------------------------------------------------
  const kept = await edge.boundingBox();
  await page.mouse.dblclick(kept.x + kept.width / 2, y);
  expect(`pressing the edge twice to make it as wide as it usually is, got ${await across()}`, Math.abs((await across()) - USUAL) <= 1);

  // ---- the keyboard -------------------------------------------------------------------------------------------------
  await edge.focus();
  for (const [key, width] of [
    ['ArrowRight', USUAL + 24],
    ['Shift+ArrowRight', USUAL + 24 + 96],
    ['ArrowLeft', USUAL + 96],
    ['Shift+ArrowLeft', USUAL],
    ['Home', LEAST],
    ['ArrowLeft', LEAST],
    ['End', MOST],
    ['Shift+ArrowRight', MOST],
  ]) {
    await page.keyboard.press(key);
    expect(`${key} to make the panel ${width} wide, got ${await across()}`, Math.abs((await across()) - width) <= 1);
    expect(`the edge to say it is ${width} wide after ${key}, got ${await said()}`, (await said()) === width);
  }
  const range = [await edge.getAttribute('aria-valuemin'), await edge.getAttribute('aria-valuemax'), await edge.getAttribute('aria-orientation')];
  expect(`the edge to say the least and the most it may be, and which way it goes, got ${range.join(' ')}`, range.join(' ') === `${LEAST} ${MOST} vertical`);
  await page.mouse.dblclick(MOST + 44, y);
  await page.screenshot({ path: `${out}/sideedge-2-usual.png` });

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
