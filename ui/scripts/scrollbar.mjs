// A table's scrollbar starts under its head (card 977; the owner, 2026-12-05: the vertical scrollbar ran up over the
// header row).
//
//   DAEMON=../target/debug/factory node scripts/scrollbar.mjs [out-dir]
//
// A table of 400 runs, wider than its page. The browser draws its scrollbars here (headless Chromium hides them unless
// told not to). By element boxes and the pixels drawn: the track's top is held in by the head's measured height
// (`--grid-head`, the head's own box); beside the head, where the scrollbar stood before, nothing of it is drawn; just
// under the head the thumb begins, the table scrolled to its top; scrolled down, the head stays where it is and the
// thumb has come down; scrolled sideways the head comes with the rows. Pictures are `scrollbar-*.png`; run with
// `SCHEME=light` too. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
import { unpaged } from './unpaged.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `scrollbar-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

// Wide enough to scroll sideways at 1280: many columns.
const FIELDS = Object.fromEntries([['title', { type: 'text', required: true }], ...Array.from({ length: 10 }, (_, n) => [`note${n + 1}`, { type: 'text' }])]);
const TABLES = blueprint({
  name: 'runs',
  description: 'A wide table of runs.',
  holds: ['projects'],
  steps: [{ key: 'runs', do: 'collection.ensure', with: { name: 'runs', fields: FIELDS } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // Drawn as it is scrolled, not a page at a time.
  await unpaged(url, cli);
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'runs', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  let next = 1;
  await Promise.all(
    Array.from({ length: 16 }, async () => {
      while (next <= 400) {
        const n = next++;
        const fields = Object.fromEntries([['title', `Run ${n}`], ...Array.from({ length: 10 }, (_, at) => [`note${at + 1}`, `A note of run ${n}`])]);
        const answer = await fetch(`${url}/api/collections/shop/runs/records`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ fields }) });
        if (!answer.ok) throw new Error(`a run was not added: ${answer.status}`);
      }
    }),
  );

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    // The scrollbars drawn, as a desk's browser and the desktop window draw them.
    ignoreDefaultArgs: ['--hide-scrollbars'],
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, colorScheme: scheme });
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.goto(`${url}/shop/runs`);
  await page.locator('.view .grid tbody tr[data-row]').first().waitFor();

  /** The scroller's box and its head's, what it says the head is, how it is scrolled, and the colours that matter. */
  const boxes = () =>
    page.evaluate(() => {
      const box = document.querySelector('.view .grid-scroll');
      const head = box.querySelector(':scope > table > thead');
      const b = box.getBoundingClientRect();
      // Where the head is drawn: its cells, which stay as the rows scroll (the head's own box scrolls with the table).
      const cells = [...head.querySelectorAll('th')].map((one) => one.getBoundingClientRect());
      const h = { top: Math.min(...cells.map((one) => one.top)), bottom: Math.max(...cells.map((one) => one.bottom)), left: Math.min(...cells.map((one) => one.left)), height: head.getBoundingClientRect().height };
      const probe = document.createElement('span');
      document.body.append(probe);
      probe.style.color = 'var(--line-strong)';
      const thumb = getComputedStyle(probe).color;
      probe.remove();
      return {
        box: { top: b.top, bottom: b.bottom, right: b.right, left: b.left, scrollbar: box.offsetWidth - box.clientWidth },
        head: { top: h.top, bottom: h.bottom, height: h.height, left: h.left },
        said: box.style.getPropertyValue('--grid-head'),
        top: box.scrollTop,
        left: box.scrollLeft,
        wide: box.scrollWidth > box.clientWidth,
        thumb,
      };
    });
  /** The colour drawn at (x, y) of a picture of the page, read back from it. */
  const pixels = async (points, name) => {
    const shot = await page.screenshot({ path: `${out}/${name}` });
    return page.evaluate(
      ({ data, points }) =>
        new Promise((done) => {
          const image = new Image();
          image.onload = () => {
            const canvas = document.createElement('canvas');
            canvas.width = image.width;
            canvas.height = image.height;
            const context = canvas.getContext('2d');
            context.drawImage(image, 0, 0);
            done(points.map(([x, y]) => [...context.getImageData(Math.round(x), Math.round(y), 1, 1).data.slice(0, 3)]));
          };
          image.src = `data:image/png;base64,${data}`;
        }),
      { data: shot.toString('base64'), points },
    );
  };
  const rgb = (said) => (said.match(/[\d.]+/g) ?? []).slice(0, 3).map(Number);
  const near = (a, b, by = 40) => a.every((one, at) => Math.abs(one - b[at]) <= by);

  // ── At its top: the track held in by the head's height, nothing of the scrollbar beside the head ──
  const atTop = await boxes();
  const said = JSON.stringify(atTop);
  expect(`a scrollbar drawn beside the rows, got ${said}`, atTop.box.scrollbar >= 8);
  expect(`the head's height said to the track, got ${said}`, Math.abs(parseFloat(atTop.said) - atTop.head.height) <= 0.5);
  const x = atTop.box.right - atTop.box.scrollbar / 2;
  const [beside, under] = await pixels(
    [
      [x, atTop.head.top + atTop.head.height / 2],
      [x, atTop.head.bottom + 8],
    ],
    `scrollbar-1-top-${scheme}.png`,
  );
  const ground = rgb(await page.evaluate(() => getComputedStyle(document.querySelector('.view .grid-scroll')).backgroundColor));
  const page0 = rgb(await page.evaluate(() => getComputedStyle(document.querySelector('.view')).backgroundColor));
  expect(`nothing of the scrollbar beside the head, the ground there, got ${beside} for ground ${page0}`, !near(beside, rgb(atTop.thumb), 12) && (near(beside, page0, 12) || near(beside, ground, 12)));
  expect(`the thumb just under the head, the table at its top, got ${under} for the thumb ${atTop.thumb}`, near(under, rgb(atTop.thumb)));

  // ── Scrolled down: the head stays, the thumb comes down, and still nothing beside the head ──
  await page.locator('.view .grid-scroll').evaluate((box) => box.scrollTo(0, 3000));
  await page.waitForFunction(() => document.querySelector('.view .grid-scroll').scrollTop >= 2900);
  const down = await boxes();
  expect(`the head where it was as the rows scroll under it, got ${JSON.stringify(down.head)} from ${JSON.stringify(atTop.head)}`, Math.abs(down.head.top - atTop.head.top) <= 0.5);
  const [besideDown, underDown] = await pixels(
    [
      [x, down.head.top + down.head.height / 2],
      [x, down.head.bottom + 8],
    ],
    `scrollbar-2-down-${scheme}.png`,
  );
  expect(`nothing of the scrollbar beside the head scrolled down, got ${besideDown}`, !near(besideDown, rgb(down.thumb), 12));
  expect(`the thumb come down from under the head, got ${underDown}`, !near(underDown, rgb(down.thumb), 12));

  // ── Sideways as before: the head comes with the rows ──
  expect(`a table wider than its page, got ${JSON.stringify(down)}`, down.wide);
  const before = await page.locator('.view .grid thead th').nth(2).boundingBox();
  await page.locator('.view .grid-scroll').evaluate((box) => box.scrollTo(300, 3000));
  await page.waitForFunction(() => document.querySelector('.view .grid-scroll').scrollLeft >= 290);
  const after = await page.locator('.view .grid thead th').nth(2).boundingBox();
  expect(`the head scrolled sideways with the rows, got ${before.x} then ${after.x}`, before.x - after.x >= 290);
  await page.screenshot({ path: `${out}/scrollbar-3-sideways-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`the table's scrollbar under its head, the head staying as the rows scroll and coming sideways with them; pictures are in ${out}`);
