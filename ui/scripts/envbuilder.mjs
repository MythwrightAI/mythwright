// An environment's Source and builder, and New: a project that is a
// repository (`main`, and `feature` with a file `main` has not), its `dev`
// saying a builder that is not there any more, which the drawer says is
// missing with New offered and Run closed; New opened, its shapes moved
// through with the keyboard alone, a command (the stand-in, which needs the
// file) made and chosen, said in the picker by what it does and in words by
// what Run would do; Run from `feature`, its checkout and its command ending
// well; then a static site made the same way and run, its address a link
// whose page is the branch's file, served by the program's own
// `site serve`; and nothing of the drawer over anything else or scrolling
// sideways at 1280, 640 and 390 wide, with New open.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/envbuilder.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs. Nothing here
// reaches the network.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded as load } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'envbuilder-data');
const home = join(out, 'envbuilder-home');
const shop = join(out, 'envbuilder-shop');

/** A builder that was, and is taken away before the check looks. */
const GONE = blueprint({ name: 'gone', description: 'Was here.', takes: [{ name: 'branch', kind: 'text' }], steps: [{ key: 'one', do: 'wait', with: { for: '1s' } }] });

await mkdir(out, { recursive: true });
for (const dir of [data, home, shop]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const gitEnv = Object.fromEntries(Object.entries(env).filter(([name]) => !/^GIT_(AUTHOR|COMMITTER)_/.test(name)));
const git = (dir, ...args) => run('git', ['-C', dir, ...args], { env: gitEnv });
// No walls: what is looked at is the drawer, and the builder's command is the stand-in where this checkout built it,
// which a wall does not show (the owner's commands are walled too: the API suite's `ownwalled.rs`).
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
let shot = null;
try {
  await mkdir(shop, { recursive: true });
  await writeFile(join(shop, 'README.md'), '# Shop\n');
  await git(shop, 'init', '--quiet', '-b', 'main');
  await git(shop, 'config', 'user.name', 'Ada');
  await git(shop, 'config', 'user.email', 'ada@example.com');
  await git(shop, 'add', '-A');
  await git(shop, 'commit', '--quiet', '-m', 'The shop as it began');
  await git(shop, 'checkout', '--quiet', '-b', 'feature');
  await writeFile(join(shop, 'hello.txt'), 'hello from feature\n');
  await git(shop, 'add', 'hello.txt');
  await git(shop, 'commit', '--quiet', '-m', 'A hello');
  await git(shop, 'checkout', '--quiet', 'main');

  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop', '--path', shop);
  await cli('project', 'environment', 'shop', 'dev', 'add');
  // A builder said, and then taken away: the environment names one that is not there.
  await load(cli, home, GONE);
  await cli('project', 'environment', 'shop', 'dev', 'builder', 'gone');
  await cli('api', 'DELETE', '/api/blueprints/gone');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shot = () => page.screenshot({ path: `${out}/envbuilder-failed.png` }).catch(() => {});
  page.on('pageerror', (err) => problems.push(err.message));

  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav [data-project="shop"]').getByText('Environments', { exact: true }).click();
  await page.getByRole('heading', { name: 'Shop environments', level: 1 }).waitFor();
  await page.locator('.envs-page tr[data-environment="dev"]').click();
  const loaded = drawerAtRest(page).locator('[data-opened="dev"] .envs-loaded');
  await loaded.waitFor();

  // ---- a builder that is not there: said, with New offered, and Run closed -----------------------
  const said = loaded.locator('[data-run-said]');
  await said.filter({ hasText: /^There is no builder gone here: no blueprint of that name takes a branch\. Make one with New…, or choose another\.$/ }).waitFor();
  const runButton = loaded.getByRole('button', { name: 'Run', exact: true });
  expect('Run closed while its builder is missing', await runButton.isDisabled());
  const pick = loaded.getByLabel('Builder', { exact: true });
  expect(`the missing one shown as chosen, got ${await pick.inputValue()}`, (await pick.inputValue()) === 'gone');
  await page.screenshot({ path: `${out}/envbuilder-0-missing.png` });

  // ---- New, with the keyboard alone: its shapes, its fields, a name ------------------------------
  const newButton = loaded.getByRole('button', { name: 'New…', exact: true });
  await newButton.focus();
  await page.keyboard.press('Enter');
  const form = loaded.locator('form[aria-label="New builder"]');
  await form.waitFor();
  const shape = (word) => form.locator(`[data-shape="${word}"] input[type="radio"]`);
  await page.waitForFunction(() => document.activeElement?.matches('form[aria-label="New builder"] [data-shape="command"] input:checked'));
  await page.keyboard.press('ArrowDown');
  await form.locator('[data-field="start"]').waitFor();
  expect('a service chosen by the arrow', await shape('service').isChecked());
  expect('its name following the shape', (await form.locator('[data-field="name"] input').inputValue()) === 'service');
  await page.keyboard.press('ArrowDown');
  await form.locator('[data-field="folder"]').waitFor();
  await page.keyboard.press('ArrowDown');
  await form.locator('[data-field="image"]').waitFor();
  await page.screenshot({ path: `${out}/envbuilder-1-shapes.png` });
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  await form.locator('[data-field="command"]').waitFor();
  const make = form.getByRole('button', { name: 'Make it', exact: true });
  expect('Make it closed until its command is said', await make.isDisabled());
  await form.getByText('Command is needed.').waitFor();
  await page.keyboard.press('Tab');
  await page.keyboard.type(`"${standin}" has hello.txt say "built %BRANCH%"`);
  await form.locator('[data-field="name"] input').fill('tests');
  await page.screenshot({ path: `${out}/envbuilder-2-command.png` });
  // The side panel put away, so that a phone's width shows the drawer.
  if ((await resources.getAttribute('aria-pressed')) === 'true') await resources.click();
  await sideSettled(page);
  for (const [width, height] of [[1280, 860], [640, 800], [390, 844]]) {
    await page.setViewportSize({ width, height });
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer with New open over anything else at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
    await page.screenshot({ path: `${out}/envbuilder-3-new-${width}.png` });
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await make.click();
  await form.waitFor({ state: 'detached' });

  // ---- made and chosen: said by what it does, and Run in words ----------------------------------
  await loaded.locator('.envs-builder-pick option[value="tests"]', { hasText: /^tests · Runs `.*` in the branch\.$/ }).waitFor({ state: 'attached' });
  await page.waitForFunction(() => document.querySelector('.envs-builder-pick')?.value === 'tests');
  await said.filter({ hasText: /^Run checks out \S+ and runs tests: Runs `/ }).waitFor();
  await loaded.getByRole('button', { name: 'The branch to load it from', exact: true }).click();
  await page.locator('.branch-list').getByRole('option', { name: /^feature\b/ }).click();
  await said.filter({ hasText: /^Run checks out feature and runs tests/ }).waitFor();
  await runButton.click();
  const ran = loaded.locator('.envs-ran');
  const stage = (key) => ran.locator('tr', { has: page.locator('code', { hasText: new RegExp(`^${key}$`) }) });
  // Each stage's ok waited for by name: where it does not come, the run's table is said as it stands (each stage, its
  // badge and what it said) and the run as the daemon has it, so that a wait that ends tells why (it timed out once, in a
  // run of many checks one after another, and not in forty crowded: card 957).
  const stageOk = async (key) => {
    try {
      await stage(key).locator('.badge.ok').waitFor({ timeout: 30_000 });
    } catch (err) {
      const table = await ran.innerText().catch(() => '(no table of the run)');
      const runs = await cli('runs').then((done) => done.stdout.split('\n').slice(0, 8).join(' | '), (failed) => String(failed));
      throw new Error(`expected the stage ${key} of the run ok within 30 s; the run's table: ${table.replace(/\s+/g, ' ')}; mw runs: ${runs}`, { cause: err });
    }
  };
  await stageOk('checked-out');
  await stageOk('ran');
  await ran.getByText(/^Last run of tests: feature at [0-9a-f]{7}/).waitFor();
  await page.screenshot({ path: `${out}/envbuilder-4-ran.png` });

  // ---- a static site, served by the program's own `site serve`: its address is the branch's file ----
  await newButton.click();
  await shape('site').check();
  await form.locator('[data-field="folder"] input').fill('.');
  await form.locator('[data-field="name"] input').fill('site');
  await form.getByRole('button', { name: 'Make it', exact: true }).click();
  await form.waitFor({ state: 'detached' });
  await page.waitForFunction(() => document.querySelector('.envs-builder-pick')?.value === 'site');
  await said.filter({ hasText: /runs site: Serves `\.` as plain files\.$/ }).waitFor();
  await runButton.click();
  await stage('started').locator('.badge.ok').waitFor({ timeout: 30_000 });
  const link = ran.locator('.envs-gave a[href^="http://127.0.0.1:"]');
  await link.waitFor({ timeout: 30_000 });
  const address = await link.getAttribute('href');
  const served = await fetch(`${address}hello.txt`);
  expect(`the branch's file served at its address, got ${served.status}`, served.ok && (await served.text()) === 'hello from feature\n');
  await page.screenshot({ path: `${out}/envbuilder-5-site.png` });

  // What the site was started as is stopped with what started it.
  const shown = JSON.parse((await cli('api', 'GET', '/api/projects/shop/environments/dev')).stdout);
  await cli('stop', shown.ran.instance);
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shot?.();
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, shop]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
