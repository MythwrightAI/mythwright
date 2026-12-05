// A project's page left open past its way in, and across a start of the
// daemon, still drawn whole with its scripts and its styles, and left
// running as it was until the daemon starts again (`useWayIn` in
// `views/livepage.tsx`, `Ways::kept_on`).
//
// A way in lasts a while (an hour; here, told `--way-lasts`, ten seconds)
// and is kept by the daemon in memory alone. Before, a page left open past
// it, or drawn again after the daemon had started again (an install), came
// from the browser's cache while its scripts and styles were refused, and
// showed unstyled saying its scripts could not be loaded (card 670). Then
// the client asked for a new way in before its own ran out, and the page
// was drawn again from its start under each: a simulation left running
// went back to its start every hour (card 703). Now the page has the
// daemon keep the way in it holds on before it runs out, and is drawn again
// under a new one only when the daemon has started again.
//
// The page, in a tab and drawn in a topic's article, is checked whole three
// times: as it opens; after it had its way in kept on twice, past where
// that would have run out, still under the same way in and still running
// as it was (what its script set as it ran first, and a count it keeps
// going); and after the daemon was stopped and started again at the same
// address, under a new one. Whole is: its script ran, its style sheet
// coloured its words, and a press fetched its data.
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
<body><h1 id="styled">Black Friday, at midnight</h1><p id="said">not run</p><p id="born"></p><p id="ticks">0</p><button id="fetch">Fetch</button><p id="got"></p>
<script type="module" src="main.js"></script></body></html>
`;
const MAIN = `import { servers } from '../sim/engine.js';
document.getElementById('said').textContent = 'ran with ' + servers + ' servers';
// What this run of the page is: drawn again from its start, it is another.
document.getElementById('born').textContent = String(Math.random());
let ticks = 0;
setInterval(() => (document.getElementById('ticks').textContent = String(++ticks)), 100);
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
    // The form to sign in, or the client signed in already (the second page of the same browser): whichever is drawn,
    // once it is (asked before the page had drawn either, the form was taken for not there, and nobody signed in).
    await page.getByLabel('Email').or(page.locator('.rail')).first().waitFor();
    if (await page.getByLabel('Email').isVisible()) {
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
  /** What this run of the page in each frame is, and how far it has counted. */
  const runs = () => Promise.all(shown.map(async (one) => ({ born: await one.page.frameLocator(one.frame).locator('#born').textContent(), ticks: Number(await one.page.frameLocator(one.frame).locator('#ticks').textContent()) })));
  // Each page's askings to have the way in it holds kept on, as they are answered: what it held, and what it was given.
  for (const one of shown) {
    one.kept = [];
    one.page.on('response', async (response) => {
      const request = response.request();
      if (request.method() !== 'POST' || !request.url().endsWith('/api/livepages/way')) return;
      const holds = JSON.parse(request.postData() ?? '{}').holds;
      if (!holds) return;
      one.kept.push({ holds, given: (await response.json().catch(() => ({}))).path });
      one.told?.();
    });
  }
  /** Until each page has asked `n` times to have its way in kept on, each answered. */
  const keptOn = (n, why) =>
    Promise.all(
      shown.map(async (one) => {
        const until = Date.now() + 4 * LASTS * 1000;
        while (one.kept.length < n) {
          if (Date.now() > until) throw new Error(`expected the page ${one.name} to ask for its way in to be kept on ${why}; it asked ${one.kept.length} times`);
          await new Promise((done) => {
            one.told = done;
            setTimeout(done, until - Date.now());
          });
        }
      }),
    );

  await whole('as it opens');
  const first = await wheres();
  const born = await runs();
  const given = Date.now();
  await tab.screenshot({ path: `${out}/waysrenewed-1-open.png` });

  // ---- left open past its way in: kept on before it ran out, and again, and still running as it was ----------------
  await keptOn(2, `twice, before its way in ran out (${LASTS} s) and again`);
  const past = (Date.now() - given) / 1000;
  expect(`the second keeping on to be past where the first way in would have run out, ${past} s after it was given`, past > LASTS);
  for (const [nth, one] of shown.entries()) {
    for (const kept of one.kept) expect(`the page ${one.name} kept under the way in it held, asked with ${kept.holds}, given ${kept.given}`, kept.holds === first[nth] && kept.given === first[nth]);
  }
  expect(`each frame still under the way in it was first given, ${JSON.stringify(first)}, got ${JSON.stringify(await wheres())}`, JSON.stringify(await wheres()) === JSON.stringify(first));
  for (const src of first) {
    for (const file of ['web/index.html', 'web/style.css', 'web/main.js']) expect(`the way in kept on to serve ${file}, past where it would have run out`, (await status(src, file)) === 200);
  }
  await whole('with its way in kept on twice');
  const ran = await runs();
  for (const [nth, one] of shown.entries()) {
    expect(`the page ${one.name} still the run it was as it opened, not drawn again from its start: ${JSON.stringify(born[nth])}, now ${JSON.stringify(ran[nth])}`, ran[nth].born === born[nth].born && ran[nth].ticks > born[nth].ticks);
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
  const after = await runs();
  for (const [nth, one] of shown.entries()) expect(`the page ${one.name} drawn again from its start under its new way in`, after[nth].born !== ran[nth].born);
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
console.log(`waysrenewed: a page left open past its way in kept running under it, and drawn whole again across a start of the daemon; pictures in ${out}`);
