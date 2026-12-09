// Which blueprints an agent's slot activates, set and seen where the
// agent is set up (card 1204, decision 0026):
//
// - one added by hand: its setup (Edit… on the Agents tab of Members)
//   says what it activates, a line each, what `usual` stands for here
//   with what each is for, `none`, and what it activates now; `none`
//   written and saved, the daemon holds it and the setup says it
//   activates nothing now;
// - one of a fleet's: its row says it (`activates`, under What they
//   activate), with the same words beside it;
// - its details beside a channel say what it activates.
//
//   DAEMON=../target/debug/factory node scripts/agentactivates.mjs [out-dir]
//
// Every agent here is the built-in assistant: no agent's program is
// started. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { pageCrowded } from './crowded.mjs';
import { DRAWER_AT_REST, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';
const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'agentactivates-data');
const home = join(out, 'agentactivates-home');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // A project with its fleet, whose worker's row says nothing of what it activates; one added by hand in a channel of it.
  await cli('project', 'create', 'Shop');
  await cli('channel', 'create', 'studio', '--project', 'shop');
  await cli('agent', 'add', 'helper', '--project', 'shop', '--channel', 'studio', '--template', 'helper', '--yes');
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
  const until = async (what, ask) => {
    let last;
    for (let tries = 0; tries < 300; tries += 1) {
      last = await ask();
      if (last === true) return;
      await new Promise((later) => setTimeout(later, 100));
    }
    throw new Error(`expected ${what}, and it is ${JSON.stringify(last)}`);
  };
  await until('the fleet to have its worker', async () => (await cli('agent', 'list')).stdout.includes('shop-worker-1') || (await cli('agent', 'list')).stdout);

  page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await agentsPage(page, out);
  const slotOf = async (name) => {
    const all = await page.evaluate(async () => (await fetch('/api/agents', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json());
    return all.agents.find((one) => one.name === name);
  };
  const drawer = page.locator(DRAWER_AT_REST);
  const edit = async (name, kind) => {
    await openMenu(page, name);
    await page.getByRole('menuitem', { name: 'Edit…', exact: true }).click();
    await drawer.locator(`.agent-setup[data-setup="${kind}"]`).waitFor();
  };
  const crowded = async (what) => {
    await drawer.locator('.activates-about').scrollIntoViewIfNeeded();
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing of ${what} over anything else, got ${JSON.stringify(wrong)}`, wrong.length === 0);
  };

  // ---- one added by hand: what it activates, explained, changed and held ------------------------------------------------------------
  await edit('helper', 'hand');
  await drawer.getByRole('heading', { name: 'What it activates', exact: true }).waitFor();
  const box = drawer.getByLabel('The blueprints it activates beyond the hard rules, a line each');
  expect(`the box to begin empty, the usual, got "${await box.inputValue()}"`, (await box.inputValue()) === '');
  const about = drawer.locator('.activates-about');
  const explained = await about.innerText();
  expect(`the usual spelled out with what each is for, got "${explained}"`, explained.includes('std/agent-reactions: Marks what an agent was asked with its own reactions') && explained.includes('none alone: nothing'));
  const now = drawer.locator('.activates-now');
  expect(`what it activates now, got "${await now.innerText()}"`, (await now.innerText()) === 'It activates std/agent-reactions, the usual now.');
  await crowded('the usual explained');
  await page.screenshot({ path: `${out}/agentactivates-1-usual-${scheme}.png` });
  await box.fill('none');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.locator('.setup-said').waitFor();
  await until('the daemon to hold that it activates nothing', async () => {
    const slot = await slotOf('helper');
    return (slot.activates.blueprints.length === 0 && slot.activates.running.length === 0) || slot.activates;
  });
  await until('its setup to say it activates nothing now', async () => (await now.innerText()) === 'It activates nothing now.' || (await now.innerText()));
  expect(`the box to say none, got "${await box.inputValue()}"`, (await box.inputValue()) === 'none');
  await page.screenshot({ path: `${out}/agentactivates-2-none-${scheme}.png` });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ---- one of a fleet's: its row says it -------------------------------------------------------------------------------------------
  await edit('shop-worker-1', 'row');
  await drawer.locator('.agent-setup .row-props .doc-prop[data-prop="activates"]').waitFor();
  const rowAbout = await drawer.locator('.activates-about').innerText();
  expect(`the row's setup to say what the usual is and what runs, got "${rowAbout}"`, rowAbout.includes('std/agent-reactions') && rowAbout.includes('It activates std/agent-reactions, the usual now.'));
  await crowded('a fleet agent');
  await page.screenshot({ path: `${out}/agentactivates-3-row-${scheme}.png` });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ---- its details beside a channel ------------------------------------------------------------------------------------------------
  const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfoldChannels(page);
  await page.locator('.nav').getByText('studio', { exact: true }).first().click();
  await page.getByRole('heading', { name: '# studio' }).waitFor();
  if ((await page.locator('.context').count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await toolsAtRest(page).waitFor();
  const tab = page.locator('.context').getByRole('tab', { name: /^Channel\b/ });
  if ((await tab.getAttribute('aria-selected')) !== 'true') await tab.click();
  await page.locator('.context').getByRole('region', { name: 'Members of this channel' }).locator('.context-member', { hasText: 'helper' }).click();
  const facts = page.locator('.context .agent-facts');
  await facts.waitFor();
  await toolsAtRest(page).waitFor();
  // The channel's part going as the agent's comes: read once neither is moving.
  await page.waitForFunction(() => document.querySelector('.context')?.getAnimations({ subtree: true }).length === 0);
  const crowdedTools = await pageCrowded(page, '.context');
  expect(`nothing of its details over anything else, got ${JSON.stringify(crowdedTools)}`, crowdedTools.length === 0);
  const said = await facts.locator('.agent-activates').innerText();
  expect(`its details to say it activates nothing, got "${said}"`, said === 'nothing');
  await page.screenshot({ path: `${out}/agentactivates-4-facts-${scheme}.png` });

  expect(`nothing thrown on the page, got ${problems.join(' | ')}`, problems.length === 0);
  await browser.close();
  console.log('agentactivates: what an agent activates is said, explained and changed in its setup, its row and its details');
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/agentactivates-0-failed.png` }).catch(() => {});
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
