// System resources under each Measurements page (card 852): what each part of the factory spends of this machine, as
// one table laid out by the one table view, followed while it is shown and let go of as it goes.
//
//   DAEMON=../target/debug/factory node scripts/sysresources.mjs [out-dir]
//
// A factory with two projects, each with its board. The workspace's Measurements shows, under its tables, System
// resources of its projects alone, followed by one stream that names them. Every workspace's (the factory's) shows the
// machine and the daemon as a whole over a table whose rows are the daemon's own parts (its async workers among them) and, where a project keeps a database of its own, that project's; its views' head (filter, sort and
// the layout, as any table's) and no button that adds a row, since nobody writes one. The page follows the daemon, which
// samples every five seconds while it is open: the line over the table says, once a second sample came, over how many
// seconds what is spent a minute was spent, and never asks for it again itself (no request but the one it follows).
// Narrowed to one project, the table holds that project's rows alone and nothing of the machine or the daemon. The
// pictures are of the factory's page at 1500 and 390 wide, and of the project's.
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
const data = join(out, 'sysresources-data');
const home = join(out, 'sysresources-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
// What the page showed as a step failed, kept as a picture.
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  for (const name of ['Riverside Shop', 'Market Stall']) {
    await cli('project', 'create', name, '--bare');
    await cli('apply', 'std/board', '--project', name.toLowerCase().replace(' ', '-'));
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  page = await browser.newPage({ viewport: { width: 1500, height: 940 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  // Every read of what is spent: the page follows it once and asks for it no other way. Which page asks (`by`) is not
// what is asked.
  const asked = [];
  page.on('request', (request) => request.url().includes('/api/metrics/resources') && asked.push(request.url().replace(url, '').replace(/[?&]by=[^&]*$/, '')));

  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ---- the workspace's page, then every workspace's: the factory's
  await page.goto(`${url}/measurements`);
  const section = page.getByRole('region', { name: 'System resources' });
  await section.scrollIntoViewIfNeeded();
  const table = section.locator('.table-body');
  await table.waitFor({ timeout: 20000 });
  const said = async () => (await section.innerText()).replace(/\s+/g, ' ');
  const ours = await said();
  expect(`nothing of the machine or the daemon on a workspace's page, got "${ours.slice(0, 300)}"`, !ours.includes('This machine:') && !ours.includes('Async workers'));
  expect(`one stream followed, of the workspace's projects, got ${JSON.stringify(asked)}`, asked.length === 1 && /^\/api\/metrics\/resources\/follow\?projects=/.test(asked[0]));
  await section.screenshot({ path: `${out}/sysresources-0-workspace.png` });
  asked.length = 0;
  await page.getByLabel(/^What is shown of /).selectOption({ label: 'All workspaces' });
  await section.getByText(/This machine: \d+ processors/).waitFor({ timeout: 20000 });
  const first = await said();
  expect(`the machine and the daemon over the table, got "${first.slice(0, 300)}"`, /This machine: \d+ processors/.test(first) && /The daemon: .* held/.test(first));
  expect(`the daemon's async workers as a row, got "${first.slice(0, 600)}"`, first.includes('Async workers'));
  expect(`the daemon's parts said as such, got "${first.slice(0, 600)}"`, first.includes('Daemon'));
  expect('the views of a table over it', (await section.getByRole('button', { name: 'Layout', exact: true }).count()) > 0);
  expect('no button that adds a row', (await section.getByRole('button', { name: /^(\+ )?New/ }).count()) === 0);
  // A second sample, five seconds on: what is spent a minute is over the time between them.
  await section.locator('.analytics-head-said', { hasText: /over the last \d+ s/ }).waitFor({ timeout: 20000 });
  const projectRows = await table.getByText('Database', { exact: true }).count();
  await page.screenshot({ path: `${out}/sysresources-1-factory.png`, fullPage: false });
  await section.screenshot({ path: `${out}/sysresources-2-table.png` });
  expect(`one stream followed and nothing asked again, got ${JSON.stringify(asked)}`, asked.length === 1 && asked[0] === '/api/metrics/resources/follow');

  // ---- a project's page
  asked.length = 0;
  await page.goto(`${url}/measurements?project=riverside-shop`);
  await section.scrollIntoViewIfNeeded();
  await section.locator('.analytics-head-said').waitFor();
  // A project keeps a database of its own where the factory was made so: then it is its row; else it has none to say.
  await page.waitForFunction(() => {
    const part = document.querySelector('[aria-label="System resources"]');
    return part && !/Reading…/.test(part.textContent ?? '');
  });
  const narrowed = await said();
  expect(`nothing of the machine or the daemon on a project's page, got "${narrowed.slice(0, 300)}"`, !narrowed.includes('This machine:') && !narrowed.includes('The daemon:') && !narrowed.includes('Async workers'));
  if (projectRows > 0) expect(`the project's database as its row, got "${narrowed.slice(0, 400)}"`, narrowed.includes('Database') && narrowed.includes('riverside-shop') && !narrowed.includes('market-stall'));
  expect(`the project's stream asked of it alone, got ${JSON.stringify(asked)}`, asked.length === 1 && asked[0] === '/api/metrics/resources/follow?projects=riverside-shop');
  await section.screenshot({ path: `${out}/sysresources-3-project.png` });

  // ---- a phone
  await page.goto(`${url}/measurements`);
  await page.setViewportSize({ width: 390, height: 844 });
  await section.scrollIntoViewIfNeeded();
  await table.waitFor({ timeout: 20000 });
  const wide = await section.evaluate((part) => part.getBoundingClientRect().right);
  expect(`the section within the phone's width, got ${wide}`, wide <= 391);
  await section.screenshot({ path: `${out}/sysresources-4-phone.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/sysresources-failed.png`, fullPage: true }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
