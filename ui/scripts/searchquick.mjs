// The search of everything as it answers while it is typed (card 1301).
//
//   DAEMON=../target/debug/factory node scripts/searchquick.mjs [out-dir]
//
// A factory with a project, Lifeline, a channel of it, #lifeline-talk, and a
// message there that says lifeline. Every search the page asks is held
// before the daemon is reached, so what the page shows is read before any
// answer, then as each is let go in the order the check says:
//
// - what the page already holds that is called so (the project and its
//   channel) is shown while no answer has come, and stays where it was, the
//   first line in the same box, once the daemon's answer comes with the
//   message under it;
// - a question made stale by a key pressed after it is stopped by the page
//   (its request fails as stopped), and an answer to it let go after the
//   later one's never replaces what the later one found.
//
// How long after the last key, and after a kind chosen, the daemon is asked
// is printed, never held to: the check goes by what the page shows.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const own = `searchquick-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const folder = join(out, `${own}-lifeline`);

await mkdir(out, { recursive: true });
for (const dir of [data, home, folder]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, folder]) await mkdir(dir, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const failures = [];
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Lifeline', '--bare', '--path', folder);
  await cli('channel', 'create', 'lifeline-talk', '--project', 'lifeline');
  await cli('post', 'lifeline-talk', 'the lifeline rope is frayed');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const desk = await (await browser.newContext({ viewport: { width: 1350, height: 860 }, colorScheme: 'dark' })).newPage();
  lastPage = desk;
  desk.on('pageerror', (err) => problems.push(err.message));
  await desk.goto(url);
  await desk.getByLabel('Email').fill('ada@example.com');
  await desk.getByLabel('Password').fill('correct horse');
  await desk.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await desk.locator('.rail').waitFor({ state: 'attached' });
  // The project and its channel are what the page holds once it has read them, as its side panel shows.
  await desk.waitForFunction(() => document.body.textContent?.includes('Lifeline'), null, { timeout: 15000 });

  // Every search held where it is asked, until the check lets it go.
  const held = [];
  const failed = new Set();
  // Who waits for a search to be asked, by what it asks.
  const waiting = [];
  await desk.route('**/api/search?*', (route) => {
    const one = { route, q: new URL(route.request().url()).searchParams.get('q'), at: Date.now(), done: false };
    held.push(one);
    for (const waiter of waiting.filter((waiter) => waiter.q === one.q)) waiter.came(one);
  });
  /** Lets go of what is held: to the daemon, or answered as `answer` says. */
  const letGo = async (one, answer) => {
    one.done = true;
    await (answer ? one.route.fulfill(answer) : one.route.continue()).catch(() => {});
  };
  const letAllGo = async () => {
    for (const one of held.filter((one) => !one.done)) await letGo(one);
  };
  /** The next search for `q` to be asked, held: when it was, and what lets it go. Never asked in 8 s is a failure. */
  const asking = (q) => {
    const waited = new Promise((came, never) => {
      const waiter = { q, came: (one) => (clearTimeout(timer), waiting.splice(waiting.indexOf(waiter), 1), came({ at: one.at, one })) };
      const timer = setTimeout(() => never(new Error(`expected the daemon asked for "${q}"`)), 8000);
      waiting.push(waiter);
    });
    // Said where it is waited for; one a failure before then never waits for is not said twice.
    waited.catch(() => {});
    return waited;
  };
  desk.on('requestfailed', (request) => {
    if (request.url().includes('/api/search?')) failed.add(request.url());
  });
  const box = desk.getByRole('textbox', { name: 'Search', exact: true });
  const HITS = `[...document.querySelectorAll('.palette-results .hit')].map((hit) => [...hit.querySelectorAll('.row > *')].map((one) => one.textContent.trim()).filter(Boolean).join(' | '))`;
  const read = () => desk.evaluate(HITS);
  const until = async (ok, what, arg) => {
    const came = await desk.waitForFunction(ok, arg, { timeout: 8000 }).then(
      () => true,
      () => false,
    );
    if (!came) throw new Error(`expected ${what}, got ${JSON.stringify(await read())}, the box saying ${JSON.stringify(await box.inputValue().catch(() => '(no box)'))}`);
  };
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const first = () => desk.locator('.palette-results .hit').first().boundingBox();

  await desk.keyboard.press('Control+k');
  await box.waitFor();

  // What the page holds, before any answer; then the answer under it, with nothing moved.
  try {
    const sending = asking('lifel');
    await box.pressSequentially('lifel');
    const lastKey = Date.now();
    await until(`${HITS}.some((line) => line.startsWith('project | Lifeline'))`, 'the project found by what the page holds, before any answer');
    expect(`no answer yet while the page holds every search: ${held.length} held`, held.every((one) => !one.done));
    const lines = await read();
    expect(`the project first and its channel after it, from what the page holds: ${JSON.stringify(lines)}`, lines[0]?.startsWith('project | Lifeline') && lines.some((line) => line.startsWith('channel | #lifeline-talk')));
    await desk.screenshot({ path: `${out}/searchquick-1-held.png` });
    const before = await first();
    const sent = await sending;
    console.log(`searchquick: asked ${sent.at - lastKey} ms after the last key`);
    await letAllGo();
    await until(`${HITS}.some((line) => line.startsWith('message'))`, 'the message the daemon found, under what was shown');
    const after = await first();
    const now = await read();
    expect(`the project still first, in the same box, once the daemon answered: ${JSON.stringify(before)} then ${JSON.stringify(after)}, ${JSON.stringify(now)}`, now[0]?.startsWith('project | Lifeline') && Math.abs((after?.y ?? -1) - (before?.y ?? -2)) < 0.5 && Math.abs((after?.height ?? -1) - (before?.height ?? -2)) < 0.5);
    await desk.screenshot({ path: `${out}/searchquick-2-answered.png` });
  } catch (err) {
    failures.push(`what the page holds: ${err.message}`);
  }

  // A question made stale is stopped, and its answer never replaces a later one's.
  try {
    await letAllGo();
    await box.fill('');
    const asked1 = asking('rope');
    await box.pressSequentially('rope');
    const stale = (await asked1).one;
    const asked2 = asking('ropes');
    await box.press('s');
    const fresh = (await asked2).one;
    const answer = (title) => ({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({ hits: [{ reference: `row:${title}`, kind: 'record', project: null, title, snippet: title, link: { id: title } }], index: { phase: 'idle' }, instead: null }),
    });
    await letGo(fresh, answer('Fresh answer'));
    await until(`${HITS}.some((line) => line.includes('Fresh answer'))`, 'the later question answered');
    // Let go after it: an answer that came late.
    await letGo(stale, answer('Stale answer'));
    // What the page made of everything let go so far, once it has read it: a later question answered after it.
    const asked3 = asking('rope');
    await box.press('Backspace');
    await letGo((await asked3).one, answer('Asked again'));
    await until(`${HITS}.some((line) => line.includes('Asked again'))`, 'the question asked again answered');
    const seen = await read();
    expect(`the stale question stopped by the page, its request failed: ${JSON.stringify([...failed])}`, [...failed].some((one) => new URL(one).searchParams.get('q') === 'rope'));
    expect(`no stale answer ever shown: ${JSON.stringify(seen)}`, !seen.some((line) => line.includes('Stale answer')));

    // A kind chosen asks at once.
    const asked4 = asking('rope');
    const pressed = Date.now();
    await desk.getByRole('button', { name: 'Rows', exact: true }).click();
    console.log(`searchquick: asked ${(await asked4).at - pressed} ms after a kind was chosen`);
  } catch (err) {
    failures.push(`a stale question: ${err.message}`);
  }
  await letAllGo();

  if (problems.length > 0) failures.push(`errors on the page: ${problems.join('; ')}`);
  await browser.close();
} catch (err) {
  failures.push(err.stack ?? String(err));
  await lastPage?.screenshot({ path: `${out}/searchquick-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failures.length > 0) {
  console.error(failures.join('\n'));
  process.exit(1);
}
console.log('searchquick: what the page holds shown before any answer and kept in place, stale questions stopped');
