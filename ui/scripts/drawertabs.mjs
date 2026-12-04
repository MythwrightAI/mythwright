// A tab's drawer is there, at rest, the moment its tab is shown (card 856):
// it slides in only when somebody opens it (`drawerkept.ts`, the `.drawer-back`
// of `drawer.css`), and a drawer that goes with its tab as another is shown
// glides out over nothing (`shifting` in `drawerleaves.ts`).
//
//   DAEMON=../target/debug/factory node scripts/drawertabs.mjs [out-dir]
//
// Ada opens the API page and Try in its drawer, then the Members page's
// Agents tab and an agent's setup in the drawer there. Between the two tabs,
// and to Start (which has none), each tab is shown by pressing it; in the
// first frame drawn after, the drawer of the tab shown is in the place it
// rests in, moved by nothing, and no copy of the other
// glides anywhere. A drawer opened afresh still comes in. Run it with
// `SCHEME=light` too. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'drawertabs-data');
const home = join(out, 'drawertabs-home');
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
  await cli('agent', 'add', 'helper', '--template', 'helper', '--yes');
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
  page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });

  /**
   * Presses a tab and reads the first frame drawn after: the drawer's title, whether it is the one given back, its right
   * edge against the workbench's, what moves it, and how many copies of a drawer are gliding.
   */
  const shown = async (key) => {
    await page.locator(`.tab[data-key="${key}"]`).click();
    return page.evaluate(
      () =>
        new Promise((done) =>
          requestAnimationFrame(() => {
            const drawer = document.querySelector('.main > .drawer');
            const box = drawer?.getBoundingClientRect();
            done({
              // Its name, which a page's own drawer beside it says in no heading (the owner).
              title: drawer?.getAttribute('aria-label') ?? null,
              back: drawer?.classList.contains('drawer-back') ?? false,
              place: box ? [box.left, box.top, box.width].map(Math.round).join(' ') : null,
              moving: drawer ? drawer.getAnimations().filter((one) => one.playState === 'running').length : 0,
              transform: drawer ? getComputedStyle(drawer).transform : null,
              leaving: document.querySelectorAll('.drawer-leaving').length,
            });
          }),
        ),
    );
  };
  const at = () => page.locator('.tab[aria-selected="true"]').first().getAttribute('data-key');

  // ---- the API page and Try in its drawer, which comes in -------------------------------------------
  const start = await at();
  const button = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('API', { exact: true }).click();
  await page.getByRole('heading', { name: 'API', level: 1 }).waitFor();
  const api = await at();
  await page.getByLabel('Find a route').fill('GET /api/projects');
  await page.getByRole('button', { name: 'Try GET /api/projects', exact: true }).click();
  const coming = await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => done(document.querySelector('.main > .drawer')?.getAnimations().length ?? 0))));
  expect(`a drawer opened afresh to come in, got ${coming} animations`, coming > 0);
  await drawerAtRest(page).waitFor();

  // ---- the Members page and an agent's setup in its drawer --------------------------------------------
  await agentsPage(page, out);
  const members = await at();
  await openMenu(page, 'helper');
  await page.getByRole('menuitem', { name: 'Edit…', exact: true }).click();
  await drawerAtRest(page).locator('.agent-setup').waitFor();

  // ---- each tab shown again: its drawer there at once, at rest, nothing gliding -----------------------
  const cases = [
    [api, 'Try GET /api/projects'],
    [members, 'helper: setup'],
    [start, null],
    [api, 'Try GET /api/projects'],
    [start, null],
    [members, 'helper: setup'],
    [api, 'Try GET /api/projects'],
  ];
  for (const [key, title] of cases) {
    const first = await shown(key);
    const said = JSON.stringify(first);
    expect(`no copy of a drawer to glide as ${key} is shown, got ${said}`, first.leaving === 0);
    if (title === null) {
      expect(`no drawer over ${key}, got ${said}`, first.title === null);
      continue;
    }
    expect(`${title} to be there in the first frame ${key} is drawn, got ${said}`, first.title === title && first.back);
    // Where it rests, read once it says it is at rest: where it was in that first frame.
    await drawerAtRest(page).waitFor();
    const rests = await page.locator('.main > .drawer').evaluate((one) => {
      const box = one.getBoundingClientRect();
      return [box.left, box.top, box.width].map(Math.round).join(' ');
    });
    expect(`it to be in its place at once (${rests}), moved by nothing, got ${said}`, first.place === rests && first.moving === 0 && first.transform === 'none');
    if (key === api) await page.screenshot({ path: `${out}/drawertabs-1-given-back-${scheme}.png` });
  }
  // The tab showing pressed again puts its drawer away as somebody does: that one goes out the way it came.
  await page.locator(`.tab[data-key="${api}"]`).click();
  const goes = await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => done(document.querySelectorAll('.drawer-leaving').length))));
  expect(`the drawer put away by its own tab to go out, got ${goes}`, goes === 1 && (await page.locator('.main > .drawer').count()) === 0);
  console.log('drawertabs: a tab shown again has its drawer at rest at once, and nothing glides as tabs are shown');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/drawertabs-0-failed.png` }).catch(() => {});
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
