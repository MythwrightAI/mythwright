// A row opened in its drawer is found and marked in its table (card 976; the owner, 2026-12-05: "when we open in new
// tab can we go to the entry and highlight it on the table too?").
//
//   DAEMON=../target/debug/factory node scripts/rowfound.mjs [out-dir]
//
// Ada's shop has a table of runs, 2,500 of them, read a window at a time. Opened at the address of the 2,000th, as a
// new tab or a link opens it: its form in the drawer, and the table brought to it and the row marked, in sight within
// the first frames after the drawer shows. The mark sweeps in once from the row's left edge to its right, frozen cells
// too, a layer in each cell scaled from the row's left edge, together as one (450 ms, easing out), then holds; three
// moments of it are `rowfound-sweep-*.png`. Another row opened from the table takes the mark, and the watch on the
// width of the row it left ends with it. Searched for words the row does not hold, the drawer says it is not in this
// view and how to show it, and Show it clears the search and marks it again. With less motion asked for, the mark is
// there at once and nothing moves. Run with `SCHEME=light` too. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `rowfound-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const ROWS = 2500;
const DEEP = 2000;

const TABLES = blueprint({
  name: 'runs',
  description: 'A table of runs, a row for each.',
  holds: ['projects'],
  steps: [{ key: 'runs', do: 'collection.ensure', with: { name: 'runs', fields: { title: { type: 'text', required: true }, result: { type: 'choice', of: ['passed', 'failed'] }, seconds: { type: 'number' } } } }],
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
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'runs', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const pad = (n) => String(n).padStart(5, '0');
  // Added fifty at a time: what each says is no matter, the table showing them by number.
  for (let from = 1; from <= ROWS; from += 50) {
    await Promise.all(
      Array.from({ length: Math.min(50, ROWS - from + 1) }, async (_, at) => {
        const n = from + at;
        const answer = await fetch(`${url}/api/collections/shop/runs/records`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ fields: { title: `Run ${pad(n)}`, result: n % 7 ? 'passed' : 'failed', seconds: n } }) });
        if (!answer.ok) throw new Error(`a run was not added: ${answer.status}`);
      }),
    );
  }
  const rows = JSON.parse((await cli('record', 'list', 'shop', 'runs', '--json')).stdout).records;
  // The 2,000th the table shows, by number, and the one before it, on the same page of the table.
  const deep = rows.find((one) => one.id === `shop-runs-${DEEP}`).id;
  const other = rows.find((one) => one.id === `shop-runs-${DEEP - 1}`).id;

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
  /** A page signed in, then opened at the row's address, as a new tab or a link opens it; frames counted from its start. */
  const atRow = async (how = {}) => {
    const page = await browser.newPage({ viewport: { width: 1400, height: 860 }, colorScheme: scheme, ...how });
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await page.addInitScript(() => {
      window.frames_ = 0;
      const count = () => {
        window.frames_ += 1;
        requestAnimationFrame(count);
      };
      requestAnimationFrame(count);
      // The watches on a table row's width still live, to find one that outlives the row's mark.
      window.rowsWatched_ = new Set();
      const Watch = window.ResizeObserver;
      window.ResizeObserver = class extends Watch {
        observe(target, options) {
          if (target instanceof HTMLTableRowElement) window.rowsWatched_.add(this);
          return super.observe(target, options);
        }
        disconnect() {
          window.rowsWatched_.delete(this);
          return super.disconnect();
        }
      };
    });
    await page.goto(`${url}/shop/runs#${deep}`);
    return page;
  };
  const marked = (id) => `.view .grid tbody tr[data-row="${id}"][aria-current="true"]`;
  /** The row's box and the box of what scrolls it, and the frame it was read at. */
  const placed = (page, id) =>
    page.evaluate((id) => {
      const row = document.querySelector(`.view .grid tbody tr[data-row="${id}"]`);
      const box = row?.closest('.grid-scroll');
      const r = row?.getBoundingClientRect();
      const b = box?.getBoundingClientRect();
      const head = box?.querySelector('thead')?.getBoundingClientRect();
      return { frame: window.frames_, row: r ? { top: r.top, bottom: r.bottom, left: r.left, right: r.right } : null, box: b ? { top: (head?.bottom ?? b.top), bottom: b.bottom, left: b.left } : null };
    }, id);

  // ── Opened at the address of the 2,000th row: the drawer, and the table brought to the row and marking it ──
  const page = await atRow();
  await page.locator('.main > .drawer').waitFor().catch(async (err) => {
    await page.screenshot({ path: `${out}/rowfound-failed-${scheme}.png` });
    console.error('at', page.url());
    throw err;
  });
  const opened = await page.evaluate(() => window.frames_);
  await page.locator(marked(deep)).waitFor();
  const seen = await placed(page, deep);
  expect(`the row 2,000 deep marked within the first frames after the drawer showed, got frame ${seen.frame} after ${opened}`, seen.frame - opened <= 60);
  expect(`the row in sight in its table, under its head, got ${JSON.stringify(seen)}`, seen.row && seen.row.top >= seen.box.top - 0.5 && seen.row.bottom <= seen.box.bottom + 0.5);

  // ── The mark sweeps in once from the row's left edge, a layer in each cell scaled across as one, then holds ──
  const sweep = await page.evaluate(() => {
    const one = document.getAnimations().find((animation) => animation.animationName === 'row-found');
    if (!one) return null;
    const timing = one.effect.getComputedTiming();
    const changes = [...new Set(one.effect.getKeyframes().flatMap((frame) => Object.keys(frame).filter((key) => !['offset', 'computedOffset', 'easing', 'composite'].includes(key))))];
    return { pseudo: one.effect.pseudoElement, duration: timing.duration, iterations: timing.iterations, changes };
  });
  expect(`the mark swept in once by its layers' transform, about 450 ms, got ${JSON.stringify(sweep)}`, sweep !== null && sweep.pseudo === '::after' && sweep.duration === 450 && sweep.iterations === 1 && sweep.changes.join() === 'transform');
  // Three moments of it, held still to be pictured: how far across the row the layer has come at each.
  const row = page.locator(`.view .grid tbody tr[data-row="${deep}"]`);
  const across = [];
  for (const [nth, at] of [[1, 60], [2, 150], [3, 330]]) {
    across.push(
      await page.evaluate(
        ({ id, at }) => {
          // A layer in each cell, all held at the same moment.
          for (const one of document.getAnimations().filter((animation) => animation.animationName === 'row-found')) {
            one.pause();
            one.currentTime = at;
          }
          const td = document.querySelector(`.view .grid tbody tr[data-row="${id}"] > td`);
          const matrix = new DOMMatrix(getComputedStyle(td, '::after').transform);
          return matrix.a;
        },
        { id: deep, at },
      ),
    );
    const box = await row.boundingBox();
    await page.screenshot({ path: `${out}/rowfound-sweep-${nth}-${scheme}.png`, clip: { x: Math.max(0, box.x - 8), y: box.y - 40, width: Math.min(900, box.width + 16), height: box.height + 80 } });
  }
  expect(`the layer coming across the row from its left, further at each moment, got ${JSON.stringify(across)}`, across[0] > 0 && across[0] < across[1] && across[1] < across[2] && across[2] < 1);
  await page.evaluate(() => document.getAnimations().filter((animation) => animation.animationName === 'row-found').forEach((one) => one.finish()));
  // A layer in each cell, never the row's own: a table's row holds nothing placed in it in WebKit, where a layer of the
  // row's lay over the whole table (card 1024, `rowshade.mjs`).
  const held = await page.evaluate((id) => {
    const tr = document.querySelector(`.view .grid tbody tr[data-row="${id}"]`);
    const cells = [...tr.cells].map((td) => {
      const after = getComputedStyle(td, '::after');
      // Scaled from the row's left edge, wherever the cell is in it: together they sweep as one.
      const from = tr.getBoundingClientRect().left - td.getBoundingClientRect().left;
      return { frozen: td.classList.contains('frozen'), transform: after.transform, ground: after.backgroundColor, placed: after.position, origin: Math.abs(parseFloat(after.transformOrigin) - from) <= 1 };
    });
    return { own: getComputedStyle(tr, '::after').content, cells, running: document.getAnimations().some((animation) => animation.animationName === 'row-found' && animation.playState === 'running') };
  }, deep);
  expect(
    `the mark held over the whole row, a layer in each cell, its frozen cells too, nothing moving once swept, got ${JSON.stringify(held)}`,
    held.own === 'none' && held.cells.length > 0 && held.cells.every((one) => one.transform === 'none' && one.placed === 'absolute' && one.origin && one.ground !== 'rgba(0, 0, 0, 0)') && !held.running,
  );
  await page.screenshot({ path: `${out}/rowfound-1-marked-${scheme}.png` });

  // ── Another row opened from the table takes the mark ──
  await page.locator(`.view .grid tbody tr[data-row="${other}"]`).hover();
  await page.locator(`.view .grid tbody tr[data-row="${other}"] .grid-open`).first().click();
  await page.locator(marked(other)).waitFor();
  expect('the mark gone from the row left', (await page.locator(marked(deep)).count()) === 0);
  // Its row's watch ended with the mark, with no resize needed: one row watched, the one marked now.
  const watching = await page.evaluate(() => window.rowsWatched_.size);
  expect(`one row's width watched once the mark moved, got ${watching}`, watching === 1);

  // ── Searched for words it does not hold: the drawer says it is not in this view, and Show it shows it ──
  await page.getByRole('button', { name: 'Search runs', exact: true }).click();
  await page.getByLabel('Search this table').fill('nothing holds these words');
  const note = page.locator('.main > .drawer .row-out');
  await note.waitFor();
  const said = await note.innerText();
  expect(`the drawer saying the row is not in this view and why, got ${JSON.stringify(said)}`, /^Not in this view\. It is not in this view: what is searched for keeps it out\. Show it$/.test(said.trim()));
  await page.screenshot({ path: `${out}/rowfound-2-not-in-view-${scheme}.png` });
  await note.getByRole('button', { name: 'Show it', exact: true }).click();
  await note.waitFor({ state: 'detached' });
  await page.locator(marked(other)).waitFor();
  expect('the search box cleared with the search', (await page.getByLabel('Search this table').inputValue()) === '');

  // ── With less motion asked for: marked at once, nothing moving ──
  const still = await atRow({ reducedMotion: 'reduce' });
  await still.locator(marked(deep)).waitFor();
  const moving = await still.evaluate(() => document.getAnimations().filter((animation) => animation.animationName === 'row-found').length);
  expect(`no sweep with less motion asked for, got ${moving}`, moving === 0);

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
console.log(`a row 2,000 deep opened at its address found, in sight and marked, its mark swept in and held; the mark following the drawer; one left out by a search said so and shown; pictures are in ${out}`);
