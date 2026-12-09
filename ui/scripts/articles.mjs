// A link to somewhere outside read in the drawer (card 966): a click on a page's link opens the drawer on its article,
// as the factory read it out of the page it fetched once, with nothing of the page round it (its menus, its footer),
// its site and Open in browser in the drawer's head, its one line (card 1214), and its headline; a page kept for
// subscribers, or drawn by its own scripts, says so; set to the browser, a click opens a tab and Ctrl with a click the
// drawer, and the article is read again from what the factory kept. The site is on the machine's own loopback, which
// the `offline` gate lets be asked.
//
//   DAEMON=../target/debug/factory node scripts/articles.mjs [out-dir]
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
const data = join(out, 'articles-data');
const home = join(out, 'articles-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site: an article inside a page of menus and a footer, one kept for subscribers, one drawn by its scripts.
const pages = {
  '/story': `<!doctype html><html><head><title>The story | Example</title><meta property="og:title" content="How queues back up"><meta property="og:site_name" content="Example Journal"></head>
    <body><nav><a href="/">Home</a> <a href="/world">World news, and more of it</a></nav>
    <article><h1>How queues back up</h1>
    <p>A queue backs up when work comes faster than it goes, and the tail is where that shows first, as <a href="/notes">the notes</a> say.</p>
    <h2>What to watch</h2><ul><li>The longest wait</li><li>The ninety-ninth percentile</li></ul>
    <blockquote><p>A queue is a promise to wait.</p></blockquote>
    <p>And then the closing paragraph, long enough to be read as part of the article, which it is, with a comma.</p></article>
    <footer><p>The footer of the site, with its address, its copyright and its many links.</p></footer></body></html>`,
  '/kept': `<html><head><script type="application/ld+json">{"isAccessibleForFree": false}</script></head><body><article><p>The first lines, which anybody may read before the rest is kept for subscribers.</p></article></body></html>`,
  '/app': `<html><head><script src="/bundle.js"></script></head><body><div id="root"></div></body></html>`,
};
let asked = 0;
const site = createServer((request, answer) => {
  asked += 1;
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
  const key = JSON.parse((await cli('key', 'articles', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const turned = await asking('/icons/fetching', { method: 'PUT', body: JSON.stringify({ on: true }) });
  if (!turned.ok) throw new Error(`fetching was not turned on: ${await turned.text()}`);
  const body = `Today: [the story](${where}/story), [the kept one](${where}/kept) and [the app](${where}/app).\n`;
  const reading = JSON.parse((await cli('page', 'make', '--discussion', 'Reading', '--body', body, '--json')).stdout).id;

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
  let opened = [];
  context.on('page', (one) => opened.push(one));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.evaluate((to) => (location.hash = to), `#/topic/${encodeURIComponent(reading)}`);
  const writer = page.locator(`.topic-page[data-topic="${reading}"] .topic-post .ProseMirror`);
  await writer.locator('p', { hasText: 'Today:' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  const drawn = page.locator('.drawer .article-read');
  const close = async () => {
    await page.locator('.drawer .drawer-fold').click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
  };
  // A press offers both ways at the pointer until the reader says one (card 1019): Open beside is chosen.
  const beside = async (link) => {
    await link.click();
    await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).click();
  };

  // ---- a click reads the article in the drawer: its headline, its site, its words, nothing of the page round it ------
  await beside(writer.locator(`a[href="${where}/story"]`));
  await drawn.locator('.article-title', { hasText: 'How queues back up' }).waitFor();
  // The drawer's head its one line (card 1214): the site, then Open in browser and the », nothing of a line of its own between it and the article.
  expect('the site named at its head', (await page.locator('.drawer .drawer-head .panel-top-title').textContent()).includes(new URL(where).host));
  expect('no line of the site under the head', (await drawn.locator('.article-head, .article-site').count()) === 0);
  const words = await drawn.locator('.article-words').textContent();
  expect(`its words read (${words})`, words.includes('A queue backs up when work comes faster') && words.includes('What to watch') && words.includes('The longest wait') && words.includes('a promise to wait'));
  expect(`nothing of the page round it (${words})`, !words.includes('footer of the site') && !words.includes('World news'));
  expect('its headline said once', (await drawn.locator('.article-heading', { hasText: 'How queues back up' }).count()) === 0);
  expect('a link of the article made whole', (await drawn.locator('.article-words a', { hasText: 'the notes' }).getAttribute('href')) === `${where}/notes`);
  expect(`no tab opened (${opened.length})`, opened.length === 0);
  const box = await page.locator('.drawer').boundingBox();
  await page.screenshot({ path: `${out}/articles-1-read.png`, clip: { x: box.x, y: box.y, width: box.width, height: Math.min(box.height, 640) } });

  // ---- Open in browser, at its head --------------------------------------------------------------------------------
  const tab = context.waitForEvent('page');
  await page.locator('.drawer .drawer-head').getByRole('button', { name: 'Open in browser' }).click();
  const story = await tab;
  await story.waitForLoadState();
  expect(`the story opened in a new tab (${story.url()})`, story.url() === `${where}/story`);
  await story.close();
  opened = [];
  await close();

  // ---- a page kept for subscribers, and one drawn by its scripts, say so -------------------------------------------
  await beside(writer.locator(`a[href="${where}/kept"]`));
  await drawn.locator('.article-said', { hasText: 'for its subscribers' }).waitFor();
  expect('what anybody may read of it, read', (await drawn.locator('.article-words').textContent()).includes('The first lines'));
  const keptBox = await page.locator('.drawer').boundingBox();
  await page.screenshot({ path: `${out}/articles-2-kept.png`, clip: { x: keptBox.x, y: keptBox.y, width: keptBox.width, height: 260 } });
  await close();
  await beside(writer.locator(`a[href="${where}/app"]`));
  await drawn.locator('.article-said', { hasText: 'its own scripts' }).waitFor();
  await close();

  // ---- the reader's setting the browser: a click opens a tab, Ctrl with a click the drawer ---------------------------
  const askedBefore = asked;
  await page.locator('.rail').waitFor();
  const set = await asking('/appearance', { method: 'PUT', body: JSON.stringify({ links: 'browser' }) });
  if (!set.ok) throw new Error(`the setting was not kept: ${await set.text()}`);
  await page.waitForFunction(() => JSON.parse(localStorage.getItem('client.appearance') ?? '{}').links === 'browser');
  const second = context.waitForEvent('page');
  await writer.locator(`a[href="${where}/story"]`).click();
  const again = await second;
  await again.waitForLoadState();
  expect(`a click opening a tab, the setting the browser (${again.url()})`, again.url() === `${where}/story`);
  await again.close();
  opened = [];
  await page.keyboard.down('Control');
  await writer.locator(`a[href="${where}/story"]`).click();
  await page.keyboard.up('Control');
  await drawn.locator('.article-title', { hasText: 'How queues back up' }).waitFor();
  expect(`no tab for Ctrl with a click, the setting the browser (${opened.length})`, opened.length === 0);
  expect(`the article read again from what was kept: the site asked by the tab alone (${asked - askedBefore})`, asked - askedBefore === 1);
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('articles: a link read in the drawer with nothing of its page round it, Open in browser, kept and scripted pages said so, the setting and Ctrl turning where it opens');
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
