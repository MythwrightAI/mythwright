// The way back in the Tools panel beside a channel and in the drawer
// (`views/toolsback.tsx`, `views/drawerback.tsx`, `views/backline.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/toolsback.mjs [out-dir]
//
// Beside a channel, Ada opens a card on the panel's Board tab, goes to its
// Comments and scrolls down them; she presses her own name where she said
// something, and is read about there, with a line at the top of the panel
// saying what it goes back to: the card and its tab, and to a screen
// reader "Back to …". Pressed, it is the card's Comments again, scrolled
// where she left it, and the line is gone. The same with Alt and the left
// arrow. The card it waits on, gone to from its Waits on (its title's menu, Go to card), is a step
// back too. Then two steps: a card named in a thread read in the panel
// opens that card, her name in its Comments opens her, and the line goes
// back one step at a time, the card named, then the thread. A name pressed
// in the channel itself, outside the panel, leaves no way back.
//
// On the board the same in the drawer: the card opened from the board, its
// Comments scrolled, her name pressed and the drawer reading about her,
// back by the line and by the keys to the card's Comments where she left
// them; the card it waits on gone to from its Waits on and back to the first
// card's Details; another card pressed on the board leaves no way back.
// Nothing of either line lies over anything else. The environment
// variables are those of walkthrough.mjs; `SHOTS_TO` copies the pictures
// of the lines there.
import { execFile, spawn } from 'node:child_process';
import { copyFile, mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'toolsback-data');
const home = join(out, 'toolsback-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Sell mugs', '--body', 'Mugs with the shop on them.');
  await cli('board', 'add', 'shop', 'Price the mugs');
  await cli('channel', 'create', 'yard', '--project', 'shop');
  // Enough said on the first card that its Comments scroll well past the panel's height.
  for (let n = 1; n <= 24; n += 1) await cli('record', 'comment', 'shop-1', `Thought ${n} on the mugs: the handle, the glaze, the box they go in.`);
  const asked = JSON.parse((await cli('post', 'yard', 'Where are we on the mugs?', '--json')).stdout);
  await cli('post', 'yard', 'The price is on shop-2, which comes first.', '--thread', asked.id);
  await cli('record', 'comment', 'shop-2', 'Ten each, or three for twenty-five.');
  await cli('board', 'set', 'shop-1', 'after=shop-2');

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
  // What a relation names is gone to from its title's menu (`src/views/relation.tsx`).
  const goToCard = () => page.locator('.row-menu[role="menu"]').getByRole('menuitem', { name: 'Go to card', exact: true }).click();
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await unfoldChannels(page);
  const yard = page.locator('.nav').getByText('yard', { exact: true });
  if ((await yard.count()) === 0) await page.locator('.rail').getByRole('button', { name: 'Channels', exact: true }).click();
  await yard.click();
  await page.getByRole('heading', { name: '# yard' }).waitFor();
  const panel = page.getByRole('complementary', { name: 'Tools' });
  if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await toolsAtRest(page).waitFor();
  const tools = toolsAtRest(page);
  const body = tools.locator('.context-body');
  const line = tools.locator('button.tools-back');
  const cardTab = (name) => tools.locator('.card-tabs').getByRole('tab', { name, exact: true });
  /** How far what scrolls in `where` is scrolled, waited for until it is `top`, or said as it stands. */
  const scrolledTo = async (where, top, what) => {
    try {
      await page.waitForFunction(([at, want]) => Math.abs(document.querySelector(at).scrollTop - want) <= 1, [where, top], { timeout: 5000 });
    } catch {
      throw new Error(`expected ${what} to be scrolled to ${top}, and it is at ${await page.evaluate((at) => document.querySelector(at).scrollTop, where)}`);
    }
  };
  const BODY = 'aside.context .context-body';
  /** The card on the Board tab, at its Comments, scrolled well down them. Says how far. */
  const onComments = async () => {
    await tools.getByRole('tab', { name: 'Board' }).click();
    await tools.locator('.context-row', { hasText: 'Sell mugs' }).click();
    await cardTab('Comments').click();
    await tools.locator('.journey-spoken', { hasText: 'Thought 24 on the mugs' }).waitFor();
    const most = await body.evaluate((one) => one.scrollHeight - one.clientHeight);
    expect(`the card's Comments to scroll in the panel, got ${most}`, most > 400);
    await body.evaluate((one) => one.scrollTo(0, 360));
    await scrolledTo(BODY, 360, 'the card as it was scrolled');
    return 360;
  };
  /** Ada's name where she said something on the card, the first in view in what scrolls (`within`): pressed, nothing scrolls first. */
  const herNameIn = async (within) => {
    await within.evaluate((one) => {
      for (const marked of document.querySelectorAll('[data-pick]')) delete marked.dataset.pick;
      const rim = one.getBoundingClientRect();
      const seen = [...one.querySelectorAll('button.journey-by')].find((name) => {
        const at = name.getBoundingClientRect();
        return at.top >= rim.top && at.bottom <= rim.bottom;
      });
      if (seen) seen.dataset.pick = '';
    });
    return page.locator('button.journey-by[data-pick]');
  };
  const herName = () => herNameIn(body);
  /** Waits for the card of that title to be the one open in `where`, under its Details. */
  const titledIn = (where, title) =>
    page.waitForFunction(([at, want]) => [...document.querySelectorAll(`${at} form.card-form input`)].some((one) => (one.labels?.[0]?.textContent.trim().startsWith('Title') ? one.value === want : false)), [where, title]);
  const titled = (title) => titledIn('aside.context', title);
  /** The line, as it is read and as it is heard. */
  const said = async (of) => ({ shows: (await of.innerText()).replace(/\s+/g, ' ').trim(), says: await of.getAttribute('aria-label') });
  const readAbout = async () => {
    await tools.locator('.context-crumbs', { hasText: 'Ada' }).waitFor();
    expect('the card no longer showing', (await tools.locator('form.card-form').count()) === 0);
  };

  // ── Her name pressed in the card's Comments, and back by the line ─────────
  const top = await onComments();
  expect('no back line before anything was pressed', (await line.count()) === 0);
  await (await herName()).click();
  await readAbout();
  await line.waitFor();
  const words = await said(line);
  expect(`the line to say the card and the tab it was on, got ${JSON.stringify(words)}`, words.shows === '← shop-1 · Comments' && words.says === 'Back to shop-1, Comments');
  expect('the line found by what it says to a screen reader', (await tools.getByRole('button', { name: 'Back to shop-1, Comments' }).count()) === 1);
  // It is under the panel's tabs and over what it shows, in the panel, over nothing else.
  const [tabsBox, lineBox, bodyBox, panelBox] = [await tools.locator('.context-tabs').boundingBox(), await line.boundingBox(), await body.boundingBox(), await tools.boundingBox()];
  expect(`the line between the panel's tabs and what it shows, got ${JSON.stringify({ tabsBox, lineBox, bodyBox })}`, lineBox.y >= tabsBox.y + tabsBox.height - 0.5 && lineBox.y + lineBox.height <= bodyBox.y + 0.5 && lineBox.x >= panelBox.x && lineBox.x + lineBox.width <= panelBox.x + panelBox.width + 0.5);
  const crowded = await pageCrowded(page, 'aside.context');
  expect(`nothing of the panel over anything else with the line, got ${crowded.join('; ')}`, crowded.length === 0);
  const shot = `${out}/toolsback-1-line.png`;
  await tools.screenshot({ path: shot });
  if (process.env.SHOTS_TO) await copyFile(shot, join(process.env.SHOTS_TO, 'toolsback-line.png'));
  await line.click();
  await tools.locator('.journey-spoken', { hasText: 'Thought 24 on the mugs' }).waitFor();
  expect('the card back on its Comments', (await cardTab('Comments').getAttribute('aria-selected')) === 'true');
  await scrolledTo(BODY, top, 'the card gone back to by the line');
  expect('no line left to go back by', (await line.count()) === 0);
  await page.screenshot({ path: `${out}/toolsback-2-back.png` });

  // ── The same with Alt and the left arrow ─────────────────────────────────
  await (await herName()).click();
  await readAbout();
  await line.waitFor();
  await page.keyboard.press('Alt+ArrowLeft');
  await tools.locator('.journey-spoken', { hasText: 'Thought 24 on the mugs' }).waitFor();
  expect('the card back on its Comments by the keys', (await cardTab('Comments').getAttribute('aria-selected')) === 'true');
  await scrolledTo(BODY, top, 'the card gone back to by the keys');
  expect('no line left after the keys', (await line.count()) === 0);
  expect(`the page itself where it was, got ${page.url()}`, (await page.getByRole('heading', { name: '# yard' }).count()) === 1);

  // ── The card it waits on, gone to from its title's menu in Waits on ─────
  await cardTab('Details').click();
  const waitsOn = tools.locator('.select-field .tag').getByRole('button', { name: 'Price the mugs', exact: true });
  await waitsOn.scrollIntoViewIfNeeded();
  const onDetails = await body.evaluate((one) => Math.round(one.scrollTop));
  await waitsOn.click();
  await goToCard();
  await titled('Price the mugs');
  expect(`the line back to the first card's Details, got "${await line.getAttribute('aria-label')}"`, (await line.getAttribute('aria-label')) === 'Back to shop-1, Details');
  await line.click();
  await titled('Sell mugs');
  expect('the first card back on its Details', (await cardTab('Details').getAttribute('aria-selected')) === 'true');
  await scrolledTo(BODY, onDetails, 'the card gone back to from the one it waits on');
  expect('no line left after going back from the card it waits on', (await line.count()) === 0);

  // ── Two steps, gone back one at a time ───────────────────────────────────
  // A card named in a thread read in the panel opens that card; there her name opens her.
  await page.locator('.messages .message', { hasText: 'Where are we on the mugs?' }).getByRole('button', { name: '1 reply' }).click();
  const thread = tools.locator('.context-thread');
  await thread.locator('.message', { hasText: 'which comes first' }).waitFor();
  await thread.locator('button.card-link', { hasText: 'shop-2' }).click();
  await titled('Price the mugs');
  expect(`the line back to the thread, got "${await line.getAttribute('aria-label')}"`, (await line.getAttribute('aria-label')) === 'Back to Thread');
  await cardTab('Comments').click();
  await tools.locator('.journey-spoken', { hasText: 'three for twenty-five' }).waitFor();
  await (await herName()).click();
  await readAbout();
  expect(`the line back to the card named, got "${await line.getAttribute('aria-label')}"`, (await line.getAttribute('aria-label')) === 'Back to shop-2, Comments');
  await line.click();
  await tools.locator('.journey-spoken', { hasText: 'three for twenty-five' }).waitFor();
  await line.waitFor();
  expect(`back on the card named, the line back to the thread, got "${await line.getAttribute('aria-label')}"`, (await line.getAttribute('aria-label')) === 'Back to Thread');
  await line.click();
  await thread.locator('.message', { hasText: 'which comes first' }).waitFor();
  expect('no line left after both steps', (await line.count()) === 0);

  // ── Something opened from outside the panel starts afresh ────────────────
  await thread.locator('.message', { hasText: 'which comes first' }).locator('.avatar').first().click();
  await readAbout();
  await line.waitFor();
  await page.locator('.messages .message', { hasText: 'Where are we on the mugs?' }).locator('.avatar').first().click();
  await readAbout();
  expect('no way back once her name was pressed in the channel', (await line.count()) === 0);

  // ── On the board, in the drawer ──────────────────────────────────────────
  await page.evaluate(() => (location.hash = '/board/shop'));
  await page.locator('.board .card', { hasText: 'Sell mugs' }).click();
  const drawer = drawerAtRest(page);
  const DRAWER_BODY = '.main > .drawer > .drawer-body';
  const inside = drawer.locator('.drawer-body');
  const back = drawer.locator('button.tools-back');
  const drawerTab = (name) => drawer.locator('.card-tabs').getByRole('tab', { name, exact: true });
  const heading = (name) => drawer.locator('.drawer-head h2', { hasText: new RegExp(`^${name}$`) });
  await heading('shop-1').waitFor();
  await drawerTab('Comments').click();
  await drawer.locator('.journey-spoken', { hasText: 'Thought 24 on the mugs' }).waitFor();
  expect('no back line in the drawer before anything was pressed in it', (await back.count()) === 0);
  await inside.evaluate((one) => one.scrollTo(0, 360));
  await scrolledTo(DRAWER_BODY, 360, 'the card in the drawer as it was scrolled');
  for (const how of ['the line', 'the keys']) {
    await (await herNameIn(inside)).click();
    await heading('Ada').waitFor();
    expect('the card no longer in the drawer', (await drawer.locator('form.card-form').count()) === 0);
    await back.waitFor();
    const there = await said(back);
    expect(`the drawer's line to say the card and the tab it was on, got ${JSON.stringify(there)}`, there.shows === '← shop-1 · Comments' && there.says === 'Back to shop-1, Comments');
    if (how === 'the line') {
      const [head, at, under] = [await drawer.locator('.drawer-head').boundingBox(), await back.boundingBox(), await inside.boundingBox()];
      expect(`the line between the drawer's head and what it holds, got ${JSON.stringify({ head, at, under })}`, at.y >= head.y + head.height - 0.5 && at.y + at.height <= under.y + 0.5);
      const crowdedThere = await pageCrowded(page, '.drawer');
      expect(`nothing of the drawer over anything else with the line, got ${crowdedThere.join('; ')}`, crowdedThere.length === 0);
      const drawn = `${out}/toolsback-3-drawer-line.png`;
      await page.screenshot({ path: drawn });
      if (process.env.SHOTS_TO) await copyFile(drawn, join(process.env.SHOTS_TO, 'toolsback-drawer-line.png'));
      await back.click();
    } else await page.keyboard.press('Alt+ArrowLeft');
    await heading('shop-1').waitFor();
    await drawer.locator('.journey-spoken', { hasText: 'Thought 24 on the mugs' }).waitFor();
    expect(`the card back on its Comments in the drawer by ${how}`, (await drawerTab('Comments').getAttribute('aria-selected')) === 'true');
    await scrolledTo(DRAWER_BODY, 360, `the card gone back to in the drawer by ${how}`);
    expect(`no line left in the drawer after ${how}`, (await back.count()) === 0);
  }
  await page.screenshot({ path: `${out}/toolsback-4-drawer-back.png` });

  // The card it waits on, gone to from its title's menu in the drawer, and back.
  await drawerTab('Details').click();
  const link = drawer.locator('.select-field .tag').getByRole('button', { name: 'Price the mugs', exact: true });
  await link.scrollIntoViewIfNeeded();
  const linkAt = await inside.evaluate((one) => Math.round(one.scrollTop));
  await link.click();
  await goToCard();
  await heading('shop-2').waitFor();
  await titledIn('.main > .drawer', 'Price the mugs');
  expect(`the drawer's line back to the first card's Details, got "${await back.getAttribute('aria-label')}"`, (await back.getAttribute('aria-label')) === 'Back to shop-1, Details');
  await back.click();
  await heading('shop-1').waitFor();
  await titledIn('.main > .drawer', 'Sell mugs');
  expect('the first card back on its Details in the drawer', (await drawerTab('Details').getAttribute('aria-selected')) === 'true');
  await scrolledTo(DRAWER_BODY, linkAt, 'the card gone back to in the drawer from the one it waits on');
  expect('no line left in the drawer after going back from the card it waits on', (await back.count()) === 0);

  // A card pressed on the board, outside the drawer, starts afresh.
  await link.click();
  await goToCard();
  await heading('shop-2').waitFor();
  await back.waitFor();
  await page.locator('.board .card', { hasText: 'Sell mugs' }).click();
  await heading('shop-1').waitFor();
  expect('no way back in the drawer once a card was pressed on the board', (await back.count()) === 0);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/toolsback-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`toolsback: ok, pictures in ${out}`);
