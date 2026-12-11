// Settings list what is the current workspace's (card 1058, decision 0019: `views/credentials.tsx`, `spaced.ts`).
//
//   DAEMON=../target/debug/factory node scripts/spacedsettings.mjs [out-dir]
//
// Shop is in Ada's workspace and Mill in Nephilim's, each with a key for scripts made in its workspace, and a key that
// names no project. Settings › Credentials with the side panel of Ada's workspace lists Shop's key and not Mill's, and
// the key of no project under a small Factory heading; of Nephilim, Mill's and not Shop's, and the Factory one. A key
// made from Settings while the panel is of Nephilim is listed there and not in Ada's. Laid out with nothing over
// anything at a desk's width and a phone's, dark and light (`spacedsettings-*-<width>-<scheme>.png`). The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `spacedsettings-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const USUAL = "Ada's workspace";

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await cli('project', 'create', 'Mill', '--bare');
  await cli('workspace', 'create', 'Nephilim');
  await cli('workspace', 'put', 'nephilim', 'mill');
  const spaces = JSON.parse((await cli('api', 'GET', '/api/workspaces')).stdout).workspaces;
  const usual = spaces.find((one) => one.usual).id;
  const key = (name, workspace) => cli('api', 'POST', '/api/credentials', '--body', JSON.stringify({ name, scopes: ['board:read'], ...(workspace ? { workspace } : {}) }));
  await key('shop-ci', usual);
  await key('mill-ci', 'nephilim');
  await key('anywhere');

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
  const signedIn = async (how, scheme) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    return page;
  };
  /** Settings › Credentials, read once it has listed: this workspace's names, and the Factory's. */
  const credentials = async (page, of) => {
    await page.goto(`${url}/settings/credentials`);
    const panel = page.locator(`.credentials-panel[data-workspace="${of}"]`);
    await panel.locator('tr[data-credential="anywhere"]').waitFor();
    return panel.evaluate((box) => {
      const heading = box.querySelector('.settings-factory');
      const rows = [...box.querySelectorAll('tr[data-credential]')];
      const after = (row) => heading && heading.compareDocumentPosition(row) & Node.DOCUMENT_POSITION_FOLLOWING;
      return {
        ours: rows.filter((row) => !after(row)).map((row) => row.dataset.credential),
        factory: rows.filter((row) => after(row)).map((row) => row.dataset.credential),
      };
    });
  };
  const toSpace = async (page, name) => {
    const button = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
    const resources = page.getByRole('navigation', { name: 'Resources' });
    await resources.waitFor();
    await unfoldAll(page);
    await resources.locator('.space-foot .space-pick').click();
    const menu = page.getByRole('menu', { name: 'Workspace', exact: true });
    await menu.getByRole('menuitemradio', { name: new RegExp(`^${name}(:|$)`) }).click();
    await menu.waitFor({ state: 'detached' });
    await page.waitForFunction((want) => document.querySelector('.space-foot .space-said strong')?.textContent === want, name);
  };
  const laid = async (page, what) => {
    const wrong = await pageCrowded(page, '.credentials-panel');
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };

  // ── Ada's workspace: Shop's key, the Factory's, not Mill's ────────────
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'dark');
  let seen = await credentials(desk, usual);
  expect(`Shop's key alone of the workspace's, got ${JSON.stringify(seen)}`, seen.ours.includes('shop-ci') && !seen.ours.includes('mill-ci') && !seen.factory.includes('mill-ci'));
  expect(`the key of no project under Factory, got ${JSON.stringify(seen)}`, seen.factory.includes('anywhere') && !seen.ours.includes('anywhere'));
  await laid(desk, `in ${USUAL}`);
  await desk.screenshot({ path: `${out}/spacedsettings-1-ada-1280-dark.png` });

  // ── Nephilim: Mill's key, the Factory's, not Shop's; a key made here stays here ──
  await toSpace(desk, 'Nephilim');
  seen = await credentials(desk, 'nephilim');
  expect(`Mill's key alone of the workspace's, got ${JSON.stringify(seen)}`, seen.ours.includes('mill-ci') && !seen.ours.includes('shop-ci') && !seen.factory.includes('shop-ci'));
  expect(`the key of no project under Factory there too, got ${JSON.stringify(seen)}`, seen.factory.includes('anywhere'));
  await desk.locator('.credentials-panel').getByRole('button', { name: 'Make a key for scripts', exact: true }).click();
  await desk.locator('.credentials-panel tr[data-credential="script"]').waitFor();
  seen = await credentials(desk, 'nephilim');
  expect(`the key made here listed here, got ${JSON.stringify(seen)}`, seen.ours.includes('script'));
  await desk.screenshot({ path: `${out}/spacedsettings-2-nephilim-1280-dark.png` });
  await toSpace(desk, USUAL);
  seen = await credentials(desk, usual);
  expect(`the key made in Nephilim not listed in ${USUAL}, got ${JSON.stringify(seen)}`, !seen.ours.includes('script') && !seen.factory.includes('script'));

  // ── Laid out at a desk's width and a phone's, dark and light ──────────
  const ways = [
    [{ viewport: { width: 1280, height: 860 } }, 1280, 'light'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'dark'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'light'],
  ];
  for (const [how, width, scheme] of ways) {
    const page = await signedIn(how, scheme);
    seen = await credentials(page, usual);
    expect(`at ${width} wide, ${scheme}, Shop's key and not Mill's, got ${JSON.stringify(seen)}`, seen.ours.includes('shop-ci') && !seen.ours.includes('mill-ci'));
    await laid(page, `at ${width} wide, ${scheme}`);
    await page.screenshot({ path: `${out}/spacedsettings-1-ada-${width}-${scheme}.png`, fullPage: true });
  }

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/spacedsettings-failed-${nth}.png` }).catch(() => undefined);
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
