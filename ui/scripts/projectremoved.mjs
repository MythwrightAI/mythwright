// A project removed whole from its menu (card 1463), and who made it on its page (card 1462). Its page says who made
// it and through which door; Remove… in its menu says first what goes (what runs for it, its agents, its channel,
// its tables), and on yes it leaves the side panel with nothing of it running, its channel archived; given back from
// the Trash it is back, its fleet with it.
//
//   DAEMON=../target/debug/factory node scripts/projectremoved.mjs [out-dir]
//
// Ada makes Shop from a terminal, with its fleet on the built-in assistant. Pictures are `projectremoved-*.png`.
// The environment variables are those of walkthrough.mjs; several may run at once.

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
const own = `projectremoved-${process.pid}`;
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
const api = async (method, path) => JSON.parse((await cli('api', method, path)).stdout);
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
  await cli('project', 'create', 'Shop');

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

  // ── Who made it, on its page ──
  await page.goto(`${url}/shop`);
  const made = page.locator('.view-head .project-made');
  await waited(made, "Shop's page to say who made it");
  const said = (await made.innerText()).trim();
  expect(`its page to say Ada made it from the command line, got ${said}`, said.startsWith('Made by you, through the command line, '));
  await page.screenshot({ path: `${out}/projectremoved-1-made.png` });

  // ── Removed from its menu: what goes said first ──
  await side(page, 'Resources');
  const resources = page.getByRole('navigation', { name: 'Resources' });
  const row = resources.locator('[data-project="shop"] > .nav-row');
  await row.hover();
  await row.getByRole('button', { name: 'More for Shop', exact: true }).click();
  const lines = (await page.getByRole('menu').getByRole('menuitem').allInnerTexts()).map((line) => line.trim());
  expect(`Remove… the last line of the project's menu, got ${lines.join(' | ')}`, lines.at(-1) === 'Remove…');
  await page.getByRole('menu').getByRole('menuitem', { name: 'Remove…' }).click();
  const asks = page.getByRole('dialog');
  await asks.getByRole('heading', { name: 'Remove Shop?' }).waitFor();
  const goes = asks.locator('.removing-goes li');
  await waited(goes.first(), 'what goes to be listed');
  const going = (await goes.allInnerTexts()).map((line) => line.trim());
  expect(`what goes to name its fleet, its agents and its channel, got ${going.join(' | ')}`, going.some((line) => line.includes('std/fleet')) && going.some((line) => line.includes('agent')) && going.some((line) => line.includes('#shop')));
  await page.screenshot({ path: `${out}/projectremoved-2-asked.png` });
  await asks.getByRole('button', { name: 'Remove', exact: true }).click();
  await page.locator('.toast', { hasText: 'Shop: Moved to Trash' }).waitFor();
  await waited(row, 'Shop gone from the side panel', 'detached');
  await page.screenshot({ path: `${out}/projectremoved-3-gone.png` });
  const live = await api('GET', '/api/processes?live=true&project=shop');
  expect(`nothing of it running, got ${JSON.stringify(live.instances)}`, live.instances.length === 0);
  const slots = await api('GET', '/api/agents');
  expect('none of its agents left', slots.agents.every((one) => one.project !== 'shop'));

  // ── Given back as one ──
  const trash = await api('GET', '/api/trash');
  const entry = trash.trash.find((one) => one.kind === 'project' && one.thing === 'shop');
  expect('Shop in the Trash', entry);
  await cli('trash', 'restore', entry.id);
  await waited(row, 'Shop back in the side panel');
  const back = await api('GET', '/api/processes?live=true&project=shop');
  expect('its fleet running again', back.instances.some((one) => one.blueprint.startsWith('std/fleet')));
  await page.screenshot({ path: `${out}/projectremoved-4-back.png` });

  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/projectremoved-failed.png` }).catch(() => {});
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
console.log(`projectremoved: all good; pictures in ${out}`);
