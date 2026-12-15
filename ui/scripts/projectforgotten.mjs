// A project forgotten leaves the side panel as it goes, and comes back as it is given back (card 1464; the owner,
// 2026-12-14, with a picture of the Pages panel still listing the libraries of seven projects forgotten). The client
// never polls: it follows what the daemon says (`project.removed`, and `project.created` as one is given back).
//
//   DAEMON=../target/debug/factory node scripts/projectforgotten.mjs [out-dir]
//
// Ada has Shop and Till, each with its library (`std/docs`) and a channel of its own. At 1280, with the Pages panel
// open: Till forgotten from a terminal leaves the Pages panel with nothing read by hand, and given back from the Trash
// comes back after Shop, where it was. The same for Resources (Till's line). In the Channels panel Till's heading
// goes at once; #till-orders is kept, made the workspace's own as Till is forgotten, and stays so once it is back.
// Pictures are `projectforgotten-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { side } from './sidefolds.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `projectforgotten-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
await rm(data, { recursive: true, force: true });
await rm(home, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const waited = (locator, what, state = 'visible') =>
  locator.waitFor({ state, timeout: 10000 }).catch(() => {
    throw new Error(`expected ${what}`);
  });

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  for (const name of ['Shop', 'Till']) {
    await cli('project', 'create', '--bare', name);
    await cli('apply', 'std/docs', '--project', name.toLowerCase());
    await cli('channel', 'create', `${name.toLowerCase()}-orders`, '--project', name.toLowerCase());
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  last = page;
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  /** Forgets Till from a terminal, then waits on what `look` says of it gone; gives it back and waits on it back. */
  const goneAndBack = async (what, line, after, back = true) => {
    await waited(line, `Till in ${what} to begin with`);
    const forgot = JSON.parse((await cli('api', 'DELETE', '/api/projects/till')).stdout);
    const trash = forgot.trash ?? forgot.kept?.trash ?? forgot.in_trash;
    expect(`the forgetting to say where in the Trash Till is, got ${JSON.stringify(forgot)}`, typeof trash === 'string');
    await waited(line, `Till gone from ${what} with nothing read by hand`, 'detached');
    await page.screenshot({ path: `${out}/projectforgotten-${what.toLowerCase().replace(/\W+/g, '-')}-gone.png` });
    await cli('trash', 'restore', trash);
    if (!back) return;
    await waited(line, `Till back in ${what} once given back`);
    if (after) {
      const order = await after();
      expect(`Till back after Shop in ${what}, got ${order.join(', ')}`, order.indexOf('Till') > order.indexOf('Shop') && order.indexOf('Shop') >= 0);
    }
    await page.screenshot({ path: `${out}/projectforgotten-${what.toLowerCase().replace(/\W+/g, '-')}-back.png` });
  };

  // ── The Channels panel ──
  await side(page, 'Channels');
  const channelsNav = page.getByRole('navigation', { name: 'Channels', exact: true });
  const expand = page.getByRole('button', { name: 'Expand all', exact: true });
  if ((await expand.count()) > 0) await expand.first().click();
  // Its channel is made the workspace's own as it is forgotten, and stays so once Till is given back (the daemon's
  // `workspaces`): Till's heading goes at once, and #till-orders is listed still.
  await goneAndBack('the Channels panel', channelsNav.locator('.nav-item', { hasText: /^Till$/ }).first(), null, false);
  expect('#till-orders still listed: a forgotten project leaves its channels', (await channelsNav.locator('.grouped-channel', { hasText: 'till-orders' }).count()) === 1);

  // ── The Pages panel ──
  await side(page, 'Pages');
  const pages = page.getByRole('navigation', { name: 'Pages', exact: true });
  await waited(pages.locator('.wikis > .topic-line[data-topic="shop-docs"]'), "Shop's library in the Pages panel");
  await goneAndBack('the Pages panel', pages.locator('.wikis > .topic-line[data-topic="till-docs"]'), () =>
    pages.locator('.wikis > .topic-line > .nav-row .truncate').allInnerTexts().then((all) => all.map((one) => one.trim())),
  );

  // ── Resources ──
  await side(page, 'Resources');
  const resources = page.getByRole('navigation', { name: 'Resources' });
  await goneAndBack('Resources', resources.locator('.nav-item', { hasText: /^Till$/ }).first());

  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/projectforgotten-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`projectforgotten: all good; pictures in ${out}`);
