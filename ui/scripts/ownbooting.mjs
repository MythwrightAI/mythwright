// A factory's own loading screen (card 1205, `shaped::booted`; the owner: "if somebody wanted to hook in and create their
// own full screen loader would it be possible?"), as a person meets it:
//
//   DAEMON=../target/debug/factory node scripts/ownbooting.mjs [out-dir]
//
// The client's own script is held on its way for the whole of each look, so that what is seen is what the page has
// before anything of the client has run. With nothing of the factory's own, the screen shows the usual mark
// (`ownbooting-1-usual.png`). Then `start/booting.svg` (a ring that turns by a sheet's animation, and dots that grow by
// the picture's own style, in the theme's colour) and `start/booting.css` (the screen shown at once, on a ground of its
// own, the picture sized, a picture of the application project beside them as its glow) are written from the command
// line, each with what may not run: a `<script>`, an `onload`, an `onclick`, a `<foreignObject>` with an `onerror`, a
// picture and a cursor at an address elsewhere. A page opened then shows the factory's own from its first frame with
// the client's script still held (`ownbooting-2-own.png`): its picture is in the screen, sized by its sheet, its glow
// drawn (a `data:` address in the page), its animations running, nothing in it has run and nothing was asked of
// elsewhere (every request watched, any not to the daemon stopped and counted). Let go, the client starts and the
// screen goes, its sheet with it. A picture that moves by its own animations (`<animate>`), which a browser begins in
// the page only at its `load`, is drawn as an image of its own and seen moving with the client's script still held
// (`ownbooting-3-moving.png`). `?nocss` shows the usual mark (`ownbooting-4-nocss.png`), and so does
// `part css off`; and `part booting` says what was left out. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `ownbooting-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that nothing here reads or writes what a factory
// already on this machine keeps. The workspace is given: the screen is a file of its application project.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const daemonHost = new URL(url).host;
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

const PICTURE = `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" onload="window.ran = 'onload'">
  <script>window.ran = 'script'</script>
  <foreignObject width="10" height="10"><img xmlns="http://www.w3.org/1999/xhtml" src="x" onerror="window.ran = 'onerror'"/></foreignObject>
  <defs>
    <linearGradient id="arc" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ff8800"/>
      <stop offset="1" stop-color="#ff8800" stop-opacity="0"/>
    </linearGradient>
  </defs>
  <image href="https://example.com/far.png" width="10" height="10"/>
  <g class="ring"><circle cx="50" cy="50" r="40" fill="none" stroke="url(#arc)" stroke-width="6" stroke-linecap="round" stroke-dasharray="180 80" onclick="window.ran = 'onclick'"/></g>
  <style>.dot { transform-box: fill-box; transform-origin: center; animation: own-dot 1.2s ease-in-out infinite alternate; } @keyframes own-dot { to { transform: scale(1.8); } }</style>
  <g fill="var(--text, #f1f1f1)">
    <circle class="dot" cx="35" cy="50" r="3"/>
    <circle class="dot" cx="50" cy="50" r="3" style="animation-delay: 0.2s"/>
    <circle class="dot" cx="65" cy="50" r="3" style="animation-delay: 0.4s"/>
  </g>
</svg>
`;
// One that moves by its own animations (SMIL), which is drawn as an image of its own.
const MOVING = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="160" height="160">
  <script>window.ran = 'script'</script>
  <circle cx="50" cy="50" r="20" fill="#ff8800"><animate attributeName="r" values="10;40;10" dur="1s" repeatCount="indefinite"/></circle>
</svg>
`;
const SHEET = `/* Shown at once, on a ground of its own, the picture large, with a glow beside it. */
#booting { animation: none; opacity: 1; background: radial-gradient(circle at 50% 45%, #2a1a0c, #0c0c0c 70%); }
#booting > svg { width: 160px; height: 160px; }
#booting::after { content: ''; position: absolute; width: 8px; height: 8px; top: calc(50% + 100px); background: url(glow.png); background-size: cover; }
#booting .ring { transform-origin: 50px 50px; animation: own-turn 1.4s linear infinite; }
#booting { cursor: url(https://example.com/far.cur), auto; }
@keyframes own-turn { to { transform: rotate(1turn); } }
`;
// One orange pixel, as a picture of the application project.
const GLOW = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==', 'base64');

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const application = JSON.parse((await cli('part', '--json')).stdout).application;
  expect('an application project', typeof application === 'string');
  /** Writes `text` as the application project's file at `path`, as somebody does from the command line. */
  const written = async (path, text) => {
    const from = join(out, `${own}-written`);
    await writeFile(from, text);
    await cli('file', 'write', application, path, '--from', from);
  };

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });

  const elsewhere = [];
  /**
   * The page at `path`, opened with the client's script held on its way until `letGo` is called: what it shows is
   * what it has before anything of the client has run.
   */
  const held = async (path) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: 'dark' });
    await context.route('**/*', async (route) => {
      if (new URL(route.request().url()).host !== daemonHost) {
        elsewhere.push(route.request().url());
        return route.abort();
      }
      return route.fallback();
    });
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    let letGo;
    const going = new Promise((go) => (letGo = go));
    let asked;
    const scriptAsked = new Promise((it) => (asked = it));
    await page.route(/\/assets\/[^/]*\.js$/, async (route) => {
      if (route.request().resourceType() === 'script' && route.request().frame() === page.mainFrame()) {
        asked();
        await going;
      }
      await route.fallback();
    });
    await page.goto(`${url}${path}`, { waitUntil: 'commit' });
    await scriptAsked;
    // The screen as it is drawn: its look in, at its full strength.
    await page.waitForFunction(() => {
      const screen = document.getElementById('booting');
      return screen && getComputedStyle(screen).position === 'fixed' && Number(getComputedStyle(screen).opacity) === 1;
    });
    const seen = await page.evaluate(() => {
      const screen = document.getElementById('booting');
      const picture = screen.querySelector(':scope > svg') ?? screen.querySelector(':scope > img');
      const box = picture.getBoundingClientRect();
      return {
        own: screen.hasAttribute('data-own'),
        sheet: !!document.getElementById('booting-own'),
        started: document.getElementById('app').childElementCount > 0,
        ran: window.ran ?? null,
        box: { left: Math.round(box.left), top: Math.round(box.top), width: Math.round(box.width), height: Math.round(box.height) },
        ground: getComputedStyle(screen).backgroundImage,
        glow: getComputedStyle(screen, '::after').backgroundImage.slice(0, 32),
        mark: picture.getAttribute('viewBox'),
        imaged: picture.tagName === 'IMG' && picture.src.startsWith('data:image/svg+xml;base64,'),
        cssAnimations: (picture.getAnimations?.({ subtree: true }) ?? []).filter((one) => one.playState === 'running').length,
        dots: picture.querySelectorAll('.dot').length,
        inPage: [...screen.querySelectorAll('script, foreignObject, [onload], [onclick], [onerror]')].length,
      };
    });
    return { context, page, problems, letGo, seen };
  };

  // ---- none: the usual mark
  const usual = await held('/');
  expect(`the usual mark with nothing of the factory's own, got ${JSON.stringify(usual.seen)}`, !usual.seen.own && !usual.seen.sheet && usual.seen.mark === '99 88 360 360' && usual.seen.box.width === 36);
  expect('the client not started while its script is held', !usual.seen.started);
  await usual.page.screenshot({ path: join(out, 'ownbooting-1-usual.png') });
  usual.letGo();
  await usual.context.close();

  // ---- the factory's own, from the first frame
  await written('start/glow.png', GLOW);
  await written('start/booting.svg', PICTURE);
  await written('start/booting.css', SHEET);
  const mine = await held('/');
  const { seen } = mine;
  console.log(`ownbooting: the factory's own with the client's script held: ${JSON.stringify(seen)}`);
  expect(`the factory's own picture in the screen, got ${JSON.stringify(seen)}`, seen.own && seen.sheet && seen.mark === '0 0 100 100');
  expect(`the client not started while its script is held, so the screen is the page's own`, !seen.started);
  expect(`the picture sized by its sheet and in the middle, got ${JSON.stringify(seen.box)}`, seen.box.width === 160 && seen.box.height === 160 && Math.abs(seen.box.left + 80 - 640) <= 1 && Math.abs(seen.box.top + 80 - 400) <= 1);
  expect(`the ground of its sheet, got ${seen.ground}`, seen.ground.startsWith('radial-gradient'));
  expect(`its glow beside it put in the page, got ${seen.glow}`, seen.glow.startsWith('url("data:image/png;base64,'));
  expect(`the ring turning by its sheet and the dots by the picture's own style, got ${seen.cssAnimations}`, seen.cssAnimations >= 4);
  expect(`the dots in the picture, got ${seen.dots}`, seen.dots === 3);
  expect(`nothing in it run, got ${seen.ran}`, seen.ran === null);
  expect(`nothing that runs in the page, got ${seen.inPage}`, seen.inPage === 0);
  // The ring has turned between two looks, the picture's own clock having gone on.
  const turned = async () => mine.page.evaluate(() => getComputedStyle(document.querySelector('#booting .ring')).transform);
  const first = await turned();
  await mine.page.waitForFunction((was) => getComputedStyle(document.querySelector('#booting .ring')).transform !== was, first);
  await mine.page.screenshot({ path: join(out, 'ownbooting-2-own.png') });
  // Let go: the client starts, and the screen goes with its sheet.
  mine.letGo();
  await mine.page.getByLabel('Email').waitFor();
  await mine.page.waitForFunction(() => !document.getElementById('booting') && !document.getElementById('booting-own'));
  expect(`nothing in it run once the client started either, got ${await mine.page.evaluate(() => window.ran ?? null)}`, (await mine.page.evaluate(() => window.ran ?? null)) === null);
  expect(`no error on the page, got ${mine.problems.join('; ')}`, mine.problems.length === 0);
  await mine.context.close();

  // ---- one that moves by its own animations: an image of its own, moving from the first frame
  await written('start/booting.svg', MOVING);
  const moving = await held('/');
  expect(`an image of its own, got ${JSON.stringify(moving.seen)}`, moving.seen.own && moving.seen.imaged && moving.seen.box.width === 160);
  expect(`nothing in it run, got ${moving.seen.ran}`, moving.seen.ran === null);
  const shot = async () => (await moving.page.locator('#booting > img').screenshot()).toString('base64');
  const before = await shot();
  let moved = false;
  for (let tries = 0; tries < 40 && !moved; tries += 1) moved = (await shot()) !== before;
  expect('the image moving by its own animation while the client is still held', moved);
  await moving.page.screenshot({ path: join(out, 'ownbooting-3-moving.png') });
  moving.letGo();
  await moving.page.getByLabel('Email').waitFor();
  await moving.page.waitForFunction(() => !document.getElementById('booting'));
  await moving.context.close();
  await written('start/booting.svg', PICTURE);

  // ---- ?nocss, and switched off with the stylesheet: the usual mark
  const nocss = await held('/?nocss');
  expect(`the usual mark with ?nocss, got ${JSON.stringify(nocss.seen)}`, !nocss.seen.own && !nocss.seen.sheet && nocss.seen.mark === '99 88 360 360');
  await nocss.page.screenshot({ path: join(out, 'ownbooting-4-nocss.png') });
  nocss.letGo();
  await nocss.context.close();
  await cli('part', 'css', 'off');
  const off = await held('/');
  expect(`the usual mark switched off, got ${JSON.stringify(off.seen)}`, !off.seen.own && !off.seen.sheet && off.seen.mark === '99 88 360 360');
  off.letGo();
  await off.context.close();
  await cli('part', 'css', 'on');

  const said = (await cli('part', 'booting')).stdout;
  console.log(said);
  for (const left of ['`<script>` is left out', '`onload` is left out', '`<foreignObject>` is left out', 'https://example.com/far.png', 'url(https://example.com/far.cur)'])
    expect(`\`part booting\` to say ${left}, got ${said}`, said.includes(left));
  expect(`nothing asked of elsewhere, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
} catch (error) {
  failed = error;
  for (const context of browser?.contexts() ?? []) for (const [n, one] of context.pages().entries()) await one.screenshot({ path: join(out, `ownbooting-failed-${n}.png`) }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(`ownbooting: ${failed.stack ?? failed.message}`);
  process.exit(1);
}
console.log("ownbooting: ok, the factory's own loading screen from the first frame with the client's script held, animated, nothing in it run or asked of elsewhere; the usual mark with none, ?nocss and the stylesheet off");
