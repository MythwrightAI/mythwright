// One project's work stopped and started again from the client (decision
// 0048; `src/workstopped.ts`, `views/stopwork.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/stopwork.mjs [out-dir]
//
// Ada stops Shop's work from its line's menu in the side panel (Stop work):
// with nothing at work it is not asked about. Shop's board says at its head
// that its work is stopped and by whom, with Start beside it, and a card is
// still added there. The menu offers Start work in its place. Yard goes on,
// and says nothing. Start at the head has it go on, and the line is gone
// without the page being read again. Stopped from the command line for an
// hour it says until when. Nell, a member who may not stop it, reads that it
// is stopped and is offered neither line nor button. At 1280 and at 390, by
// the boxes. The environment variables are those of walkthrough.mjs;
// SCHEME=light for the light pictures.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'stopwork-data');
const home = join(out, 'stopwork-home');
const hers = join(out, 'stopwork-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env: as(home),
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  for (const name of ['Shop', 'Yard']) {
    await cli('project', 'create', '--bare', name);
    await cli('apply', 'std/board', '--project', name.toLowerCase());
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (email, width = 1280) => {
    const context = await browser.newContext({ viewport: { width, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(`${url}/shop/board`);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    return page;
  };
  const still = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running' || one.effect?.getComputedTiming().iterations === Infinity));
  const uncrowded = async (page, where) => {
    await still(page);
    const wrong = await pageCrowded(page, '.panes');
    expect(`nothing over anything at ${where}, got ${wrong.join('; ')}`, wrong.length === 0);
  };
  const stopped = (page) => page.locator('.work-stopped');
  const line = (page, id) => resourcesOf(page).locator(`[data-project="${id}"] > .nav-row .nav-item`);
  /** What a project's line offers in its menu, which is left open. */
  const offered = async (page, id) => {
    await line(page, id).click({ button: 'right' });
    await page.getByRole('menu').waitFor();
    return (await page.getByRole('menu').getByRole('menuitem').allInnerTexts()).map((one) => one.trim());
  };
  const shut = async (page) => {
    await page.keyboard.press('Escape');
    await page.getByRole('menu').waitFor({ state: 'detached' });
  };

  const page = await signedIn('ada@example.com');
  if ((await page.locator('.rail').getByRole('button', { name: 'Resources', exact: true }).getAttribute('aria-pressed')) !== 'true') await page.locator('.rail').getByRole('button', { name: 'Resources', exact: true }).click();
  await unfoldAll(page);
  await line(page, 'shop').waitFor();
  expect('nothing said of work that goes on', (await stopped(page).count()) === 0);

  // ── Stop work, on Shop's line ──
  const before = await offered(page, 'shop');
  expect(`Stop work on its menu, and no Start work, got ${before.join(', ')}`, before.includes('Stop work') && !before.includes('Start work'));
  await page.screenshot({ path: `${out}/stopwork-1-menu-${scheme}.png` });
  await page.getByRole('menuitem', { name: 'Stop work', exact: true }).click();
  await stopped(page).getByRole('button', { name: 'Start', exact: true }).waitFor();
  const said = (await stopped(page).locator('span').first().innerText()).trim();
  expect(`the page to say its work is stopped and by whom, got ${said}`, said === 'Its work is stopped, by Ada');
  await uncrowded(page, "Shop's page at 1280");
  await page.screenshot({ path: `${out}/stopwork-2-project-${scheme}.png` });
  const after = await offered(page, 'shop');
  expect(`Start work in its place, got ${after.join(', ')}`, after.includes('Start work') && !after.includes('Stop work'));
  await shut(page);
  const yard = await offered(page, 'yard');
  expect(`Yard to go on, got ${yard.join(', ')}`, yard.includes('Stop work'));
  await shut(page);

  // ── Its board says so too, and goes on ──
  await page.goto(`${url}/shop/board`);
  await stopped(page).waitFor();
  await cli('board', 'add', 'shop', 'Add a till');
  await page.getByText('Add a till', { exact: true }).waitFor();
  await uncrowded(page, "Shop's board at 1280");
  await page.screenshot({ path: `${out}/stopwork-3-board-${scheme}.png` });

  // ── Whoever may not stop it ──
  const member = await signedIn('nell@example.com');
  await stopped(member).waitFor();
  expect('no Start for Nell, who may not', (await stopped(member).getByRole('button').count()) === 0);

  // ── Start, at the head ──
  await stopped(page).getByRole('button', { name: 'Start', exact: true }).click();
  await stopped(page).waitFor({ state: 'detached' });
  await stopped(member).waitFor({ state: 'detached' });

  // ── For an hour, from the command line, at a phone's width ──
  const told = (await cli('work', 'stop', 'shop', '--for', '1h')).stdout;
  expect(`the command line to say it is stopped, got ${told}`, told.includes('is stopped'));
  const small = await signedIn('ada@example.com', 390);
  await stopped(small).waitFor();
  const until = (await stopped(small).locator('span').first().innerText()).trim();
  expect(`until when, got ${until}`, /^Its work is stopped until .+, by Ada$/.test(until));
  await uncrowded(small, "Shop's page at 390");
  await small.screenshot({ path: `${out}/stopwork-4-until-390-${scheme}.png` });
  await cli('work', 'start', 'shop');
  await stopped(small).waitFor({ state: 'detached' });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
