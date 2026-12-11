// An environment loaded from a branch, in its drawer's Source and builder:
// a project that is a repository with branches of its own and a remote
// beside it with one more, made by the check; Run closed and saying a
// builder is to be chosen first, the builder (the factory's own, a
// blueprint that takes a branch) chosen in the picker by what it says it
// does, and what Run would do said in words; the branches
// offered, the remote's come by only once Fetch is pressed and said by
// what came; a branch chosen and Run, the deploy's stages appearing and
// ending as it goes, each by its key, with the page never
// read again, what it gave out shown and its address a link, and what
// each step gave read whole on its card, wrapping, its lines under heads
// that stand in one column (card 1228: cut to "commit: 4…"); the last run
// said in the environments' table; run again for a branch whose build
// fails, the step that failed shown with what it said, read whole at
// 1280 and 390 as what each step gave is, and the table
// saying so, with no head of the table broken inside a word beside the
// open drawer; an environment that names no blueprint it is loaded by
// saying so with the command that names one, and once something is
// applied under it from a terminal by a key of its own, with no Run, its
// last run being that, said as what was applied, beside what runs under it
// and never "never run", the page not read again; a project that is no
// repository offering no Run and saying why; and nothing of the drawer over anything else or scrolling
// sideways at 1280, 900, 640 and 390 wide. And the environment's branches
// said in its drawer (`views/envrules.tsx`): Run of one it does not name
// refused in the daemon's sentence with nothing started and its last run as
// it was, the deploy's runs listed under it the newest first, the failed one
// its last run, and its line opening the run's page; and said as any again.
//
//   DAEMON=../target/debug/factory node scripts/deployed.mjs [out-dir]
//
// With BEFORE=1 the steps' results are only pictured, not held: what a
// program from before showed, for the evidence beside what it shows now.
//
// The environment variables are those of walkthrough.mjs. Nothing here
// reaches the network: the remote is a repository in the check's folder.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { blueprint, loaded as load } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { headsBroken } from './heads.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'deployed-data');
const home = join(out, 'deployed-home');
const shop = join(out, 'deployed-shop');
const remote = join(out, 'deployed-remote.git');
const other = join(out, 'deployed-other');
const plain = join(out, 'deployed-plain');

/** The project's own deploy: a few seconds over several steps, and a build that fails for the branch called `broken`. */
/** The deploy: a few seconds over several steps, and a build that fails for the branch called `broken`. */
const DEPLOY = blueprint({
  name: 'deploy',
  description: 'Build the branch it is handed and serve it.',
  holds: ['shell'],
  takes: [
    { name: 'branch', kind: 'text', sentence: 'The branch to build.' },
    { name: 'commit', kind: 'text', sentence: 'The commit it is at.' },
  ],
  steps: [
    { key: 'checked', do: 'wait', with: { for: '2s' } },
    { key: 'built', do: 'wait', with: { for: '2s' } },
    // What it gave is longer than a line of the drawer: a whole commit id and an address, which break where they must.
    // Said with its code and how long it took, it stays under the 140 characters a line is cut to (`gave.ts`) however long that is.
    { key: 'linked', do: 'shell', with: ({ about }) => ({ cmd: ['echo', `linked ${about.commit} into http://127.0.0.1:7801/shop/current`] }) },
    { key: 'broke', when: ({ about }) => about.branch === 'broken', do: 'fail', with: { message: 'the branch broken does not build: src/main.rs is not there' } },
    { key: 'served', when: ({ about }) => about.branch !== 'broken', do: 'wait', with: { for: '1s' } },
  ],
  said: () => ({ address: 'http://127.0.0.1:7801/' }),
});

/** Serve the branch as it is, for a look; it stands, hearing a poke. */
const PREVIEW = blueprint({
  name: 'preview',
  description: 'Serve the branch as it is, for a look.',
  steps: [{ key: 'served', do: 'wait', with: { for: '1s' } }],
  on: { poke: { hears: { on: 'preview.poke', outside: true }, steps: [] } },
});

await mkdir(out, { recursive: true });
for (const dir of [data, home, shop, remote, other, plain]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
// Git as the check asks it: who commits is what the repository says, never whoever runs the check.
const gitEnv = Object.fromEntries(Object.entries(env).filter(([name]) => !/^GIT_(AUTHOR|COMMITTER)_/.test(name)));
const git = (dir, ...args) => run('git', ['-C', dir, ...args], { env: gitEnv });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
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
const before = process.env.BEFORE === '1';
/** What is wrong with the steps' results, held unless only what a program from before showed is pictured. */
const resultsRead = (what, wrong) => {
  if (!before) expect(`${what}: ${wrong.join('; ')}`, wrong.length === 0);
  else if (wrong.length > 0) console.log(`before, not held: ${what}: ${wrong.join('; ')}`);
};

/**
 * What is wrong with how the steps of the run in `ran` say how each came out, by the boxes: a result cut off inside a
 * box of its own (wider or taller than what shows it), and, where the steps are cards, a card whose lines do not start
 * their words at one edge under its heads.
 */
const resultsCut = (ran) =>
  ran.evaluate((root) => {
    const wrong = [];
    const table = root.querySelector('.cardable > table');
    if (!table) return ['there is no list of steps'];
    const named = (row) => row.querySelector('td code')?.textContent ?? '?';
    for (const cell of table.querySelectorAll('td.run-result')) {
      for (const one of [cell, ...cell.querySelectorAll('*')]) {
        const style = getComputedStyle(one);
        const clips = style.overflowX !== 'visible' || style.overflowY !== 'visible';
        if (clips && (one.scrollWidth > one.clientWidth + 1 || one.scrollHeight > one.clientHeight + 1))
          wrong.push(`${named(cell.closest('tr'))} says "${cell.textContent}" cut to ${one.clientWidth}×${one.clientHeight} of ${one.scrollWidth}×${one.scrollHeight}`);
      }
    }
    if (getComputedStyle(table).display !== 'block') return wrong;
    for (const row of table.querySelectorAll(':scope > tbody > tr:not(.run-whole)')) {
      const starts = [...row.querySelectorAll(':scope > td[data-label]:not(:first-child)')].map((cell) => {
        const words = document.createRange();
        words.selectNodeContents(cell);
        return Math.round(words.getClientRects()[0]?.left ?? -1);
      });
      if (new Set(starts).size > 1) wrong.push(`${named(row)}'s lines start at ${starts.join(', ')}, not at one edge`);
    }
    return wrong;
  });

let failed = null;
let shot = null;
try {
  // A repository with branches of its own, and a remote beside it with one more.
  for (const dir of [shop, plain]) {
    await mkdir(dir, { recursive: true });
    await writeFile(join(dir, 'README.md'), '# A project\n');
  }
  await git(shop, 'init', '--quiet', '-b', 'main');
  await git(shop, 'config', 'user.name', 'Ada');
  await git(shop, 'config', 'user.email', 'ada@example.com');
  await git(shop, 'add', '-A');
  await git(shop, 'commit', '--quiet', '-m', 'The shop as it began');
  await git(shop, 'branch', 'broken');
  await git(shop, 'checkout', '--quiet', '-b', 'dev');
  await git(shop, 'commit', '--quiet', '--allow-empty', '-m', 'A cart that keeps what is in it');
  await git(shop, 'checkout', '--quiet', 'main');
  await run('git', ['init', '--quiet', '--bare', remote], { env: gitEnv });
  await git(shop, 'remote', 'add', 'origin', remote);
  await run('git', ['clone', '--quiet', remote, other], { env: gitEnv });
  await git(other, 'config', 'user.name', 'Grace');
  await git(other, 'config', 'user.email', 'grace@example.com');
  await git(other, 'checkout', '--quiet', '-b', 'feature');
  await git(other, 'commit', '--quiet', '--allow-empty', '-m', 'Checkout in one step, as somebody else wrote it');
  await git(other, 'push', '--quiet', 'origin', 'feature');

  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop', '--path', shop);
  await cli('project', 'create', '--bare', 'Plain', '--path', plain);
  // The factory's own deploy, which an environment is loaded by.
  await load(cli, home, DEPLOY);
  await cli('project', 'environment', 'shop', 'dev', 'add');
  await cli('project', 'environment', 'plain', 'dev', 'add');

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
  shot = () => page.screenshot({ path: `${out}/deployed-failed.png` }).catch(() => {});
  page.on('pageerror', (err) => problems.push(err.message));
  // The page is read once: everything after is what it hears.
  let reads = 0;
  // A page loaded again, and not the address bar following the tab showing, which the browser calls a navigation too.
  page.on('domcontentloaded', () => (reads += 1));

  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const nav = page.locator('.nav');
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  let readsAfterSignIn = reads;

  // ---- the environment opened, and its builder chosen there ---------------------------------
  await nav.locator('[data-project="shop"]').getByText('Environments', { exact: true }).click();
  await page.getByRole('heading', { name: 'Shop environments', level: 1 }).waitFor();
  const panel = page.locator('.envs-page');
  const row = panel.locator('tr[data-environment="dev"]');
  // Nothing has run under it: Never, in a word; that no builder is chosen is the drawer's to say (card 939).
  await row.locator('[data-last-run]', { hasText: /^Never$/ }).waitFor();
  await row.click();
  const drawer = drawerAtRest(page);
  const opened = drawer.locator('[data-opened="dev"]');
  const loaded = opened.locator('.envs-loaded');
  await loaded.waitFor();
  const runButton = loaded.getByRole('button', { name: 'Run', exact: true });
  await loaded.locator('[data-run-said]', { hasText: /^Choose a builder first: Run hands it the branch/ }).waitFor();
  expect('Run closed until a builder is chosen', await runButton.isDisabled());
  const builderPick = loaded.getByLabel('Builder', { exact: true });
  await loaded.locator('.envs-builder-pick option[value="deploy"]', { hasText: 'deploy · Build the branch it is handed and serve it.' }).waitFor({ state: 'attached' });
  const said = page.waitForResponse((answer) => answer.url().endsWith('/environments/dev/deploy') && answer.request().method() === 'PUT' && answer.ok());
  await builderPick.selectOption('deploy');
  await said;
  await loaded.locator('[data-run-said]', { hasText: /runs deploy: Build the branch it is handed and serve it\.$/ }).waitFor();
  await loaded.getByText('It has not been run yet.').waitFor();
  await row.locator('[data-last-run]', { hasText: /^Never$/ }).waitFor();

  // ---- the branches, the remote's only once somebody fetches ---------------------------------
  // The app's own list (`branchpick.tsx`): opened from the field, a line a branch, kept inside the window.
  const select = loaded.getByRole('button', { name: 'The branch to load it from', exact: true });
  const list = page.locator('.branch-list');
  const offered = async () => {
    await select.click();
    await list.waitFor();
    const names = await list.locator('.branch-line .branch-name').allInnerTexts();
    const box = await list.boundingBox();
    const view = page.viewportSize();
    expect(`the list of branches inside the window, got ${JSON.stringify(box)} in ${JSON.stringify(view)}`, box.x >= 0 && box.y >= 0 && box.x + box.width <= view.width + 0.5 && box.y + box.height <= view.height + 0.5);
    await page.keyboard.press('Escape');
    await list.waitFor({ state: 'detached' });
    return names;
  };
  const pick = async (name) => {
    await select.click();
    await list.getByRole('option', { name: new RegExp(`^${name.replace(/[/.]/g, '\\$&')}\\b`) }).click();
    await list.waitFor({ state: 'detached' });
  };
  await page.waitForFunction(() => document.querySelector('.envs-loaded .branch-field') !== null);
  expect(`the project's own branches offered, got ${await offered()}`, JSON.stringify(await offered()) === '["broken","dev","main"]');
  await page.screenshot({ path: `${out}/deployed-0-branches.png` });
  await loaded.getByRole('button', { name: 'Fetch', exact: true }).click();
  await page.getByText('Fetched. new: `origin/feature`.', { exact: true }).first().waitFor();
  let once = [];
  for (let tries = 0; tries < 20 && !once.includes('origin/feature'); tries++) once = await offered();
  expect(`the remote's branch offered once fetched, got ${once}`, once.includes('origin/feature'));

  // ---- Run, and the stages as they go ---------------------------------------------------------
  await pick('origin/feature');
  expect(`the field to say the branch chosen, got ${await select.innerText()}`, (await select.locator('.branch-name').innerText()) === 'origin/feature');
  expect('Run open once a branch is chosen', !(await runButton.isDisabled()));
  await page.screenshot({ path: `${out}/deployed-1-chosen.png` });
  await runButton.click();
  const ran = loaded.locator('.envs-ran');
  // The stages appear and go on with nothing read again: the first under way, each said by its key.
  const stage = (key) => ran.locator('tr', { has: page.locator('code', { hasText: new RegExp(`^${key}$`) }) });
  await stage('checked').locator('.badge.running').waitFor();
  await page.screenshot({ path: `${out}/deployed-2-running.png` });
  await stage('checked').locator('.badge.ok').waitFor();
  await stage('built').locator('.badge.running').waitFor();
  await page.screenshot({ path: `${out}/deployed-3-building.png` });
  await stage('served').locator('.badge.ok').waitFor({ timeout: 20_000 });
  await ran.locator('.row .badge.ok').first().waitFor();
  const link = ran.locator('.envs-gave a[href="http://127.0.0.1:7801/"]');
  await link.waitFor();
  expect('the address it gave out a link that opens a tab of its own', (await link.getAttribute('target')) === '_blank');
  await ran.getByText(/^Last run of deploy: origin\/feature at [0-9a-f]{7}/).waitFor();
  await row.locator('[data-last-run]', { hasText: /^origin\/feature at [0-9a-f]{7}, went well/ }).waitFor();
  // What a step gave is read whole on its line, its commit id and address broken where they must be, and no more of it.
  const linked = stage('linked').locator('.run-result');
  await linked.filter({ hasText: /linked [0-9a-f]{40} into http:\/\/127\.0\.0\.1:7801\/shop\/current/ }).waitFor();
  resultsRead('what each step gave read whole', await resultsCut(ran));
  await page.screenshot({ path: `${out}/deployed-4-done.png` });

  // ---- run again for a branch whose build fails ----------------------------------------------
  await pick('broken');
  await runButton.click();
  await stage('broke').locator('.badge.failed').waitFor({ timeout: 20_000 });
  await ran.getByText('the branch broken does not build', { exact: false }).first().waitFor();
  await row.locator('[data-last-run]', { hasText: /^broken at [0-9a-f]{7}, failed/ }).waitFor();
  // Why it failed and what each step gave, read whole on their lines beside the page and as the whole window; pictured
  // here, before anything is said over them.
  for (const [width, height] of [[1280, 860], [390, 844]]) {
    await page.setViewportSize({ width, height });
    if (width === 390) {
      // On a phone the side panel lies over the page while it is open: it is put away, as a person would (`tablecards.mjs`).
      await page.waitForFunction(() => !document.querySelector('.shell > .sidebar') || document.querySelector('.side-under'));
      if ((await page.locator('.side-under').count()) > 0) await page.locator('.side-under').click({ position: { x: width - 8, y: 400 } });
      await page.waitForFunction(() => !document.querySelector('.sidebar, .side-leaving'), null, { polling: 'raf' });
    }
    resultsRead(`why the step failed and what each gave read whole on their lines at ${width}`, await resultsCut(ran));
    await ran.locator('.cardable').scrollIntoViewIfNeeded();
    await ran.locator('.cardable').screenshot({ path: `${out}/deployed-12-results-${width}.png` });
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  if (!(await nav.isVisible())) await resources.click();
  expect('the run that failed giving out nothing shown as gone well', (await ran.locator('.row .badge.failed').count()) > 0);
  await page.screenshot({ path: `${out}/deployed-5-failed.png` });
  // The whole of why, opened under its line.
  await stage('broke').locator('.run-gave').click();
  await ran.locator('.run-whole', { hasText: 'src/main.rs is not there' }).waitFor();
  await page.screenshot({ path: `${out}/deployed-6-why.png` });

  // ---- which branches it runs: one it does not name refused at Run, in the daemon's sentence ---
  const rules = opened.locator('[data-rules]');
  const branches = rules.getByLabel('The branches it runs, by spaces');
  await branches.fill('main origin/*');
  await branches.press('Enter');
  await rules.locator('[data-rule="branches"] [data-said]', { hasText: 'Only main and origin/* may be run under it.' }).waitFor();
  const before = await row.locator('[data-last-run]').innerText();
  await pick('broken');
  await runButton.click();
  await page.getByText('`broken` may not be run under `dev` of `shop`, which lets main, origin/* alone', { exact: false }).first().waitFor();
  expect('the last run as it was, with nothing started', (await row.locator('[data-last-run]').innerText()) === before);
  await page.screenshot({ path: `${out}/deployed-10-branch-refused.png` });
  // The deploy's runs under it, the newest first: the one that failed is its last run, and opens its page.
  const runs = opened.locator('[data-runs] [data-acted]');
  await runs.first().filter({ hasText: /^.*deploy as deploy-dev, failed, by Ada, / }).waitFor();
  expect('the first of them its last run', (await runs.first().innerText()).includes('its last run'));
  expect('the run that went well listed after it', /deploy as deploy-dev, went well, by Ada, /.test(await runs.nth(1).innerText()));
  // A link to a run's page opens it beside what is open, the bar saying its address (`/run/<id>`), and reads nothing again.
  const beforeLink = reads;
  await page.evaluate(() => (window.__stayed = true));
  await runs.first().getByRole('link').click();
  await page.locator('.pipeline-run .pipeline-facts', { hasText: 'under dev' }).waitFor();
  expect('the page not loaded again by a run\'s link', await page.evaluate(() => window.__stayed === true));
  readsAfterSignIn += reads - beforeLink;
  await page.screenshot({ path: `${out}/deployed-11-its-run.png` });
  await page.locator('.tab', { hasText: 'Shop environments' }).first().click();
  await opened.waitFor();
  await branches.fill('');
  await branches.press('Enter');
  await rules.locator('[data-rule="branches"] [data-said]', { hasText: 'Any branch may be run under it.' }).waitFor();

  for (const [width, height] of [[1280, 860], [900, 800], [640, 800], [390, 844]]) {
    await page.setViewportSize({ width, height });
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer over anything else or scrolling sideways at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
    if (width > 390) {
      // Beside the open drawer, the environments' page: no head broken inside a word, nothing over anything else.
      const broken = await headsBroken(page, '.envs-table th');
      expect(`no head of the table broken inside a word at ${width}: ${broken.join('; ')}`, broken.length === 0);
      const crowded = await pageCrowded(page, '.envs-page');
      expect(`nothing of the page beside the drawer over anything else at ${width}: ${crowded.join('; ')}`, crowded.length === 0);
    }
    // The steps' results read whole at every width, as cards beside the page or as the whole window (card 1228).
    resultsRead(`each step's result read whole at ${width}`, await resultsCut(ran));
    await page.screenshot({ path: `${out}/deployed-7-${width}.png` });
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  expect(`the page never read again, read ${reads - readsAfterSignIn} more times`, reads === readsAfterSignIn);

  // ---- a project that is no repository has no branch and offers no Run -------------------------
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  if (!(await nav.isVisible())) await resources.click();
  await nav.locator('[data-project="plain"]').getByText('Environments', { exact: true }).click();
  await page.getByRole('heading', { name: 'Plain environments', level: 1 }).waitFor();

  // ---- something applied under an environment from a terminal, by a key of its own and no Run -----
  const plainRow = page.locator('.envs-page tr[data-environment="dev"]');
  await plainRow.locator('[data-last-run]', { hasText: /^Never$/ }).waitFor();
  await load(cli, home, PREVIEW, '--project', 'plain');
  await cli('apply', 'preview', '--project', 'plain', '--environment', 'dev', '--key', 'dev-preview');
  // Followed with the page not read again: what ran under it, said as what was applied, and never "never run" beside it.
  await plainRow.locator('[data-last-run]', { hasText: /^preview as dev-preview, (running|went well), by Ada, / }).waitFor();
  await plainRow.getByText('1 running', { exact: true }).waitFor();
  await plainRow.locator('[data-last-run]', { hasText: /went well/ }).waitFor();
  expect('nothing said never to have run beside something running', !(await page.locator('.envs-page').innerText()).includes('never run'));
  await page.screenshot({ path: `${out}/deployed-8-applied.png` });
  for (const [width, height] of [[1280, 860], [900, 800], [640, 800], [390, 844]]) {
    await page.setViewportSize({ width, height });
    const crowded = await pageCrowded(page, '.envs-page');
    expect(`nothing of the page with what ran under it over anything else at ${width}: ${crowded.join('; ')}`, crowded.length === 0);
    if (width > 390) {
      const broken = await headsBroken(page, '.envs-table th');
      expect(`no head of the table broken inside a word at ${width}: ${broken.join('; ')}`, broken.length === 0);
    }
    await page.screenshot({ path: `${out}/deployed-8-applied-${width}.png` });
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  expect(`the page never read again, read ${reads - readsAfterSignIn} more times`, reads === readsAfterSignIn);
  await page.locator('.envs-page tr[data-environment="dev"]').click();
  const bare = drawerAtRest(page).locator('[data-opened="dev"] .envs-loaded');
  await bare.waitFor();
  await bare.locator('.envs-builder-pick option[value="deploy"]').waitFor({ state: 'attached' });
  await bare.getByLabel('Builder', { exact: true }).selectOption('deploy');
  await bare.getByText('`plain` is no repository', { exact: false }).first().waitFor();
  expect('no Run for a project that is no repository', await bare.getByRole('button', { name: 'Run', exact: true }).isDisabled());
  expect('no Fetch for a project that is no repository', (await bare.getByRole('button', { name: 'Fetch', exact: true }).count()) === 0);
  await page.screenshot({ path: `${out}/deployed-9-no-repository.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shot?.();
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, shop, remote, other, plain]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
