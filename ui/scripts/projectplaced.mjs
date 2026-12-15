// A project's place in the side panel as a setting of its own (card 1476,
// `src/foldered.ts`, `views/projectplaced.tsx`): under another project or
// in a group with a name, for everybody, wherever its folder is.
//
//   DAEMON=../target/debug/factory node scripts/projectplaced.mjs [out-dir]
//
// Five projects, two of them taken up from folders elsewhere on the disk
// (as checkouts are), all at the top. Arena's row dragged onto Research's
// is drawn in Research's line, and its folder has not moved. Replay put
// under Research from a terminal (`project place --under`) is drawn there
// too, after Arena, for a second reader who never read the page again. App
// put in a new group from its menu's Move to… (New group…) is under a line
// called Games, which says it is on no disk; Shop dragged onto that line is
// in it too. `--top` takes Arena to the top again. Research forgotten,
// Replay is at the top. In a workspace's own arrangement the same holds,
// and a project dragged out onto a folder of it goes there. Nothing of the panel lies over anything else or
// scrolls sideways. The environment variables are those of walkthrough.mjs.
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
const data = join(out, 'projectplaced-data');
const home = join(out, 'projectplaced-home');
const checkouts = join(out, 'projectplaced-checkouts');

await mkdir(out, { recursive: true });
for (const dir of [data, home, checkouts]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, join(checkouts, 'arena'), join(checkouts, 'replay')]) await mkdir(dir, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env: as(home),
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Research');
  await cli('project', 'create', '--bare', 'Arena', '--path', join(checkouts, 'arena'));
  await cli('project', 'create', '--bare', 'Replay', '--path', join(checkouts, 'replay'));
  await cli('project', 'create', '--bare', 'App');
  await cli('project', 'create', '--bare', 'Shop');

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
  const signedIn = async () => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await resourcesOf(page).locator('[data-project="shop"]').waitFor();
    return page;
  };
  /** What the Projects part draws, line by line: a project by its name, a group or folder as `name/`, each said with what it is in; read in the page. */
  const LINES = () => {
    const heading = [...document.querySelectorAll('nav[aria-label="Resources"] h3.nav-section')].find((one) => one.textContent.trim().startsWith('Projects'));
    const part = heading?.nextElementSibling;
    if (!part?.matches('.tree')) return [];
    const said = [];
    const walk = (box, within) => {
      for (const one of box.children) {
        const folder = one.matches('[data-folder]');
        if (!folder && !one.matches('[data-project]')) continue;
        const name = one.querySelector(':scope > .nav-row .nav-item .truncate').textContent.trim();
        said.push(`${[...within, name].join('/')}${folder ? '/' : ''}`);
        const under = one.querySelector(':scope > .tree');
        if (under) walk(under, [...within, name]);
      }
    };
    walk(part, []);
    return said;
  };
  // What a terminal or another reader does comes a moment later; the page is never read again for it, and is waited on as it draws.
  const drawn = async (page, meant, what) => {
    const wanted = JSON.stringify(meant);
    const reached = await page
      .waitForFunction(`JSON.stringify((${LINES.toString()})()) === ${JSON.stringify(wanted)}`, undefined, { timeout: 15_000 })
      .then(() => true, () => false);
    if (!reached) expect(`${what}: ${wanted}, got ${JSON.stringify(await page.evaluate(LINES))}`, false);
  };
  const row = (page, id) => resourcesOf(page).locator(`[data-project="${id}"] > .nav-row`).first();
  const pathOf = async (id) => JSON.parse((await cli('api', 'GET', `/api/projects/${id}`)).stdout).path;

  const page = await signedIn();
  const other = await signedIn();
  await drawn(page, ['Research', 'Arena', 'Replay', 'App', 'Shop'], 'every project at the top, in the order made');
  const arenaAt = await pathOf('arena');

  // ── Dragged onto another project ───────────────────────────────────────
  await row(page, 'arena').dragTo(row(page, 'research'));
  await unfoldAll(page);
  await drawn(page, ['Research', 'Research/Arena', 'Replay', 'App', 'Shop'], 'Arena in Research’s line once dragged onto it');
  expect('Arena’s folder where it was', (await pathOf('arena')) === arenaAt);

  // ── From a terminal, and for a reader who never read the page again ────
  await cli('project', 'place', 'replay', '--under', 'research');
  await drawn(page, ['Research', 'Research/Arena', 'Research/Replay', 'App', 'Shop'], 'Replay under Research from a terminal');
  await unfoldAll(other);
  await drawn(other, ['Research', 'Research/Arena', 'Research/Replay', 'App', 'Shop'], 'the same for a second reader');
  await page.mouse.move(900, 500);
  await resourcesOf(page).screenshot({ path: `${out}/projectplaced-1-under.png` });

  // ── A new group from Move to… ──────────────────────────────────────────
  await row(page, 'app').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Move to…' }).hover();
  await page.getByRole('menuitem', { name: 'New group…' }).click();
  await page.getByLabel('Name of the new group').fill('Games');
  await page.getByRole('button', { name: 'Create', exact: true }).click();
  await drawn(page, ['Research', 'Research/Arena', 'Research/Replay', 'Games/', 'Shop'], 'App in a group called Games, folded as a folder starts');
  const games = resourcesOf(page).locator('[data-group="Games"]');
  expect('the group to say it is on no disk', ((await games.locator(':scope > .nav-row > button.nav-item').getAttribute('title')) ?? '').includes('on no disk'));
  await games.locator(':scope > .nav-row > button.nav-item').click();
  await drawn(page, ['Research', 'Research/Arena', 'Research/Replay', 'Games/', 'Games/App', 'Shop'], 'the group unfolded');
  await row(page, 'shop').dragTo(games.locator(':scope > .nav-row'));
  await drawn(page, ['Research', 'Research/Arena', 'Research/Replay', 'Games/', 'Games/App', 'Games/Shop'], 'Shop in Games once dragged onto it');
  await page.screenshot({ path: `${out}/projectplaced-2-group.png` });

  // ── At the top again, and what was under a project forgotten ───────────
  await cli('project', 'place', 'arena', '--top');
  await drawn(page, ['Research', 'Research/Replay', 'Arena', 'Games/', 'Games/App', 'Games/Shop'], 'Arena at the top again, where it was made');
  await cli('project', 'forget', 'research');
  await drawn(page, ['Arena', 'Replay', 'Games/', 'Games/App', 'Games/Shop'], 'Replay at the top once Research is forgotten');

  // ── The same in a workspace's own arrangement ──────────────────────────
  const workspace = JSON.parse((await cli('workspace', 'list', '--json')).stdout).workspaces[0].id;
  await cli('api', 'POST', `/api/workspaces/${workspace}/tree`, '--body', JSON.stringify({ op: 'folder', name: 'Making', seen: ['project:arena', 'project:replay', 'project:app', 'project:shop'] }));
  const making = resourcesOf(page).locator('[data-tree-folder]');
  await making.waitFor();
  const under = resourcesOf(page).locator('[data-project="arena"] [data-project="replay"]');
  await row(page, 'replay').dragTo(row(page, 'arena'));
  await unfoldAll(page);
  await under.waitFor();
  expect('Replay drawn once, under Arena', (await resourcesOf(page).locator('[data-project="replay"]').count()) === 1);
  expect('the group drawn after what was arranged', (await resourcesOf(page).locator('[data-group="Games"] [data-project="shop"]').count()) === 1);
  // Let go of over its own row, it stays where it is.
  await under.locator(':scope > .nav-row').dragTo(under.locator(':scope > .nav-row'), { sourcePosition: { x: 40, y: 8 }, targetPosition: { x: 90, y: 12 } });
  expect('Replay still under Arena once let go of over itself', JSON.parse((await cli('api', 'GET', '/api/projects/replay')).stdout).under === 'arena');
  // Dragged out onto a folder of the arrangement, Replay goes there and Arena stays where it was.
  await under.locator(':scope > .nav-row').dragTo(making.locator(':scope > .nav-row'));
  await making.locator('.tree-folder-name').click();
  await making.locator('[data-project="replay"]').waitFor();
  expect('Replay no longer under Arena, and Arena not in the folder', (await under.count()) === 0 && (await making.locator('[data-project="arena"]').count()) === 0);
  for (const width of [1280, 900]) {
    await page.setViewportSize({ width, height: 860 });
    const wrong = await pageCrowded(page, 'nav[aria-label="Resources"]');
    expect(`at ${width} wide nothing of the panel over anything else, got ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`at ${width} wide nothing to scroll sideways, got ${sideways}px`, sideways <= 0);
  }

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, checkouts]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
