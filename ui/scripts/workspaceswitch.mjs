// Switching the workspace switches what is shown (card 1136; the owner, 2026-12-08: viewing #general of one workspace
// and switching to another left #general showing beside the other's channels, and that one's channel then opened with
// no messages).
//
//   DAEMON=../target/debug/factory node scripts/workspaceswitch.mjs [out-dir]
//
// In a browser, where one thing shows at a time (`src/inplace.ts`). Ada's workspace has its own channel, general, and
// LifeOS has its own, lane-test, and its project's, lifeos, each with something said in it. Ada opens general from the
// side panel and switches to LifeOS at its foot: what shows is LifeOS's start page, not general, and the address says
// so. She opens lifeos from the panel and its messages are there. Switched back to her workspace, general shows again
// with its messages, its last place; switched to LifeOS again, lifeos shows with its messages, and both hold once the page
// is read again. And a channel's list never stands empty under its head: lane-test, its reading held, says it is being
// read, and refused, says so with Try again, which reads it. The panel put on Ada's workspace by asking for the activity of
// her project Shop from its page shows the activity, Back going to that page and not to general. Pictures at 1280 and 390 wide are `workspaceswitch-*.png`.
// The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `workspaceswitch-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failure = null;
let browser = null;
// The page as it stood when something was not as meant, for whoever reads why.
let shownPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('post', 'general', 'the quince ledger');
  await cli('post', 'general', 'the plum order is in');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('workspace', 'create', 'LifeOS');
  await cli('project', 'create', '--bare', 'LifeOS', '--workspace', 'lifeos');
  await cli('channel', 'create', 'lane-test', '--workspace', 'lifeos');
  await cli('channel', 'create', 'lifeos', '--project', 'lifeos');
  await cli('post', 'lane-test', 'a lane is tested');
  await cli('post', 'lifeos', 'the morning list');
  await cli('post', 'lifeos', 'water the fern');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  shownPage = page;
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** What shows beside the panel: its tab's key, the address and what its messages say, if it is a channel. */
  const shown = () => {
    const view = document.querySelector('.view:not([data-away])');
    const said = [...(view?.querySelectorAll('.messages [data-id]') ?? [])].map((one) => one.textContent ?? '');
    return { tab: view?.getAttribute('data-tab') ?? null, at: location.pathname, said };
  };
  /** Waits, a frame at a time, for `test` in the page to be true; says `what`, and what shows, where it never is. */
  const until = async (what, test, arg) => {
    try {
      await page.waitForFunction(test, arg, { timeout: 15_000, polling: 'raf' });
    } catch (err) {
      throw new Error(`expected ${what} (${err.message.split('\n')[0]}), showing ${JSON.stringify(await page.evaluate(shown))}`);
    }
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await sideAtRest(page).waitFor();
  expect('the page to be a browser\'s, told nothing of the window', await page.evaluate(() => window.desktop === undefined));
  const ids = await page.evaluate(async () => {
    const asked = await fetch('/api/channels', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } });
    return Object.fromEntries((await asked.json()).channels.map((one) => [one.name, one.id]));
  });

  const panel = page.getByRole('navigation', { name: 'Channels' });
  const menu = page.getByRole('menu', { name: 'Workspace', exact: true });
  /** What shows is `tab`, at address `at`, and where `has` is said, each of those among its messages. */
  const showing = (what, tab, at, has = []) =>
    until(
      what,
      ([tab, at, has]) => {
        const view = document.querySelector('.view:not([data-away])');
        const said = [...(view?.querySelectorAll('.messages [data-id]') ?? [])].map((one) => one.textContent ?? '');
        return view?.getAttribute('data-tab') === tab && location.pathname === at && has.every((one) => said.some((line) => line.includes(one)));
      },
      [tab, at, has],
    );
  /** The panel's foot says workspace `name`, and it lists channel `has` and not `not`. */
  const panelOf = (name, has, not) =>
    until(
      `the side panel of ${name}, listing ${has} and not ${not}`,
      ([name, has, not]) => {
        const nav = document.querySelector('nav[aria-label="Channels"]');
        const names = [...(nav?.querySelectorAll('.nav-item') ?? [])].map((one) => one.textContent?.replace(/\W/g, '') ?? '');
        return nav?.querySelector('.space-foot .space-said strong')?.textContent === name && names.includes(has) && !names.includes(not);
      },
      [name, has.replace(/\W/g, ''), not.replace(/\W/g, '')],
    );
  const toSpace = async (name) => {
    await panel.locator('.space-foot .space-pick').click();
    await menu.waitFor();
    await menu.getByRole('menuitemradio', { name: new RegExp(`^${name}(:|$)`) }).click();
    await menu.waitFor({ state: 'detached' });
  };
  const open = (name) => panel.getByRole('button', { name: new RegExp(`^\\W*${name}$`) }).click();
  /** Pictures of what shows now, at 1280 and at a phone's 390, where the side panel is away while something shows. */
  const pictured = async (name) => {
    await page.mouse.move(900, 600);
    await page.screenshot({ path: `${out}/workspaceswitch-${name}-1280.png` });
    await page.setViewportSize({ width: 390, height: 844 });
    const expand = page.locator('.placebar').getByRole('button', { name: 'Expand the side panel', exact: true });
    // The panel, which a phone lays over the page, goes as the page comes to be that narrow: pictured once it has gone.
    await expand.waitFor();
    await sideSettled(page);
    await page.screenshot({ path: `${out}/workspaceswitch-${name}-390.png` });
    await page.setViewportSize({ width: 1280, height: 860 });
    // Wider than a phone no bar is over the page (card 1255): the panel is brought back by its key, as it was folded.
    await page.locator('.placebar').waitFor({ state: 'detached' });
    if ((await page.locator('.shell.side-closed').count()) > 0) await page.keyboard.press('Control+Backslash');
    await sideAtRest(page).waitFor();
  };

  // ---- general, of Ada's workspace, opened from the panel, with what was said there
  await unfoldChannels(page);
  await panelOf("Ada's workspace", 'general', 'lane-test');
  await open('general');
  await showing('general showing, with what was said in it', `channel:${ids.general}`, `/channels/${ids.general}`, ['the quince ledger', 'the plum order is in']);
  await pictured('1-general');

  // ---- switched to LifeOS: its channels listed, and its own place shown, which is its start, never general
  await toSpace('LifeOS');
  await unfoldChannels(page);
  await panelOf('LifeOS', 'lifeos', 'general');
  await page.mouse.move(900, 600);
  await page.screenshot({ path: `${out}/workspaceswitch-2-switched-1280.png` });
  await showing("LifeOS's start showing, not general", 'home', '/');
  await pictured('2-switched');

  // ---- lifeos opened from the panel, with what was said in it
  await open('lifeos');
  await showing('lifeos showing, with what was said in it', `channel:${ids.lifeos}`, `/channels/${ids.lifeos}`, ['the morning list', 'water the fern']);
  await pictured('3-lifeos');

  // ---- back to Ada's workspace: general, where she was there, with its messages
  await toSpace("Ada's workspace");
  await panelOf("Ada's workspace", 'general', 'lifeos');
  await showing("general again, Ada's workspace's last place, with its messages", `channel:${ids.general}`, `/channels/${ids.general}`, ['the quince ledger', 'the plum order is in']);
  await pictured('4-back');

  // ---- and to LifeOS again: lifeos, with its messages
  await toSpace('LifeOS');
  await panelOf('LifeOS', 'lifeos', 'general');
  await showing("lifeos again, LifeOS's last place, with its messages", `channel:${ids.lifeos}`, `/channels/${ids.lifeos}`, ['the morning list', 'water the fern']);

  // ---- the page read again: the panel and what shows are LifeOS's still
  await page.reload();
  await sideAtRest(page).waitFor();
  await showing('lifeos after the page is read again', `channel:${ids.lifeos}`, `/channels/${ids.lifeos}`, ['the morning list', 'water the fern']);
  await toSpace("Ada's workspace");
  await showing("general once the page was read again, Ada's workspace's last place still", `channel:${ids.general}`, `/channels/${ids.general}`, ['the quince ledger']);

  // ---- a channel being read says so, and one that could not be read says so with the way to read it again, never a
  // list of nothing under its head (the owner's #lifeos, opened after the switch)
  let release = () => {};
  const answered = new Promise((done) => (release = done));
  let refused = false;
  await page.route(`**/api/channels/${ids['lane-test']}/messages*`, async (route) => {
    if (refused) return route.continue();
    refused = true;
    await answered;
    await route.fulfill({ status: 500, json: { error: { kind: 'error', message: 'The daemon could not read the channel.' } } });
  });
  await toSpace('LifeOS');
  await open('lane-test');
  const said = page.locator('.view:not([data-away]) .messages .empty');
  await said.filter({ hasText: 'Reading what was said here' }).waitFor();
  await pictured('5-reading');
  release();
  const failed = said.filter({ hasText: 'What was said here could not be read' });
  await failed.filter({ hasText: 'The daemon could not read the channel.' }).waitFor();
  await pictured('6-not-read');
  await failed.getByRole('button', { name: 'Try again', exact: true }).click();
  await showing('lane-test read again, with what was said in it', `channel:${ids['lane-test']}`, `/channels/${ids['lane-test']}`, ['a lane is tested']);
  expect('nothing said over the messages once they are read', (await said.count()) === 0);

  // ---- the panel put on another workspace by what is opened (the activity of a project of Ada's workspace, asked from its
  // page opened by its address while the panel is of LifeOS): what was asked for shows, not that workspace's last place
  await page.evaluate(() => (location.hash = '/project/shop'));
  await page.getByRole('heading', { name: 'Shop', level: 1 }).waitFor();
  await page.locator('.view-head .head-acts').getByRole('button', { name: 'More for this page', exact: true }).click();
  await page.locator('.row-menu').getByRole('menuitem', { name: 'Activity of Shop' }).click();
  await until(
    "the panel put on Ada's workspace, the activity asked for showing and not general",
    () => document.querySelector('.space-foot .space-said strong')?.textContent === "Ada's workspace" && document.querySelector('.view:not([data-away])')?.getAttribute('data-tab') === 'activity',
  );
  expect('one entry of the browser\'s history for the activity, and none for general between', !(await page.evaluate(() => location.pathname.startsWith('/channels/'))));
  await page.goBack();
  await showing('Back from the activity to the project\'s page it was asked from', 'project:shop', '/shop');

  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
  console.log('workspace switch: ok');
} catch (err) {
  failure = err;
  await shownPage?.screenshot({ path: `${out}/workspaceswitch-failed.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill();
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
