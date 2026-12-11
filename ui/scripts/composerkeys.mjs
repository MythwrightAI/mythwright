// What a key typed in a channel's composer costs (card 1277: "the typing experience seems oddly laggy on the
// composer for channels"). A sentence of sixty characters typed a key at a time, as a quick typist types, the browser
// slowed six times, into: a short channel; a long one (three hundred messages, some with reactions and files, six
// agents among its members); a thread of forty replies under one of them; and the long one again with the names
// offered after `@` and the emoji after `:` open at nearly every key. For each key, the time from its keydown to the
// frame after it painted (read in the page: from the keydown's own time to a message posted from the next frame's
// animation callback, which is heard once that frame is drawn), and from the browser's trace how often the page was
// laid out. A layout of the page beside a long channel is a long channel's worth whatever changed (2.3 ms a time here,
// the browser slowed six times), so each key is to lay it out once, as the browser itself does to put the
// letter in, and no more: the composer used to write its height and read it back, and its bar and what it offers
// measured themselves, at every key, three layouts a key and five with names offered.
//
//   DAEMON=../target/debug/factory node scripts/composerkeys.mjs [out-dir]
//
// The layouts are the page's alone, and held always. The time a key takes is the machine's as much as the page's: it
// is held only where the machine was quiet while it was typed (`machine.mjs`), and said otherwise with why.
// `THROTTLE=<n>` says how many times slower the browser goes (six); `MESSAGES=<n>` how many messages the long channel
// has (three hundred); `UI=<folder>` serves another build of the client to measure against; `MEASURE=1` only says
// what it measured; `PROFILE=1` says where the page's script went as the long channel was typed in; `WHY=1` says what
// asked for each layout begun from script; `STYLE=<css>` tries a rule on the page; `TRACE=<folder>` keeps the
// browser's traces. The other environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir, loadavg } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { between, mark, renderers } from './machine.mjs';
import { sendsAgain } from './networked.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'composerkeys-data');
const home = join(out, 'composerkeys-home');
const THROTTLE = Number(process.env.THROTTLE ?? 6);
const MESSAGES = Number(process.env.MESSAGES ?? 300);
/** How far apart keys are begun, in ms: a quick typist, near a hundred words a minute. */
const EVERY = 110;
/** The most the middle key may take from keydown to painted, in ms, the browser `THROTTLE` times slower, where quiet:
 *  measured 12 to 19 (16 to 29 before card 1277), load 2 to 3 of 32; and 22 to 26 walked beside two other groups of
 *  checks, as a train and a version walk them (train 177: 26 failed a limit of 25). What card 1277 changed is held by
 *  the layouts a key costs, below; the times only catch a key grown far slower, so they have the room of a walk. */
const MIDDLE_MS = 35;
/** The most the slowest twentieth of the keys may take, in ms, where quiet: measured 17 to 38 (22 to 44 before), 29 to
 *  36 beside other checks. */
const SLOW_MS = 60;
/** The most layouts of the page a key may cost, on average over a case: the browser's own to put the letter in, and
 *  room; with something offered over the box, that placed once as well, and the frame laying it out where it went. */
const LAYOUTS_A_KEY = 1.5;
const LAYOUTS_A_KEY_OFFERED = 3.5;

// Sixty characters each: the words of a message; and words with a name or a shortcode begun at nearly every key, so
// that what is offered after `@` or `:` is open as they are typed.
const PLAIN = 'The glaze on the mugs came out darker than the samples were.';
const NAMING = '@shop-architect-1 @shop-worker-1 @amber @basalt @cobalt @dun';
const CODES = ':sparkles :rocket :thumbs :heart :grin :fire :star :wave :ta';
for (const words of [PLAIN, NAMING, CODES]) if (words.length !== 60) throw new Error(`"${words}" is ${words.length} characters, not 60`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // A project with its fleet (its channel, an architect and a worker), and four agents more in its channel.
  await cli('project', 'create', 'Shop');
  for (const name of ['amber', 'basalt', 'cobalt', 'dune']) await cli('agent', 'add', name, '--adapter', 'builtin', '--project', 'shop', '--channel', 'shop', '--yes');
  await cli('channel', 'create', 'short', '--project', 'shop');
  await cli('channel', 'add', 'short', 'amber');
  const key = JSON.parse((await cli('key', 'typing', '--json')).stdout).token;
  const asked = async (path, how = {}) => {
    const answer = await fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json', ...how.headers } });
    if (!answer.ok) throw new Error(`${how.method ?? 'GET'} ${path}: ${answer.status} ${await answer.text()}`);
    return answer.json();
  };
  const channels = (await asked('/channels')).channels;
  const long = channels.find((one) => one.name === 'shop');
  const short = channels.find((one) => one.name === 'short');
  if (!long || !short) throw new Error(`the channels shop and short were not both made: ${channels.map((one) => one.name).join(', ')}`);
  const post = (channel, body, more = {}) => asked(`/channels/${channel}/messages`, { method: 'POST', body: JSON.stringify({ body, ...more }) });
  for (const words of ['the kiln is free on Thursday', 'agreed, Thursday then', 'I will bring the samples']) await post(short.id, words);
  // The long channel: words of several lengths, a file with every tenth, reactions on every seventh.
  const said = [];
  const lines = ['A short one.', 'The glaze test came back and the celadon is a touch greener than we hoped, but it holds.', 'Thursday works.\n\n- the kiln\n- the shelves\n- the cones', 'Running `mw board shop` shows three cards in review, one of them waiting on the photos.', 'ok'];
  for (let at = 0; at < MESSAGES; at += 20) {
    said.push(
      ...(await Promise.all(
        Array.from({ length: Math.min(20, MESSAGES - at) }, async (_, one) => {
          const nth = at + one;
          const attachments = [];
          if (nth % 10 === 3) {
            const file = await fetch(`${url}/api/channels/${long.id}/attachments?name=${encodeURIComponent(`notes-${nth}.txt`)}`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'text/plain' }, body: `notes, number ${nth}\n` });
            if (!file.ok) throw new Error(`attaching: ${file.status} ${await file.text()}`);
            attachments.push((await file.json()).id);
          }
          return (await post(long.id, `${lines[nth % lines.length]} (${nth})`, { attachments })).id;
        }),
      )),
    );
  }
  await Promise.all(said.filter((_, nth) => nth % 7 === 2).flatMap((id, nth) => ['👍', '🎉', '🚀'].slice(0, 1 + (nth % 3)).map((emoji) => asked(`/messages/${id}/reactions/${encodeURIComponent(emoji)}`, { method: 'PUT' }))));
  const root = (await post(long.id, 'The thread for the glazes')).id;
  for (let nth = 0; nth < 40; nth += 1) await post(long.id, `${lines[nth % lines.length]} (reply ${nth})`, { thread: root });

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
  page.on('pageerror', (err) => problems.push(err.message));
  await sendsAgain(page);
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await sideSettled(page);
  const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfoldChannels(page);
  const open = async (name) => {
    await page.getByRole('navigation', { name: 'Channels' }).locator('.grouped-channel', { has: page.locator('.nav-item .truncate', { hasText: new RegExp(`^${name}$`) }) }).locator('.nav-item').first().click();
    await page.locator('.channel .composer textarea').first().waitFor();
  };
  // Each key's keydown to the frame after it painted: a message posted from the next frame's animation callback is
  // heard once that frame has been drawn.
  await page.evaluate(() => {
    const kept = { took: [], on: false };
    window.__keys = kept;
    document.addEventListener(
      'keydown',
      (event) => {
        if (!kept.on) return;
        const began = event.timeStamp;
        requestAnimationFrame(() => {
          const after = new MessageChannel();
          after.port1.onmessage = () => kept.took.push(performance.now() - began);
          after.port2.postMessage(0);
        });
      },
      true,
    );
  });
  // A rule tried on the page, to measure what it changes (`STYLE=<css>`).
  if (process.env.STYLE) await page.addStyleTag({ content: process.env.STYLE });
  const settle = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
  const cdp = await page.context().newCDPSession(page);
  const pages = await renderers();

  /** `words` typed a key at a time into `box`, a key begun every `EVERY` ms, with what each cost. */
  const typed = async (name, box, words, { profile = false, offered = false } = {}) => {
    await box.click();
    await box.fill('');
    await settle();
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: THROTTLE });
    const path = join(process.env.TRACE ? resolve(process.env.TRACE) : out, `composerkeys-${name.replace(/[^a-z]+/g, '-')}.json`);
    await browser.startTracing(page, { path, screenshots: false, categories: ['devtools.timeline', 'disabled-by-default-devtools.timeline', 'disabled-by-default-devtools.timeline.frame', ...(process.env.WHY ? ['disabled-by-default-devtools.timeline.stack'] : [])] });
    if (profile) {
      await cdp.send('Profiler.enable');
      await cdp.send('Profiler.setSamplingInterval', { interval: 200 });
      await cdp.send('Profiler.start');
    }
    const load = loadavg()[0];
    const machineWas = await mark(pages);
    await page.evaluate(() => {
      window.__keys.took = [];
      window.__keys.on = true;
    });
    for (const [nth, one] of [...words].entries()) {
      const began = Date.now();
      await page.keyboard.type(one);
      await page.waitForFunction((n) => window.__keys.took.length >= n, nth + 1, { polling: 5 });
      const left = EVERY - (Date.now() - began);
      if (left > 0) await page.waitForTimeout(left);
    }
    const took = await page.evaluate(() => {
      window.__keys.on = false;
      return window.__keys.took;
    });
    const machine = between(machineWas, await mark(pages));
    const loadAfter = loadavg()[0];
    const profiled = profile ? (await cdp.send('Profiler.stop')).profile : null;
    await browser.stopTracing();
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: 1 });
    // What was offered was open as the last key was typed: the case measured what it says it did.
    if (offered && !(await page.locator('.floated[role="listbox"]').isVisible())) throw new Error(`${name}: nothing was offered over the box as "${words}" was typed`);
    const written = await box.inputValue();
    if (!written.endsWith(words.slice(-8))) throw new Error(`${name}: the box held "${written}" once "${words}" was typed`);
    const events = JSON.parse(await readFile(path, 'utf8')).traceEvents;
    const main = events.find((one) => one.name === 'thread_name' && one.args?.name === 'CrRendererMain');
    const ours = events.filter((one) => one.pid === main?.pid && one.tid === main?.tid && one.ph === 'X');
    const layouts = ours.filter((one) => one.name === 'Layout');
    const styles = ours.filter((one) => one.name === 'UpdateLayoutTree');
    // `WHY=1`: what asked for each layout begun from script, by the script's frames as the browser kept them; one with
    // none kept is the browser's own (putting the letter in, or the frame's).
    if (process.env.WHY) {
      const asking = new Map();
      for (const one of layouts) {
        const stack = (one.args?.beginData?.stackTrace ?? []).slice(0, 4).map((frame) => `${frame.functionName || '(anonymous)'}:${frame.lineNumber}`).join(' < ');
        asking.set(stack, (asking.get(stack) ?? 0) + 1);
      }
      console.log(`${name}, layouts by what asked:\n${[...asking].sort((a, b) => b[1] - a[1]).map(([stack, count]) => `  ${count} ${stack || '(the browser\'s own)'}`).join('\n')}`);
    }
    const ms = (these) => Math.round(these.reduce((all, one) => all + one.dur, 0) / 100) / 10;
    const sorted = [...took].sort((a, b) => a - b);
    const at = (share) => Math.round(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))]);
    return {
      name,
      keys: words.length,
      middle: at(0.5),
      slow: at(0.95),
      slowest: Math.round(sorted.at(-1)),
      layouts: layouts.length / words.length,
      layoutMs: ms(layouts) / words.length,
      styleMs: ms(styles) / words.length,
      long: ours.filter((one) => one.name === 'RunTask' && one.dur > 50_000).length,
      load: `${load.toFixed(2)} to ${loadAfter.toFixed(2)}`,
      machine,
      profiled,
      offered,
    };
  };
  const said1 = (cost) =>
    `${cost.name}: keydown to painted, middle ${cost.middle} ms, slowest twentieth ${cost.slow} ms, slowest ${cost.slowest} ms; a key: ${cost.layouts.toFixed(2)} layouts of the page (${cost.layoutMs.toFixed(2)} ms), working out styles ${cost.styleMs.toFixed(2)} ms; ${cost.long} tasks over 50 ms; load ${cost.load}\n  the machine meanwhile: ${cost.machine.said}`;
  /** Where the page's script went, by function: its own time and with what it called, from a sampled profile. */
  const spent = (profile) => {
    const byId = new Map(profile.nodes.map((node) => [node.id, node]));
    const parent = new Map();
    for (const node of profile.nodes) for (const child of node.children ?? []) parent.set(child, node.id);
    const step = (profile.endTime - profile.startTime) / 1000 / Math.max(1, profile.samples.length);
    const name = (node) => `${node.callFrame.functionName || '(anonymous)'} ${node.callFrame.url.split('/').at(-1)}:${node.callFrame.lineNumber}`;
    const own = new Map();
    const whole = new Map();
    for (const id of profile.samples) {
      const node = byId.get(id);
      own.set(name(node), (own.get(name(node)) ?? 0) + step);
      const seen = new Set();
      for (let up = id; up !== undefined; up = parent.get(up)) {
        const called = name(byId.get(up));
        if (seen.has(called)) continue;
        seen.add(called);
        whole.set(called, (whole.get(called) ?? 0) + step);
      }
    }
    const top = (map, n) => [...map].filter(([what]) => !/^\((idle|program|garbage collector|root)\)/.test(what)).sort((a, b) => b[1] - a[1]).slice(0, n).map(([what, ms]) => `${what} ${Math.round(ms)} ms`);
    return `  own time: ${top(own, 15).join('; ')}\n  with what it called: ${top(whole, 25).join('; ')}`;
  };

  const costs = [];
  await open('short');
  costs.push(await typed('a short channel', page.locator('.channel .composer textarea').first(), PLAIN));
  await page.locator('.channel .composer textarea').first().fill('');
  await open('shop');
  await page.locator('.channel .message', { hasText: 'The thread for the glazes' }).first().waitFor();
  const box = page.locator('.channel .composer:not(.thread *) textarea').first();
  costs.push(await typed('a long channel', box, PLAIN, { profile: !!process.env.PROFILE }));
  costs.push(await typed('a long channel, names offered after @', box, NAMING, { offered: true }));
  costs.push(await typed('a long channel, emoji offered after :', box, CODES, { offered: true }));
  await box.fill('');
  const rootShown = page.locator('.channel .message', { hasText: 'The thread for the glazes' }).first();
  await rootShown.getByRole('button', { name: '40 replies', exact: true }).click();
  const thread = page.locator('.thread');
  await thread.locator('.thread-count', { hasText: '40 replies' }).waitFor();
  costs.push(await typed('a thread of 40 replies beside the long channel', thread.getByLabel('Reply'), PLAIN));
  await thread.getByLabel('Reply').fill('');
  for (const cost of costs) console.log(said1(cost));
  if (process.env.PROFILE) console.log(`profile, the long channel\n${spent(costs[1].profiled)}`);
  if (problems.length) throw new Error(`the page said: ${problems.slice(0, 5).join(' | ')}`);
  if (process.env.MEASURE) throw new Error('measured only');

  // ---- held -------------------------------------------------------------------------------------------------
  // A key lays the page out once, as the browser puts the letter in; with names or emoji offered over the box, once
  // more to place them and once as the frame draws them where they went. Each layout beside a long channel is a long
  // channel's worth, so every one more is held as the fault it is.
  for (const cost of costs) {
    const most = cost.offered ? LAYOUTS_A_KEY_OFFERED : LAYOUTS_A_KEY;
    if (cost.layouts > most) throw new Error(`${cost.name}: each key laid the page out ${cost.layouts.toFixed(2)} times, no more than ${most}`);
  }
  // The time to painted is the machine's as much as the page's: held where the machine was quiet.
  for (const cost of costs) {
    const over = cost.middle > MIDDLE_MS || cost.slow > SLOW_MS;
    const line = `${cost.name}: the middle key ${cost.middle} ms and the slowest twentieth ${cost.slow} ms from keydown to painted, the browser ${THROTTLE} times slower (no more than ${MIDDLE_MS} and ${SLOW_MS})`;
    if (over && cost.machine.quiet) throw new Error(line);
    console.log(`${line}: ${over ? 'over' : 'within'}, ${cost.machine.said}`);
  }
  console.log(`composerkeys: each key laid the page out no more than ${LAYOUTS_A_KEY} times, and ${LAYOUTS_A_KEY_OFFERED} with something offered over the box`);
  await browser.close();
} catch (err) {
  failed = err;
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed.message === 'measured only' ? 'measured only' : failed);
  process.exit(failed.message === 'measured only' ? 0 : 1);
}
