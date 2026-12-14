// The side panel's Factory › Extensions (card 1080): the extensions the
// workspace the panel is of uses, each by its title opening its page, then
// how many more are installed and not used here; the line's name shows the
// Extensions panel; it is drawn as a plug there and on the rail (card
// 1311), each extension under it as a package. And the board's Tools panel's Pipelines and their
// triggers opens Pipelines in the board's place, under a path back to it
// (card 1081).
//
//   DAEMON=../target/debug/factory node scripts/extensionsline.mjs [out-dir]
//
// Shop has an agent on the first agents' package the program offers;
// another package, of no agents, is installed and nothing of Shop's runs
// on it. Unfolded, Extensions lists the first, said to be used by Shop's
// agent, and "1 more installed, not used here"; the first pressed opens
// its page; Extensions pressed shows the Extensions panel. At 1280 and 390
// wide. No package is named here (the `providers` gate): both are read
// from what the program offers. The environment variables are those of
// walkthrough.mjs.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { openPart } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `extensionsline-${process.pid}`;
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
  const { offered } = JSON.parse((await cli('api', 'GET', '/api/packages')).stdout);
  const agents = offered.find((one) => one.agent);
  const other = offered.find((one) => !one.agent);
  if (!agents || !other) throw new Error(`expected the program to offer a package of agents and one of none, got ${offered.map((one) => one.name).join(', ')}`);
  await cli('package', 'add', agents.name);
  await cli('package', 'add', other.name);
  await cli('project', 'create', 'Shop');
  await cli('agent', 'add', 'shop-helper', '--project', 'shop', '--adapter', agents.name);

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
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    // On a phone the side panel starts put away, and is put away again by what is opened from it.
    const showResources = async () => {
      const opener = page.getByRole('button', { name: 'Expand the side panel', exact: true });
      const rail = page.locator('.rail');
      if (width < 500 && !(await rail.isVisible())) {
        await opener.waitFor();
        await opener.click();
      }
      await rail.waitFor();
      if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    };
    await showResources();
    await unfoldAll(page);
    await showResources();
    const panel = page.locator('nav.sidebar[aria-label="Resources"]');
    const line = (name) => panel.locator('.nav-item', { has: page.locator(`.truncate:text-is("${name}")`) }).first();
    await line(agents.title).waitFor();
    const listed = await panel.locator('.nav-item .truncate').allInnerTexts();
    const at = listed.indexOf('Extensions');
    expect(`Extensions among the Factory's lines, after Members, got ${listed.join(' | ')}`, at > listed.indexOf('Members') && listed.indexOf('Members') >= 0);
    expect(`the extensions this workspace uses under it, then how many more are installed, got ${listed.slice(at, at + 4).join(' | ')}`, listed[at + 1] === agents.title && listed[at + 2] === '1 more installed, not used here' && !listed.includes(other.title));
    expect(`the first said to be used by Shop's agent, got "${await line(agents.title).getAttribute('title')}"`, (await line(agents.title).getAttribute('title')).includes('shop-helper'));
    // Extensions is drawn as a plug, in the panel and on the rail (card 1311); each extension under it as a package.
    expect('the Extensions line drawn as a plug', (await line('Extensions').locator('svg[data-sign="plug"]').count()) === 1);
    expect('each extension under it drawn as a package', (await line(agents.title).locator('svg[data-sign="package"]').count()) === 1);
    expect('the rail\'s Extensions drawn as a plug', (await page.locator('.rail').getByRole('button', { name: 'Extensions', exact: true }).locator('svg[data-sign="plug"]').count()) === 1);
    await line('Extensions').scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/extensionsline-${width}-${scheme}.png` });
    await line(agents.title).click();
    await page.getByRole('heading', { name: agents.title }).first().waitFor();
    await showResources();
    await line('Extensions').locator('.truncate').click();
    await page.getByRole('navigation', { name: 'Extensions' }).waitFor();
    // Pipelines and their triggers, in the board's Automations, opens Pipelines in the board's place under a path back (card 1081).
    if (width >= 500) {
      await page.goto(`${url}/shop/board`);
      const automations = await openPart(page, 'Automations');
      await automations.getByText('Pipelines and their triggers', { exact: true }).click();
      const trail = page.locator('.view:not([data-away]) .sametab-trail');
      await trail.waitFor();
      const said = (await trail.innerText()).replace(/\s+/g, ' ');
      expect(`a path back to the board over Pipelines, got "${said}"`, /Board/.test(said) && /Pipelines/.test(said));
      await page.screenshot({ path: `${out}/extensionsline-pipelines-from-board-${scheme}.png` });
      await trail.locator('.sametab-crumb').first().click();
      await trail.waitFor({ state: 'detached' });
    }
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
