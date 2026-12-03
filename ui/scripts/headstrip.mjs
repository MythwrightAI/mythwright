// What is above a table's head as its rows scroll under it: nothing of them.
//
//   DAEMON=../target/debug/factory node scripts/headstrip.mjs [out-dir]
//
// A project has a table of ten columns and one whose columns are in groups
// (a band of headings over its heads), each of more rows than the screen
// has. At every density, at a zoom of 1 and of 1.25, scrolled to several
// places, held here by the boxes and by what is painted:
//
//   - the first row of heads is at the very top of what scrolls, and a
//     second begins where the first ends, with no room between them;
//   - from the row of tools down to the last head's foot, nothing that is
//     at a point of the page is a row's;
//   - the page there is painted as it is with the rows hidden where they
//     are: a head that begins a part of a pixel down has no line of the
//     rows showing over it, nor between it and the band of headings.
//
// What a compositing window paints of a part of a pixel is an engine's own:
// this looks in Chromium. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';
import { unpaged } from './unpaged.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const ROWS = 240;
const own = `headstrip-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'runs',
  description: 'A table of test runs.',
  holds: ['projects'],
  steps: [
    {
      key: 'runs',
      do: 'collection.ensure',
      with: {
        name: 'test-runs',
        fields: {
          title: { type: 'text', required: true },
          began: { type: 'text' },
          result: { type: 'choice', of: ['passed', 'failed'] },
          card: { type: 'text' },
          date: { type: 'text' },
          code: { type: 'number' },
          seconds: { type: 'number' },
          command: { type: 'text' },
          commit: { type: 'text' },
          lane: { type: 'text' },
        },
      },
    },
    {
      key: 'grouped',
      do: 'collection.ensure',
      with: {
        name: 'grouped',
        fields: { title: { type: 'text', required: true }, aisle: { type: 'text' }, shelf: { type: 'text' }, maker: { type: 'text' }, note: { type: 'text' } },
        groups: [{ Where: ['aisle', 'shelf'] }],
      },
    },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await unpaged(url, cli);
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'runs', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const add = (table, fields) =>
    fetch(`${url}/api/collections/shop/${table}/records`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ fields }) }).then((answer) => {
      if (!answer.ok) throw new Error(`a row was not added: ${answer.status}`);
    });
  const made = Array.from({ length: ROWS }, (_, nth) => [
    ['test-runs', { title: `20261201-1${String(nth).padStart(5, '0')}-a`, began: '9:41:07 AM UTC', result: nth % 5 ? 'passed' : 'failed', card: `shop-${700 + (nth % 70)}`, date: '2026-12-01', code: nth % 5 ? 0 : 101, seconds: (nth * 37) % 900, command: 'a long command that was run', commit: ((nth * 2654435761) >>> 0).toString(16).slice(0, 9), lane: 'abcd'[nth % 4] }],
    ['grouped', { title: `Thing ${nth}`, aisle: `Aisle ${nth}`, shelf: `Shelf ${nth}`, maker: `Maker ${nth}`, note: `Note ${nth}` }],
  ]).flat();
  let next = 0;
  await Promise.all(
    Array.from({ length: 8 }, async () => {
      while (next < made.length) await add(...made[next++]);
    }),
  );

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const wrong = [];
  let looked = 0;
  for (const zoom of [1, 1.25]) {
    // A page zoomed is laid out in so much less room, each of its pixels so much larger.
    const context = await browser.newContext({ viewport: { width: Math.round(1280 / zoom), height: Math.round(860 / zoom) }, deviceScaleFactor: zoom, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    lastPage = page;
    page.setDefaultTimeout(30_000);
    await page.goto(url);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await page.locator('.panes').waitFor();
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    for (const [table, heads] of [['Test-runs', 1], ['Grouped', 2]]) {
      await nav.locator('[data-project="shop"]').getByRole('button', { name: table, exact: true }).first().click();
      await page.getByRole('heading', { name: `Shop ${table.toLowerCase()}`, level: 1 }).waitFor();
      await page.locator('table.grid tbody tr[data-row]').first().waitFor();
      for (const density of ['0.8', '1', '1.25']) {
        /** The table scrolled to `top` once it is drawn there: its boxes, and what of its rows is at a point above its heads' foot. */
        const at = (top) =>
          page.evaluate(
            async ([density, top]) => {
              document.documentElement.style.setProperty('--density', density);
              const box = document.querySelector('.split .grid-scroll');
              box.scrollTop = top;
              for (let frame = 0; frame < 4; frame++) await new Promise((drawn) => requestAnimationFrame(drawn));
              const room = box.getBoundingClientRect();
              const tools = document.querySelector('.split .view-tools').getBoundingClientRect().bottom;
              const rows = [...box.querySelectorAll('thead tr')].map((row) => {
                const boxes = [...row.querySelectorAll('th')].map((th) => th.getBoundingClientRect());
                return { top: Math.max(...boxes.map((one) => one.top)), bottom: Math.min(...boxes.map((one) => one.bottom)) };
              });
              const foot = rows.at(-1).bottom;
              const rowAt = [];
              for (let y = tools + 0.25; y < foot - 0.25; y += 0.5) {
                for (let x = room.left + 30; x < room.right - 30; x += 40) {
                  if (document.elementFromPoint(x, y)?.closest('tbody tr')) {
                    rowAt.push(+(y - tools).toFixed(2));
                    break;
                  }
                }
              }
              return { tools, room: { top: room.top, left: room.left, width: room.width }, rows, rowAt, scrolled: box.scrollTop };
            },
            [density, top],
          );
        const still = await at(0);
        await page.mouse.move(5, 5);
        const clip = { x: still.room.left + 4, y: still.tools, width: still.room.width - 34, height: still.rows.at(-1).bottom - still.tools };
        for (const top of [301, 511, 1234, 1777]) {
          const now = await at(top);
          looked += 1;
          const where = `${table}, density ${density}, zoom ${zoom}, scrolled ${now.scrolled}`;
          const after = (await page.screenshot({ clip })).toString('base64');
          const rows = (seen) =>
            page.evaluate(async (seen) => {
              document.querySelector('.split .grid-scroll tbody').style.visibility = seen;
              for (let frame = 0; frame < 4; frame++) await new Promise((drawn) => requestAnimationFrame(drawn));
            }, seen);
          await rows('hidden');
          const before = (await page.screenshot({ clip })).toString('base64');
          await rows('');
          // The lines of pixels a row shows in, down to the heads' foot but for the line the rows begin in.
          const lines = await page.evaluate(
            async ([a, b]) => {
              const drawn = async (data) => {
                const image = new Image();
                image.src = `data:image/png;base64,${data}`;
                await image.decode();
                const canvas = Object.assign(document.createElement('canvas'), { width: image.width, height: image.height });
                const on = canvas.getContext('2d');
                on.drawImage(image, 0, 0);
                return on.getImageData(0, 0, image.width, image.height);
              };
              const [was, is] = [await drawn(a), await drawn(b)];
              const said = [];
              for (let y = 0; y < was.height; y++) {
                let others = 0;
                let most = 0;
                let first = -1;
                for (let x = 0; x < was.width * 4; x += 4) {
                  const i = y * was.width * 4 + x;
                  const by = Math.max(...[0, 1, 2].map((c) => Math.abs(was.data[i + c] - is.data[i + c])));
                  if (by > 4) {
                    others += 1;
                    if (first < 0) first = x / 4;
                  }
                  most = Math.max(most, by);
                }
                if (others > 0) said.push([y, others, most, first]);
              }
              return said;
            },
            [before, after],
          );
          const foot = Math.floor((now.rows.at(-1).bottom - now.tools) * zoom) - 1;
          const shows = lines.filter(([y]) => y < foot);
          const said = [];
          if (now.rows.length !== heads) said.push(`${now.rows.length} rows of heads, not ${heads}`);
          if (Math.abs(now.rows[0].top - now.room.top) > 0.02) said.push(`its heads ${(now.rows[0].top - now.room.top).toFixed(2)} px under the top of what scrolls`);
          for (let nth = 1; nth < now.rows.length; nth++) {
            const between = now.rows[nth].top - now.rows[nth - 1].bottom;
            if (between > 0.02) said.push(`${between.toFixed(2)} px between its rows of heads`);
          }
          if (now.rowAt.length) said.push(`a row at ${now.rowAt.join(', ')} px under the tools`);
          if (shows.length) said.push(`lines of pixels painted otherwise, [line, how many, most, first x]: ${JSON.stringify(shows)}, its heads beginning at ${JSON.stringify(now.rows.map((row) => [row.top, row.bottom].map((y) => +((y - now.tools) * zoom).toFixed(2))))}`);
          if (said.length) wrong.push(`${where}: ${said.join('; ')}`);
        }
        if (density === '1') await page.screenshot({ path: `${out}/headstrip-${table.toLowerCase()}-${zoom}.png` });
      }
    }
    await context.close();
  }
  await browser.close();
  if (wrong.length) throw new Error(`${wrong.length} of ${looked} places show rows over the heads:\n${wrong.join('\n')}`);
} catch (err) {
  failure = err;
  await lastPage?.screenshot({ path: `${out}/headstrip-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
