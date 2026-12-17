// A page's bookmarks inside what a layout block holds (the owner: "my daily notes are showing just as text
// links, i wanted widget style links"): a paragraph that is only a link outside is a bookmark's card in a tab of a tabs
// block, a section and a column, as at the page's top, fetched by the factory alike. The daily note is written as
// LifeOS writes one since its notes' sections became tabs: Articles a tab, a heading a subject and its picks under it.
// In the tab, as wide as the page, two cards to a line at 1280 and one on a phone; in a column of two, one to a line.
// Pictures `bookmarkholders-1-tab-1280.png`, `-2-column-1280.png`, `-3-tab-390.png`. The site is on the machine's own
// loopback, which the `offline` gate lets be asked.
//
//   DAEMON=../target/debug/factory node scripts/bookmarkholders.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'bookmarkholders-data');
const home = join(out, 'bookmarkholders-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site: an article for each pick, each saying what it is.
const meta = (title, summary) =>
  `<!doctype html><html><head><title>${title} | Example</title><meta property="og:title" content="${title}"><meta property="og:description" content="${summary}"><meta property="og:site_name" content="Example Journal"></head><body><p>${title}</p></body></html>`;
const pages = {
  '/queues': meta('Queues in practice', 'How backpressure is said.'),
  '/pools': meta('Connection pools, sized', 'Why the pool that is too large is slower.'),
  '/lanes': meta('Lanes and locks', 'Four lanes, eight processors each.'),
  '/caches': meta('Caches kept warm', 'What a warm build is worth.'),
  '/bands': meta('A band across the page', 'What a section holds.'),
};
const site = createServer((request, answer) => {
  const page = pages[request.url];
  if (!page) return answer.writeHead(404).end();
  answer.writeHead(200, { 'content-type': 'text/html' }).end(page);
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'bookmarkholders', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const turned = await asking('/icons/fetching', { method: 'PUT', body: JSON.stringify({ on: true }) });
  if (!turned.ok) throw new Error(`fetching was not turned on: ${await turned.text()}`);
  const body = [
    'Weather: clear.',
    '',
    '````tabs',
    '## Notes',
    'A quiet day.',
    '## Articles',
    '### Systems',
    `[Queues](${where}/queues "The reader’s own line.")`,
    '',
    `[Pools](${where}/pools)`,
    '',
    `[Lanes](${where}/lanes)`,
    '## Tasks',
    'Nothing yet.',
    '````',
    '',
    '````columns',
    `[Caches](${where}/caches)`,
    '',
    `[Pools again](${where}/pools)`,
    '---',
    'Words beside them.',
    '````',
    '',
    '```section',
    `[Bands](${where}/bands)`,
    '```',
    '',
    'The end of the day.',
    '',
  ].join('\n');
  const note = JSON.parse((await cli('page', 'make', '--discussion', 'Daily note', '--body', body, '--json')).stdout).id;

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.evaluate((to) => (location.hash = to), `#/topic/${encodeURIComponent(note)}`);
  const writer = page.locator(`.topic-page[data-topic="${note}"] .topic-post .ProseMirror`);
  await writer.locator('p', { hasText: 'The end of the day.' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  const frames = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));

  // ---- the Articles tab chosen: its picks drawn as cards, as the factory kept their pages ---------------------------
  await writer.locator('[role="tab"][data-tab="Articles"]').click();
  await writer.locator('[role="tab"][aria-selected="true"][data-tab="Articles"]').waitFor();
  const panel = writer.locator('.tabs-panel:not([hidden])');
  await panel.getByText('Systems', { exact: true }).waitFor();
  const shot = async (name, near) => {
    await frames();
    const box = await near.boundingBox();
    const view = page.viewportSize();
    const x = Math.max(0, box.x - 16);
    const y = Math.max(0, box.y - 16);
    await page.screenshot({ path: `${out}/bookmarkholders-${name}.png`, clip: { x, y, width: Math.min(view.width - x, box.width + 32), height: Math.min(view.height - y, box.height + 32) } });
  };
  const tabCards = panel.locator('.writer-drawn[data-drawn="bookmark"] > .bookmark');
  // The factory fetches each pick once the page is written: what is waited for is each card drawn from what it kept.
  await page
    .waitForFunction(() => document.querySelectorAll('.ProseMirror .tabs-panel:not([hidden]) .writer-drawn[data-drawn="bookmark"] > .bookmark:not(.plain)').length === 3)
    .catch(async (err) => {
      await shot('1-tab-1280', panel);
      const links = await panel.locator('a').allTextContents();
      throw new Error(`expected the three picks in the Articles tab drawn as cards of what the factory kept (${await tabCards.count()} cards; the tab's links: ${JSON.stringify(links)}): ${err.message}`);
    });
  expect('the page’s own headline', (await tabCards.nth(0).locator('.bookmark-title').textContent()) === 'Queues in practice');
  expect('the reader’s own line over the page’s summary', (await tabCards.nth(0).locator('.bookmark-summary').textContent()) === 'The reader’s own line.');
  expect('the lines of the links out of sight', await page.evaluate(() => [...document.querySelectorAll('.ProseMirror .tabs-panel p')].every((p) => !p.textContent.startsWith('Queues') || p.offsetParent === null)));

  /** Each card's box in `scope`, in the order of the page. */
  const boxesIn = (scope) => scope.evaluate((holder) => [...holder.querySelectorAll('.writer-drawn[data-drawn="bookmark"] > .bookmark')].map((card) => card.getBoundingClientRect().toJSON()));
  const tabBox = async () => (await panel.locator('.writer-tab-words').boundingBox());

  // ---- in the tab, as wide as the page: two to a line, the two of a line as tall as each other -------------------
  await page.waitForFunction(() => document.querySelector('.ProseMirror .tabs-panel:not([hidden])')?.classList.contains('bookmarks-wide'));
  await frames();
  let [one, two, three] = await boxesIn(panel);
  let said = JSON.stringify({ tab: await tabBox(), one, two, three });
  expect(`the first two side by side in the tab (${said})`, Math.abs(one.top - two.top) <= 1 && two.left > one.right && two.left - one.right < 16);
  expect(`the two of a line as tall as each other (${said})`, Math.abs(one.height - two.height) <= 1);
  expect(`the third under the first (${said})`, Math.abs(three.left - one.left) <= 1 && three.top > one.bottom);
  await shot('1-tab-1280', panel);

  // ---- in a column of two, narrower than two cards: one to a line, each across its column --------------------------
  const column = writer.locator('.laid-column').first();
  const columnCards = column.locator('.writer-drawn[data-drawn="bookmark"] > .bookmark');
  await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .laid-column .writer-drawn[data-drawn="bookmark"] > .bookmark:not(.plain)').length === 2);
  expect('the column’s first card drawn from what the factory kept', (await columnCards.nth(0).locator('.bookmark-title').textContent()) === 'Caches kept warm');
  const columnBox = await column.boundingBox();
  [one, two] = await boxesIn(column);
  said = JSON.stringify({ column: columnBox, one, two });
  expect(`the column narrower than two cards (${said})`, columnBox.width < 640 && !(await column.evaluate((holder) => holder.classList.contains('bookmarks-wide'))));
  expect(`one to a line in the column (${said})`, Math.abs(one.left - two.left) <= 1 && two.top >= one.bottom);
  expect(`each card across its column (${said})`, one.width >= columnBox.width - 4 && one.right <= columnBox.x + columnBox.width + 1);
  await shot('2-column-1280', writer.locator('.laid-columns').first());

  // ---- in a section: a card ------------------------------------------------------------------------------------------
  await page.waitForFunction(() => document.querySelector('.ProseMirror .laid-section .writer-drawn[data-drawn="bookmark"] > .bookmark:not(.plain) .bookmark-title')?.textContent === 'A band across the page');

  // ---- on a phone: one to a line in the tab, nothing sideways ------------------------------------------------------
  await page.setViewportSize({ width: 390, height: 860 });
  // The side panel lies over the page on a phone: folded away, as a reader there has it.
  await sideSettled(page);
  const fold = page.getByRole('button', { name: 'Collapse the side panel', exact: true });
  if (await fold.first().isVisible().catch(() => false)) {
    await fold.first().click();
    await sideSettled(page);
  }
  await page.waitForFunction(() => !document.querySelector('.ProseMirror .tabs-panel:not([hidden])')?.classList.contains('bookmarks-wide'));
  await frames();
  [one, two] = await boxesIn(panel);
  said = JSON.stringify({ tab: await tabBox(), one, two });
  expect(`one to a line in the tab on a phone (${said})`, Math.abs(one.left - two.left) <= 1 && two.top >= one.bottom);
  const sideways = await page.evaluate(() => document.scrollingElement.scrollWidth - document.scrollingElement.clientWidth);
  expect(`nothing sideways on a phone (${sideways})`, sideways <= 0);
  await panel.locator('.writer-drawn[data-drawn="bookmark"]').first().scrollIntoViewIfNeeded();
  await shot('3-tab-390', panel.locator('.writer-tab-words'));
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('bookmarkholders: picks in a tab, a column and a section drawn as cards of what the factory kept; two to a line in a wide tab, one in a column and on a phone');
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  site.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
