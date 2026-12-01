// A board's rules, and the one button at the head of every column
// (`views/columnmenu.tsx` over `ui/src/rules.ts` and `ui/src/lanes.ts`,
// `GET /api/board/{project}/rules`).
//
//   DAEMON=../target/debug/factory node scripts/ruled.mjs [out-dir]
//
// A shop with a fleet whose worker is the stand-in program (`STANDIN`,
// built with the command line's tests: `cargo test -p cli --no-run`), held
// where this check listens; no agent's real program is started. Every
// column's head has the button. Ready's menu, opened before the board's
// rules are answered (held back until it is open), says its rule in a
// sentence with the bot's name and face as they come; Doing's says the bot brings cards there
// from Ready, with how many are at work and free, and its head says
// nothing while nothing is. Ada pauses Ready's rule from its menu, and its
// button is marked; three cards moved to Ready stay there, its head says
// they wait, and Doing's says "Paused · 3 waiting in Ready". She filters
// Ready by a label from its menu, and its head says "2 of 3", then shows
// them all from the head;
// sorts it newest first, and the newest is at its top. She resumes the
// rule, and the bot takes the first card: in Doing, it is given to the
// worker, and its History says "conductor assigned it to shop-worker-1 · by
// the rule for Ready". The environment variables are those of
// walkthrough.mjs; `SHOTS_TO` copies the pictures there.
import { execFile, spawn } from 'node:child_process';
import { access, chmod, copyFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { fleetTook } from './fleettook.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'ruled-data');
const home = join(out, 'ruled-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

/** A place the stand-in waits at to be let go (`held` of the stand-in). */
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
const path = join(home, 'writer');
await writeFile(path, `#!/bin/sh\nexec '${standin}' swallow held ${work.at} worker append CHANGES.md changed say 'I changed it.'\n`);
await chmod(path, 0o755);

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `writer=${path}`], {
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
let held = null;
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
    { title: 'reviewer', role: 'reviewer', count: 0 },
  ];
  const stages = [
    { title: 'work', column: 'ready', does: 'work', role: 'worker', pass: 'review', asks_first: 'channel' },
    { title: 'review', column: 'review', does: 'review', role: 'reviewer', pass: 'done', fail: 'doing', merge: true },
  ];
  await cli('apply', 'std/fleet', '--project', 'shop', '--param', 'project=shop', '--param', `agents=${JSON.stringify(agents)}`, '--param', `stages=${JSON.stringify(stages)}`, '--param', 'push=false');
  await cli('board', 'add', 'shop', 'Add a cart', '--status', 'draft', '--label', 'ui');
  await cli('board', 'add', 'shop', 'Fix the till', '--status', 'draft', '--label', 'ops');
  await cli('board', 'add', 'shop', 'Paint the door', '--status', 'draft', '--label', 'ui');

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
    const at = `${out}/ruled-${name}.png`;
    await target.screenshot({ path: at });
    shots.push(at);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').first().waitFor({ state: 'attached' });
  // The board's rules are held back until Ready's menu is open, as a factory under load answers them after the menu is
  // pressed: the menu then says them as they arrive.
  let letRules;
  const rulesHeld = new Promise((done) => (letRules = done));
  await page.route('**/api/board/shop/rules', async (route) => {
    await rulesHeld;
    await route.continue();
  });
  await page.evaluate(() => (location.hash = '#/board/shop'));

  const column = (name) => page.locator('.board .column', { has: page.locator('.column-name > span', { hasText: new RegExp(`^${name}$`) }) });
  const button = (name) => column(name).locator('button.column-menu');
  const menu = page.locator('.row-menu').first();
  const opened = async (name) => {
    await button(name).click();
    await menu.waitFor();
    return menu;
  };
  const shut = async () => {
    await page.keyboard.press('Escape');
    await menu.waitFor({ state: 'detached' });
  };
  const count = (name) => column(name).locator('.column-head > .column-count');
  await column('draft').locator('.card[data-card="shop-3"]').waitFor();

  // ── Every column has the one button ─────────────────────────────────────
  for (const name of ['draft', 'ready', 'doing', 'review', 'done']) expect(`a button at the head of ${name}`, (await button(name).count()) === 1);

  // ── Ready's rule, in a sentence with the bot's name and face ────────────
  const ready = await opened('ready');
  letRules();
  const sentence = 'When a worker is free, conductor moves the next card to Doing and gives it to a worker; on pass, to Review.';
  await ready.locator('.rule-said', { hasText: sentence }).waitFor();
  expect('the bot’s face beside its rule', (await ready.locator('.rule-said .avatar.face').count()) > 0);
  for (const heading of ['Rules', 'Filter', 'Sort']) await ready.locator('.menu-heading', { hasText: heading }).waitFor();
  await ready.getByRole('menuitem', { name: /Add a rule for Ready/ }).waitFor();
  await shoot(page, '0-ready-menu');
  await shut();

  // ── Doing's menu says where its cards come from ─────────────────────────
  const doing = await opened('doing');
  await doing.locator('.rule-said', { hasText: 'conductor brings cards here from Ready (0 at work, 1 worker free)' }).waitFor();
  await shoot(page, '1-doing-menu');
  await shut();
  // Nothing at work and nothing waiting: Doing's head says nothing of it.
  expect('nothing said in Doing’s head while it is idle', (await column('doing').locator('.column-rule').count()) === 0);

  // ── Paused from its menu: the button is marked, and cards stay ──────────
  expect('no mark on Ready’s button while nothing is paused or filtered', (await button('ready').locator('.column-set-dot').count()) === 0);
  await (await opened('ready')).getByRole('menuitem', { name: /Pause the rule for Ready/ }).click();
  await button('ready').locator('.column-set-dot').waitFor();
  for (const id of ['shop-1', 'shop-2', 'shop-3']) await cli('board', 'move', id, 'ready');
  await column('ready').locator('.card[data-card="shop-3"]').waitFor();
  await column('ready').locator('.column-rule', { hasText: '3 wait while it is paused' }).waitFor();
  await column('doing').locator('.column-rule', { hasText: 'Paused · 3 waiting in Ready' }).waitFor();
  const paused = await opened('ready');
  await paused.locator('.rule-said', { hasText: 'Paused: conductor takes no card from Ready until the rule is resumed.' }).waitFor();
  await shoot(page, '2-paused');
  await shut();
  expect('the cards still in Ready', (await column('ready').locator('.card').count()) === 3);

  // ── Filtered by a label: its head says how many of how many ─────────────
  const filter = await opened('ready');
  await filter.getByRole('menuitem', { name: /^Label/ }).click();
  await page.locator('.row-beside').getByRole('menuitemcheckbox', { name: 'ui' }).click();
  await count('ready').filter({ hasText: '2 of 3' }).waitFor();
  await shut();
  expect('two cards shown in Ready', (await column('ready').locator('.card').count()) === 2);
  await shoot(column('ready'), '3-filtered');
  // Kept with the view: read again, it is as it was.
  await page.reload();
  await count('ready').filter({ hasText: '2 of 3' }).waitFor();
  await column('ready').getByRole('button', { name: 'Show every card of this column' }).click();
  await column('ready').locator('.card[data-card="shop-2"]').waitFor();
  expect('every card of Ready again', (await column('ready').locator('.card').count()) === 3);

  // ── Sorted newest first ──────────────────────────────────────────────────
  await (await opened('ready')).getByRole('menuitemradio', { name: 'Newest first' }).click();
  await page.waitForFunction(() => document.querySelector('.board .column[data-column="ready"] .card')?.getAttribute('data-card') === 'shop-3');
  await shoot(column('ready'), '4-sorted');

  // ── Resumed: the bot takes the first card and gives it to the worker ────
  await (await opened('ready')).getByRole('menuitem', { name: /Resume the rule for Ready/ }).click();
  held = await work.next('the worker to be given the card');
  await column('doing').locator('.card[data-card="shop-1"]').waitFor();
  await page.waitForFunction(() => !document.querySelector('.board .column[data-column="ready"] button.column-menu .column-set-dot'));
  await column('doing').locator('.card[data-card="shop-1"]').click();
  const drawer = drawerAtRest(page);
  await drawer.getByRole('tab', { name: /^History/ }).click();
  await drawer.getByText('conductor assigned it to shop-worker-1 · by the rule for Ready', { exact: false }).first().waitFor();
  await shoot(page, '5-assigned');
  const said = (await cli('board', 'rules', 'shop')).stdout;
  expect(`the command line to say the same sentence, got ${JSON.stringify(said)}`, said.includes(sentence));

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (process.env.SHOTS_TO) for (const shot of shots) await copyFile(shot, join(process.env.SHOTS_TO, shot.slice(out.length + 1)));
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/ruled-failed.png` }).catch(() => {});
} finally {
  held?.write('go\n');
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  work.server.close();
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
