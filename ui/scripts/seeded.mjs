// A factory of the size of one in use, and a browser signed in to it: what the checks of how long the client takes to
// load share (`firstload.mjs`, cards 1296; `reload.mjs`, card 1318). Each starts a daemon of its own with its data and
// home under the check's out-dir, seeds it (`PROJECTS` projects across `WORKSPACES` workspaces, and `AGENTS` agents of
// those projects), opens a browser and signs it in once at the full speed of the machine, so that what is measured is a
// page opened by somebody signed in. Each figure is held to its line of a part of `build-budget.toml` (`held`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const repo = resolve('..');

/**
 * A daemon of `binary` with its data and home under `out` (named for `name`), seeded with `projects` projects across
 * `workspaces` workspaces and `agents` agents, each of a project in turn: the daemon, its address and a way to run its
 * command line.
 */
export async function seeded({ out, name, binary, projects, workspaces, agents = 0 }) {
  const data = join(out, `${name}-data`);
  const home = join(out, `${name}-home`);
  await mkdir(out, { recursive: true });
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
  await mkdir(home, { recursive: true });
  const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
  const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(daemon);
  const url = await saysWhere(daemon);
  const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 64 << 20 });
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const areas = [];
  for (let nth = 2; nth <= workspaces; nth += 1) {
    await cli('workspace', 'create', `Area ${nth}`);
    areas.push(`Area ${nth}`);
  }
  for (let nth = 1; nth <= projects; nth += 1) {
    const where = nth % workspaces === 0 || !areas.length ? [] : ['--workspace', areas[(nth % workspaces) - 1]];
    await cli('project', 'create', `Shop ${nth}`, ...where);
  }
  // Idle, as most of a factory's agents are most of the time: what the page reads of each is what is in hand for it.
  for (let nth = 1; nth <= agents; nth += 1) await cli('agent', 'add', `helper-${nth}`, '--project', `shop-${((nth - 1) % projects) + 1}`);
  return { daemon, url, cli };
}

/** A browser, its window as a desktop's, signed in to `url` as the one `seeded` registered. */
export async function signedIn(url) {
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' });
  const first = await context.newPage();
  await first.goto(url);
  await first.getByLabel('Email').fill('ada@example.com');
  await first.getByLabel('Password').fill('correct horse');
  await first.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await first.locator('.rail').waitFor();
  await first.close();
  return { browser, context };
}

/** The figures of `[part]` of `build-budget.toml`, each a name and a number. */
export async function held(part) {
  const text = await readFile(join(repo, 'build-budget.toml'), 'utf8');
  const lines = text.split(new RegExp(`^\\[${part}\\]\\s*$`, 'm'))[1]?.split(/^\[/m)[0] ?? '';
  return Object.fromEntries([...lines.matchAll(/^(\w+)\s*=\s*(\d+)\s*$/gm)].map((one) => [one[1], Number(one[2])]));
}

/** The middle of `values`. */
export const middle = (values) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];

/**
 * Holds `figures` to `[part]` of `build-budget.toml`, where `timed` says which are times as the machine gives them: a
 * time over its line in a stretch that was not quiet (`quiet`, from `machine.mjs`) is said and holds nothing up; any
 * other figure over its line fails the check, with `what` saying what was measured.
 */
export async function holdTo(part, figures, quiet, timed, what) {
  const lines = await held(part);
  const missing = Object.keys(figures).filter((name) => !(name in lines));
  if (missing.length) {
    console.error(`build-budget.toml says nothing of ${missing.join(', ')} under [${part}]: say what each may be, and why`);
    process.exit(1);
  }
  const overAll = Object.entries(figures).filter(([name, value]) => value > lines[name]);
  const busyOver = overAll.filter(([name]) => timed(name) && !quiet?.quiet);
  for (const [name, value] of busyOver) console.log(`${name} ${value}, over ${lines[name]}, ${quiet?.said}: said and not held`);
  const over = overAll.filter((one) => !busyOver.includes(one));
  if (over.length) {
    console.error(`over what ${what} may take (build-budget.toml, [${part}]): ${over.map(([name, value]) => `${name} ${value}, at most ${lines[name]}`).join('; ')}`);
    process.exit(1);
  }
}
