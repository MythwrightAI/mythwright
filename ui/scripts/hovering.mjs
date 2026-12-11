// A table's rows crossed by the pointer one row a frame, as a person moves the mouse, with the factory quiet and with
// ten things a second happening in it (cards moved, messages posted), the browser four times slower than this machine
// as the desktop window's engine is slower than Chromium (card 955): every row lit at the frame after the pointer got
// there; with cards changing, no frame of the crossing over 100 ms and at most ten over 50; the cards changed drawing
// again their own rows and those whose place they changed, never every row shown; a change of the row pointed at
// painting that row and the one it left and not the page (each row a painting of its own), with what a cell's editor
// opens still over the rows under it; and the page at rest, with the mark
// of agents at work on it, drawing nothing once that has breathed. It says, from the browser's trace, the frames, the
// longest tasks and the time spent working out styles, laying out, painting and running script, at rest and per
// change of the row pointed at.
//
// What it holds is the page's own work, whatever else runs beside it (card 986): the row lit the frame after the
// pointer got there; a crossing drawing nothing of the table again (a hover is the browser's); the page's thread's time
// painting a change of the row pointed at against its script at each move of the same crossing, and its script for
// each thing that happened, read as the browser's thread time, which does not run while the thread waits for a
// processor; the rows a card changed drew again. The gaps
// between frames as the pointer crosses with things happening are the machine's as much as the page's: they are held
// where the crossing was quiet (`machine.mjs`), and on a busy machine said with why, and not held (in trains 131 and 133
// a walk beside a train's builds had 48 of them over 50 ms, and none alone).
//
//   DAEMON=../target/debug/factory node scripts/hovering.mjs [out-dir]
//
// `CARDS=<n>` says how many cards the board has (three hundred), `RATE=<n>` how many things happen a second (ten) and
// `HAPPEN=cards|messages|both` which; `THROTTLE=<n>` how many times slower the browser goes (four; one is this
// machine's pace); `UI=<folder>` serves another build of the client to measure against; `PROFILE=1` says where the
// script's time went while things happened; `STYLE=<css>` tries a rule on the page; `INVALIDATIONS=1` keeps in the
// traces what the browser worked out again and why; `MEASURE=1` only says what it measured; `TRACE=<folder>` keeps the
// browser's traces. The other environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { between, mark, renderers } from './machine.mjs';
import { sendsAgain } from './networked.mjs';
import { saysWhere } from './where.ts';
import { unpaged } from './unpaged.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'hovering-data');
const home = join(out, 'hovering-home');
const CARDS = Number(process.env.CARDS ?? 300);
const RATE = Number(process.env.RATE ?? 10);
/** How many times slower than this machine the browser goes: the desktop window's engine is slower than Chromium. */
const THROTTLE = Number(process.env.THROTTLE ?? 4);
/** The most script a thing that happens may cost the page's thread at rest, in ms, the browser `THROTTLE` times slower. */
const SCRIPT_A_THING = 60;
/** The most the page's thread may spend painting a change of the row pointed at, against the script it runs at each move. */
const PAINT_OF_SCRIPT = 0.6;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let busy = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await unpaged(url, cli);
  // A board and nothing that works it, and a channel to talk in.
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('channel', 'create', 'talk', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'busy', '--json')).stdout).token;
  const asked = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const columns = (await (await asked('/board/shop')).json()).columns;
  const labels = ['ui', 'board', 'tables', 'docs', 'fleet'];
  const ids = [];
  for (let at = 0; at < CARDS; at += 20)
    ids.push(
      ...(await Promise.all(
        Array.from({ length: Math.min(20, CARDS - at) }, async (_, one) => {
          const nth = at + one;
          const sent = await asked('/board/shop/items', {
            method: 'POST',
            body: JSON.stringify({ title: `A card on the board, number ${nth}, with a few words more`, status: columns[nth % columns.length], labels: [labels[nth % labels.length], labels[(nth * 3) % labels.length]] }),
          });
          if (!sent.ok) throw new Error(await sent.text());
          return (await sent.json()).id;
        }),
      )),
    );
  const channel = (await (await asked('/channels')).json()).channels.find((one) => one.name === 'talk');
  if (!channel) throw new Error('the channel `talk` was not made');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  // A slower machine, or an engine slower than this one, as the browser goes slower by so many times.
  if (THROTTLE > 1) await (await page.context().newCDPSession(page)).send('Emulation.setCPUThrottlingRate', { rate: THROTTLE });
  page.on('pageerror', (err) => problems.push(err.message));
  await sendsAgain(page);
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // The board, laid out as a table.
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  await page.locator('.board .card').first().waitFor();
  await page.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^Table/ }).click();
  await page.getByRole('tablist', { name: 'Views' }).getByRole('tab', { name: 'Table', exact: true, selected: true }).waitFor();
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  // A rule tried on the page, to measure what it changes (`STYLE=<css>`).
  if (process.env.STYLE) await page.addStyleTag({ content: process.env.STYLE });
  const settle = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
  await settle();
  // The page's own processes, whose waiting for a processor says whether a stretch was the machine's (`machine.mjs`).
  const pages = await renderers();

  /** What the browser did over `does`, read from its own trace: each kind of work's time and count, the frames it
   *  drew, the tasks over 50 ms, and what ran as script, by what started it. */
  const traced = async (name, does) => {
    const path = join(process.env.TRACE ? resolve(process.env.TRACE) : out, `hovering-${name}.json`);
    await browser.startTracing(page, { path, screenshots: false, categories: ['devtools.timeline', 'disabled-by-default-devtools.timeline', 'disabled-by-default-devtools.timeline.frame', 'blink.user_timing', ...(process.env.INVALIDATIONS ? ['disabled-by-default-devtools.timeline.invalidationTracking'] : [])] });
    const began = Date.now();
    const machineWas = await mark(pages);
    const more = await does();
    const machine = between(machineWas, await mark(pages));
    await settle();
    const took = Date.now() - began;
    await browser.stopTracing();
    const events = JSON.parse(await readFile(path, 'utf8')).traceEvents;
    const main = events.find((one) => one.name === 'thread_name' && one.args?.name === 'CrRendererMain');
    const ours = events.filter((one) => one.pid === main?.pid && one.tid === main?.tid && one.ph === 'X');
    // Each kind of work's time as it took (`ms`) and the thread's own time on a processor while it did it (`thread`):
    // what the page did, which a busy machine does not lengthen, as it does the time it took.
    const sum = (names) => {
      const these = ours.filter((one) => names.includes(one.name));
      return { ms: Math.round(these.reduce((all, one) => all + one.dur, 0) / 100) / 10, thread: Math.round(these.reduce((all, one) => all + (one.tdur ?? one.dur), 0) / 100) / 10, count: these.length };
    };
    const ran = {};
    for (const one of ours.filter((one) => ['FunctionCall', 'TimerFire', 'FireAnimationFrame', 'EventDispatch', 'XHRReadyStateChange', 'v8.callFunction'].includes(one.name))) {
      const what = one.name === 'EventDispatch' ? `event ${one.args?.data?.type}` : one.name === 'FunctionCall' ? `call ${one.args?.data?.functionName || '(anonymous)'} ${one.args?.data?.url?.split('/').at(-1) ?? ''}:${one.args?.data?.lineNumber ?? ''}` : one.name;
      ran[what] = (ran[what] ?? 0) + one.dur / 1000;
    }
    const top = Object.entries(ran).sort((a, b) => b[1] - a[1]).slice(0, 8).map(([what, ms]) => `${what} ${Math.round(ms)} ms`);
    const frames = events.filter((one) => one.name === 'DrawFrame' || (one.name === 'BeginFrame' && one.cat?.includes('frame'))).length;
    return {
      name,
      took,
      styles: sum(['UpdateLayoutTree', 'RecalculateStyles']),
      layout: sum(['Layout']),
      paint: sum(['Paint', 'PrePaint']),
      composite: sum(['Layerize', 'Commit', 'UpdateLayer', 'CompositeLayers']),
      script: sum(['FunctionCall', 'EvaluateScript', 'TimerFire', 'FireAnimationFrame', 'v8.callFunction']),
      long: ours.filter((one) => one.name === 'RunTask' && one.dur > 50_000).map((one) => Math.round(one.dur / 1000)),
      tasks: sum(['RunTask']),
      frames,
      machine,
      top,
      ...more,
    };
  };
  const said = (cost, per) =>
    `${cost.name}: ${cost.took} ms, ${cost.frames} frames; styles ${cost.styles.ms} ms (${cost.styles.count}), layout ${cost.layout.ms} ms (${cost.layout.count}), paint ${cost.paint.ms} ms (${cost.paint.count}), compositing ${cost.composite.ms} ms (${cost.composite.count}), script ${cost.script.ms} ms (${cost.script.count}); tasks over 50 ms: ${cost.long.length ? cost.long.join(', ') : 'none'}` +
    (per ? `; per hover change: styles ${(cost.styles.ms / per).toFixed(2)} ms, layout ${(cost.layout.ms / per).toFixed(2)} ms, paint ${(cost.paint.ms / per).toFixed(2)} ms (its thread ${(cost.paint.thread / per).toFixed(2)} ms), script ${(cost.script.thread / per).toFixed(2)} ms of its thread` : '') +
    (cost.gaps ? `; frame gaps: middle ${cost.gaps.middle} ms, slowest ${cost.gaps.slowest} ms, ${cost.gaps.slow} over 34 ms, ${cost.gaps.late} over 50; ${cost.lagged} of ${cost.moves} moves not lit the frame after` : '') +
    `\n  running: ${cost.top.join('; ') || 'nothing'}\n  the machine meanwhile: ${cost.machine.said}`;

  const first = await page.locator('table.grid tbody tr[data-row]').first().boundingBox();
  const shown = await page.evaluate(() => {
    const scroll = document.querySelector('.grid-scroll').getBoundingClientRect();
    return [...document.querySelectorAll('table.grid tbody tr[data-row]')].filter((row) => row.getBoundingClientRect().bottom <= scroll.bottom).length;
  });
  const across = Math.min(shown, 24);
  const x = first.x + 400;
  /** The pointer down the rows shown and back, one row a frame as a hand moves it, each move held to its frame:
   *  whether the row under it was lit at the frame after it got there. */
  const crossed = async () => {
    const drawnWas = await page.evaluate(() => ({ ...window.__drawn }));
    await page.evaluate(() => {
      const seen = { gaps: [], last: performance.now(), going: true };
      window.__gaps = seen;
      const tick = (now) => {
        seen.gaps.push(now - seen.last);
        seen.last = now;
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
    let lagged = 0;
    let moves = 0;
    for (let round = 0; round < 4; round += 1)
      for (let step = 0; step < across; step += 1) {
        const nth = round % 2 ? across - 1 - step : step;
        const y = first.y + first.height / 2 + nth * first.height;
        await page.mouse.move(x, y);
        moves += 1;
        const lit = await page.evaluate(
          ([x, y]) =>
            new Promise((drawn) =>
              requestAnimationFrame(() => {
                const under = document.elementFromPoint(x, y)?.closest('tr');
                const hovered = [...document.querySelectorAll('table.grid tbody tr:hover')];
                drawn(hovered.length === 1 && hovered[0] === under);
              }),
            ),
          [x, y],
        );
        if (!lit) lagged += 1;
      }
    const gaps = await page.evaluate(() => {
      window.__gaps.going = false;
      const gaps = window.__gaps.gaps.slice(1).sort((a, b) => a - b);
      return { middle: Math.round(gaps[Math.floor(gaps.length / 2)] ?? 0), slowest: Math.round(gaps.at(-1) ?? 0), slow: gaps.filter((gap) => gap > 34).length, late: gaps.filter((gap) => gap > 50).length };
    });
    // What the crossing drew again of the table, which a hover is not to draw at all: it is the browser's `:hover`.
    const redrawn = await page.evaluate((was) => ({ table: (window.__drawn.table ?? 0) - (was.table ?? 0), rows: (window.__drawn.row ?? 0) - (was.row ?? 0) }), drawnWas);
    return { lagged, moves, gaps, redrawn };
  };
  /** Things happening in the factory, `RATE` a second, until stopped: a card moved to the next column, then a message. */
  let cardsMoved = 0;
  let happened = 0;
  const happening = () => {
    let nth = 0;
    const timer = setInterval(() => {
      nth += 1;
      happened += 1;
      const happens = process.env.HAPPEN ?? 'both';
      const card = happens === 'cards' || (happens === 'both' && nth % 2);
      if (card) cardsMoved += 1;
      const sent =
        card
          ? asked(`/board/items/${ids[nth % ids.length]}`, { method: 'PATCH', body: JSON.stringify({ status: columns[(nth >> 1) % columns.length] }) })
          : asked(`/channels/${channel.id}/messages`, { method: 'POST', body: JSON.stringify({ body: `A message, number ${nth}` }) });
      sent.then((answer) => (answer.ok ? null : answer.text().then((text) => problems.push(`${answer.status} ${text}`)))).catch((err) => problems.push(err.message));
    }, 1000 / RATE);
    return () => clearInterval(timer);
  };

  await page.mouse.move(first.x + 400, first.y - 200);
  await settle();
    // The agents' words as they are while an agent works: their dot breathing (`agentspill.css`).
    await page.evaluate(() => {
      const bar = document.querySelector('.rail') ?? document.body;
      const pill = document.createElement('span');
      pill.className = 'agents-pill busy';
      pill.innerHTML = '<span class="agents-pill-dot"></span>';
      bar.append(pill);
    });
  // Past the breaths it is let take as it is put on the page (`agentspill.css`).
  await page.waitForTimeout(6000);
  const rest = await traced('at rest, quiet, 5 s', () => page.waitForTimeout(5000).then(() => ({})));
  console.log(said(rest));
  const quiet = await traced('the pointer across the rows, quiet', crossed);
  console.log(said(quiet, quiet.moves));
  busy = happening();
  await page.waitForTimeout(1000);
  const drawnBefore = await page.evaluate(() => ({ ...window.__drawn }));
  const movedBefore = cardsMoved;
  const happenedBefore = happened;
  const restBusy = await traced(`at rest, ${RATE} things a second, 5 s`, () => page.waitForTimeout(5000).then(() => ({})));
  console.log(said(restBusy));
  const moved = cardsMoved - movedBefore;
  // What the page's thread worked, of its own time, for each thing that happened while it was at rest.
  const things = Math.max(1, happened - happenedBefore);
  const perThing = { script: restBusy.script.thread / things, all: restBusy.tasks.thread / things };
  console.log(`  for each of ${things} things that happened: ${perThing.script.toFixed(1)} ms of script, ${perThing.all.toFixed(1)} ms of work in all, of the page's thread`);
  const drawnBusy = await page.evaluate((was) => (window.__drawn.row ?? 0) - (was.row ?? 0), drawnBefore);
  console.log(`  rows drawn again: ${drawnBusy} for ${moved} cards changed`);
  if (process.env.PROFILE) {
    // Where the script's time went while things happened, by function: its own time, and with what it called.
    const cdp = await page.context().newCDPSession(page);
    await cdp.send('Profiler.enable');
    await cdp.send('Profiler.setSamplingInterval', { interval: 200 });
    await cdp.send('Profiler.start');
    await page.waitForTimeout(5000);
    const { profile } = await cdp.send('Profiler.stop');
    const byId = new Map(profile.nodes.map((node) => [node.id, node]));
    const step = (profile.endTime - profile.startTime) / 1000 / Math.max(1, profile.samples.length);
    const self = new Map();
    for (const id of profile.samples) self.set(id, (self.get(id) ?? 0) + step);
    const total = new Map();
    const whole = (node) => {
      if (total.has(node.id)) return total.get(node.id);
      const sum = (self.get(node.id) ?? 0) + (node.children ?? []).reduce((all, child) => all + whole(byId.get(child)), 0);
      total.set(node.id, sum);
      return sum;
    };
    const name = (node) => `${node.callFrame.functionName || '(anonymous)'} ${node.callFrame.url.split('/').at(-1)}:${node.callFrame.lineNumber}`;
    const owns = new Map();
    const withAll = new Map();
    for (const node of profile.nodes) {
      owns.set(name(node), (owns.get(name(node)) ?? 0) + (self.get(node.id) ?? 0));
      // A component's whole time, counted once where it calls itself.
      const above = new Set();
      let up = profile.nodes.find((one) => one.children?.includes(node.id));
      while (up) {
        above.add(name(up));
        up = profile.nodes.find((one) => one.children?.includes(up.id));
      }
      if (!above.has(name(node))) withAll.set(name(node), (withAll.get(name(node)) ?? 0) + whole(node));
    }
    const top = (map, n) => [...map].filter(([what]) => !/^\((idle|program|garbage collector|root)\)/.test(what)).sort((a, b) => b[1] - a[1]).slice(0, n).map(([what, ms]) => `${what} ${Math.round(ms)} ms`);
    console.log(`profile, ${RATE} things a second, 5 s\n  own time: ${top(owns, 15).join('; ')}\n  with what it called, components: ${top(new Map([...withAll].filter(([what]) => /^[A-Z]/.test(what))), 25).join('; ')}`);
  }
  const pointedBusy = await traced(`the pointer across the rows, ${RATE} things a second`, crossed);
  console.log(said(pointedBusy, pointedBusy.moves));
  busy();
  busy = null;
  if (problems.length) throw new Error(`the page or what was sent said: ${problems.slice(0, 5).join(' | ')}`);
  if (process.env.MEASURE) throw new Error('measured only');

  // ---- held: the row under the pointer lit at the frame after it got there, and nothing run while nothing happens --
  for (const [cost, what] of [
    [quiet, 'with the factory quiet'],
    [pointedBusy, 'with things happening'],
  ])
    if (cost.lagged) throw new Error(`${cost.lagged} of ${cost.moves} moves of the pointer across the rows ${what} were not lit at the frame after it got there`);
  // A hover is the browser's `:hover`: crossing the rows draws nothing of the table again, neither it nor a row.
  if (quiet.redrawn.table || quiet.redrawn.rows) throw new Error(`the pointer crossing the rows drew the table again ${quiet.redrawn.table} times and ${quiet.redrawn.rows} rows: a hover is the browser's, and draws nothing of the table again`);
  // A row lit repaints itself and the row it left, each a painting of its own, and not the page with them. Held against
  // the same thread's script in the same crossing, which is the same work at every move (the pointer's events and the
  // check's own look at the row lit), so that a busy machine, which lengthens both alike, moves neither line: painting
  // took a quarter to a third of that script in every run, quiet or beside a train, and as much as all of it with the
  // page painted at each move (card 986). The thread's time painting, a change, is also held to 2.5 ms a time the
  // browser is slowed where the crossing was quiet, and said otherwise.
  const painted = quiet.paint.thread / quiet.moves;
  const scripted = quiet.script.thread / quiet.moves;
  const share = painted / Math.max(scripted, 0.001);
  if (share > PAINT_OF_SCRIPT) throw new Error(`a change of the row pointed at took ${painted.toFixed(1)} ms of the page's thread painting, ${Math.round(share * 100)}% of the ${scripted.toFixed(1)} ms of script it ran at each move: no more than ${Math.round(PAINT_OF_SCRIPT * 100)}%, as each row is a painting of its own (\`table.css\`)`);
  const paintSaid = `a change of the row pointed at took ${painted.toFixed(1)} ms of the page's thread painting (no more than ${2.5 * THROTTLE}, the browser ${THROTTLE} times slower), ${Math.round(share * 100)}% of its script at each move`;
  if (painted > 2.5 * THROTTLE && quiet.machine.quiet) throw new Error(`${paintSaid}, as each row is a painting of its own (\`table.css\`)`);
  console.log(`${paintSaid}: ${painted > 2.5 * THROTTLE ? 'over' : 'within'}, ${quiet.machine.said}`);
  // What each thing that happened cost the page's thread at rest, of its own time: a card moved or a message said is
  // to draw what it changed, not the board (some 25 ms each of script measured, the browser four times slower).
  if (perThing.script > SCRIPT_A_THING) throw new Error(`each thing that happened cost the page's thread ${perThing.script.toFixed(1)} ms of script, the browser ${THROTTLE} times slower: no more than ${SCRIPT_A_THING}`);
  // What a cell's editor opens is over the rows under it: the row whose cell is changed is no painting of its own.
  await page.mouse.move(first.x + 400, first.y - 200);
  await page.locator('table.grid tbody tr[data-row]').first().getByRole('button', { name: /^Status of / }).click();
  const menu = page.locator('.cell-edit .select-menu');
  await menu.waitFor();
  const opened = await menu.boundingBox();
  const over = await page.evaluate(([x, y]) => !!document.elementFromPoint(x, y)?.closest('.select-menu'), [opened.x + opened.width / 2, opened.y + opened.height - 6]);
  if (!over || opened.height < first.height * 2) throw new Error(`the first row's Status opened ${Math.round(opened.height)} px high, and its foot was ${over ? '' : 'not '}over the rows under it`);
  await page.keyboard.press('Escape');
  // At rest, with the mark of agents at work on the page, nothing drawn once it has breathed.
  if (rest.frames > 30) throw new Error(`the page at rest drew ${rest.frames} frames in 5 s with the agents' mark on it: it is to breathe a few times and hold still`);
  // Cards changing ten times a second leave the pointer's frames on time, the browser four times slower: held where the
  // crossing was quiet. On a busy machine the gap between frames is the machine's (a quota's stop alone is up to a
  // tenth of a second), and what the page did for them is held above by its own thread's time.
  const late = pointedBusy.gaps.slowest > 100 || pointedBusy.gaps.late > 10;
  const gapsSaid = `with cards changing, the frames as the pointer crossed the rows came ${pointedBusy.gaps.late} times over 50 ms and at most ${pointedBusy.gaps.slowest} ms apart (no more than ten over 50 and none over 100)`;
  if (late && pointedBusy.machine.quiet) throw new Error(gapsSaid);
  console.log(`${gapsSaid}: ${late ? 'over' : 'within'}, ${pointedBusy.machine.said}`);
  // A card changed draws its own row again, and those whose place among the rows it changed: never every row shown.
  if (drawnBusy > moved * 5) throw new Error(`${moved} cards changed drew ${drawnBusy} rows again: a card changed is to draw its own row, not every row shown`);
  console.log(`hovering: the row under the pointer lit at the frame after it got there, quiet and busy; ${moved} cards changed drew ${drawnBusy} rows`);
  await browser.close();
} catch (err) {
  failed = err;
} finally {
  busy?.();
  daemon.kill();
}
if (failed) {
  console.error(failed.message === 'measured only' ? 'measured only' : failed);
  process.exit(failed.message === 'measured only' ? 0 : 1);
}
