// Another profile on the device started over from Settings (card 634):
//
//   DAEMON=../target/debug/factory node scripts/profilereset.mjs [out-dir]
//
// Two factories by name, prod and dev1, in a home of the check's own. Signed
// in to prod, Settings lists dev1 with Start over… and prod with none. The
// dialog asks for dev1's name typed back (Go on stays closed to another),
// then asks again; said yes, dev1's daemon stops, its data folder is put
// aside, dated, beside where it was, and nothing of it is deleted; prod
// goes on. Nothing of the dialog lies over anything else. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, stat } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
import { confirmItsYou } from './confirming.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const home = join(out, `profilereset-${process.pid}-home`);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const PASSWORD = 'correct horse';

/** Starts a daemon of a profile, and where it answers. */
async function start(profile) {
  const daemon = spawn(binary, ['serve', '--workspace', 'off', '--adapter', 'builtin', '--profile', profile], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(daemon);
  return { daemon, url: await saysWhere(daemon), gone: new Promise((ended) => daemon.on('exit', ended)) };
}

await mkdir(out, { recursive: true });
await rm(home, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const started = [];
let failed = null;
let browser = null;
try {
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const prod = await start('prod');
  started.push(prod);
  const dev = await start('dev1');
  started.push(dev);
  const cli = (...args) => run(binary, args, { cwd: repo, env });
  await cli('--profile', 'prod', 'register', '--email', 'ada@example.com', '--name', 'Ada', '--password', PASSWORD);
  const share = join(home, 'share');
  const devData = (await readdir(share)).map((name) => join(share, name)).find((path) => path.endsWith('-dev1'));
  expect(`dev1's data folder, got ${await readdir(share)}`, Boolean(devData));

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
  await page.goto(prod.url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill(PASSWORD);
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ---- Settings lists dev1 with Start over…, and prod, where the page is, with none
  await page.goto(`${prod.url}/settings/profile`);
  const lines = page.locator('.where-list > li');
  await lines.nth(1).waitFor();
  const mine = page.locator('.where-list > li[aria-current="true"]');
  const other = lines.filter({ hasText: 'dev1' });
  expect('Start over… on dev1', (await other.getByRole('button', { name: 'Start over…', exact: true }).count()) === 1);
  expect('prod listed as where the page is', (await mine.innerText()).includes('prod'));
  expect('no Start over… on prod, where the page is', (await mine.getByRole('button', { name: 'Start over…' }).count()) === 0);
  await page.screenshot({ path: `${out}/profilereset-1-listed.png` });

  // ---- asked twice: its name typed back, then yes
  await other.getByRole('button', { name: 'Start over…', exact: true }).click();
  const dialog = page.locator('.scrim');
  await dialog.getByRole('heading', { name: 'Start dev1 over?' }).waitFor();
  const goOn = dialog.getByRole('button', { name: 'Go on', exact: true });
  await dialog.getByLabel(/^Type dev1/).fill('prod');
  expect('Go on closed to another name', await goOn.isDisabled());
  await dialog.getByLabel(/^Type dev1/).fill('dev1');
  await goOn.click();
  const yes = dialog.getByRole('button', { name: 'Yes, start dev1 over', exact: true });
  await yes.waitFor();
  const crowded = await pageCrowded(page, '.scrim');
  expect(`nothing of the dialog over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/profilereset-2-sure.png` });
  await yes.click();
  // What cannot be put back from here: the owner confirms it's them first (`elevated.mjs`).
  await confirmItsYou(page, { password: PASSWORD });
  await dialog.waitFor({ state: 'detached' });
  await page.locator('.toast', { hasText: 'dev1 is started over' }).first().waitFor();

  // ---- dev1 stopped, its folder put aside whole; prod goes on
  await dev.gone;
  const beside = (await readdir(share)).filter((name) => name.includes('-dev1.before-'));
  expect(`dev1's folder put aside beside where it was, got ${await readdir(share)}`, beside.length === 1);
  expect('its database kept in the folder put aside', (await stat(join(share, beside[0], 'journal.db'))).isFile());
  expect('nothing left where it was', await stat(devData).then(() => false, () => true));
  expect('prod going on', (await fetch(`${prod.url}/api/meta`)).ok && prod.daemon.exitCode === null);
  await page.screenshot({ path: `${out}/profilereset-3-done.png` });
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  for (const { daemon } of started) {
    if (daemon.exitCode !== null || daemon.signalCode !== null) continue;
    daemon.kill('SIGTERM');
    await new Promise((gone) => daemon.on('exit', gone));
  }
  await rm(home, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('profilereset: another profile started over from Settings, asked twice, stopped and put aside');
