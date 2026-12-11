// Create extension (card 1123): the Extensions panel's + and the menu of
// Factory › Extensions in the side panel each open it, a dialog of two
// ways: From a file, and With an agent. With an agent, the extension to be
// named and an agent of the factory that is running chosen, opens a channel
// named for it, with whoever asked, the agent and the conductor; as it
// opens, the conductor says there how an extension is made, with a link to
// the guide, which pressed opens the guide's page; and then tells the agent,
// by its name, what the channel is for.
//
//   DAEMON=../target/debug/factory node scripts/extensionmade.mjs [out-dir]
//
// The agent runs on the built-in assistant, so no program of anybody's is
// started. At 1280 and 390 wide. The environment variables are those of
// walkthrough.mjs.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `extensionmade-${process.pid}`;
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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('agent', 'add', 'helper', '--channel', 'general');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  for (const [width, height] of [
    [1280, 860],
    [390, 844],
  ]) {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, ...(width < 500 ? { hasTouch: true, isMobile: true } : {}) });
    const page = await context.newPage();
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    // On a phone the side panel starts put away, and is put away again by what is opened from it.
    const showPanel = async (name) => {
      const opener = page.getByRole('button', { name: 'Expand the side panel', exact: true });
      const rail = page.locator('.rail');
      if (width < 500 && !(await rail.isVisible())) {
        await opener.waitFor();
        await opener.click();
      }
      await rail.waitFor();
      const button = rail.getByRole('button', { name, exact: true });
      if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
    };
    const dialog = page.locator('.modal.ext-create, .ext-create').first();

    // The menu of Factory › Extensions offers it.
    await showPanel('Resources');
    await unfoldAll(page);
    await showPanel('Resources');
    const panel = page.locator('nav.sidebar[aria-label="Resources"]');
    const line = panel.locator('.nav-row', { has: page.locator('.nav-item .truncate:text-is("Extensions")') }).first();
    await line.scrollIntoViewIfNeeded();
    await line.hover();
    await line.locator('.row-more').click();
    await page.getByRole('menu').getByRole('menuitem', { name: 'Create extension…' }).click();
    await dialog.waitFor();
    await page.keyboard.press('Escape');
    await dialog.waitFor({ state: 'detached' });

    // And the Extensions panel's +: a dialog of two ways.
    await showPanel('Extensions');
    await page.getByRole('navigation', { name: 'Extensions' }).getByRole('button', { name: 'Create extension', exact: true }).click();
    await dialog.waitFor();
    const ways = await dialog.locator('.ext-way strong').allInnerTexts();
    expect(`two ways, From a file and With an agent, got ${ways.join(' | ')}`, ways.join('|') === 'From a file|With an agent');
    expect('From a file open to whoever may install', await dialog.locator('.ext-way[data-way="file"]').isEnabled());
    await page.screenshot({ path: `${out}/extensionmade-ways-${width}-${scheme}.png` });
    await dialog.locator('.ext-way[data-way="agent"]').click();
    await dialog.getByLabel('Extension name').fill(`tracker ${width}`);
    await dialog.getByLabel('Agent').selectOption('helper');
    await page.screenshot({ path: `${out}/extensionmade-agent-${width}-${scheme}.png` });
    await dialog.getByRole('button', { name: 'Open channel', exact: true }).click();
    await dialog.waitFor({ state: 'detached' });

    // The channel opens, named for it, the conductor saying how, with the guide, and then telling the agent.
    const said = page.locator('.view:not([data-away])').getByText(`This channel is for making the extension tracker-${width}`, { exact: false }).first();
    await said.waitFor();
    const asked = page.locator('.view:not([data-away])').getByText('This channel is for helping Ada make a new extension package', { exact: false }).first();
    await asked.waitFor();
    const head = await page.locator('.view:not([data-away]) .view-head').first().innerText();
    expect(`the channel named for the extension, got "${head}"`, head.includes(`extension-tracker-${width}`));
    const guide = page.locator('.view:not([data-away]) a', { hasText: 'Extension packages' }).first();
    expect(`a link to the guide, got ${await guide.getAttribute('href')}`, (await guide.getAttribute('href')).endsWith('/about#docs/extensions'));
    await page.screenshot({ path: `${out}/extensionmade-channel-${width}-${scheme}.png` });
    await guide.click();
    // The guide, read in place on the page about the program: its steps, which the agent is told to follow.
    await page.locator('.about-page .about-read[data-reading="extensions"]').waitFor();
    await page.frameLocator('.about-page iframe.page-frame').getByRole('heading', { name: 'Making one, step by step' }).waitFor();
    await page.screenshot({ path: `${out}/extensionmade-guide-${width}-${scheme}.png` });
    expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
    await context.close();
  }
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
