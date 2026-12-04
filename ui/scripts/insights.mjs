// A project's Insights, chosen as it is set up or added later from its New…,
// and its one-screen guide to adding a table its own scripts fill (card 864:
// `views/insights.tsx`, `insights.ts`, `std/insights`).
//
//   DAEMON=../target/debug/factory node scripts/insights.mjs [out-dir]
//
// Shop is made with Insights (`--with insights`), Mill without. The New
// project dialog offers Insights among what a project starts with, not
// ticked. Shop's side panel has an Insights line, Mill's none, and no table
// of either is filled. The line opens the guide: what an insight table is in
// a few plain lines, a link to the full guide, and four steps, the whole of
// it on one screen at a desk's width. Build times is used: its pipeline set;
// the key made, shown once, holding its topic alone; the line to copy saying
// that key, `emit build.ran` and what a build says. That line run from the
// terminal brings the first row in, and the table opens with it. Mill's New…
// offers Insights, which puts its line there and opens its guide; its New…
// then offers it no more. At a phone's width nothing lies over anything else
// or scrolls sideways. The environment variables are those of walkthrough.mjs.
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
const own = `insights-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'board', '--without', 'docs', '--with', 'insights');
  await cli('project', 'create', 'Mill', '--bare');
  const tables = async (project) => JSON.parse((await run(binary, ['record', 'list', project, 'fills', '--json', '--url', url], { cwd: repo, env }).catch(() => ({ stdout: '[]' }))).stdout);
  const meta = await (await fetch(`${url}/api/meta`)).json();

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const until = async (page, test, arg, what) => {
    await page.waitForFunction(test, arg, { timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (how, to = url) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const laid = async (page, what) => {
    const wrong = await pageCrowded(page, '.insights-page');
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const project = (page, name) => resourcesOf(page).locator('[data-project]', { has: page.locator('.nav-item', { hasText: new RegExp(`^${name}$`) }) }).first();

  // ── Offered as a project is made, not ticked ───────────────────────────
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } });
  await desk.locator('.rail').waitFor();
  const resources = desk.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(desk);
  expect('nothing of Insights filled as Shop was made', (await tables('shop')).length === 0);
  await desk.locator('.sidebar').getByRole('button', { name: /^New resource group/ }).first().click();
  const offeredSwitch = desk.locator('.scrim .modal').getByRole('switch', { name: 'Insights', exact: true });
  await offeredSwitch.waitFor();
  expect('Insights offered as a project is made, not on', !(await offeredSwitch.isChecked()));
  await desk.keyboard.press('Escape');
  await desk.locator('.scrim .modal').waitFor({ state: 'detached' });

  // ── Shop's line, Mill's none ───────────────────────────────────────────
  const shopLine = resourcesOf(desk).getByRole('button', { name: 'Insights', exact: true });
  await shopLine.first().waitFor();
  expect('one Insights line, Shop\'s', (await shopLine.count()) === 1);
  await shopLine.click();
  const guide = desk.locator('.insights-page');
  await guide.getByRole('heading', { name: 'Shop insights' }).waitFor();
  expect('what an insight table is, in plain words', (await guide.locator('.insights-lead').innerText()).includes('keeps a row for each thing your own scripts say happened'));
  const fits = await desk.evaluate(() => {
    const page = document.querySelector('.insights-page');
    const body = page.querySelector('.insights-body');
    return { bottom: body.getBoundingClientRect().bottom - body.scrollTop + body.scrollHeight - body.clientHeight, window: window.innerHeight };
  });
  expect(`the guide on one screen, ${JSON.stringify(fits)}`, fits.bottom <= fits.window);
  const starts = await guide.locator('.insights-start strong').allInnerTexts();
  expect(`four starting points, got ${starts}`, starts.join(',') === 'Build times,Deployments,Merge trains,Blank');
  await desk.screenshot({ path: `${out}/insights-1-guide-${scheme}.png` });

  // ── Build times: the pipeline, the key, the line ───────────────────────
  await guide.getByRole('button', { name: 'Use it', exact: true }).click();
  await guide.locator('.insights-done').waitFor();
  await guide.getByRole('button', { name: 'Make the key', exact: true }).click();
  const token = (await guide.locator('.insights-token').innerText()).trim();
  expect(`a key shown, got ${token}`, token.length > 10);
  const line = (await guide.locator('.insights-line').innerText()).trim();
  const wanted = `${meta.token_var}=${token} ${meta.cli} emit build.ran --data '`;
  expect(`the line to say the key and the topic, got ${line}`, line.startsWith(wanted) && line.endsWith(' --from build.sh'));
  await desk.screenshot({ path: `${out}/insights-2-line-${scheme}.png` });
  // The line run: its data, with the key it says.
  const said = line.slice(wanted.length, line.lastIndexOf("' --from"));
  await run(binary, ['emit', 'build.ran', '--data', said, '--from', 'build.sh', '--url', url], { cwd: repo, env: { ...env, [meta.token_var]: token } });
  await guide.locator('.insights-seen', { hasText: 'Its first row is in.' }).waitFor();
  await guide.getByRole('button', { name: 'Open Build times', exact: true }).click();
  // The row the line said, once the table has read it.
  await desk.locator('table.grid tbody tr', { hasText: 'what happened' }).first().waitFor();
  // The key says that topic and nothing else.
  const other = await run(binary, ['emit', 'release.installed', 'title=x', '--url', url], { cwd: repo, env: { ...env, [meta.token_var]: token } }).then(() => null, (err) => err.stderr);
  expect(`the key refused another topic, got ${other}`, other !== null);
  await desk.screenshot({ path: `${out}/insights-3-row-${scheme}.png` });

  // ── Mill: added from its New…, offered no more after ───────────────────
  await project(desk, 'Mill').locator('.nav-item').first().hover();
  await resourcesOf(desk).getByRole('button', { name: 'More for Mill', exact: true }).click();
  const rowMenu = desk.locator('.row-menu:not(.row-beside)');
  await rowMenu.getByRole('menuitem', { name: 'New…', exact: true }).click();
  const beside = desk.locator('.row-menu.row-beside');
  await beside.getByRole('menuitem', { name: 'Insights', exact: true }).click();
  await desk.locator('.insights-page').getByRole('heading', { name: 'Mill insights' }).waitFor();
  await until(desk, () => document.querySelectorAll('nav.sidebar[aria-label="Resources"] .nav-item').length > 0 && [...document.querySelectorAll('nav.sidebar[aria-label="Resources"] .nav-item')].filter((one) => one.textContent.trim() === 'Insights').length === 2, null, 'Mill\'s Insights line beside Shop\'s');
  await desk.keyboard.press('Escape');
  await project(desk, 'Mill').locator('.nav-item').first().hover();
  await resourcesOf(desk).getByRole('button', { name: 'More for Mill', exact: true }).click();
  await rowMenu.getByRole('menuitem', { name: 'New…', exact: true }).click();
  await beside.waitFor();
  const offered = await beside.getByRole('menuitem').allInnerTexts();
  expect(`Insights offered no more where it is there, got ${offered}`, !offered.some((one) => one.trim() === 'Insights'));
  await desk.keyboard.press('Escape');

  // ── At a phone's width ─────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, `${url}/shop/insights`);
  await phone.locator('.insights-page .insights-steps').waitFor();
  await laid(phone, 'on a phone');
  await phone.screenshot({ path: `${out}/insights-4-phone-${scheme}.png`, fullPage: true });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/insights-failed-${nth}.png` }).catch(() => undefined);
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
console.log(`pictures are in ${out}`);
