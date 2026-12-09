// A page's bookmarks (card 967): a paragraph that is only a link outside is drawn as a card of the page it links to
// (the site's icon and name, its headline, a line of summary and its picture), which the factory fetched once as the
// bookmark was written; a run of them is a feed, two to a line where the page is wide and one where it is narrow, the
// two of a line as tall as each other with their footers on one line, a long headline beside a short one (card 1213;
// `bookmarks-4-even-1280.png`, `bookmarks-5-phone-390.png`). The
// summary written as the link's title (as LifeOS's daily note writes a pick) stands over the page's own. Pressed, a
// card's link is read in the drawer, and opens in a new tab with Ctrl; Edit as text, from the keyboard, shows its line. With the factory's setting off it
// is a plain card of its link's words. The site is on the machine's own loopback, which the `offline` gate lets be
// asked.
//
//   DAEMON=../target/debug/factory node scripts/bookmarks.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { createServer } from 'node:http';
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
const data = join(out, 'bookmarks-data');
const home = join(out, 'bookmarks-home');

/** A small blue PNG, the first article's picture; and a PNG of one pixel, the site's icon. */
const PICTURE = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAgAAAAGCAIAAABxZ0isAAAAEUlEQVR4nGNwy1uAFTEMpAQAngQ/wf7e24kAAAAASUVORK5CYII=', 'base64');
const ICON = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==', 'base64');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site: two articles that say what they are, one page that says nothing, its icon, and every request counted.
const meta = (title, summary, picture) =>
  `<!doctype html><html><head><title>${title} | Example</title><meta property="og:title" content="${title}"><meta property="og:description" content="${summary}"><meta property="og:site_name" content="Example Journal">${picture ? `<meta property="og:image" content="${picture}">` : ''}</head><body><p>${title}</p></body></html>`;
const pages = {
  '/queues': meta('Queues in practice', 'What the page says of itself, which the reader’s own line stands over.', '/queues.png'),
  '/pools': meta('Connection pools, sized: why the pool that is too large is slower than the one too small, and how to tell', 'Why the pool that is too large is slower than the one that is too small.', null),
  '/bare': '<!doctype html><html><body><p>Nothing about itself.</p></body></html>',
};
let asked = 0;
const site = createServer((request, answer) => {
  asked += 1;
  if (request.url === '/favicon.ico') return answer.writeHead(200, { 'content-type': 'image/png' }).end(ICON);
  if (request.url === '/queues.png') return answer.writeHead(200, { 'content-type': 'image/png' }).end(PICTURE);
  const page = pages[request.url];
  if (!page) return answer.writeHead(404).end();
  // Each refuses to be framed elsewhere, as most news sites do: beside, its article is read (card 1019).
  answer.writeHead(200, { 'content-type': 'text/html', 'x-frame-options': 'DENY' }).end(page);
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'bookmarks', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const turn = async (on) => {
    const turned = await asking('/icons/fetching', { method: 'PUT', body: JSON.stringify({ on }) });
    if (!turned.ok) throw new Error(`fetching was not turned ${on ? 'on' : 'off'}: ${await turned.text()}`);
  };
  await turn(true);
  // A daily note as LifeOS writes one (version 4): each pick a paragraph that is only its link, the reader's line as
  // the link's title.
  const body = [
    '## Reading',
    '',
    '### Systems',
    '',
    `[Queues](${where}/queues "The reader’s own line: read the second half first.")`,
    '',
    `[Pools](${where}/pools)`,
    '',
    `[Nothing said](${where}/bare)`,
    '',
    'Reading: 3 picked.',
    '',
  ].join('\n');
  const note = JSON.parse((await cli('page', 'make', '--discussion', 'Daily note', '--body', body, '--json')).stdout).id;
  // The factory fetches each bookmark once the page is written: that is what is waited for.
  const keptOf = async (path) => (await (await asking(`/bookmarks?url=${encodeURIComponent(where + path)}`)).json());
  for (let tries = 0; ; tries += 1) {
    const [queues, pools] = [await keptOf('/queues'), await keptOf('/pools')];
    if (queues.kept && queues.picture && pools.kept) break;
    if (tries > 100) throw new Error('expected the factory to keep what the bookmarked pages say of themselves');
    await new Promise((then) => setTimeout(then, 100));
  }
  const askedBefore = asked;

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
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.evaluate((to) => (location.hash = to), `#/topic/${encodeURIComponent(note)}`);
  const writer = page.locator(`.topic-page[data-topic="${note}"] .topic-post .ProseMirror`);
  await writer.locator('p', { hasText: 'Reading: 3 picked.' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  const frames = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));

  // ---- each bookmark a card, as the factory kept its page ---------------------------------------------------------
  const cards = writer.locator('.writer-drawn[data-drawn="bookmark"] .bookmark');
  await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 2).catch(async (err) => {
    throw new Error(`${err.message}; the page drew: ${await writer.evaluate((editor) => editor.innerHTML.slice(0, 3000))}`);
  });
  expect(`three cards (${await cards.count()})`, (await cards.count()) === 3);
  const [queues, pools, bare] = [cards.nth(0), cards.nth(1), cards.nth(2)];
  expect('the page’s own headline', (await queues.locator('.bookmark-title').textContent()) === 'Queues in practice');
  expect('the reader’s own line over the page’s summary', (await queues.locator('.bookmark-summary').textContent()) === 'The reader’s own line: read the second half first.');
  expect('the page’s summary where nobody wrote one', (await pools.locator('.bookmark-summary').textContent()).startsWith('Why the pool'));
  expect('the site’s name as the page says it', (await queues.locator('.bookmark-site-name').textContent()) === 'Example Journal');
  await page
    .waitForFunction(() => document.querySelector('.ProseMirror .bookmark-picture')?.naturalWidth > 0 && document.querySelector('.ProseMirror img.bookmark-icon')?.naturalWidth > 0)
    .catch(async (err) => {
      const drawn = await queues.evaluate(async (card) => JSON.stringify(await Promise.all([...card.querySelectorAll('img')].map(async (img) => { const r = await fetch(img.src); return [img.className, img.complete, img.naturalWidth, r.status, r.headers.get('content-type'), (await r.arrayBuffer()).byteLength]; }))));
      const kept = await Promise.all(['/api/icons/' + encodeURIComponent(where.slice(7)), `/api/bookmarks/picture?url=${encodeURIComponent(where + '/queues')}`].map(async (path) => `${path}: ${(await fetch(url + path, { headers: { authorization: `Bearer ${key}` } })).status}`));
      throw new Error(`${err.message}; the card: ${drawn}; the factory: ${kept.join(', ')}`);
    });
  expect('the picture read from the factory', (await queues.locator('.bookmark-picture').getAttribute('src')).startsWith('/api/bookmarks/picture?url='));
  expect('no picture where the page names none', (await pools.locator('.bookmark-picture').count()) === 0);
  expect('a plain card of the link’s words where the page said nothing of itself', (await bare.getAttribute('class')).includes('plain') && (await bare.locator('.bookmark-title').textContent()) === 'Nothing said');
  expect('the line of the link out of sight', await page.evaluate(() => [...document.querySelectorAll('.ProseMirror p')].every((p) => !p.textContent.startsWith('Queues') || p.offsetParent === null)));

  // ---- each card laid out by its own width (card 1047): narrow, its picture on top across it; wide, at its side ------
  const seen = new Set();
  const laidByWidth = async (where) => {
    const laid = await queues.evaluate((card) => {
      const box = (one) => one.getBoundingClientRect();
      const c = box(card), p = box(card.querySelector('.bookmark-picture')), w = box(card.querySelector('.bookmark-words'));
      return { width: Math.round(c.width), picture: { x: p.x, y: p.y, width: p.width, bottom: p.bottom, right: p.right }, words: { x: w.x, y: w.y, right: w.right } };
    });
    const said = `${where}: ${JSON.stringify(laid)}`;
    if (laid.width <= 460) {
      seen.add('narrow');
      expect(`a narrow card's picture on top across it (${said})`, laid.picture.bottom <= laid.words.y + 1 && laid.picture.width >= laid.width - 3);
    } else {
      seen.add('wide');
      expect(`a wide card's picture at its side (${said})`, laid.picture.x >= laid.words.right - 1 && laid.picture.width < laid.width / 2);
    }
  };

  // ---- the two cards of a line as tall as each other, their footers on one line (card 1213) -------------------------
  /** Each card's box, its footer's (the site and the day) and its picture's, in the order of the page. */
  const laidCards = () =>
    writer.evaluate((editor) =>
      [...editor.querySelectorAll('.writer-drawn[data-drawn="bookmark"] > .bookmark')].map((card) => {
        const box = (one) => (one ? one.getBoundingClientRect().toJSON() : null);
        return { card: box(card), site: box(card.querySelector('.bookmark-site')), picture: box(card.querySelector('.bookmark-picture')) };
      }),
    );
  const evenLine = async (width) => {
    await frames();
    const [left, right] = await laidCards();
    const said = `at ${width}: ${JSON.stringify([left, right])}`;
    expect(`the two of a line side by side, ${said}`, Math.abs(left.card.top - right.card.top) <= 1 && right.card.left > left.card.right);
    expect(`the two of a line as tall as each other, ${said}`, Math.abs(left.card.height - right.card.height) <= 1);
    expect(`their footers on one line at their feet, ${said}`, Math.abs(left.site.bottom - right.site.bottom) <= 1 && left.card.bottom - left.site.bottom <= 14);
    // A picture keeps its own height over the words, however tall its card is made.
    expect(`the picture its own height over the words, ${said}`, left.picture && left.picture.height <= 140 && left.picture.bottom <= left.site.top);
  };

  // ---- a feed: two to a line where the page is wide ----------------------------------------------------------------
  const boxes = async () => Promise.all([queues, pools, bare].map((card) => card.boundingBox()));
  let [one, two, three] = await boxes();
  const wide = await writer.evaluate((editor) => editor.classList.contains('bookmarks-wide'));
  expect(`the page wide enough for two (${await writer.evaluate((editor) => editor.clientWidth)})`, wide);
  expect(`the first two side by side (${JSON.stringify([one, two])})`, Math.abs(one.y - two.y) < 2 && two.x > one.x + one.width && two.x - (one.x + one.width) < 16);
  expect(`the third under the first (${JSON.stringify([one, three])})`, Math.abs(three.x - one.x) < 2 && three.y > one.y + one.height);
  const writerBox = await writer.boundingBox();
  expect(`the two filling the line (${JSON.stringify([writerBox, one, two])})`, Math.abs(one.x - writerBox.x) < 24 && two.x + two.width <= writerBox.x + writerBox.width + 1);
  await laidByWidth('two to a line');
  await evenLine(1400);
  await page.screenshot({ path: `${out}/bookmarks-1-feed.png`, clip: { x: one.x - 20, y: one.y - 60, width: Math.min(1100, two.x + two.width - one.x + 40), height: three.y + three.height - one.y + 120 } });

  // ---- one to a line where it is narrow ------------------------------------------------------------------------------
  await page.setViewportSize({ width: 600, height: 900 });
  await page.waitForFunction(() => !document.querySelector('.ProseMirror')?.classList.contains('bookmarks-wide') || document.querySelector('.ProseMirror').clientWidth >= 640);
  if (!(await writer.evaluate((editor) => editor.classList.contains('bookmarks-wide')))) {
    [one, two, three] = await boxes();
    expect(`one to a line, narrow (${JSON.stringify([one, two, three])})`, Math.abs(one.x - two.x) < 2 && two.y > one.y + one.height && three.y > two.y + two.height);
    await laidByWidth('one to a line');
    // No picture of it: the side panel lies over the page as narrow as this.
  } else throw new Error(`expected the page narrower than two cards at 600 across (${await writer.evaluate((editor) => editor.clientWidth)})`);
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.waitForFunction(() => document.querySelector('.ProseMirror')?.classList.contains('bookmarks-wide'));
  expect(`a card seen both narrow and wide (${[...seen].join(', ')})`, seen.has('narrow') && seen.has('wide'));
  // At 1280 the two of a line even (card 1213); on a phone, one to a line, each as tall as it is, nothing made taller.
  const feedShot = async (name) => {
    await page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
    await frames();
    const cards = await laidCards();
    const view = page.viewportSize();
    const x = Math.max(0, Math.min(...cards.map((one) => one.card.left)) - 12);
    const y = Math.max(0, cards[0].card.top - 12);
    await page.screenshot({ path: `${out}/bookmarks-${name}.png`, clip: { x, y, width: Math.min(view.width - x, Math.max(...cards.map((one) => one.card.right)) - x + 12), height: Math.min(view.height - y, Math.max(...cards.map((one) => one.card.bottom)) - y + 12) } });
  };
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.waitForFunction(() => document.querySelector('.ProseMirror')?.classList.contains('bookmarks-wide'));
  await evenLine(1280);
  await feedShot('4-even-1280');
  const reopened = async () => {
    await page.reload();
    await writer.locator('p', { hasText: 'Reading: 3 picked.' }).waitFor();
    await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null && document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 2);
    await frames();
  };
  await page.setViewportSize({ width: 390, height: 860 });
  await reopened();
  const phone = await laidCards();
  const heldTo = await writer.evaluate((editor) => [...editor.querySelectorAll('.writer-drawn[data-drawn="bookmark"]')].map((one) => one.style.minHeight));
  expect(`one to a line on a phone (${JSON.stringify(phone)})`, Math.abs(phone[0].card.left - phone[1].card.left) <= 1 && phone[1].card.top >= phone[0].card.bottom);
  expect(`nothing made taller on a phone (${JSON.stringify(heldTo)})`, heldTo.every((one) => one === ''));
  await feedShot('5-phone-390');
  await page.setViewportSize({ width: 1400, height: 900 });
  await reopened();
  await page.waitForFunction(() => document.querySelector('.ProseMirror')?.classList.contains('bookmarks-wide'));

  // ---- pressed, a card's link is read beside, chosen at the pointer (cards 966, 1019); with Ctrl, in a new tab -------------------------------
  await queues.locator('.bookmark-title').click();
  await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).click();
  await page.locator('.drawer .article-title', { hasText: 'Queues in practice' }).waitFor();
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const tab = context.waitForEvent('page');
  await page.keyboard.down('Control');
  await queues.locator('.bookmark-title').click();
  await page.keyboard.up('Control');
  const article = await tab;
  await article.waitForLoadState();
  expect(`the article opened in a new tab (${article.url()})`, article.url() === `${where}/queues`);
  await article.close();

  // ---- from the keyboard: chosen whole, and Enter shows its line ----------------------------------------------------
  const after = writer.locator('p', { hasText: 'Reading: 3 picked.' });
  const afterBox = await after.boundingBox();
  await page.mouse.click(afterBox.x + 2, afterBox.y + afterBox.height / 2);
  await page.keyboard.press('Home');
  await page.keyboard.press('ArrowUp');
  await frames();
  expect('the last card chosen whole', await page.evaluate(() => document.querySelector('.ProseMirror .writer-drawn.chosen .bookmark.plain') !== null));
  await page.keyboard.press('Enter');
  await writer.locator('p a', { hasText: 'Nothing said' }).waitFor();
  expect('its line shown, the link it is', (await writer.locator('p a', { hasText: 'Nothing said' }).getAttribute('href')) === `${where}/bare`);
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .writer-drawn[data-drawn="bookmark"]').length === 3);

  // ---- viewing asks the site nothing; turned off, plain cards ---------------------------------------------------------
  expect(`the site asked by the drawer once and the tab, never by the page viewed (${asked - askedBefore} asked)`, asked - askedBefore === 2);
  await turn(false);
  await page.waitForFunction(() => [...document.querySelectorAll('.ProseMirror .bookmark')].every((card) => card.classList.contains('plain')) && !document.querySelector('.ProseMirror .bookmark-picture'));
  expect('the link’s words as the headline, with the setting off', (await queues.locator('.bookmark-title').textContent()) === 'Queues');
  expect('the reader’s own line kept, with the setting off', (await queues.locator('.bookmark-summary').textContent()).startsWith('The reader’s own line'));
  [one] = await boxes();
  await page.screenshot({ path: `${out}/bookmarks-3-off.png`, clip: { x: one.x - 20, y: one.y - 20, width: 1000, height: 260 } });
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('bookmarks: cards as the factory kept their pages, a feed two to a line where wide, the two of a line as tall as each other with their footers on one line, a press reading the link in the drawer and Ctrl opening it, Edit as text, plain cards with the setting off');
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
