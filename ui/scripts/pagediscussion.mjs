// A page, and a page's discussion (card 733): what was a topic is a page,
// and its replies, answer, status and followers are a discussion it has or
// is without, switched in its Details.
//
//   DAEMON=../target/debug/factory node scripts/pagediscussion.mjs [out-dir]
//
// Ada owns the factory. The rail and the panel say Pages; the `+` at the
// panel's head offers New page and New discussion. New page makes one with
// no discussion: its Details say Discussion, off, and nothing of a status or
// followers, its head has no Follow, and the terminal reads it off. Switched
// on there, its Status and Followers are in Details and Follow at its head,
// as the daemon says; off again, they go. New discussion makes one with it
// on. A reply said there while it is on is kept, and with it switched off its
// Comments say the discussion is off, draw no reply to the page as a whole
// and offer no box for one. Its address is `/page/<title's words>-<number>`. The environment
// variables are those of walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { closePane, inPane, openPane, paneTab } from './topicdrawer.mjs';
import { BAND } from './drawer.mjs';
import { saysWhere } from './where.ts';
import { pageSlug } from '../src/pageaddress.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pagediscussion-data');
const home = join(out, 'pagediscussion-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const discussionOf = async (title) => JSON.parse((await cli('page', 'show', title, '--json')).stdout).page?.data?.discussion;

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // The first page sets the pages up, which a page made in the panel then need not wait for.
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');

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
  const shown = async (locator, what, state = 'visible') => {
    await locator.waitFor({ state, timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();

  // ── The rail and the panel say Pages ───────────────────────────────────
  const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
  await shown(rail, 'Pages on the rail');
  await rail.click();
  const panel = page.getByRole('navigation', { name: 'Pages', exact: true });
  await shown(panel.locator('.topic-line .nav-item', { hasText: 'Handbook' }), 'the panel listing the page made from a terminal');
  expect('the panel to say Pages at its head', (await panel.locator('.brand > span').first().innerText()).trim() === 'Pages');

  /** Makes a page by the panel's `+`, as `how` (New page or New discussion), called `title`: once its tab is open. */
  const made = async (how, title, picture) => {
    await panel.locator('.brand').getByRole('button', { name: 'New page or discussion', exact: true }).click();
    const menu = page.getByRole('menu');
    await shown(menu.getByRole('menuitem', { name: how, exact: true }), `${how} offered at the panel's head`);
    const lines = await menu.getByRole('menuitem').evaluateAll((all) => all.map((one) => one.textContent.trim()));
    expect(`the head's menu to be New page and New discussion, got ${lines.join(', ')}`, lines.join() === 'New page,New discussion');
    const crowded = await pageCrowded(page, '[role="menu"]');
    expect(`nothing of the menu over anything else: ${crowded.join('; ')}`, crowded.length === 0);
    if (picture) await page.screenshot({ path: `${out}/pagediscussion-01-new${looked}.png` });
    await menu.getByRole('menuitem', { name: how, exact: true }).click();
    const field = panel.getByRole('textbox', { name: 'Page title', exact: true });
    await shown(field, 'its title written in its line');
    await page.waitForFunction(() => document.activeElement?.matches('.wiki-title-field'));
    await page.keyboard.type(title);
    await page.keyboard.press('Enter');
    await shown(field, 'the title field gone once Enter is pressed', 'detached');
    await page.waitForFunction((said) => [...document.querySelectorAll('.topic-page-title')].some((one) => (one.value ?? one.innerText) === said), title);
  };
  const details = () => page.locator('.drawer .topic-details');
  const toggle = () => details().getByRole('switch', { name: 'Discussion', exact: true });
  // At its head, or over the drawer while the drawer is open beside the page (card 1013).
  const follow = () => page.locator(`.topic-page .head-follow, ${BAND} .head-follow`);

  // ── New page: no discussion ─────────────────────────────────────────────
  await made('New page', 'Naming branches', true);
  await page.waitForFunction((pattern) => new RegExp(pattern).test(location.pathname), `^/page/${pageSlug('Naming branches')}-[0-9]+$`);
  expect('the terminal to read it with no discussion', (await discussionOf('Naming branches')) === false);
  await openPane(page, 'details', "its drawer opened at Details");
  await shown(toggle(), 'Discussion in its Details');
  expect('its discussion off', !(await toggle().isChecked()));
  // Details opens with the page's properties and its Page group (card 840); Discussion leads the lines after them.
  const terms = (await details().locator('dt').allInnerTexts()).map((one) => one.trim());
  expect(`Discussion said in its Details after Title and the Page group, got ${terms.join(', ')}`, terms.includes('Discussion') && terms[0] === 'Title');
  expect('nothing of a status or followers while it is off', (await details().locator('.topic-details-status, .topic-details-followers').count()) === 0);
  expect('no Follow at its head', (await follow().count()) === 0);
  const crowded = await pageCrowded(page, '.drawer');
  expect(`nothing of Details over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/pagediscussion-02-page${looked}.png` });

  // ── Switched on in Details, and off again ───────────────────────────────
  await toggle().click();
  await shown(details().locator('.topic-details-status'), 'its Status once its discussion is on');
  await shown(details().locator('.topic-details-followers'), 'its Followers once its discussion is on');
  await shown(follow(), 'Follow at its head once its discussion is on');
  expect('the switch on', await toggle().isChecked());
  expect('the terminal to read it on', (await discussionOf('Naming branches')) === true);
  await page.screenshot({ path: `${out}/pagediscussion-03-on${looked}.png` });
  await toggle().click();
  await shown(details().locator('.topic-details-status'), 'its Status gone once its discussion is off again', 'detached');
  await shown(follow(), 'Follow gone with it', 'detached');
  expect('the terminal to read it off again', (await discussionOf('Naming branches')) === false);
  await closePane(page);

  // ── New discussion: on from the first ───────────────────────────────────
  await made('New discussion', 'Which store');
  await page.waitForFunction((pattern) => new RegExp(pattern).test(location.pathname), `^/page/${pageSlug('Which store')}-[0-9]+$`);
  expect('the terminal to read it with its discussion on', (await discussionOf('Which store')) === true);
  await shown(follow(), 'Follow at the head of a new discussion');
  await openPane(page, 'details', 'its Details');
  expect('its discussion on in Details', await toggle().isChecked());

  // What was said while it was on is kept, and drawn only while it is.
  await cli('page', 'reply', 'Which store', 'The quiet one, by the river.');
  await shown(page.locator('.topic-reply', { hasText: 'The quiet one, by the river.' }).first(), 'the reply on the discussion');
  await toggle().click();
  await shown(follow(), 'no Follow once it is off', 'detached');
  const comments = await openPane(page, 'comments', 'its Comments, as an article');
  await shown(comments.locator('.topic-discussion-off'), 'Comments saying its discussion is off');
  expect('no reply to the page as a whole drawn while it is off', (await comments.locator('.topic-reply', { hasText: 'The quiet one' }).count()) === 0);
  expect('no box to reply to the page as a whole', (await comments.getByRole('textbox', { name: 'Reply to the page', exact: true }).count()) === 0);
  const counted = (await paneTab(page, 'comments').innerText()).replace(/\s+/g, ' ').trim();
  expect(`its Comments counting nothing said of the whole while it is off, got ${counted}`, !counted.includes('(1)'));
  await page.screenshot({ path: `${out}/pagediscussion-04-off${looked}.png` });
  const refused = await cli('page', 'reply', 'Which store', 'Still?').then(
    () => '',
    (error) => String(error.stderr ?? error),
  );
  expect(`the terminal refused a reply with how to switch it on, got ${refused}`, refused.includes('has no discussion') && refused.includes('page discussion'));
  // On again, it is as it was.
  await openPane(page, 'details', 'Details again');
  await toggle().click();
  await inPane(page, 'details', 'Details still');
  await shown(page.locator('.topic-reply', { hasText: 'The quiet one, by the river.' }).first(), 'the reply back once it is on again');

  // ── At a phone's width, the switch is the same ──────────────────────────
  await page.setViewportSize({ width: 390, height: 800 });
  await openPane(page, 'details', "Details at a phone's width");
  await shown(toggle(), "the switch at a phone's width");
  const narrow = await pageCrowded(page, '.drawer');
  expect(`nothing of Details over anything else at a phone's width: ${narrow.join('; ')}`, narrow.length === 0);
  await page.screenshot({ path: `${out}/pagediscussion-05-phone${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/pagediscussion-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pagediscussion: all good; pictures in ${out}`);
