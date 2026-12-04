// Resource groups listed in the side panel as their folders are arranged on the
// disk (`src/foldered.ts`): those put together in a folder of the
// factory's place for projects are under a line named after it.
//
//   DAEMON=../target/debug/factory node scripts/foldered.mjs [out-dir]
//
// Five projects: four made where the factory makes them, one taken up from
// a folder elsewhere on the disk (as a checkout is). Listed at the top, in
// the order they were made. Two are moved from a terminal into
// `black-friday` (`project move`), and a page that is never read again
// draws a black-friday line where the first of them stood, folded as
// everything of the panel starts; it is no project (no menu, no page), and
// pressed it unfolds with the two under it. Its fold is kept: the page
// read again has it open, and pressed again it folds. The panel's box
// finds a project in it by its own name (the folder held open), the folder
// by its name (as it was left), and a project by both; Escape leaves it
// folded. A third moved into a folder in it
// (`black-friday/older`) is a line in the line, unfolded by Expand all. One
// moved back out is at the top again, where it was made. The one taken up
// from elsewhere stays at the top throughout. At a phone's width the
// folder is drawn and folds by a tap, and nothing of the panel lies over
// anything else or scrolls sideways. The environment variables are those
// of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'foldered-data');
const home = join(out, 'foldered-home');
const elsewhere = join(out, 'foldered-checkout');

await mkdir(out, { recursive: true });
for (const dir of [data, home, elsewhere]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, elsewhere]) await mkdir(dir, { recursive: true });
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
  for (const name of ['Shop', 'Blackfriday', 'Cafe', 'Opus']) await cli('project', 'create', '--bare', name);
  await cli('project', 'create', '--bare', 'Checkout', '--path', elsewhere);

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
  const signedIn = async (how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    if (how.isMobile) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    await unfoldAll(page);
    // Expand all leaves the panel as it was: Resources is shown, as a person would to look at it.
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await (how.isMobile ? resources.tap() : resources.click());
    await resourcesOf(page).locator('[data-project="checkout"]').waitFor();
    return page;
  };
  /** What the Resource groups part draws, line by line: a project by its name, a folder of them as `name/`, each said with the folders it is in; read in the page. */
  const LINES = () => {
    const heading = [...document.querySelectorAll('nav[aria-label="Resources"] h3.nav-section')].find((one) => one.textContent.trim().startsWith('Resource groups'));
    const part = heading?.nextElementSibling;
    if (!part?.matches('.tree')) return [];
    const said = [];
    const walk = (box, within) => {
      for (const one of box.children) {
        if (one.matches('[data-folder]')) {
          const name = one.querySelector(':scope > .nav-row .nav-item .truncate').textContent.trim();
          said.push(`${[...within, name].join('/')}/`);
          const under = one.querySelector(':scope > .tree');
          if (under) walk(under, [...within, name]);
        } else if (one.matches('[data-project]')) {
          said.push([...within, one.querySelector(':scope > .nav-row .nav-item .truncate').textContent.trim()].join('/'));
        }
      }
    };
    walk(part, []);
    return said;
  };
  // What a terminal does comes a moment later; the page is never read again for it, and is waited on as it draws.
  const drawn = async (page, meant, what) => {
    const wanted = JSON.stringify(meant);
    const reached = await page
      .waitForFunction(`JSON.stringify((${LINES.toString()})()) === ${JSON.stringify(wanted)}`, undefined, { timeout: 15_000 })
      .then(() => true, () => false);
    if (!reached) expect(`${what}: ${wanted}, got ${JSON.stringify(await page.evaluate(LINES))}`, false);
  };
  const crowded = async (page, what) => {
    const wrong = await pageCrowded(page, 'nav[aria-label="Resources"]');
    expect(`${what}: nothing of the panel over anything else or past its sides, got ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`${what}: nothing to scroll sideways, got ${sideways}px`, sideways <= 0);
  };
  const folder = (page, path) => resourcesOf(page).locator(`[data-folder="${path}"]`);
  const line = (page, path) => folder(page, path).locator(':scope > .nav-row > button.nav-item');

  // ── As they were made: all at the top ──────────────────────────────────
  const page = await signedIn();
  await drawn(page, ['Shop', 'Blackfriday', 'Cafe', 'Opus', 'Checkout'], 'every project at the top, in the order made');
  // The factory makes projects in a folder of its data (`projects_folder` of the listing, which the API suite holds to it).
  const place = join(data, 'projects');
  const listed = (await cli('project', 'list')).stdout;
  expect(`a project made by the factory to be in ${place}, got ${listed}`, listed.includes(join(place, 'shop')));

  // ── Two moved into one folder, from a terminal ─────────────────────────
  for (const id of ['blackfriday', 'opus']) await cli('project', 'move', id, join(place, 'black-friday', id));
  // It stands where the first of them stood, folded as everything of the panel starts.
  await drawn(page, ['Shop', 'black-friday/', 'Cafe', 'Checkout'], 'black-friday where Blackfriday stood, folded');
  expect('the folder line to be no project: no menu on it', (await folder(page, 'black-friday').locator(':scope > .nav-row > :not(.nav-twist, .nav-item)').count()) === 0);
  expect('the folder line to say where it is', (await line(page, 'black-friday').getAttribute('title')) === join(place, 'black-friday'));
  const tabs = await page.locator('.tab').count();
  await line(page, 'black-friday').click();
  await drawn(page, ['Shop', 'black-friday/', 'black-friday/Blackfriday', 'black-friday/Opus', 'Cafe', 'Checkout'], 'black-friday unfolded');
  expect('pressing the folder to open nothing', (await page.locator('.tab').count()) === tabs);
  // Its projects are as any: the name opens the project's page.
  await folder(page, 'black-friday').locator('[data-project="opus"] > .nav-row .nav-item').click();
  await page.locator('.view-head h1', { hasText: 'Opus' }).waitFor();
  await page.mouse.move(900, 500);
  await page.screenshot({ path: `${out}/foldered-1-open.png` });
  await resourcesOf(page).screenshot({ path: `${out}/foldered-1-panel.png` });

  // ── Its fold is kept ───────────────────────────────────────────────────
  await page.reload();
  await resourcesOf(page).locator('[data-project="checkout"]').waitFor();
  await drawn(page, ['Shop', 'black-friday/', 'black-friday/Blackfriday', 'black-friday/Opus', 'Cafe', 'Checkout'], 'black-friday still unfolded once read again');
  await line(page, 'black-friday').click();
  await drawn(page, ['Shop', 'black-friday/', 'Cafe', 'Checkout'], 'black-friday folded again');

  // ── Found by the panel's box ───────────────────────────────────────────
  const box = resourcesOf(page).locator('.panel-seek input');
  await box.fill('opus');
  await drawn(page, ['black-friday/', 'black-friday/Opus'], 'Opus found in black-friday, the folder held open');
  expect('a folder held open to say so', (await line(page, 'black-friday').getAttribute('aria-disabled')) === 'true');
  // Found by its own name it is shown as it was left, folded, as a project found by its name is.
  await box.fill('black-friday');
  await drawn(page, ['black-friday/'], 'the folder found by its name, as it was left');
  await box.fill('black-friday blackfriday');
  await drawn(page, ['black-friday/', 'black-friday/Blackfriday'], 'a project found by its name and its folder\'s');
  await box.press('Escape');
  await drawn(page, ['Shop', 'black-friday/', 'Cafe', 'Checkout'], 'the folds as they were once the box is emptied');

  // ── A folder in the folder, and Expand all ─────────────────────────────
  await cli('project', 'move', 'cafe', join(place, 'black-friday', 'older', 'cafe'));
  await drawn(page, ['Shop', 'black-friday/', 'Checkout'], 'Cafe gone into black-friday');
  await unfoldAll(page);
  await drawn(page, ['Shop', 'black-friday/', 'black-friday/Blackfriday', 'black-friday/older/', 'black-friday/older/Cafe', 'black-friday/Opus', 'Checkout'], 'Expand all unfolding black-friday and older in it');
  await page.screenshot({ path: `${out}/foldered-2-nested.png` });

  // ── One moved back out ─────────────────────────────────────────────────
  await cli('project', 'move', 'opus', join(place, 'opus'));
  await drawn(page, ['Shop', 'black-friday/', 'black-friday/Blackfriday', 'black-friday/older/', 'black-friday/older/Cafe', 'Opus', 'Checkout'], 'Opus at the top again, where it was made');
  for (const width of [1280, 1000, 800]) {
    await page.setViewportSize({ width, height: 860 });
    await crowded(page, `the side panel at ${width} wide`);
  }

  // ── At a phone's width ─────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await drawn(phone, ['Shop', 'black-friday/', 'black-friday/Blackfriday', 'black-friday/older/', 'black-friday/older/Cafe', 'Opus', 'Checkout'], 'the folders on a phone, Expand all having unfolded them');
  await crowded(phone, "the side panel at a phone's width");
  const box390 = await line(phone, 'black-friday').boundingBox();
  expect(`the folder's line finger-sized, got ${box390?.height}`, (box390?.height ?? 0) >= 36);
  await phone.screenshot({ path: `${out}/foldered-3-phone.png` });
  await line(phone, 'black-friday').tap();
  await drawn(phone, ['Shop', 'black-friday/', 'Opus', 'Checkout'], 'black-friday folded by a tap');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, elsewhere]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
