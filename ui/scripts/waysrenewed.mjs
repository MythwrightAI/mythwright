// A project's page left open past its way in, and across a start of the
// daemon, still drawn whole with its scripts and its styles
// (`useWayIn` in `views/livepage.tsx`).
//
// A way in lasts a while (an hour; here, told `--way-lasts`, ten seconds)
// and is kept by the daemon in memory alone. Before, a page left open past
// it, or drawn again after the daemon had started again (an install), came
// from the browser's cache while its scripts and styles were refused, and
// showed unstyled saying its scripts could not be loaded. Now the client
// asks for a new way in before its own runs out and whenever the daemon has
// started again, and draws the page again under it.
//
// The page, in a tab and drawn in a topic's article, is checked whole three
// times: as it opens, after it was given a new way in twice (the first one
// it had refused by then, file by file), and after the daemon was stopped
// and started again at the same address. Whole is: its script ran, its
// style sheet coloured its words, and a press fetched its data.
//
//   DAEMON=../target/debug/factory node scripts/waysrenewed.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'waysrenewed-data');
const home = join(out, 'waysrenewed-home');
const sim = join(out, 'waysrenewed-sim');
const LASTS = 10;

await mkdir(out, { recursive: true });
for (const dir of [data, home, sim]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
// A profile of its own, told no address: it listens where it did before when it is started again.
const started = () => {
  const one = spawn(binary, ['serve', '--workspace', 'off', '--profile', 'waysrenewed', '--data', data, '--adapter', 'builtin', '--way-lasts', String(LASTS)], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(one);
  return one;
};
let daemon = started();
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const put = async (path, text) => {
  await mkdir(dirname(join(sim, path)), { recursive: true });
  await writeFile(join(sim, path), text);
};
const PAGE = `<!doctype html><html><head><meta charset="utf-8"><title>Load balancer</title><link rel="stylesheet" href="style.css"></head>
<body><h1 id="styled">Black Friday, at midnight</h1><p id="said">not run</p><button id="fetch">Fetch</button><p id="got"></p>
<script type="module" src="main.js"></script></body></html>
`;
const MAIN = `import { servers } from '../sim/engine.js';
document.getElementById('said').textContent = 'ran with ' + servers + ' servers';
document.getElementById('fetch').addEventListener('click', async () => {
  try { document.getElementById('got').textContent = 'servers ' + (await (await fetch('../sim/data.json')).json()).servers; }
  catch { document.getElementById('got').textContent = 'refused'; }
});
`;

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await put('web/index.html', PAGE);
  await put('web/main.js', MAIN);
  await put('web/style.css', '#styled { color: rgb(0, 170, 136); }\n');
  await put('sim/engine.js', 'export const servers = 4;\n');
  await put('sim/data.json', '{ "servers": 4 }\n');
  await cli('project', 'create', '--bare', 'Sim', '--path', sim);
  await cli('page', 'make', '--discussion', 'Black Friday at midnight', '--body', 'It ran like this:\n\n[The simulator](/sim/run/web/index.html)\n\nThat is all.');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signIn = async (at) => {
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}${at}`);
    if (await page.getByLabel('Email').isVisible().catch(() => false)) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await page.locator('.rail').waitFor();
    return page;
  };
  // The page in a tab of its own, and drawn in a topic's article.
  const tab = await signIn('/sim/run/web/index.html');
  const topic = await signIn(`/topic/${encodeURIComponent('Black Friday at midnight')}`);
  const shown = [
    { page: tab, frame: '.live-stage .live-frame', name: 'in a tab' },
    { page: topic, frame: '.live-among .live-frame', name: 'in a topic' },
  ];
  /** Where each frame's page is served from now. */
  const wheres = () => Promise.all(shown.map((one) => one.page.locator(one.frame).getAttribute('src')));
  /** The page drawn whole in each: its script ran, its style sheet coloured its words, and a press fetched its data. */
  const whole = async (when) => {
    for (const one of shown) {
      const frame = one.page.frameLocator(one.frame);
      await frame.locator('#said', { hasText: 'ran with 4 servers' }).waitFor().catch(async (err) => {
        await one.page.screenshot({ path: `${out}/waysrenewed-failed.png` });
        throw new Error(`expected the page's script to have run ${one.name} ${when}: ${err.message}`);
      });
      const colour = await frame.locator('#styled').evaluate((words) => getComputedStyle(words).color);
      expect(`the page's style sheet to colour its words ${one.name} ${when}, got ${colour}`, colour === 'rgb(0, 170, 136)');
      await frame.locator('#got').evaluate((said) => (said.textContent = ''));
      await frame.getByRole('button', { name: 'Fetch', exact: true }).click();
      await frame.locator('#got', { hasText: /servers 4|refused/ }).waitFor();
      const got = await frame.locator('#got').textContent();
      expect(`a press in the page to fetch its data ${one.name} ${when}, got ${got}`, got === 'servers 4');
    }
  };
  /** Until each frame is drawn under another way in than `was`. */
  const movedOn = (was, why) =>
    Promise.all(
      shown.map((one, nth) =>
        one.page
          .waitForFunction(({ frame, was }) => { const src = document.querySelector(frame)?.getAttribute('src'); return src && src !== was; }, { frame: one.frame, was: was[nth] }, { timeout: 4 * LASTS * 1000 })
          .catch(() => {
            throw new Error(`expected the page ${one.name} drawn under a new way in ${why}; it is still at ${was[nth]}`);
          }),
      ),
    );
  /** What the daemon answers for a file under a way in, asked as anybody: the way in is all it takes. */
  const status = async (src, file) => (await fetch(new URL(src.replace(/web\/index\.html$/, file), url))).status;

  await whole('as it opens');
  const first = await wheres();
  await tab.screenshot({ path: `${out}/waysrenewed-1-open.png` });

  // ---- left open past its way in: given a new one before it ran out, and again --------------------------------------
  await movedOn(first, `before its first way in ran out (${LASTS} s)`);
  await whole('under its second way in');
  const second = await wheres();
  await movedOn(second, 'before its second way in ran out');
  await whole('under its third way in');
  for (const src of first) {
    for (const file of ['web/index.html', 'web/style.css', 'web/main.js']) expect(`the first way in to refuse ${file} by now, ${LASTS * 1.5} s and more after it was given`, (await status(src, file)) === 404);
  }
  await tab.screenshot({ path: `${out}/waysrenewed-2-renewed.png` });

  // ---- across a start of the daemon: at the same address, with no way in it gave before -----------------------------
  const before = await wheres();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  daemon = started();
  const again = await saysWhere(daemon);
  expect(`the daemon started again where it was, ${url}, got ${again}`, again === url);
  for (const src of before) expect('the ways in from before the start refused', (await status(src, 'web/style.css')) === 404);
  await movedOn(before, 'once the daemon had started again');
  await whole('after the daemon started again');
  await tab.screenshot({ path: `${out}/waysrenewed-3-restarted.png` });
  await topic.screenshot({ path: `${out}/waysrenewed-4-topic.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => (daemon.exitCode !== null || daemon.signalCode !== null ? gone() : daemon.on('exit', gone)));
  for (const dir of [data, home, sim]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`waysrenewed: a page left open past its way in, and across a start of the daemon, drawn whole; pictures in ${out}`);
