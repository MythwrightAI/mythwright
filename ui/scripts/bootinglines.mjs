// What the loading screen says while the client starts (card 1310; the owner, on the window onto WSL: "load screen
// hangs for a bit, can we include some sort of messaging like 'preparing the laser machine....'"):
//
//   DAEMON=../target/debug/factory node scripts/bootinglines.mjs [out-dir]
//
// The client's own script is held on its way for the whole of each look, so that what is seen is what the page has
// before anything of the client has run. Under the mark the screen says one line at a time, from the lines that ship
// (`start/booting.txt` of the application project, as the workspace was given it), and the line shown changes by
// itself with the script still held: nothing of it is asked for, and nothing of it runs (`bootinglines-1280.png`,
// `bootinglines-390.png`). Which line comes first is the daemon's pick, page by page. The factory's own lines, written
// from the command line, are said as text: a line written as HTML is shown as written, a `#` line is a remark, a line
// longer than the screen takes is left out, and `part booting` says so. An empty file says none, and so do `?nocss`
// and the stylesheet switched off. Let go, the client starts and the lines go with the screen. The environment
// variables are those of walkthrough.mjs.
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
const own = `bootinglines-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const daemonHost = new URL(url).host;
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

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
  /** The lines in the screen as the page has them, and which of them is shown now (the one drawn at full strength). */
  const lines = (page) =>
    page.evaluate(() => {
      const said = document.getElementById('booting-lines');
      if (!said) return null;
      const all = [...said.children];
      const shown = all.filter((one) => Number(getComputedStyle(one).opacity) > 0.9);
      const box = said.getBoundingClientRect();
      const mark = document.querySelector('#booting > svg, #booting > img')?.getBoundingClientRect();
      return {
        all: all.map((one) => one.textContent),
        shown: shown.map((one) => one.textContent),
        elements: said.querySelectorAll('*:not(span)').length,
        inScreen: said.parentElement?.id === 'booting',
        under: mark ? Math.round(box.top - mark.bottom) : null,
        centred: Math.abs(box.left + box.width / 2 - innerWidth / 2) <= 1,
      };
    });
  /**
   * The page at `path`, opened `width` wide with the client's script held on its way until `letGo` is called: what it
   * shows is what it has before anything of the client has run.
   */
  const held = async (path, width = 1280) => {
    const context = await browser.newContext({ viewport: { width, height: width < 500 ? 844 : 800 }, colorScheme: 'dark', ...(width < 500 ? { hasTouch: true, isMobile: true } : {}) });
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
    const started = await page.evaluate(() => document.getElementById('app').childElementCount > 0);
    expect(`the client not started while its script is held at ${path}`, !started);
    return { context, page, problems, letGo };
  };

  // ---- the lines that ship, one at a time, changing by themselves with the client's script held
  for (const width of [1280, 390]) {
    const shipped = await held('/', width);
    await shipped.page.waitForFunction(() => [...(document.getElementById('booting-lines')?.children ?? [])].some((one) => Number(getComputedStyle(one).opacity) > 0.9));
    const first = await lines(shipped.page);
    console.log(`bootinglines: ${width} wide, with the client's script held: ${JSON.stringify({ ...first, all: first?.all.length })}`);
    expect(`the lines in the screen, got ${JSON.stringify(first)}`, first && first.inScreen && first.all.length >= 20 && first.elements === 0);
    expect(`one line shown at a time, got ${JSON.stringify(first.shown)}`, first.shown.length === 1 && first.shown[0].trim().length > 0);
    expect(`the lines under the mark and in the middle, got ${first.under} below it`, first.under !== null && first.under >= 0 && first.under <= 40 && first.centred);
    await shipped.page.screenshot({ path: join(out, `bootinglines-${width}.png`) });
    // The next line, by itself: the page's own clock going on, nothing of the client's run.
    await shipped.page.waitForFunction(
      (was) => {
        const shown = [...document.getElementById('booting-lines').children].filter((one) => Number(getComputedStyle(one).opacity) > 0.9);
        return shown.length === 1 && shown[0].textContent !== was;
      },
      first.shown[0],
    );
    const next = await lines(shipped.page);
    expect(`another line shown, got ${JSON.stringify(next.shown)} after ${JSON.stringify(first.shown)}`, next.shown.length === 1 && next.shown[0] !== first.shown[0]);
    if (width === 1280) {
      // Let go: the client starts, and the lines go with the screen and their sheet.
      shipped.letGo();
      await shipped.page.getByLabel('Email').waitFor();
      await shipped.page.waitForFunction(() => !document.getElementById('booting') && !document.getElementById('booting-lines') && !document.getElementById('booting-lines-sheet'));
    } else shipped.letGo();
    expect(`no error on the page, got ${shipped.problems.join('; ')}`, shipped.problems.length === 0);
    await shipped.context.close();
  }

  // ---- which line comes first is the daemon's pick, page by page
  const firsts = new Set();
  for (let tries = 0; tries < 8; tries += 1) {
    const page = await (await fetch(`${url}/`)).text();
    firsts.add(page.match(/<p id="booting-lines"[^>]*><span[^>]*>([^<]*)</)?.[1]);
  }
  expect(`the first line picked page by page, got ${[...firsts].join(' | ')}`, firsts.size > 1 && !firsts.has(undefined));

  // ---- the factory's own: said as text, remarks and lines too long left out
  await written('start/booting.txt', '# The factory\'s own lines.\n<b>Bold</b> & "brave"\n\n   Oiling   the gears   \n' + 'x'.repeat(200) + '\n');
  const mine = await held('/');
  await mine.page.waitForFunction(() => [...(document.getElementById('booting-lines')?.children ?? [])].some((one) => Number(getComputedStyle(one).opacity) > 0.9));
  const seen = await lines(mine.page);
  console.log(`bootinglines: the factory's own: ${JSON.stringify(seen)}`);
  expect(`its two lines as written, as text, got ${JSON.stringify(seen)}`, JSON.stringify([...seen.all].sort()) === JSON.stringify(['<b>Bold</b> & "brave"', 'Oiling the gears']) && seen.elements === 0);
  const other = seen.all.find((one) => one !== seen.shown[0]);
  await mine.page.waitForFunction((next) => [...document.getElementById('booting-lines').children].some((one) => one.textContent === next && Number(getComputedStyle(one).opacity) > 0.9), other);
  await mine.page.screenshot({ path: join(out, 'bootinglines-own.png') });
  mine.letGo();
  await mine.context.close();
  const said = (await cli('part', 'booting')).stdout;
  console.log(said);
  expect(`\`part booting\` to say the line too long was left out, got ${said}`, /start\/booting\.txt: line 5 is longer than/.test(said));

  // ---- an empty file says none; nor do ?nocss or the stylesheet switched off
  await written('start/booting.txt', '# Nothing said while it loads.\n');
  const none = await held('/');
  expect(`no lines with an empty file, got ${JSON.stringify(await lines(none.page))}`, (await lines(none.page)) === null);
  none.letGo();
  await none.context.close();
  await written('start/booting.txt', 'Sweeping the floor\nWinding the clock\n');
  const nocss = await held('/?nocss');
  expect(`no lines with ?nocss, got ${JSON.stringify(await lines(nocss.page))}`, (await lines(nocss.page)) === null);
  nocss.letGo();
  await nocss.context.close();
  await cli('part', 'css', 'off');
  const off = await held('/');
  expect(`no lines with the stylesheet off, got ${JSON.stringify(await lines(off.page))}`, (await lines(off.page)) === null);
  off.letGo();
  await off.context.close();
  await cli('part', 'css', 'on');
  expect(`nothing asked of elsewhere, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
} catch (error) {
  failed = error;
  for (const context of browser?.contexts() ?? []) for (const [n, one] of context.pages().entries()) await one.screenshot({ path: join(out, `bootinglines-failed-${n}.png`) }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(`bootinglines: ${failed.stack ?? failed.message}`);
  process.exit(1);
}
console.log("bootinglines: ok, the loading screen says one line at a time under the mark from its first frame, changing by itself with the client's script held; the factory's own said as text; none with an empty file, ?nocss or the stylesheet off");
