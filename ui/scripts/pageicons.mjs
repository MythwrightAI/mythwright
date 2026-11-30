// A page's own icon, as Notion has one (`views/pageicon.tsx`,
// `views/topicicon.tsx`), and the chevron that folds a page in the Topics
// panel's tree.
//
//   DAEMON=../target/debug/factory node scripts/pageicons.mjs [out-dir]
//
// Ada, who owns the factory, with a wiki made from a terminal (Handbook,
// two pages under it). Every page shows the plain page's icon until it has
// one: in the tree, on its tab and before its name. The tree's Handbook
// line, which holds pages, shows its icon, which turns into the chevron
// while the line is pointed at; the chevron unfolds and folds it, turned
// down while it is unfolded. On its page, Add icon is kept invisible above
// the title until the head is pointed at; pressed, it opens the picker on
// its Emoji tab; an icon of the set is found on the Icons tab and chosen,
// and shows in the tree, on the tab and large above the title, by the
// boxes; pressed, the large icon opens the picker again, an emoji is
// found and chosen, and shows in all three; Remove brings back the plain
// page's icon and Add icon. An icon given from a terminal (`topic icon`)
// shows on a page's line with nothing read again. The plain page's icon
// and an icon with no colour are drawn in the colour of the text; a
// colour chosen among the theme's (blue) draws the icon in it. A wiki of
// a project says nothing of the project in its line, and says it where
// it is pointed at. At a phone's width,
// touched, the chevron is what a page that holds pages shows, nothing of
// the panel, the page's head or the open picker lies over anything else,
// and nothing scrolls sideways. Pictures in the dark and in the light.
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
import { sideSettled } from './drawer.mjs';
import { joined } from './joined.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pageicons-data');
const home = join(out, 'pageicons-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const made = async (...args) => (await cli('topic', 'make', ...args)).stdout.match(/@-topics-\d+/)[0];

/** What the places a page is named in draw as its icon, by its title: run in the page (`window.__drawnAs`). */
function DRAWN_AS(title) {
  const said = (one) => {
    if (!one) return null;
    const kind = one.dataset.pageIcon;
    const box = one.getBoundingClientRect();
    // An icon of the set is said once it is drawn: until the set is read its square is empty.
    if (kind === 'icon' && !one.querySelector('svg')) return { said: 'drawing' };
    const said = kind === 'page' ? 'page' : `${kind}:${one.dataset.icon}${one.dataset.colour ? `:${one.dataset.colour}` : ''}`;
    return { said, size: Math.round(box.width), box: { left: box.left, top: box.top, right: box.right, bottom: box.bottom }, colour: getComputedStyle(one).color };
  };
  // The colour a measure of the theme's comes to, as the browser draws it.
  const resolved = (style) => {
    const probe = document.createElement('span');
    probe.setAttribute('style', style);
    document.body.append(probe);
    const colour = getComputedStyle(probe).color;
    probe.remove();
    return colour;
  };
  const line = [...document.querySelectorAll('nav[aria-label="Topics"] .topic-line')].find((one) => one.querySelector(':scope > :is(.nav-row, .nav-line) .truncate')?.textContent === title);
  const row = line?.querySelector(':scope > :is(.nav-row, .nav-line)');
  const tab = [...document.querySelectorAll('.tab')].find((one) => one.querySelector('.truncate')?.textContent === title);
  const head = document.querySelector('.topic-icon-row');
  const shown = (one) => !!one && getComputedStyle(one).visibility !== 'hidden' && Number(getComputedStyle(one).opacity) > 0;
  const twist = row?.querySelector('.page-fold-mark > .twist');
  return {
    tree: said(row?.querySelector('.page-icon')),
    treeShows: twist ? (shown(twist) ? 'arrow' : shown(row.querySelector('.page-fold-mark > .page-icon')) ? 'icon' : 'nothing') : 'icon',
    name: row?.querySelector('.truncate')?.getBoundingClientRect().left ?? null,
    tab: said(tab?.querySelector('.page-icon')),
    head: head ? said(head.querySelector('.topic-icon .page-icon')) : null,
    adds: head ? shown(head.querySelector('.topic-add-icon')) : null,
    title: document.querySelector('.topic-page-head .topic-page-title')?.getBoundingClientRect().top ?? null,
    // What the line says beside its title, and where it is pointed at.
    hint: row?.querySelector('.nav-hint')?.textContent ?? null,
    tip: row?.querySelector('.nav-item')?.getAttribute('title') ?? null,
    text: resolved('color: var(--text)'),
    blue: resolved('color: var(--info)'),
  };
}

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const handbook = await made('Handbook');
  await made('Getting started', '--under', handbook);
  const deploying = await made('Deploying', '--under', handbook);
  await cli('project', 'create', 'Shop', '--bare');
  await made('Ledger', '--project', 'shop');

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
  const signedIn = async (how = { viewport: { width: 1280, height: 860 } }, scheme = 'dark') => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.addInitScript(`window.__drawnAs = ${DRAWN_AS.toString()}`);
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const toPanel = async (on, tap = false) => {
    const rail = on.locator('.rail').getByRole('button', { name: 'Topics', exact: true });
    await rail.waitFor();
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await (tap ? rail.tap() : rail.click());
    await on.getByRole('navigation', { name: 'Topics', exact: true }).waitFor();
  };
  // What each place a page is named in draws as its icon, by its title (`DRAWN_AS`).
  const drawnAs = (page, title) => page.evaluate((title) => window.__drawnAs(title), title);
  /** Waits until what the places named `title` draw is as `holds` says (each `path.to: value`), and says what they drew where it never is. */
  const until = async (page, title, holds, what) => {
    try {
      await page.waitForFunction(
        ([title, holds]) => {
          const drawn = window.__drawnAs(title);
          return Object.entries(holds).every(([path, value]) => (path.split('.').reduce((at, part) => at?.[part], drawn) ?? null) === value);
        },
        [title, holds],
        { timeout: 10000 },
      );
    } catch {
      throw new Error(`expected ${what}, got ${JSON.stringify(await drawnAs(page, title))}`);
    }
    return drawnAs(page, title);
  };
  const page = await signedIn();
  await toPanel(page);
  const panel = page.getByRole('navigation', { name: 'Topics', exact: true });
  const lineOf = (title) => panel.locator('.topic-line').filter({ has: page.locator(`:scope > :is(.nav-row, .nav-line) .truncate:text-is("${title}")`) });

  // Before anything is chosen: the plain page's icon in the tree, and not the arrow while nothing points at the line.
  let now = await until(page, 'Handbook', { 'tree.said': 'page' }, 'Handbook drawn with the plain page in the tree');
  expect(`the plain page drawn in the colour of the text, got ${now.tree.colour} for ${now.text}`, now.tree.colour === now.text);
  // A wiki of a project says nothing of it in its line, which read as its title again; pointed at, it says it.
  now = await until(page, 'Ledger', { 'tree.said': 'page' }, "the project's wiki listed");
  expect(`no project beside a wiki's title, got ${now.hint}`, now.hint === null);
  expect(`its project said where it is pointed at, got ${now.tip}`, now.tip === 'Ledger (Shop)');
  await page.mouse.move(900, 600);
  now = await until(page, 'Handbook', { treeShows: 'icon' }, 'the icon, and not the arrow, where nothing points at the line');
  await lineOf('Handbook').locator(':scope > .nav-row > .nav-item').hover();
  now = await until(page, 'Handbook', { treeShows: 'arrow' }, 'the arrow where the line is pointed at');
  await page.screenshot({ path: `${out}/pageicons-00-chevron.png`, clip: { x: 0, y: 0, width: 300, height: 180 } });

  // The chevron unfolds and folds the page, turned down while unfolded.
  const turned = () => panel.locator('button[aria-label$="Handbook"] .twist svg').evaluate((one) => getComputedStyle(one).transform);
  const folded = await turned();
  await panel.getByRole('button', { name: 'Unfold Handbook', exact: true }).click();
  await lineOf('Deploying').waitFor();
  await page.waitForFunction(() => getComputedStyle(document.querySelector('button[aria-label="Fold Handbook"] .twist svg')).transform !== 'none');
  expect(`the chevron turned down once unfolded, from ${folded} to ${await turned()}`, folded === 'none' && (await turned()).startsWith('matrix('));
  now = await until(page, 'Deploying', { 'tree.said': 'page' }, 'a page under it with the plain page');
  await panel.getByRole('button', { name: 'Fold Handbook', exact: true }).click();
  await lineOf('Deploying').waitFor({ state: 'detached' });
  await panel.getByRole('button', { name: 'Unfold Handbook', exact: true }).click();
  await lineOf('Deploying').waitFor();

  // Its page: Add icon is kept above the title, unseen until the head is pointed at.
  await lineOf('Handbook').locator(':scope > .nav-row > .nav-item').click();
  await page.locator('.topic-page-head').waitFor();
  await page.mouse.move(1200, 820);
  now = await until(page, 'Handbook', { adds: false, 'tab.said': 'page' }, 'Add icon unseen, and the plain page on the tab');
  const titleAt = now.title;
  await page.locator('.topic-page-head .topic-page-title').hover();
  now = await until(page, 'Handbook', { adds: true }, 'Add icon shown as the head is pointed at');
  expect('nothing to move as Add icon shows', now.title === titleAt);
  await page.screenshot({ path: `${out}/pageicons-01-add.png` });
  await page.getByRole('button', { name: 'Add icon', exact: true }).click();
  const picker = page.getByRole('dialog', { name: 'Icon of Handbook' });
  await picker.waitFor();
  expect('the picker to open at its emoji', (await picker.getByRole('tab', { name: 'Emoji' }).getAttribute('aria-selected')) === 'true');
  expect('no Remove where nothing is chosen', (await picker.getByRole('button', { name: 'Remove' }).count()) === 0);

  // An icon of the set, found on its tab.
  await picker.getByRole('tab', { name: 'Icons' }).click();
  await picker.getByRole('combobox').fill('rocket');
  await picker.locator('[role="option"][data-icon="rocket"]').waitFor();
  // In a colour of the theme's, chosen among its colours, the text's first and marked to begin with.
  expect('the text colour marked to begin with', (await picker.getByRole('radio', { name: 'Text colour' }).getAttribute('aria-checked')) === 'true');
  await picker.getByRole('radio', { name: 'Blue' }).click();
  await page.screenshot({ path: `${out}/pageicons-02-icons.png` });
  await picker.locator('[role="option"][data-icon="rocket"]').click();
  await picker.waitFor({ state: 'detached' });
  now = await until(page, 'Handbook', { 'head.said': 'icon:rocket:blue', 'tree.said': 'icon:rocket:blue', 'tab.said': 'icon:rocket:blue' }, 'the blue rocket in the head, the tree and the tab');
  expect(`the rocket drawn in the theme's blue, got ${now.head.colour} for ${now.blue}`, now.head.colour === now.blue && now.tree.colour === now.blue);
  expect(`the head's icon large, above the title: ${JSON.stringify(now.head)}`, now.head.size >= 48 && now.head.box.bottom <= now.title);
  expect(`the tree's icon a line's size, before the title: ${JSON.stringify(now.tree)}`, now.tree.size === 14 && now.tree.box.right <= now.name);
  expect(`the tab's icon small: ${JSON.stringify(now.tab)}`, now.tab.size <= 14);

  // An emoji, from the icon itself.
  await page.locator('.topic-icon-row button.topic-icon').click();
  await picker.waitFor();
  expect('the picker to open where what is chosen is', (await picker.getByRole('tab', { name: 'Icons' }).getAttribute('aria-selected')) === 'true');
  await picker.getByRole('tab', { name: 'Emoji' }).click();
  await picker.getByRole('combobox').fill('blue book');
  await picker.locator('[role="option"][data-icon="📘"]').waitFor();
  await page.screenshot({ path: `${out}/pageicons-03-emoji.png` });
  await picker.locator('[role="option"][data-icon="📘"]').click();
  await picker.waitFor({ state: 'detached' });
  now = await until(page, 'Handbook', { 'head.said': 'emoji:📘', 'tree.said': 'emoji:📘', 'tab.said': 'emoji:📘' }, 'the emoji in the head, the tree and the tab');
  const shown = JSON.parse((await cli('record', 'show', handbook, '--json')).stdout);
  expect(`the topic's field to hold it: ${JSON.stringify(shown.data)}`, shown.data.icon === '📘');

  // One given from a terminal shows where the page is named, with nothing read again.
  await cli('topic', 'icon', deploying, 'rocket');
  now = await until(page, 'Deploying', { 'tree.said': 'icon:rocket' }, 'the rocket given from a terminal on its line');
  expect(`an icon with no colour drawn in the colour of the text, got ${now.tree.colour} for ${now.text}`, now.tree.colour === now.text);
  await page.mouse.move(1200, 820);
  await until(page, 'Handbook', { treeShows: 'icon' }, 'the emoji, not the arrow, once nothing points at the line');
  const loose = await joined(page, 'nav[aria-label="Topics"]');
  expect(`the Topics panel to be one tree with its icons: ${loose.join('; ')}`, loose.length === 0);
  await page.screenshot({ path: `${out}/pageicons-04-dark.png` });

  // Remove brings back the plain page's icon.
  await page.locator('.topic-icon-row button.topic-icon').click();
  await picker.waitFor();
  await picker.getByRole('button', { name: 'Remove' }).click();
  await picker.waitFor({ state: 'detached' });
  now = await until(page, 'Handbook', { head: null, 'tree.said': 'page', 'tab.said': 'page' }, 'the plain page everywhere once removed');
  expect('Add icon there again', (await page.getByRole('button', { name: 'Add icon', exact: true }).count()) === 1);
  await cli('topic', 'icon', handbook, '📘');
  await until(page, 'Handbook', { 'head.said': 'emoji:📘' }, 'the emoji again, given from a terminal');

  // In the light.
  const light = await signedIn({ viewport: { width: 1280, height: 860 } }, 'light');
  await toPanel(light);
  const lit = light.getByRole('navigation', { name: 'Topics', exact: true });
  await lit.getByRole('button', { name: 'Unfold Handbook', exact: true }).click();
  await lit.locator('.topic-line').filter({ hasText: 'Handbook' }).first().locator(':scope > .nav-row > .nav-item').click();
  await until(light, 'Deploying', { 'tree.said': 'icon:rocket' }, 'the rocket in the light');
  await until(light, 'Handbook', { 'head.said': 'emoji:📘' }, 'the emoji in the light');
  await light.mouse.move(1200, 820);
  await light.screenshot({ path: `${out}/pageicons-05-light.png` });

  // At a phone's width, touched: the chevron is what a page that holds pages shows, and nothing lies over anything.
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  if ((await phone.locator('nav.sidebar').count()) === 0) await phone.getByRole('button', { name: 'Expand the side panel' }).tap();
  await sideSettled(phone);
  await toPanel(phone, true);
  const small = phone.getByRole('navigation', { name: 'Topics', exact: true });
  await small.getByRole('button', { name: 'Unfold Handbook', exact: true }).tap();
  await until(phone, 'Handbook', { treeShows: 'arrow' }, 'the arrow under a finger');
  await until(phone, 'Deploying', { 'tree.said': 'icon:rocket' }, "the rocket at a phone's width");
  const laid = async (within, what) => {
    const wrong = await pageCrowded(phone, within);
    const wide = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    if (wrong.length > 0 || wide > 0) throw new Error(`${what}: ${[...wrong, ...(wide > 0 ? [`the page scrolls ${wide}px sideways`] : [])].join('; ')}`);
  };
  await laid('nav[aria-label="Topics"]', "the panel at a phone's width");
  const tree = await joined(phone, 'nav[aria-label="Topics"]');
  expect(`the Topics panel to be one tree at a phone's width: ${tree.join('; ')}`, tree.length === 0);
  await phone.screenshot({ path: `${out}/pageicons-06-phone-tree.png` });
  await small.locator('.topic-line').filter({ hasText: 'Deploying' }).last().locator(':scope > .nav-line > .nav-item').tap();
  await phone.locator('.topic-icon-row button.topic-icon').waitFor();
  // The panel is put away as a page is opened on a phone.
  await sideSettled(phone);
  await until(phone, 'Deploying', { 'head.said': 'icon:rocket' }, "the head's rocket at a phone's width");
  await laid('.topic-page', "the page's head at a phone's width");
  await phone.locator('.topic-icon-row button.topic-icon').tap();
  const small_picker = phone.getByRole('dialog', { name: 'Icon of Deploying' });
  await small_picker.waitFor();
  const inside = await pageCrowded(phone, '.iconpick');
  const box = await small_picker.boundingBox();
  if (inside.length > 0) throw new Error(`the picker at a phone's width: ${inside.join('; ')}`);
  expect(`the picker wholly in the window: ${JSON.stringify(box)}`, box.x >= 0 && box.x + box.width <= 390 && box.y >= 0 && box.y + box.height <= 844);
  await phone.screenshot({ path: `${out}/pageicons-07-phone-picker.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
