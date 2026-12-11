// A folded branch's count in the Channels panel (card 1164; the owner, 2026-12-08, of the BigLeagues workspace: two
// projects' counts at the panel's right edge, a third's well left of them near its name, and in another colour): every
// branch's count stands in one column, its right edge where a channel row's count ends, whatever the name's length,
// and in one colour, which is the channel rows'.
//
//   DAEMON=../target/debug/factory node scripts/groupcounts.mjs [out-dir]
//
// Ada has three projects, BigLeagues-Marketing, BigLeagues-Services and BigLeagues (long names and a short one), a
// channel of her own, #lobby, and a group of her own, Later, with #later in it. Nell, a member, writes in each once the panel is
// shown, once naming Ada. The project branches and Later are folded, so each says how many wait in it; #lobby is in no branch and
// says its own. At 1280 wide, the panel dragged to 420, and at 390: each branch's count's right edge within 1 px of the others' and of #lobby's, and
// each count in #lobby's colour. Pictures are `groupcounts-<width>.png`. The environment variables are those of
// walkthrough.mjs; several may run at once.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `groupcounts-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const hers = join(out, `${own}-home-nell`);
const scheme = process.env.SCHEME ?? 'dark';
const PROJECTS = ['BigLeagues-Marketing', 'BigLeagues-Services', 'BigLeagues'];

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

/** Each count the panel shows, by the line it is on: its right edge and its colour. */
const counted = (page) =>
  page.evaluate(() => {
    const nav = document.querySelector('nav.sidebar[aria-label="Channels"]');
    return [...nav.querySelectorAll('.nav-item .count')].map((count) => {
      const item = count.closest('.nav-item');
      const box = count.getBoundingClientRect();
      return { line: item.querySelector('.truncate')?.textContent.trim() ?? '', branch: !item.closest('.grouped-channel, .tree'), right: box.right, colour: getComputedStyle(count).color, said: count.textContent };
    });
  });

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  for (const name of PROJECTS) await cli('project', 'create', '--bare', name);
  for (const name of PROJECTS) await cli('channel', 'create', name.toLowerCase(), '--project', name.toLowerCase());
  for (const name of ['lobby', 'later']) await cli('channel', 'create', name);
  const CHANNELS = [...PROJECTS.map((name) => name.toLowerCase()), 'lobby', 'later'];
  for (const channel of CHANNELS) await cli('channel', 'add', channel, 'Nell');
  // What waits unread is what was said since the page was read: Nell writes once Ada's panel is shown.
  const written = async () => {
    for (const channel of CHANNELS) await nell('post', channel, 'the', 'scores', 'are', 'in');
    // Once naming Ada: a branch whose channel names her is counted as the others are.
    await nell('post', 'bigleagues', '@ada', 'look', 'at', 'this', 'one');
  };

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
  // What the boxes miss at each width is gathered, so that a picture is taken at both before the check fails.
  const missed = [];
  for (const [width, height] of [
    [1280, 860],
    [390, 844],
  ]) {
    const phone = width < 500;
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, ...(phone ? { hasTouch: true, isMobile: true } : {}) });
    // On a wide window the panel is made wider, as a person may drag it: a name has the room to be whole then.
    if (!phone) await context.addInitScript(() => localStorage.setItem('client.side.width', '420'));
    const page = await context.newPage();
    last = page;
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    // On a phone the side panel starts put away.
    const opener = page.getByRole('button', { name: 'Expand the side panel', exact: true });
    if (phone) {
      await opener.waitFor();
      await opener.click();
    }
    const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    await rail.waitFor();
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    const panel = page.getByRole('navigation', { name: 'Channels' });
    await panel.waitFor();
    // Later, made from the panel's head, with #later put in it; every branch is folded as it starts.
    if (width === 1280) {
      await page.getByRole('button', { name: 'New group' }).click();
      await page.getByLabel('Name').fill('Later');
      await page.getByRole('button', { name: 'Create', exact: true }).click();
      await page.getByRole('dialog').waitFor({ state: 'detached' });
      const later = panel.locator('.grouped-channel', { has: page.getByRole('button', { name: '# later', exact: true }) });
      await later.hover();
      await page.getByRole('button', { name: 'More for #later' }).click();
      const menu = page.getByRole('menu');
      await menu.getByText('Later', { exact: true }).click();
      await menu.waitFor({ state: 'detached' });
    }
    // A group made here is unfolded at once; folded, it says how many wait in it, as a project's branch does.
    const fold = panel.getByRole('button', { name: 'Fold Later', exact: true });
    if ((await fold.count()) > 0) await fold.click();
    await written();
    // Every branch's count, and #lobby's.
    const wanted = [...PROJECTS, 'Later', 'lobby'];
    const until = Date.now() + 15000;
    let now = await counted(page);
    while (!wanted.every((line) => now.some((one) => one.line === line))) {
      if (Date.now() > until) throw new Error(`expected a count on each of ${wanted.join(', ')}, got ${JSON.stringify(now)}`);
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
      now = await counted(page);
    }
    // Pointed at nothing: a row's buttons are not over its count.
    await page.mouse.move(width - 1, height - 1);
    now = await counted(page);
    await page.screenshot({ path: `${out}/groupcounts-${width}.png` });
    const lobby = now.find((one) => one.line === 'lobby');
    const said = `at ${width}: ${JSON.stringify(now)}`;
    for (const one of now.filter((each) => wanted.includes(each.line) && each !== lobby)) {
      if (Math.abs(one.right - lobby.right) > 1) missed.push(`${one.line}'s count's right edge (${one.right.toFixed(1)}) within 1 px of #lobby's (${lobby.right.toFixed(1)}), ${said}`);
      if (one.colour !== lobby.colour) missed.push(`${one.line}'s count in #lobby's colour (${lobby.colour}), got ${one.colour}, ${said}`);
    }
    expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
    await context.close();
  }
  expect(missed.join('; and '), missed.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/groupcounts-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`groupcounts: all good; pictures in ${out}`);
