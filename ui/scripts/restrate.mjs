// A factory at rest, held to what it may spend (card 956): four projects with their fleets and stand-in agents, nothing
// asked of it. What the daemon spends of a processor and how often its threads wake, a minute, for some minutes with
// no page open and then with a page open on a board laid out as a table; what that page's processes spend; and the
// frames the page draws in ten seconds at rest. Then each other page a person leaves open (card 49): the start page, a
// channel, a board laid out as a board, a project's table, Activity and the agents, a minute each, what its renderer
// spends and the frames it draws, the most of any held to its line. Each is held to its line of `[rest]` in `build-budget.toml`, which
// says why it is what it is; what wakes the daemon is said by thread, and the events said meanwhile by topic.
//
// Wakes are the times a thread gave up its processor to wait and was woken; the times the machine took one off a
// processor to run something else are said apart and not held. Wakes and frames are held always: they are the
// factory's and the page's whatever runs beside them. Processor time a minute is held only where its minutes were
// quiet (`machine.mjs`: the machine's load and pressure, and how long what was measured waited for a processor), and
// said otherwise with why, since a busy machine takes more of it for the same work (card 986).
//
//   DAEMON=../target/debug/factory node scripts/restrate.mjs [out-dir]
//
// `PROJECTS=<n>` (four), `MINUTES=<n>` each part (three), `SETTLE=<s>` before measuring (sixty), `PAGE_MINUTES=<n>`
// each other page (one), `PAGES=start,channel,…` which of them (all). `MEASURE=1` only
// says what it measured; `HISTORY=1` also adds a line to `docs/rest-history.csv`; `PERIOD=1` says, a tenth of a
// second at a time for half a minute, when the daemon wakes, and stops there. Linux only: it reads `/proc`.
import { execFile, spawn } from 'node:child_process';
import { appendFile, mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { between, mark, renderers } from './machine.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'restrate-data');
const home = join(out, 'restrate-home');
const PROJECTS = Number(process.env.PROJECTS ?? 4);
const MINUTES = Number(process.env.MINUTES ?? 3);
const SETTLE = Number(process.env.SETTLE ?? 60);
const PAGE_MINUTES = Number(process.env.PAGE_MINUTES ?? 1);
const TICK = 100;

/** The figures a factory at rest is held to: `[rest]` of `build-budget.toml`, each a name and a number. */
async function budget() {
  const text = await readFile(join(repo, 'build-budget.toml'), 'utf8');
  const part = text.split(/^\[rest\]\s*$/m)[1]?.split(/^\[/m)[0] ?? '';
  return Object.fromEntries([...part.matchAll(/^(\w+)\s*=\s*(\d+)\s*$/gm)].map((one) => [one[1], Number(one[2])]));
}

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 64 << 20 });
const wait = (ms) => new Promise((done) => setTimeout(done, ms));

/** A process's processor time in ms, and each of its threads' wakes, by name: the times it gave up a processor to wait
 *  for something and was woken (its voluntary switches), which are the process's alone. The times it was taken off one
 *  to let something else run (its involuntary switches) are the machine's, and counted apart (`preempted`). */
async function sample(pid) {
  const stat = (await readFile(`/proc/${pid}/stat`, 'utf8')).split(') ')[1].split(' ');
  const cpu = ((Number(stat[11]) + Number(stat[12])) * 1000) / TICK;
  const threads = {};
  for (const tid of await readdir(`/proc/${pid}/task`).catch(() => [])) {
    const status = await readFile(`/proc/${pid}/task/${tid}/status`, 'utf8').catch(() => '');
    const name = status.match(/^Name:\s*(.*)$/m)?.[1] ?? '?';
    const woke = Number(status.match(/^voluntary_ctxt_switches:\s*(\d+)/m)?.[1] ?? 0);
    const preempted = Number(status.match(/^nonvoluntary_ctxt_switches:\s*(\d+)/m)?.[1] ?? 0);
    const kind = name.replace(/[-_ ]?\d+$/, '');
    threads[`${kind}`] ??= { count: 0, wakes: 0, by: {}, preempted: {} };
    threads[kind].count += 1;
    threads[kind].wakes += woke;
    threads[kind].by[tid] = woke;
    threads[kind].preempted[tid] = preempted;
  }
  return { cpu, threads };
}
/** What changed between two samples, a minute. */
function rate(a, b, minutes) {
  const threads = Object.entries(b.threads)
    .map(([kind, now]) => {
      const was = a.threads[kind];
      const wakes = Object.entries(now.by).reduce((all, [tid, woke]) => all + woke - (was?.by[tid] ?? 0), 0);
      return [kind, now.count, Math.round(wakes / minutes)];
    })
    .filter(([, , wakes]) => wakes > 0)
    .sort((x, y) => y[2] - x[2]);
  const preempted = Object.entries(b.threads).reduce((all, [kind, now]) => all + Object.entries(now.preempted).reduce((sum, [tid, one]) => sum + one - (a.threads[kind]?.preempted[tid] ?? 0), 0), 0);
  return { cpu: Math.round((b.cpu - a.cpu) / minutes), wakes: threads.reduce((all, one) => all + one[2], 0), threads, preempted: Math.round(preempted / minutes) };
}
const saidRate = (what, r) => `${what}: ${r.cpu} ms of a processor a minute (${(r.cpu / 600).toFixed(2)}%), ${r.wakes} wakes a minute; by thread: ${r.threads.map(([kind, count, wakes]) => `${kind}${count > 1 ? ` ×${count}` : ''} ${wakes}`).join(', ')}; taken off a processor by the machine ${r.preempted} times a minute`;
/**
 * Which figures are held always and which only where the minutes they were measured over were quiet (card 986). Wakes
 * and frames are the factory's and the page's whatever runs beside them. Processor time a minute is not: on a busy
 * machine the same work takes more of it (the page's renderer read 63 and 70 ms a minute against 60 beside a train's
 * builds, its client the release's byte for byte), so it is held where the machine and what was measured were quiet
 * (`machine.mjs`), and said otherwise.
 */
const TIMED = { daemon_ms: 'alone', daemon_page_ms: 'page', page_ms: 'page', other_pages_ms: 'others' };
/** The events said since `after` (a place), by topic, and the place now. */
let key = '';
async function eventsSince(after) {
  const answer = await (await fetch(`${url}/api/events/recent?limit=1000${after ? `&after=${encodeURIComponent(after)}` : ''}`, { headers: { authorization: `Bearer ${key}` } })).json();
  const topics = {};
  for (const one of answer.events ?? []) topics[one.topic] = (topics[one.topic] ?? 0) + 1;
  return { last: answer.cursor, topics };
}

let failed = null;
let figures = null;
/** How busy each stretch measured was (`machine.mjs`): `alone`, `page`, `others`. */
const machine = {};
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  key = JSON.parse((await cli('key', 'rest', '--json')).stdout).token;
  for (let nth = 1; nth <= PROJECTS; nth += 1) await cli('project', 'create', `Shop ${nth}`);
  for (let nth = 1; nth <= PROJECTS; nth += 1) await cli('board', 'add', `shop-${nth}`, 'A card that waits in the backlog');
  const agents = (await cli('agent', 'list')).stdout.trim().split('\n').length;
  const processes = (await cli('processes')).stdout.trim().split('\n').length;
  console.log(`${PROJECTS} projects, about ${agents} lines of agents and ${processes} lines of processes; settling ${SETTLE} s`);
  await wait(SETTLE * 1000);
  if (process.env.PERIOD) {
    // When the daemon's threads wake, a tenth of a second at a time for half a minute: the wakes in each tenth.
    const wakes = (s) => Object.values(s.threads).reduce((all, one) => all + one.wakes, 0);
    let was = wakes(await sample(daemon.pid));
    const line = [];
    for (let nth = 0; nth < 300; nth += 1) {
      await wait(100);
      const now = wakes(await sample(daemon.pid));
      line.push(now - was);
      was = now;
    }
    console.log(`wakes each tenth of a second, 30 s:\n${line.join(' ')}`);
    const at = line.flatMap((n, i) => (n > 0 ? [i] : []));
    console.log(`tenths with a wake: ${at.length}; gaps between them: ${at.slice(1).map((one, i) => one - at[i]).join(' ')}`);
    throw new Error('measured only');
  }
  let seen = await eventsSince('');

  // ---- no page open --------------------------------------------------------------------------------------------
  let a = await sample(daemon.pid);
  const aloneFrom = await mark([daemon.pid]);
  await wait(MINUTES * 60_000);
  let b = await sample(daemon.pid);
  machine.alone = between(aloneFrom, await mark([daemon.pid]));
  const alone = rate(a, b, MINUTES);
  console.log(`  the machine meanwhile: ${machine.alone.said}`);
  console.log(saidRate(`the daemon at rest, no page open, ${MINUTES} min`, alone));
  seen = await eventsSince(seen.last);
  console.log(`  events said: ${JSON.stringify(seen.topics)}`);

  // ---- a page open on a board laid out as a table ----------------------------------------------------------------
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop 1', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop 1', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop-1"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  await page.locator('.board .card').first().waitFor();
  await page.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^Table/ }).click();
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  await wait(10_000);
  // The frames the page draws at rest, from the browser's own trace.
  const traced = join(out, 'restrate-trace.json');
  await browser.startTracing(page, { path: traced, screenshots: false, categories: ['devtools.timeline', 'disabled-by-default-devtools.timeline.frame'] });
  await wait(10_000);
  await browser.stopTracing();
  const frames = JSON.parse(await readFile(traced, 'utf8')).traceEvents.filter((one) => one.name === 'DrawFrame').length;
  console.log(`the page at rest drew ${frames} frames in 10 s`);
  // The page's own processes: the renderer is a child of the browser (`machine.mjs`).
  const pages = await renderers();
  a = await sample(daemon.pid);
  const pa = await Promise.all(pages.map(sample));
  const pageFrom = await mark([daemon.pid, ...pages]);
  await wait(MINUTES * 60_000);
  b = await sample(daemon.pid);
  const pb = await Promise.all(pages.map(sample));
  machine.page = between(pageFrom, await mark([daemon.pid, ...pages]));
  const withPage = rate(a, b, MINUTES);
  console.log(saidRate(`the daemon at rest, a page open, ${MINUTES} min`, withPage));
  const renderer = pages.map((_, nth) => rate(pa[nth], pb[nth], MINUTES));
  renderer.forEach((one, nth) => console.log(saidRate(`  the page's renderer process ${nth + 1}`, one)));
  console.log(`  the machine meanwhile: ${machine.page.said}`);
  seen = await eventsSince(seen.last);
  console.log(`  events said: ${JSON.stringify(seen.topics)}`);

  // ---- each other page a person leaves open, a minute each (card 49) -----------------------------------------------
  // The frames one draws in ten seconds, from the browser's trace, and what its renderer spends.
  const framesOf = async (name) => {
    const file = join(out, `restrate-trace-${name}.json`);
    await browser.startTracing(page, { path: file, screenshots: false, categories: ['devtools.timeline', 'disabled-by-default-devtools.timeline.frame'] });
    await wait(10_000);
    await browser.stopTracing();
    return JSON.parse(await readFile(file, 'utf8')).traceEvents.filter((one) => one.name === 'DrawFrame').length;
  };
  const asking = async (path) => (await fetch(`${url}/api${path}`, { headers: { authorization: `Bearer ${key}` } })).json();
  const channel = (await asking('/channels')).channels.find((one) => one.name === 'shop-1');
  // Each by its address, and what shows that it is drawn. The board of a project whose views nobody changed, so that
  // it is laid out as a board; the table of a project's agents, a table with rows.
  const others = [
    ['start', '/', '.rail'],
    ['channel', `/channels/${encodeURIComponent(channel?.id ?? '')}`, '.channel .messages'],
    ['board', '/shop-2/board', '.board .card'],
    ['table', '/shop-3/agents', 'table.grid tbody tr[data-row]'],
    ['activity', '/activity', '.view'],
    ['agents', '/agents', '.view'],
  ].filter(([name]) => !process.env.PAGES || process.env.PAGES.split(',').includes(name));
  const each = {};
  for (const [name, path, drawn] of others) {
    await page.goto(`${url}${path}`);
    await page.locator(drawn).first().waitFor();
    await wait(10_000);
    // A field that has the keyboard as the page opens (a channel's composer) has the browser's caret blinking in it,
    // which is the browser's, not the page's: it is let go of, and said, so that what the page itself draws is held.
    const focused = await page.evaluate(() => {
      const had = document.activeElement;
      if (!had || had === document.body) return null;
      const said = `${had.tagName.toLowerCase()}${had.getAttribute('aria-label') ? ` "${had.getAttribute('aria-label')}"` : ''}`;
      had.blur();
      return said;
    });
    if (focused) console.log(`  the ${name} page opened with the keyboard in ${focused}, whose caret blinks; let go of before measuring`);
    const drew = await framesOf(name);
    const ours = await renderers();
    const before = await Promise.all(ours.map(sample));
    const from = await mark(ours);
    await wait(PAGE_MINUTES * 60_000);
    const after = await Promise.all(ours.map(sample));
    const meanwhile = between(from, await mark(ours));
    const spent = ours.reduce((all, _, nth) => all + rate(before[nth], after[nth], PAGE_MINUTES).cpu, 0);
    const woke = ours.reduce((all, _, nth) => all + rate(before[nth], after[nth], PAGE_MINUTES).wakes, 0);
    each[name] = { ms: spent, frames: drew, wakes: woke, quiet: meanwhile.quiet };
    console.log(`the ${name} page (${path}) at rest: its renderer ${spent} ms of a processor a minute, ${drew} frames in 10 s, ${woke} wakes a minute; the machine meanwhile: ${meanwhile.said}`);
  }
  const most = (what) => Object.entries(each).reduce((top, [name, one]) => (one[what] > top[1] ? [name, one[what]] : top), ['none', 0]);
  const [costly, other_pages_ms] = most('ms');
  const [drawing, other_pages_frames] = most('frames');
  const [waking, other_pages_wakes] = most('wakes');
  // The most any spent is held where every page's minute was quiet.
  machine.others = Object.values(each).every((one) => one.quiet) ? { quiet: true, said: 'every page measured in quiet minutes' } : { quiet: false, said: `said and not held, the machine's and not the page's: ${Object.entries(each).filter(([, one]) => !one.quiet).map(([name]) => name).join(', ')} measured in busy minutes` };
  if (others.length) console.log(`  the most: ${costly} spent ${other_pages_ms} ms a minute; ${drawing} drew ${other_pages_frames} frames; ${waking} woke ${other_pages_wakes} times a minute`);
  figures = {
    daemon_ms: alone.cpu,
    daemon_wakes: alone.wakes,
    daemon_page_ms: withPage.cpu,
    daemon_page_wakes: withPage.wakes,
    page_ms: renderer.reduce((all, one) => all + one.cpu, 0),
    page_wakes: renderer.reduce((all, one) => all + one.wakes, 0),
    page_frames: frames,
    ...(others.length ? { other_pages_ms, other_pages_frames, other_pages_wakes } : {}),
  };
  await browser.close();
} catch (err) {
  failed = err;
} finally {
  daemon.kill();
}
if (failed && failed.message !== 'measured only') {
  console.error(failed);
  process.exit(1);
}
if (figures) {
  console.log(`figures: ${JSON.stringify(figures)}`);
  if (process.env.HISTORY) {
    const file = join(repo, 'docs', 'rest-history.csv');
    const had = await readFile(file, 'utf8').catch(() => '');
    // By the columns the file was begun with, where it was: a figure added since is said here and kept by its own runs.
    const names = had ? had.split('\n')[0].split(',').slice(3) : Object.keys(figures);
    if (!had) await appendFile(file, `date,projects,minutes,${names.join(',')}\n`);
    await appendFile(file, `${new Date().toISOString().slice(0, 10)},${PROJECTS},${MINUTES},${names.map((name) => figures[name] ?? '').join(',')}\n`);
  }
  if (!process.env.MEASURE) {
    const held = await budget();
    const overAll = Object.entries(figures).filter(([name, value]) => name in held && value > held[name]);
    // A processor time over its line in a busy minute is said, and holds nothing up; in a quiet one it fails.
    const busyOver = overAll.filter(([name]) => TIMED[name] && !machine[TIMED[name]]?.quiet);
    for (const [name, value] of busyOver) console.log(`${name} ${value}, over ${held[name]}, ${machine[TIMED[name]]?.said ?? 'not measured'}`);
    for (const name of Object.keys(TIMED).filter((one) => one in figures && !overAll.some(([over]) => over === one)))
      console.log(`${name} ${figures[name]}, within ${held[name]}: ${machine[TIMED[name]]?.quiet ? 'held' : 'within all the same'}, ${machine[TIMED[name]]?.said ?? ''}`);
    const over = overAll.filter((one) => !busyOver.includes(one));
    const missing = Object.keys(figures).filter((name) => !(name in held));
    if (missing.length) {
      console.error(`build-budget.toml says nothing of ${missing.join(', ')} under [rest]: say what each may be, and why`);
      process.exit(1);
    }
    if (over.length) {
      console.error(`over what a factory at rest may spend (build-budget.toml, [rest]): ${over.map(([name, value]) => `${name} ${value}, at most ${held[name]}`).join('; ')}`);
      process.exit(1);
    }
    console.log('restrate: the factory and its page at rest within build-budget.toml');
  }
}
