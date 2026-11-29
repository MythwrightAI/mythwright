// Who has a card while the fleet's agents work it (`views/holding.tsx`
// over `ui/src/holding.ts`, `GET /api/board/{project}/holding`).
//
//   DAEMON=../target/debug/factory node scripts/heldby.mjs [out-dir]
//
// A shop with a fleet whose worker and reviewer are the stand-in program
// (`STANDIN`, `crates/hosting/standin`, built with the command line's
// tests: `cargo test -p cli --no-run`), each held where this check
// listens; no agent's real program is started. Ada moves a card to ready:
// while the worker has it its face says "Being worked by shop-worker-1",
// after a reload as well, and its form says it under Assigned to; handed
// on, "Its command is running" while the review's stage runs a command
// for it, then "In review with shop-reviewer-1"; approved and done,
// neither. The environment variables are those of walkthrough.mjs;
// `SHOTS_TO` copies the pictures there.
import { execFile, spawn } from 'node:child_process';
import { access, chmod, copyFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'heldby-data');
const home = join(out, 'heldby-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

/** A place a stand-in waits at to be let go: it comes, says who it is, and goes on when it is told a line (`held` of the stand-in). */
async function holdAt() {
  const came = [];
  let heard = null;
  const server = createServer((socket) => {
    socket.once('data', () => {
      came.push(socket);
      heard?.();
    });
  });
  await new Promise((listening) => server.listen(0, '127.0.0.1', listening));
  // Waited for as long as the page's own waits are, and then said by what it was waiting for.
  const next = (what) =>
    came.length
      ? Promise.resolve(came.shift())
      : new Promise((there, failed) => {
          const late = setTimeout(() => failed(new Error(`timed out waiting for ${what}`)), 30_000);
          heard = () => {
            heard = null;
            clearTimeout(late);
            there(came.shift());
          };
        });
  return { server, at: `127.0.0.1:${server.address().port}`, next };
}
const work = await holdAt();
const look = await holdAt();
const check = await holdAt();
/** A program that runs the stand-in with these words, each whole: a daemon splits what it is told to run at its spaces. */
async function program(name, words) {
  const path = join(home, name);
  const quoted = words.map((word) => `'${word.replaceAll("'", "'\\''")}'`).join(' ');
  await writeFile(path, `#!/bin/sh\nexec '${standin}' ${quoted}\n`);
  await chmod(path, 0o755);
  return path;
}
const writer = await program('writer', ['swallow', 'held', work.at, 'worker', 'append', 'CHANGES.md', 'changed', 'say', 'I changed it.']);
const critic = await program('critic', ['swallow', 'held', look.at, 'reviewer', 'say', 'It does what the card asks.', 'say', 'DECISION: approve']);

const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `writer=${writer}`, '--command', `critic=${critic}`], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const git = (dir, ...args) => run('git', args, { cwd: dir, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout);
  const dir = (projects.projects ?? projects).find((one) => one.id === 'shop').path;
  await git(dir, 'init', '--quiet', '.');
  await git(dir, 'config', 'user.name', 'Ada');
  await git(dir, 'config', 'user.email', 'ada@example.com');
  await git(dir, 'commit', '--quiet', '--allow-empty', '-m', 'first');
  await cli('apply', 'std/board', '--project', 'shop', '--param', 'columns=["draft","ready","doing","review","done"]');
  const agents = [
    { title: 'worker', role: 'worker', count: 1, adapter: 'writer' },
    { title: 'reviewer', role: 'reviewer', count: 1, adapter: 'critic', permission: 'read' },
  ];
  const stages = [
    { title: 'work', column: 'ready', does: 'work', role: 'worker', pass: 'review' },
    { title: 'review', column: 'review', does: 'review', role: 'reviewer', pass: 'done', fail: 'doing', rounds: 2, merge: true },
  ];
  await cli('apply', 'std/fleet', '--project', 'shop', '--param', 'project=shop', '--param', `agents=${JSON.stringify(agents)}`, '--param', `stages=${JSON.stringify(stages)}`, '--param', 'push=false');
  // A command the review's stage runs for a card before anybody looks at it, held here as the agents are.
  await cli('record', 'add', 'shop', 'segments', 'title=Tests', 'stage=review', 'order=5', 'does=std/run', `command=${standin} held ${check.at} check`);
  await cli('board', 'add', 'shop', 'Add a cart', '--body', 'A cart for the shop.');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const shots = [];
  const shoot = async (target, name) => {
    const path = `${out}/heldby-${name}.png`;
    await target.screenshot({ path });
    shots.push(path);
  };
  const signIn = async (context) => {
    const opened = await context.newPage();
    opened.on('pageerror', (err) => problems.push(err.message));
    await opened.goto(url);
    await opened.getByLabel('Email').fill('ada@example.com');
    await opened.getByLabel('Password').fill('correct horse');
    await opened.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await opened.locator('.rail').first().waitFor({ state: 'attached' });
    await opened.evaluate(() => (location.hash = '#/board/shop'));
    return opened;
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await signIn(context);
  const face = (id) => page.locator(`.board .card[data-card="${id}"]`);
  const heldOn = (id) => face(id).locator('.card-held');
  const column = (name) => page.locator('.board .column', { has: page.locator('.column-name > span', { hasText: new RegExp(`^${name}$`) }) });
  /** Waits for a card to be in a column, come to rest there. */
  const restsIn = async (id, name) => {
    await column(name).locator(`.card[data-card="${id}"]`).waitFor();
    await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'));
  };
  await face('shop-1').waitFor();
  expect('nobody said to have a card nobody has taken', (await heldOn('shop-1').count()) === 0);

  // ── Being worked: its face says by whom, after a reload too, and its form ─
  await cli('board', 'move', 'shop-1', 'ready');
  const worker = await work.next('the worker to be given the card');
  await restsIn('shop-1', 'doing');
  await heldOn('shop-1').filter({ hasText: 'Being worked by shop-worker-1' }).waitFor();
  await shoot(face('shop-1'), '0-worked');
  // The command line says the same, from the same reading.
  const said = (await cli('board', 'holding', 'shop')).stdout;
  expect(`the command line to say the worker has it, got ${JSON.stringify(said)}`, /shop-1\s+is with shop-worker-1 \(lane:shop-1\)/.test(said));
  await page.reload();
  await heldOn('shop-1').filter({ hasText: 'Being worked by shop-worker-1' }).waitFor();
  await face('shop-1').click();
  const drawer = drawerAtRest(page);
  await drawer.locator('.card-held-now', { hasText: 'Being worked by shop-worker-1' }).waitFor();
  await shoot(drawer, '1-worked-form');
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // ── Its command: no agent's, said all the same ───────────────────────────
  worker.write('go\n');
  const tests = await check.next('the command to be run for the card');
  await restsIn('shop-1', 'review');
  await heldOn('shop-1').filter({ hasText: 'Its command is running' }).waitFor();
  await heldOn('shop-1').filter({ hasText: 'Being worked by' }).waitFor({ state: 'detached' });
  await shoot(face('shop-1'), '1-command');

  // ── In review: its face says with whom ───────────────────────────────────
  tests.write('go\n');
  const reviewer = await look.next('the reviewer to be given the card');
  await heldOn('shop-1').filter({ hasText: 'In review with shop-reviewer-1' }).waitFor();
  // Its command over: said no more once the instance that ran it has ended, which is heard apart from the turn.
  await heldOn('shop-1').filter({ hasText: 'Its command' }).waitFor({ state: 'detached' });
  await shoot(face('shop-1'), '2-in-review');

  // ── Done: neither ────────────────────────────────────────────────────────
  reviewer.write('go\n');
  await restsIn('shop-1', 'done');
  await heldOn('shop-1').first().waitFor({ state: 'detached' });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (process.env.SHOTS_TO) for (const shot of shots) await copyFile(shot, join(process.env.SHOTS_TO, shot.slice(out.length + 1)));
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/heldby-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const hold of [work, look, check]) hold.server.close();
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
