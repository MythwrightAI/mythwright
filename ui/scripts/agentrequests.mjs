// The Agent requests (card 1245): a tab of the Members page beside the agents, every ask of an agent as the factory's
// own table of them.
//
//   DAEMON=../target/debug/factory node scripts/agentrequests.mjs [out-dir]
//
// Ada owns the factory. Scout, on the built-in assistant, is named in a channel and answers; Ranger is stopped and
// named, and is not asked. The Members page's tabs are People, Agents, Agent requests and Bots; Agent requests is at
// its own address (`/#/members/requests`) and draws the factory's table of them: a row for each, Scout's answered and
// Ranger's not asked with why, read only (no New, no cell to change), with how long they are kept under it, changed
// there. Gathered by agent from its view's menu, each agent is a band. Nothing of the tab lies over anything else, at
// 1280 and at a phone's 390. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'agentrequests-data');
const home = join(out, 'agentrequests-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const rows = async () => JSON.parse((await cli('api', 'GET', '/api/collections/@/agent-requests/records')).stdout).records ?? [];

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('agent', 'add', 'scout', '--template', 'helper');
  await cli('agent', 'add', 'ranger', '--template', 'helper');
  await cli('agent', 'stop', 'ranger');
  await cli('channel', 'create', 'lobby');
  await cli('post', 'lobby', '@scout which linker is faster?');
  await cli('post', 'lobby', '@ranger are you there?');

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
  const shown = async (locator, what, state = 'visible') => {
    await locator.waitFor({ state, timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ── The tab, at its own address ─────────────────────────────────────────
  await page.goto(`${url}/#/members/requests`);
  const tabs = page.getByRole('tablist', { name: 'Members', exact: true });
  await shown(tabs, 'the Members page');
  const called = (await tabs.getByRole('tab').allInnerTexts()).map((one) => one.trim());
  expect(`the tabs to be People, Agents, Agent requests and Bots, got ${called.join(', ')}`, called.join() === 'People,Agents,Agent requests,Bots');
  expect('Agent requests chosen', (await tabs.getByRole('tab', { name: 'Agent requests', exact: true }).getAttribute('aria-selected')) === 'true');
  const panel = page.locator('.members-panel[data-members-tab="requests"]');
  // Both asks are rows, Scout's answered as the built-in assistant ends its turn: the page follows the table.
  const cell = (words) => panel.getByText(words, { exact: true }).first();
  await shown(cell('@scout which linker is faster?'), "Scout's ask a row");
  await shown(cell('@ranger are you there?'), "Ranger's ask a row");
  const kept = await rows();
  const of = (words) => kept.find((row) => row.data.words === words)?.data ?? {};
  expect(`Ranger's not asked, as it is stopped, got ${JSON.stringify(of('@ranger are you there?'))}`, of('@ranger are you there?').status === 'not-asked' && of('@ranger are you there?').why === 'it is stopped');
  await page.waitForFunction(() => [...document.querySelectorAll('.members-panel [role="row"], .members-panel tr')].some((row) => /which linker/.test(row.textContent) && /answered/i.test(row.textContent)));
  expect('no New offered: the rows are the factory\'s', (await panel.getByRole('button', { name: /^\+? ?New$/ }).count()) === 0);
  await shown(panel.locator('.agent-requests-kept'), 'how long they are kept, under the table');
  const crowded = await pageCrowded(page, '.members-panel');
  expect(`nothing of the tab over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/agentrequests-01-table${looked}.png` });

  // ── How long they are kept, changed in place ────────────────────────────
  const days = panel.getByLabel('Days the agent requests are kept');
  expect(`kept for 90 days at first, got ${await days.inputValue()}`, (await days.inputValue()) === '90');
  await days.fill('30');
  await panel.getByRole('button', { name: 'Save', exact: true }).click();
  await page.waitForFunction(() => document.querySelector('.agent-requests-kept button')?.disabled === true);
  const said = JSON.parse((await cli('api', 'GET', '/api/agents/requests/kept')).stdout);
  expect(`the factory to keep them 30 days, got ${JSON.stringify(said)}`, said.days === 30);

  // ── At a phone's width, as a phone opens it ───────────────────────────
  const phone = await browser.newContext({ viewport: { width: 390, height: 800 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const small = await phone.newPage();
  shownLast = small;
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(url);
  await small.getByLabel('Email').fill('ada@example.com');
  await small.getByLabel('Password').fill('correct horse');
  await small.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await small.getByRole('button', { name: 'Sign in', exact: true }).last().waitFor({ state: 'detached' });
  await small.goto(`${url}/#/members/requests`);
  // On a phone the side panel is put away as the page opens: what slides out is gone before anything is looked at.
  await sideSettled(small);
  const onPhone = small.locator('.members-panel[data-members-tab="requests"]');
  await shown(onPhone.getByText('@scout which linker is faster?', { exact: true }).first(), "Scout's ask at a phone's width");
  const narrow = await pageCrowded(small, '.members-panel');
  expect(`nothing of the tab over anything else at a phone's width: ${narrow.join('; ')}`, narrow.length === 0);
  await small.screenshot({ path: `${out}/agentrequests-02-phone${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/agentrequests-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`agentrequests: all good; pictures in ${out}`);
