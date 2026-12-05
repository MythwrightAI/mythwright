// A workspace's graph of about eight thousand things (`views/graph.tsx`),
// drawn without lag: what its frames take while nothing is touched, while
// the pointer goes over it, and while its records are changed.
//
//   DAEMON=../target/debug/factory node scripts/graphspeed.mjs [out-dir]
//
// A project with a table of notes, `THINGS` of them (eight thousand where
// nothing is said), three in eight naming one of the first six hundred
// (so that some are linked to many), made through the route that adds one
// record, a few at a time. The Graph tab is opened flat, and:
//
//   - how long it takes to be drawn and still is said, and that it was
//     drawn still the first time it was drawn: no frame of it moving;
//   - its frames for three seconds with nothing touched;
//   - its frames while the pointer goes over it, a move a frame;
//   - its frames while ten records a second are given new titles through
//     the API, and how many times the graph was read whole for them;
//   - a thing given a new title is named so where it is drawn, the graph
//     not read again; a record made is drawn, the graph read again once.
//
// Held: the middle frame within `FRAME` ms and nine in ten within
// `MOST_FRAME` (a frame is 16.7 ms here, and a machine under load misses
// some it would not miss alone), no frame over `SLOWEST`; the graph not
// read whole for a new title. In three dimensions, drawn by WebGL in
// software here (SwiftShader), the frames are said and not held: software
// drawing measures the machine, not the page.
//
// `THINGS=<n>` says how many things. `MEASURE=1` only says what it
// measures, for a build from before a change (`DAEMON=` that program,
// `UI=<folder>` its client). The other environment variables are those
// of walkthrough.mjs.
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
const own = `graphspeed-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const THINGS = Number(process.env.THINGS ?? 8000);
const MEASURE = process.env.MEASURE === '1';
/** The middle frame, nine in ten, and the slowest, in milliseconds. */
const FRAME = 20;
const MOST_FRAME = 34;
const SLOWEST = 120;

const NOTES = `
var NOTES = { key: "notes", do: "collection.ensure", with: { name: "notes", fields: { title: { type: "text", required: true }, about: { type: "record", of: "notes" } } } };
var meta = {
  name: "notes",
  does: ["collection.ensure"],
  holds: ["projects"],
  ends: ["done"],
  cases: [{ name: "the notes first", view: { about: {}, done: [] }, answer: { do: [NOTES] } }],
};
function next(view) {
  var made = (view.done || []).filter(function (one) { return one.key === "notes"; })[0];
  if (!made || made.status === "in hand") return { do: [NOTES] };
  if (made.status === "failed") return { do: [NOTES, { key: "failed", do: "fail", with: { message: made.why } }] };
  return { end: "done" };
}
`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = async (...args) => (await run(binary, [...args, '--url', url], { cwd: repo, env })).stdout;

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const frames = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
/** Waits, a frame at a time, for `ok` to be true in the page; says what was expected where it never is. */
async function until(page, what, ok, arg, most = 3000) {
  for (let n = 0; n < most; n += 1) {
    if (await page.evaluate(ok, arg)) return;
    await frames(page);
  }
  throw new Error(`expected ${what}`);
}

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Notes');
  const blueprint = join(home, 'notes.js');
  await writeFile(blueprint, NOTES);
  await cli('blueprint', 'load', blueprint);
  await cli('apply', 'notes', '--project', 'notes');
  // Made through the route that adds one record, a few at a time: the first five eighths alone, the rest each naming one of the first six hundred.
  const key = JSON.parse(await cli('key', 'filler', '--json')).token;
  const add = async (fields) => {
    const answer = await fetch(`${url}/api/collections/notes/notes/records`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ fields }) });
    if (!answer.ok) throw new Error(`a note was not added: ${answer.status} ${await answer.text()}`);
    return (await answer.json()).id;
  };
  const ids = [];
  const plain = Math.round((THINGS * 5) / 8);
  const began = performance.now();
  for (const [from, to, naming] of [
    [0, plain, false],
    [plain, THINGS, true],
  ]) {
    let next = from;
    await Promise.all(
      Array.from({ length: 16 }, async () => {
        while (next < to) {
          const n = next++;
          const fields = { title: `Note ${String(n + 1).padStart(5, '0')}` };
          if (naming) fields.about = ids[(n * 7919) % Math.min(600, plain)];
          ids[n] = await add(fields);
        }
      }),
    );
  }
  console.log(`${THINGS} notes made in ${Math.round((performance.now() - began) / 1000)} s`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', ...(process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean)],
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' })).newPage();
  lastPage = page;
  page.setDefaultTimeout(60_000);
  page.on('pageerror', (err) => problems.push(err.message));
  /** Each time the page read the graph whole. */
  let reads = 0;
  page.on('request', (request) => /\/api\/workspaces\/[^/]+\/graph/.test(request.url()) && (reads += 1));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });

  // ---- opened: how long until it is drawn and still, and whether it was ever drawn moving ----
  // Each frame the stage drew with things where they stood while they were still being laid out, as the stage counts them as
  // it draws them (`graph moving`, `drawn.ts`), up to when it is first still. Read off the stage between frames instead (not
  // still, and not being laid out), it once counted the moment between the places coming from the worker and the frame that
  // draws them, still: the stage says it is not still from when a frame is asked for, before anything is drawn (card 803).
  await page.addInitScript(() => {
    const next = () => requestAnimationFrame(() => setTimeout(seen, 0));
    const seen = () => {
      const stage = document.querySelector('.graph-stage');
      if (!window.__stillAt && stage?.dataset.settled === 'yes' && stage.dataset.nodes !== undefined) {
        window.__stillAt = performance.now();
        window.__drawnMoving = window.__drawn?.['graph moving'] ?? 0;
      } else next();
    };
    next();
  });
  await page.goto(`${url}/graph`);
  const stage = page.locator('.graph-stage');
  await until(page, 'the graph drawn and still', () => document.querySelector('.graph-stage')?.dataset.settled === 'yes' && document.querySelector('.graph-stage')?.dataset.nodes !== undefined, undefined, 20_000);
  // From when the page was asked for, as the page counts it: a goto that waits for the page's load is no measure.
  const stillIn = Math.round(await page.evaluate(() => window.__stillAt));
  const drawnNodes = Number(await stage.getAttribute('data-nodes'));
  const drawnEdges = Number(await stage.getAttribute('data-edges'));
  console.log(`opened: ${drawnNodes} things and ${drawnEdges} links drawn and still in ${stillIn} ms`);
  expect(`every note drawn: ${drawnNodes} of ${THINGS}`, drawnNodes === THINGS);
  await page.screenshot({ path: `${out}/graphspeed-1-opened.png` });

  /** Frames from here on: each frame's time. */
  const watch = () =>
    page.evaluate(() => {
      const KEPT = 4096;
      const seen = { gaps: new Float64Array(KEPT), frames: 0, going: true, last: performance.now() };
      window.__seen = seen;
      const tick = (now) => {
        seen.gaps[seen.frames % KEPT] = now - seen.last;
        seen.frames += 1;
        seen.last = now;
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
  const watched = () =>
    page.evaluate(() => {
      const seen = window.__seen;
      seen.going = false;
      // The first is from the asking to the first frame, and not a frame's.
      const inOrder = [...seen.gaps.subarray(0, Math.min(seen.frames, seen.gaps.length))].slice(1);
      // The long frames, by which frame each was: what tells a stall at the start from one all through.
      const long = inOrder.flatMap((gap, nth) => (gap > 50 ? [`${Math.round(gap)} ms at frame ${nth + 1}`] : []));
      const gaps = inOrder.sort((a, b) => a - b);
      const at = (share) => Math.round(gaps[Math.min(gaps.length - 1, Math.floor(gaps.length * share))] ?? 0);
      return { frames: gaps.length, middle: at(0.5), ninth: at(0.9), slowest: Math.round(gaps.at(-1) ?? 0), over50: gaps.filter((gap) => gap > 50).length, long };
    });
  /** Until `count` frames were seen since `watch`: a measure of nothing touched, by frames and not by a wait. */
  const framesSeen = (count) => page.waitForFunction((count) => window.__seen.frames >= count, count, { timeout: 120_000 });
  const said = (cost) => `${cost.frames} frames, middle ${cost.middle} ms, nine in ten within ${cost.ninth} ms, slowest ${cost.slowest} ms, ${cost.over50} over 50 ms${cost.long.length ? ` (${cost.long.slice(0, 6).join(', ')})` : ''}`;
  const held = [];
  const hold = (what, cost) => {
    if (cost.middle > FRAME) held.push(`the middle frame ${what} within ${FRAME} ms, it took ${cost.middle} ms`);
    if (cost.ninth > MOST_FRAME) held.push(`nine frames in ten ${what} within ${MOST_FRAME} ms, the tenth took ${cost.ninth} ms`);
    if (cost.slowest > SLOWEST) held.push(`no frame ${what} over ${SLOWEST} ms, the slowest took ${cost.slowest} ms`);
  };

  // ---- nothing touched -----------------------------------------------------------------------
  await watch();
  await framesSeen(180);
  const idle = await watched();
  console.log(`idle, flat: ${said(idle)}`);
  hold('with nothing touched', idle);

  // ---- the pointer over it, a move a frame ----------------------------------------------------
  const box = await stage.boundingBox();
  /** The pointer moved over the stage along a zigzag, `moves` times, a move each frame or as fast as the page takes them. */
  const sweep = async (moves) => {
    for (let n = 0; n < moves; n += 1) {
      const across = (n % 60) / 60;
      const row = Math.floor(n / 60) % 6;
      await page.mouse.move(box.x + box.width * (0.15 + 0.7 * across), box.y + box.height * (0.2 + 0.12 * row + 0.05 * Math.sin(n / 3)));
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
  };
  await watch();
  await sweep(240);
  const hover = await watched();
  console.log(`the pointer over it, flat: ${said(hover)}`);
  hold('while the pointer goes over it', hover);
  await page.mouse.move(box.x + 2, box.y + box.height - 2);
  await page.screenshot({ path: `${out}/graphspeed-2-pointed.png` });

  // ---- ten records a second given new titles --------------------------------------------------
  const readsBefore = reads;
  await page.evaluate(
    ({ ids }) => {
      const mine = { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' };
      let nth = 0;
      let going = 0;
      window.__changes = 0;
      window.__stream = setInterval(() => {
        if (going >= 20) return;
        const id = ids[(nth * 37) % ids.length];
        nth += 1;
        going += 1;
        void fetch(`/api/records/${id}`, { method: 'PATCH', headers: mine, body: JSON.stringify({ fields: { title: `Note renamed ${nth} times` } }) })
          .then((answer) => answer.ok && (window.__changes += 1), () => undefined)
          .finally(() => (going -= 1));
      }, 100);
    },
    { ids },
  );
  await page.waitForFunction(() => window.__changes >= 3);
  await watch();
  await page.waitForFunction(() => window.__changes >= 35, undefined, { timeout: 30_000 });
  const changing = await watched();
  await page.evaluate(() => clearInterval(window.__stream));
  const readsForTitles = reads - readsBefore;
  console.log(`ten records a second given new titles, flat: ${said(changing)}; the graph read whole ${readsForTitles} times for them`);
  hold('while records are given new titles', changing);

  // ---- a new title named where it is drawn, and a new record drawn ----------------------------
  // The most linked note, which is named whatever else is.
  const hub = ids[0];
  const quiet = reads;
  const answer = await page.evaluate(
    async (id) => (await fetch(`/api/records/${id}`, { method: 'PATCH', headers: { 'x-page-key': localStorage.getItem('page-key') ?? '', 'content-type': 'application/json' }, body: JSON.stringify({ fields: { title: 'The note most named' } }) })).ok,
    hub,
  );
  expect('the most linked note given a new title', answer);
  let renamedSaid = 'not checked';
  if (!MEASURE) {
    await until(page, 'the most linked note named by its new title', (id) => document.querySelector(`.graph-name[data-node="${id}"]`)?.textContent === 'The note most named', hub);
    renamedSaid = `named anew with ${reads - quiet} readings of the graph`;
    held.push(...(reads - quiet === 0 ? [] : [`a new title named without the graph read again, it was read ${reads - quiet} times`]));
  }
  const readsBeforeMade = reads;
  const made = await add({ title: 'A note made while it was open', about: hub });
  await until(page, 'the note made drawn', (count) => document.querySelector('.graph-stage')?.dataset.nodes === String(count), THINGS + 1);
  await until(page, 'still again', () => document.querySelector('.graph-stage')?.dataset.settled === 'yes', undefined, 20_000);
  // What the stage counts, said where frames drawn moving are to be had: a note made comes in as the rest make room for it.
  const movingSince = (await page.evaluate(() => window.__drawn?.['graph moving'] ?? 0)) - (await page.evaluate(() => window.__drawnMoving));
  console.log(`a new title ${renamedSaid}; a note made (${made}) drawn with ${reads - readsBeforeMade} readings, ${movingSince} frames drawn moving as it came in`);
  await page.screenshot({ path: `${out}/graphspeed-3-changed.png` });
  if (!MEASURE) {
    if (readsForTitles > 0) held.push(`the graph not read whole for new titles, it was read ${readsForTitles} times`);
    if (reads - readsBeforeMade < 1 || reads - readsBeforeMade > 2) held.push(`the graph read again once or twice for a note made, it was read ${reads - readsBeforeMade} times`);
    const moving = await page.evaluate(() => window.__drawnMoving);
    if (moving > 0) held.push(`the graph drawn still the first time it was drawn, it was drawn moving ${moving} times`);
  }

  // ---- in three dimensions, where WebGL is drawn in software: said, not held -------------------
  const webgl = await page.evaluate(() => document.createElement('canvas').getContext('webgl2') !== null);
  if (webgl) {
    await page.locator('.graph-head').getByRole('tab', { name: '3D' }).click();
    await until(page, 'drawn in three dimensions, or why not', () => ['deep', 'unable'].includes(document.querySelector('.graph-stage')?.dataset.drawn));
    if ((await stage.getAttribute('data-drawn')) === 'deep') {
      const openedDeep = performance.now();
      await until(page, 'the graph in 3D still', () => document.querySelector('.graph-stage')?.dataset.settled === 'yes', undefined, 20_000);
      console.log(`3D: still in ${Math.round(performance.now() - openedDeep)} ms`);
      await watch();
      await framesSeen(60);
      console.log(`idle, 3D (software): ${said(await watched())}`);
      await watch();
      await sweep(120);
      console.log(`the pointer over it, 3D (software): ${said(await watched())}`);
      await page.screenshot({ path: `${out}/graphspeed-4-deep.png` });
    } else console.log(`3D not drawn here: ${await page.locator('.graph-unable').innerText()}`);
  } else console.log('This browser has no WebGL 2 here, even in software: 3D is not measured.');

  if (!MEASURE) {
    expect(held.join('; '), held.length === 0);
    expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  } else if (problems.length) console.log(`said on the page: ${problems.join('; ')}`);
  await browser.close();
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/graphspeed-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true }).catch(() => {});
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(MEASURE ? 'graphspeed: measured' : `graphspeed: ${THINGS} things drawn still, idle, pointed at and changing within ${FRAME} ms a frame in the middle, a new title named without reading the graph again, a note made drawn`);
