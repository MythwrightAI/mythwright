// The workspace offered to a factory from before (`shaped::offered`) that
// has a project of the internal project's kind already, made by hand as
// the owner's was (card 633):
//
//   DAEMON=../target/debug/factory node scripts/partsoffered.mjs [out-dir]
//
// A factory started with no workspace has its owner, a project called as
// the internal project is and another; started again, it is offered the
// workspace. Settings says which projects setting it up makes, with that
// project chosen at first as the internal one; chosen to make a new one,
// it says it makes both, the second internal one with a number after it;
// chosen back and set up, the project is the internal one, no second is
// made, and it is in the workspace. Nothing lies over anything else. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `partsoffered-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
/** A daemon on the check's data, given no workspace where `before` says it is a factory from before. */
const started = async (before) => {
  const off = before ? ['--workspace', 'off'] : [];
  const one = spawn(binary, ['serve', ...off, '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(one);
  return { one, url: await saysWhere(one) };
};
let { one: daemon, url } = await started(true);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const product = (await (await fetch(`${url}/api/meta`)).json()).name;
  const internalName = `${product} internal`;
  const made = JSON.parse((await cli('project', 'create', internalName, '--bare', '--json')).stdout);
  const kept = made.id ?? made.project?.id;
  expect(`a project made of the internal kind, got ${JSON.stringify(made)}`, typeof kept === 'string');
  await cli('project', 'create', 'Shop', '--bare');
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  ({ one: daemon, url } = await started(false));
  // Started again at another address, where the terminal signs in again.
  await cli('login', '--email', 'ada@example.com', '--password', 'correct horse');
  const offered = JSON.parse((await cli('part', '--json')).stdout);
  expect(`the workspace offered, got ${offered.workspace}`, offered.workspace === 'offered');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ---- Settings offers it, saying what it makes, the project of the kind chosen at first
  await page.goto(`${url}/settings`);
  const panel = page.locator('.parts-panel');
  await panel.getByRole('heading', { name: `The ${product} workspace` }).waitFor();
  const chooser = panel.getByLabel(/^Internal resource group/);
  const says = panel.locator('.parts-makes');
  const saying = async (wanted) => {
    await says.filter({ hasText: wanted }).waitFor().catch(async () => {
      throw new Error(`the offer to say "${wanted}", got "${await says.innerText()}"`);
    });
  };
  expect(`${internalName} chosen at first, got ${await chooser.inputValue()}`, (await chooser.inputValue()) === kept);
  await saying(`Setting it up makes the resource group ${product}, and takes ${internalName} as its internal resource group.`);
  const crowded = await pageCrowded(page, '.view:not([hidden])');
  expect(`nothing of Settings over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/partsoffered-1-offered.png` });

  // ---- a new one chosen: both are said, the second with a number after it
  await chooser.selectOption('');
  await saying(`Setting it up makes the resource groups ${product} and ${internalName} 2.`);
  await chooser.selectOption(kept);
  await saying(`takes ${internalName} as its internal resource group.`);

  // ---- set up: the project is the internal one, and no second is made
  await panel.getByRole('button', { name: 'Set up', exact: true }).click();
  await panel.locator('.parts-given').waitFor();
  const given = JSON.parse((await cli('part', '--json')).stdout);
  expect(`the workspace given with ${kept} as its internal project, got ${given.workspace} and ${given.internal}`, given.workspace === 'given' && given.internal === kept);
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout).projects.map((one) => one.name);
  expect(`no second internal project, got ${projects.join(', ')}`, !projects.includes(`${internalName} 2`) && projects.includes(product));
  const space = JSON.parse((await cli('workspace', 'list', '--json')).stdout);
  const into = (space.workspaces ?? space).find((one) => one.id === given.space);
  expect(`${kept} in the workspace, got ${JSON.stringify(into)}`, (into?.projects ?? []).includes(kept));
  await page.screenshot({ path: `${out}/partsoffered-2-given.png` });
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => (daemon.exitCode !== null ? gone() : daemon.on('exit', gone)));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('partsoffered: the offer said what it makes, and took the project of the internal kind in place of a second');
