// A drawer's tabs, and a Tools panel's, giving way to one another softly (card 871, `src/panefade.ts`).
//
//   DAEMON=../target/debug/factory node scripts/panefade.mjs [out-dir]
//
// Every `animate` the page asks for, and every still copy of what a tab showed (`.pane-leaving`) put on the page, is
// noted as it happens, and the frames are read as they are drawn: never a wait for a time.
//
// Ada's article Palette has its drawer opened by its gear: nothing fades as it comes in at rest (card 856). Comments
// pressed: what Comments shows fades in by opacity alone, from 0 to 1 over 120 to 160 ms, while a still copy of
// Details, fixed where Details was seen and inside the drawer, fades out over it the same time; frame by frame the one
// never grows fainter and the other never brighter, the row of tabs not moving by a pixel (card 815), and once both
// are over nothing of either is left. The tab already chosen pressed again fades nothing; History by Enter on its tab
// fades as a press does. The drawer closed and opened again comes in with nothing fading. Beside the channel yard, the
// Tools panel's Board giving way to Channel fades the same, and a card opened there, its Details giving way to its
// Comments. Where less movement is asked for, nothing fades and no copy is put on the page. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `panefade-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
const pages = [];
const readings = {};
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Palette', '--body', 'The first paragraph.\n\nThe second paragraph.\n', '--json');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Sell mugs', '--body', 'Mugs with the shop on them.');
  for (let n = 1; n <= 4; n += 1) await cli('record', 'comment', 'shop-1', `Thought ${n} on the mugs.`);
  await cli('channel', 'create', 'yard', '--project', 'shop');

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
  /** A page signed in at `to`, noting each `animate` asked of an element and each copy of a tab's content put on the page. */
  const signedIn = async (to, how = {}) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme, ...how });
    await context.addInitScript(() => {
      window.fades = [];
      window.leaving = [];
      const animate = Element.prototype.animate;
      Element.prototype.animate = function (frames, options) {
        const made = animate.call(this, frames, options);
        if (this.closest('.drawer, aside.context')) window.fades.push({ of: this.className, frames: JSON.stringify(frames), duration: typeof options === 'number' ? options : options?.duration });
        return made;
      };
      const seen = new MutationObserver((changes) => {
        for (const change of changes) {
          for (const one of change.addedNodes) {
            if (!(one instanceof HTMLElement) || !one.classList.contains('pane-leaving')) continue;
            const [going] = one.getAnimations();
            window.leaving.push({ box: one.getBoundingClientRect().toJSON(), name: going?.animationName ?? null, duration: going?.effect.getComputedTiming().duration ?? null, position: getComputedStyle(one).position, presses: getComputedStyle(one).pointerEvents });
          }
        }
      });
      addEventListener('DOMContentLoaded', () => seen.observe(document.body, { childList: true }));
    });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  /** Forgets what was noted, once whatever fades from a press before is over (`.pane-leaving` gone, nothing fading). */
  const forget = async (page) => {
    await page.waitForFunction(() => !document.querySelector('.pane-leaving') && [...document.querySelectorAll('.drawer *, aside.context *')].every((one) => one.getAnimations().every((going) => !JSON.stringify(going.effect?.getKeyframes?.() ?? []).includes('opacity'))), null, { timeout: 10000 });
    await page.evaluate(() => ((window.fades = []), (window.leaving = [])));
  };
  const noted = (page) => page.evaluate(() => ({ fades: window.fades, leaving: window.leaving }));
  /**
   * Presses the tab `tab` (a selector) in the page, by a click or by Enter, and reads every frame drawn after it until
   * what fades is over: the opacity of what `shows` finds and of the copy, and the box of the row of tabs `row`.
   */
  const pressedAndRead = (page, tab, shows, row, key = false) =>
    page.evaluate(
      ([tab, shows, row, key]) =>
        new Promise((done) => {
          const was = document.querySelector(row).getBoundingClientRect().toJSON();
          const at = document.querySelector(tab);
          if (key) {
            at.focus();
            const enter = { key: 'Enter', bubbles: true, cancelable: true };
            at.dispatchEvent(new KeyboardEvent('keydown', enter));
            at.click();
          } else at.click();
          const began = performance.now();
          const frames = [];
          const frame = () => {
            const copy = document.querySelector('.pane-leaving');
            const panel = document.querySelector(shows);
            const rowNow = document.querySelector(row)?.getBoundingClientRect();
            const moving = [...(panel?.getAnimations() ?? []), ...(copy?.getAnimations() ?? [])].length;
            frames.push({ t: Math.round(performance.now() - began), shows: panel ? Number(getComputedStyle(panel).opacity) : null, copy: copy ? Number(getComputedStyle(copy).opacity) : null, row: rowNow ? [rowNow.top - was.top, rowNow.left - was.left, rowNow.height - was.height] : null, moving });
            if ((moving > 0 || frames.length < 2) && frames.length < 600) requestAnimationFrame(frame);
            else done(frames);
          };
          requestAnimationFrame(frame);
        }),
      [tab, shows, row, key],
    );
  /** Holds a press's frames and what was noted of it to a soft fade: opacity alone, 120 to 160 ms, nothing moved, nothing left. */
  const faded = async (page, frames, what) => {
    const { fades, leaving } = await noted(page);
    const said = JSON.stringify({ fades, leaving, frames });
    const comes = fades.filter((one) => one.frames === '[{"opacity":0},{"opacity":1}]');
    expect(`what ${what} shows faded in by opacity alone, 120 to 160 ms: ${said}`, comes.length >= 1 && comes.every((one) => one.duration >= 120 && one.duration <= 160) && fades.filter((one) => one.frames.includes('opacity')).every((one) => /^\[\{"opacity":[\d.]+\},\{"opacity":[\d.]+\}\]$/.test(one.frames)));
    expect(`one still copy of what showed before ${what}, fixed, never pressed, fading out 120 to 160 ms: ${said}`, leaving.length === 1 && leaving[0].name === 'pane-leaving' && leaving[0].duration >= 120 && leaving[0].duration <= 160 && leaving[0].position === 'fixed' && leaving[0].presses === 'none');
    const shows = frames.map((one) => one.shows).filter((one) => one !== null);
    const copies = frames.map((one) => one.copy).filter((one) => one !== null);
    expect(`what comes never fainter and the copy never brighter, frame by frame, ${what}: ${said}`, shows.every((one, at) => at === 0 || one >= shows[at - 1] - 0.001) && copies.every((one, at) => at === 0 || one <= copies[at - 1] + 0.001));
    expect(`the row of tabs where it was in every frame ${what}: ${said}`, frames.every((one) => one.row && one.row.every((by) => Math.abs(by) <= 0.5)));
    const last = frames.at(-1);
    expect(`nothing of the fade left once it is over ${what}: ${said}`, last.moving === 0 && last.copy === null && last.shows === 1 && (await page.locator('.pane-leaving').count()) === 0);
    return frames;
  };
  /** Holds that nothing faded since it was last forgotten. */
  const nothingFaded = async (page, what) => {
    const { fades, leaving } = await noted(page);
    expect(`nothing faded ${what}: ${JSON.stringify({ fades, leaving })}`, fades.filter((one) => one.frames.includes('opacity')).length === 0 && leaving.length === 0);
  };

  // ── A page's drawer: in at rest with nothing fading, then Comments fading in over Details fading out ──
  const page = await signedIn(`${url}/topic/Palette`);
  await page.locator('.topic-post .ProseMirror p', { hasText: 'second paragraph' }).waitFor();
  await forget(page);
  await page.locator('.topic-top .topic-drawer-open').click();
  const drawer = drawerAtRest(page);
  await drawer.locator('.topic-drawer[data-pane="details"]').waitFor();
  await nothingFaded(page, 'as the drawer comes in');
  await forget(page);
  const ROW = '.drawer .topic-drawer > .view-tabs';
  readings.comments = await faded(page, await pressedAndRead(page, '.drawer .topic-drawer [role="tab"][data-tab="comments"]', '.drawer .topic-talk', ROW), 'as Comments is pressed');
  await page.screenshot({ path: `${out}/panefade-1-comments-${scheme}.png` });
  await forget(page);
  await page.locator('.drawer .topic-drawer [role="tab"][data-tab="comments"]').click();
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await nothingFaded(page, 'as the tab already chosen is pressed again');
  await forget(page);
  readings.history = await faded(page, await pressedAndRead(page, '.drawer .topic-drawer [role="tab"][data-tab="history"]', '.drawer .topic-history', ROW, true), 'as History is chosen by Enter');
  // Closed and opened again: at rest, nothing fading.
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await forget(page);
  await page.locator('.topic-top .topic-drawer-open').click();
  await drawer.locator('.topic-drawer').waitFor();
  await nothingFaded(page, 'as the drawer is opened again');

  // ── The Tools panel beside a channel: Board to Channel, and a card's Details to its Comments there ──
  await page.goto(url);
  await page.locator('.rail').waitFor();
  await unfoldChannels(page);
  const yard = page.locator('.nav').getByText('yard', { exact: true });
  if ((await yard.count()) === 0) await page.locator('.rail').getByRole('button', { name: 'Channels', exact: true }).click();
  await yard.click();
  await page.getByRole('heading', { name: '# yard' }).waitFor();
  if ((await page.getByRole('complementary', { name: 'Tools' }).count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  const tools = toolsAtRest(page);
  await tools.waitFor();
  await tools.getByRole('tab', { name: 'Board' }).click();
  await tools.locator('.context-row', { hasText: 'Sell mugs' }).waitFor();
  await page.evaluate(() => document.querySelectorAll('aside.context [role="tab"]').forEach((one, at) => (one.dataset.n = String(at))));
  const channelTab = await tools.locator('[role="tab"]', { hasText: /^Channel/ }).getAttribute('data-n');
  await forget(page);
  readings.channel = await faded(page, await pressedAndRead(page, `aside.context [role="tab"][data-n="${channelTab}"]`, 'aside.context .context-body', 'aside.context .context-tabs'), 'as the Tools panel goes from Board to Channel');
  await tools.getByRole('tab', { name: 'Board' }).click();
  await tools.locator('.context-row', { hasText: 'Sell mugs' }).click();
  await tools.locator('.card-tabs [role="tab"][data-tab="details"][aria-selected="true"]').waitFor();
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await forget(page);
  readings.card = await faded(page, await pressedAndRead(page, 'aside.context .card-tabs [role="tab"][data-tab="@comments"]', 'aside.context .card-tabs .journey', 'aside.context .card-tabs > .view-tabs'), "as a card's Details give way to its Comments in the Tools panel");
  await page.screenshot({ path: `${out}/panefade-2-tools-${scheme}.png` });

  // ── Less movement asked for: nothing fades ──────────────────────────────
  const still = await signedIn(`${url}/topic/Palette`, { reducedMotion: 'reduce' });
  await still.locator('.topic-post .ProseMirror p', { hasText: 'second paragraph' }).waitFor();
  await still.locator('.topic-top .topic-drawer-open').click();
  await drawerAtRest(still).locator('.topic-drawer[data-pane="details"]').waitFor();
  await forget(still);
  await still.locator('.drawer .topic-drawer [role="tab"][data-tab="comments"]').click();
  await still.locator('.drawer .topic-talk').waitFor();
  await still.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await nothingFaded(still, 'where less movement is asked for');

  await writeFile(join(out, `panefade-frames-${scheme}.json`), JSON.stringify(readings, null, 1));
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/panefade-failed-${nth}.png` }).catch(() => undefined);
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
