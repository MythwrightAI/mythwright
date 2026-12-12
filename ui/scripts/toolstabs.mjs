// The tabs a channel's Tools panel comes with have no × (card 1178), by element boxes and keys.
//
//   DAEMON=../target/debug/factory node scripts/toolstabs.mjs [out-dir]
//
// Ada's new factory is given its workspace, whose application project holds `channels/tools.toml`, the tabs every
// channel comes with (`shaped::tooled`). At 1280 and at a phone's 390 by touch, `general`'s Tools panel has Docs,
// Channel and Board, none with a close control: no × box inside the tab, Delete and Shift+F10 on it closing nothing
// and opening nothing. A page pinned with the + has its ×, and closes by it; pinned again, Delete on it closes it.
// Then the file saved with Board left out: every open panel at once has Channel and Docs only, Board offered by the +,
// and Board added so has its ×, which closes it. The file put back, Board is there again with no ×. A file that cannot
// be read leaves the tabs as they ship, and `mw part tools` says why. Pictures: toolstabs-1280.png, toolstabs-390.png,
// toolstabs-added-1280.png, toolstabs-own-list-1280.png. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'toolstabs-data');
const home = join(out, 'toolstabs-home');
const scheme = process.env.SCHEME ?? 'dark';
const TABS = 'channels/tools.toml';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
// Started as a new factory is: given its workspace, which holds the file of the tabs.
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('post', 'general', 'the quince ledger');
  const parts = JSON.parse((await cli('part', '--json')).stdout);
  expect(`the factory to have been given its workspace, got ${parts.workspace}`, parts.workspace === 'given');
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout).projects;
  const file = join(projects.find((one) => one.id === parts.application).path, TABS);
  const shipped = await readFile(file, 'utf8');
  const said = JSON.parse((await cli('part', 'tools', '--json')).stdout);
  expect(`mw part tools to say the tabs are as they ship, got ${JSON.stringify(said)}`, said.standing === 'shipped' && said.tabs.join() === 'docs,channel,board');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const panel = (one) => one.locator('.context');
  const tablist = (one) => panel(one).getByRole('tablist', { name: 'Tools' });
  const tab = (one, name) => tablist(one).getByRole('tab').filter({ hasText: new RegExp(`^\\s*${name}`) }).first();
  const plus = (one) => panel(one).getByRole('button', { name: 'Add a tab', exact: true });
  const picker = (one) => panel(one).getByRole('dialog', { name: 'Add a tab' });
  // Each tab by its own words, with the boxes of what is inside it that is not its words: a close control is one.
  const tabsNow = (one) =>
    tablist(one).evaluate((list) =>
      [...list.querySelectorAll('[role="tab"]')].map((each) => ({
        name: [...each.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE).map((node) => node.textContent).join('').trim(),
        closers: [...each.querySelectorAll('.context-drop, [role="button"]')].map((inner) => {
          const box = inner.getBoundingClientRect();
          return { label: inner.getAttribute('aria-label'), width: box.width, height: box.height };
        }),
      })),
    );
  const tabsAre = async (one, wanted, what) => {
    await one
      .waitForFunction(
        (want) =>
          [...document.querySelectorAll('.context [role="tablist"][aria-label="Tools"] [role="tab"]')]
            .map((each) => [...each.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE).map((node) => node.textContent).join('').trim())
            .join('|') === want,
        wanted.join('|'),
        { timeout: 10_000 },
      )
      .catch(async () => {
        throw new Error(`expected ${what}: the tabs to be ${wanted.join('|')}, got ${(await tabsNow(one)).map((each) => each.name).join('|')}`);
      });
  };
  /** That each of `names` has no close control: no box inside it, and Delete and Shift+F10 on it closing and opening nothing. */
  const fixed = async (one, names, what) => {
    const now = await tabsNow(one);
    for (const name of names) {
      const there = now.find((each) => each.name === name);
      expect(`${what}: ${name} to be there with no close control, got ${JSON.stringify(there)}`, !!there && there.closers.length === 0);
    }
    const before = now.map((each) => each.name).join('|');
    for (const name of names) {
      await tab(one, name).focus();
      await one.keyboard.press('Delete');
      await one.keyboard.press('Shift+F10');
      expect(`${what}: no menu opened from ${name}`, (await one.getByRole('menu').count()) === 0);
      await one.keyboard.press('Escape');
    }
    const after = (await tabsNow(one)).map((each) => each.name).join('|');
    expect(`${what}: the keys to have closed nothing, was ${before}, is ${after}`, before === after);
  };
  /** That `name` has one close control, a box that can be pressed. */
  const closable = async (one, name, what) => {
    const there = (await tabsNow(one)).find((each) => each.name === name);
    expect(`${what}: ${name} to have its ×, got ${JSON.stringify(there)}`, !!there && there.closers.length === 1 && there.closers[0].width > 4 && there.closers[0].height > 4);
  };
  const opened = async (how, phone) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const one = await context.newPage();
    one.setDefaultTimeout(20_000);
    one.on('pageerror', (err) => problems.push(err.message));
    await one.goto(url);
    await one.getByLabel('Email').fill('ada@example.com');
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await one.locator('.rail').waitFor({ state: 'attached' });
    if (phone) {
      await one.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(one);
      await one.locator('.sidebar .nav-item', { hasText: 'general' }).first().tap();
      const away = one.getByRole('button', { name: 'Collapse the side panel', exact: true });
      if ((await away.count()) > 0) await away.first().tap();
      await one.locator('.shell > .sidebar').waitFor({ state: 'detached' });
      await sideSettled(one);
    } else {
      const rail = one.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
      if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
      await one.locator('.sidebar .nav-item', { hasText: 'general' }).first().click();
    }
    await one.getByRole('heading', { name: '# general' }).waitFor();
    if ((await panel(one).count()) === 0) {
      const gear = one.getByRole('button', { name: 'Expand the tools panel' });
      await (phone ? gear.tap() : gear.click());
    }
    await toolsAtRest(one).waitFor();
    return one;
  };

  // ── At a desk ────────────────────────────────────────────────────────────────────
  const page = await opened({ viewport: { width: 1280, height: 800 } }, false);
  await tabsAre(page, ['Docs', 'Channel', 'Board'], 'at 1280');
  await page.screenshot({ path: `${out}/toolstabs-1280.png` });
  await fixed(page, ['Docs', 'Channel', 'Board'], 'at 1280');
  expect('the + to stay', (await plus(page).count()) === 1);

  // A page pinned with the + has its ×, and closes by it.
  await plus(page).click();
  await picker(page).getByRole('combobox', { name: 'Find a tab to add' }).fill('activ');
  await picker(page).getByRole('option').first().filter({ hasText: 'Activity' }).waitFor();
  await page.keyboard.press('Enter');
  await tabsAre(page, ['Docs', 'Channel', 'Board', 'Activity'], 'with Activity pinned');
  await closable(page, 'Activity', 'pinned with the +');
  await page.screenshot({ path: `${out}/toolstabs-added-1280.png` });
  await panel(page).getByRole('button', { name: 'Unpin the Activity tab' }).click();
  await tabsAre(page, ['Docs', 'Channel', 'Board'], 'with Activity closed by its ×');
  // Pinned again, Delete on it closes it.
  await plus(page).click();
  await picker(page).getByRole('combobox', { name: 'Find a tab to add' }).fill('activ');
  await picker(page).getByRole('option').first().filter({ hasText: 'Activity' }).waitFor();
  await page.keyboard.press('Enter');
  await tabsAre(page, ['Docs', 'Channel', 'Board', 'Activity'], 'with Activity pinned again');
  await tab(page, 'Activity').focus();
  await page.keyboard.press('Delete');
  await tabsAre(page, ['Docs', 'Channel', 'Board'], 'with Activity closed by Delete');

  // ── The factory's own list, saved: Board left out ────────────────────────────────
  await writeFile(file, 'tabs = ["channel", "docs"]\n');
  await tabsAre(page, ['Channel', 'Docs'], 'as the file was saved, with no reload');
  await fixed(page, ['Channel', 'Docs'], 'of the factory\'s own list');
  await plus(page).click();
  await picker(page).getByRole('option').filter({ hasText: 'Board' }).first().click();
  await tabsAre(page, ['Channel', 'Docs', 'Board'], 'with Board added with the +');
  await closable(page, 'Board', 'Board added with the +');
  await page.screenshot({ path: `${out}/toolstabs-own-list-1280.png` });
  await tab(page, 'Board').focus();
  await page.keyboard.press('Delete');
  await tabsAre(page, ['Channel', 'Docs'], 'with Board closed by Delete');
  const own = JSON.parse((await cli('part', 'tools', '--json')).stdout);
  expect(`mw part tools to say the list is the factory's own, got ${JSON.stringify(own)}`, own.standing === 'own' && own.tabs.join() === 'channel,docs');
  // One that cannot be read leaves the tabs as they ship, and says why.
  await writeFile(file, 'tabs = ["docs", "docs"]\n');
  await tabsAre(page, ['Docs', 'Channel', 'Board'], 'with a file that cannot be read');
  const refused = JSON.parse((await cli('part', 'tools', '--json')).stdout);
  expect(`mw part tools to say why, got ${JSON.stringify(refused)}`, refused.standing === 'refused' && /twice/.test(refused.why));
  await writeFile(file, shipped);
  await tabsAre(page, ['Docs', 'Channel', 'Board'], 'with the file put back');
  await fixed(page, ['Board'], 'with the file put back');
  await page.context().close();

  // ── On a phone ───────────────────────────────────────────────────────────────────
  const phone = await opened({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, true);
  await tabsAre(phone, ['Docs', 'Channel', 'Board'], 'at 390');
  await phone.screenshot({ path: `${out}/toolstabs-390.png` });
  await fixed(phone, ['Docs', 'Channel', 'Board'], 'at 390');
  const row = await plus(phone).boundingBox();
  expect(`the + inside the window at 390, got ${JSON.stringify(row)}`, !!row && row.x >= 0 && row.x + row.width <= 390.5);
  await phone.context().close();

  expect(`no errors on the page, got ${problems.join('; ')}`, problems.length === 0);
  console.log(`toolstabs: the tabs a channel comes with have no ×; added ones do and close; the factory's list taken up at once (${out})`);
} catch (error) {
  failed = error;
} finally {
  await browser?.close().catch(() => undefined);
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
