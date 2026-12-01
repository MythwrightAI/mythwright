// A saved request's checks (card 600): written in Try's Checks box, kept
// with the request as it is saved, run by the daemon on each answer, and
// what came of each kept with that answer and shown under its line in
// Kept answers (`views/savedtry.tsx`, over `src/saved.ts`).
//
//   DAEMON=../target/debug/factory node scripts/checkedrequests.mjs [out-dir]
//
// Ada tries `GET /api/meta`, writes three checks (its status, that it
// says a version, and that it came within a minute), and saves it in
// Shop, in the folder Smoke, called Meta. Sent, every check passes: its
// kept line says 3 of 3 checks passed, and each is listed as passed. She
// changes the checks to ask for a 404, saves and sends again: the newest
// kept line says 1 of 2 passed, and the failed one says what was found
// (it was 200). The older answer, opened, still shows its own. Opened
// again from the Saved section, the Checks box is as saved. Nothing of
// the checks leaves the drawer's width. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'checkedrequests-data');
const home = join(out, 'checkedrequests-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  lastPage = page;
  page.on('pageerror', (err) => problems.push(err.message));
  const elsewhere = [];
  page.on('request', (request) => {
    if (!request.url().startsWith(url) && !request.url().startsWith('data:') && !request.url().startsWith('about:')) elsewhere.push(request.url());
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });

  // The API page, its Saved section empty for Shop.
  const button = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('API', { exact: true }).click();
  await page.getByRole('heading', { name: 'API', level: 1 }).waitFor();
  const savedList = page.locator('.api-saved');
  await savedList.locator('.api-saved-none').waitFor();

  // Tried, and written three checks, saved in Shop, in Smoke, called Meta.
  await page.getByRole('searchbox', { name: 'Find a route' }).fill('GET /api/meta');
  await page.getByRole('button', { name: 'Try GET /api/meta', exact: true }).click();
  const drawer = drawerAtRest(page);
  await drawer.waitFor();
  const checks = drawer.getByRole('textbox', { name: 'Checks', exact: true });
  await checks.fill('status is 200\n$.version exists\nwithin 60000 ms');
  await drawer.getByLabel('Folder').fill('Smoke');
  await drawer.getByLabel('Title').fill('Meta');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.getByRole('button', { name: 'Save changes', exact: true }).waitFor();
  await drawer.locator('.try-kept', { hasText: 'Not sent yet' }).waitFor();
  await page.screenshot({ path: `${out}/checkedrequests-1-saved.png` });

  // Sent: every check passes, and so its kept line says, and each is listed as passed.
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  const kept = drawer.locator('.try-kept-line');
  await kept.first().locator('.try-checked', { hasText: '3 of 3 checks passed' }).waitFor();
  const came = drawer.getByRole('list', { name: 'What the checks came to' });
  await came.locator('li.try-good').nth(2).waitFor();
  expect('three passed and none failed', (await came.locator('li.try-good').count()) === 3 && (await came.locator('li.try-bad').count()) === 0);
  expect('each check as it is written', (await came.locator('li').nth(1).innerText()).includes('$.version exists'));
  await page.screenshot({ path: `${out}/checkedrequests-2-passed.png` });

  // Changed to ask for a 404, and sent again: the newest says one of two passed, and why the other failed.
  await checks.fill('status is 404\n$.version exists');
  await drawer.getByRole('button', { name: 'Save changes', exact: true }).click();
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  await page.waitForFunction(() => document.querySelectorAll('.drawer[data-rest] .try-kept-line').length === 2);
  const newest = kept.first().locator('.try-checked');
  await newest.filter({ hasText: '1 of 2 checks passed' }).waitFor();
  expect('the newest said as failing', (await newest.getAttribute('class')).includes('try-bad'));
  const failedOne = came.locator('li.try-bad');
  await failedOne.waitFor();
  const failedSaid = await failedOne.innerText();
  expect(`the failed check with what was found, got ${failedSaid}`, failedSaid.includes('Failed') && failedSaid.includes('status is 404') && failedSaid.includes('it was 200'));
  // Nothing of what the checks came to leaves the drawer's width: what they say, nor a kept line saying it.
  const drawerBox = await drawer.boundingBox();
  const lines = drawer.locator('.try-kept-line, .try-kept-line > *, .try-kept-line .try-again > *, .try-checks li');
  for (const box of await lines.evaluateAll((all) => all.map((one) => one.getBoundingClientRect().toJSON()))) {
    expect(`a check's line inside the drawer, got ${JSON.stringify(box)}`, box.left >= drawerBox.x - 1 && box.right <= drawerBox.x + drawerBox.width + 1);
  }
  // And a kept line that goes on below takes the room it needs: none is drawn over the next.
  // Each line as far down as anything in it is drawn, which is what overlaps the next where the line does not grow.
  const keptBoxes = await kept.evaluateAll((all) =>
    all.map((one) => {
      const box = one.getBoundingClientRect();
      const bottom = Math.max(box.bottom, ...[...one.querySelectorAll('*')].map((inside) => inside.getBoundingClientRect().bottom));
      return { top: box.top, bottom };
    }),
  );
  for (let at = 1; at < keptBoxes.length; at++) expect(`kept lines apart, got ${JSON.stringify(keptBoxes)}`, keptBoxes[at - 1].bottom <= keptBoxes[at].top + 1);
  const lastKept = keptBoxes.at(-1);
  const firstCame = await came.locator('li').first().boundingBox();
  expect(`the checks below the kept lines, got ${JSON.stringify([lastKept, firstCame])}`, lastKept.bottom <= firstCame.y + 1);
  await came.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/checkedrequests-3-failed.png` });

  // The older answer, opened, shows what came of its own checks.
  await kept.nth(1).getByRole('button').click();
  await came.locator('li').nth(2).waitFor();
  expect('the older answer passed all three', (await came.locator('li.try-good').count()) === 3);

  // Opened again from the Saved section: the Checks box as saved.
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const folder = savedList.locator('.api-folder[data-folder="Smoke"]');
  await folder.getByRole('button', { name: 'Open Meta', exact: true }).click();
  await page.waitForFunction(() => document.querySelector('.drawer[data-rest]')?.textContent?.includes('Try Meta'));
  expect('the checks as saved', (await checks.inputValue()) === 'status is 404\n$.version exists');
  await page.screenshot({ path: `${out}/checkedrequests-4-opened.png` });

  expect(`nothing asked of anywhere but the factory, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/checkedrequests-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`checkedrequests: checks saved from Try, run on each answer and kept with it, pictures in ${out}`);
