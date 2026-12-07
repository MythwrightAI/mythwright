// A page's links as Notion has them (cards 963, 964 and 966): an outside link has its site's small icon before it, as
// the factory fetched it once the link was written, is read in the drawer as it is clicked, and opens in a new tab as
// it is clicked once the reader's setting says the browser; a click on a link the caret
// is already in places the caret; Ctrl with a click on a paragraph places the caret there and never chooses the
// paragraph whole (no box round it); Ctrl with a click on a link opens it the other way. With the factory's setting off, a link has
// a plain mark. The site is on the machine's own loopback, which the `offline` gate lets be asked.
//
//   DAEMON=../target/debug/factory node scripts/linkclicks.mjs [out-dir]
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
const data = join(out, 'linkclicks-data');
const home = join(out, 'linkclicks-home');

/** A PNG of one pixel, the site's icon. */
const ICON = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==', 'base64');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site a link names: its icon and an article, each request counted.
let asked = 0;
const site = createServer((request, answer) => {
  asked += 1;
  if (request.url === '/favicon.ico') return answer.writeHead(200, { 'content-type': 'image/png' }).end(ICON);
  // It refuses to be framed elsewhere, as most news sites do: beside, its article is read (card 1019).
  answer.writeHead(200, { 'content-type': 'text/html', 'x-frame-options': 'DENY' }).end('<!doctype html><title>The article</title><p>The article.</p>');
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'links', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const turned = await asking('/icons/fetching', { method: 'PUT', body: JSON.stringify({ on: true }) });
  if (!turned.ok) throw new Error(`fetching icons was not turned on: ${await turned.text()}`);
  const body = `Reading: [the article](http://${where}/article) for today.\n\nA paragraph to press in, with Ctrl held, which is not chosen whole.\n`;
  const reading = JSON.parse((await cli('page', 'make', '--discussion', 'Reading', '--body', body, '--json')).stdout).id;
  // The factory asks the site for its icon once the page is written: that is what is waited for.
  for (let tries = 0; ; tries += 1) {
    if ((await asking(`/icons/${where}`)).ok) break;
    if (tries > 100) throw new Error('expected the factory to keep the site\'s icon');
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
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: process.env.SCHEME ?? 'dark' });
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
  await writer.locator('p', { hasText: 'Reading:' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  const frames = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));

  // ---- the site's icon, drawn just before the link, from the factory -------------------------------------------
  const link = writer.locator(`a[href="http://${where}/article"]`);
  const icon = writer.locator('.link-site img');
  await icon.waitFor();
  await page.waitForFunction(() => document.querySelector('.ProseMirror .link-site img')?.naturalWidth > 0);
  const [iconBox, linkBox] = [await icon.boundingBox(), await link.boundingBox()];
  expect(`the icon just before the link, on its line (${JSON.stringify(iconBox)} and ${JSON.stringify(linkBox)})`, iconBox.x + iconBox.width <= linkBox.x + 1 && linkBox.x - (iconBox.x + iconBox.width) < 8 && Math.abs(iconBox.y + iconBox.height / 2 - (linkBox.y + linkBox.height / 2)) < 6);
  expect('the icon read from the factory', (await icon.getAttribute('src')).startsWith(`/api/icons/${encodeURIComponent(where)}?by=`));
  await page.screenshot({ path: `${out}/linkclicks-1-icon.png`, clip: { x: linkBox.x - 60, y: linkBox.y - 30, width: 520, height: 120 } });

  // ---- a click on the link offers both ways, and Open beside reads it in the drawer (cards 966, 1019) ---------
  // Twice: a press that opens a link leaves the caret where it was, so the same link pressed again opens again.
  for (let time = 1; time <= 2; time += 1) {
    // Both ways offered at the pointer, until the reader says one (card 1019): Open beside chosen.
    await link.click();
    await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).click();
    await page.locator('.drawer .article-read').waitFor();
    expect(`no tab opened for a click that reads the link in the drawer, time ${time} (${opened.length})`, opened.length === 0);
    expect(`the caret not put in the link by the press, time ${time}`, await page.evaluate(() => !getSelection()?.anchorNode?.parentElement?.closest('.ProseMirror a[href^="http"]')));
    await page.locator('.drawer .drawer-fold').click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
  }

  // ---- set to the browser, a click on the link opens it in a new tab -------------------------------------------
  await asking('/appearance', { method: 'PUT', body: JSON.stringify({ links: 'browser' }) });
  await page.waitForFunction(() => JSON.parse(localStorage.getItem('client.appearance') ?? '{}').links === 'browser');
  for (let time = 1; time <= 2; time += 1) {
    const tab = context.waitForEvent('page');
    await link.click();
    const article = await tab;
    await article.waitForLoadState();
    expect(`the article opened in a new tab, time ${time} (${article.url()})`, article.url() === `http://${where}/article`);
    await article.close();
  }
  opened = [];

  // ---- a click on the link with the caret in it already places the caret ---------------------------------------
  // The caret put in it from the keyboard: at the end of the line, then back into the link's words.
  const readingLine = writer.locator('p', { hasText: 'Reading:' });
  const lineBox = await readingLine.boundingBox();
  await page.mouse.click(lineBox.x + lineBox.width - 2, lineBox.y + lineBox.height / 2);
  for (let back = 0; back < ' for today.'.length + 3; back += 1) await page.keyboard.press('ArrowLeft');
  await frames();
  expect('the caret in the link', await page.evaluate(() => Boolean(getSelection()?.anchorNode?.parentElement?.closest('a[href^="http"]'))));
  const inLink = await link.boundingBox();
  await page.mouse.click(inLink.x + inLink.width / 2, inLink.y + inLink.height / 2);
  await frames();
  expect(`no tab opened for a click on the link the caret was in (${opened.length})`, opened.length === 0);
  expect('the caret still in the link, placed there', await page.evaluate(() => getSelection()?.isCollapsed && Boolean(getSelection()?.anchorNode?.parentElement?.closest('a[href^="http"]'))));

  // ---- Ctrl with a click on a paragraph places the caret, and draws no box round it -----------------------------
  const plain = writer.locator('p', { hasText: 'A paragraph to press in' });
  const plainBox = await plain.boundingBox();
  await page.keyboard.down('Control');
  await page.mouse.click(plainBox.x + plainBox.width / 3, plainBox.y + plainBox.height / 2);
  await page.keyboard.up('Control');
  await frames();
  const chosen = await page.evaluate(() => {
    const selection = getSelection();
    return {
      whole: document.querySelector('.ProseMirror .ProseMirror-selectednode') !== null,
      caret: Boolean(selection?.isCollapsed && selection.anchorNode?.parentElement?.closest('p')?.textContent?.startsWith('A paragraph to press in')),
    };
  });
  expect(`Ctrl with a click choosing no paragraph whole (${JSON.stringify(chosen)})`, !chosen.whole);
  expect(`the caret where Ctrl and the click put it (${JSON.stringify(chosen)})`, chosen.caret);
  await page.screenshot({ path: `${out}/linkclicks-2-ctrl.png`, clip: { x: plainBox.x - 20, y: plainBox.y - 40, width: 640, height: 120 } });

  // ---- Ctrl with a click on the link opens it the other way: in the drawer, the reader's setting the browser -------
  await page.keyboard.down('Control');
  await link.click();
  await page.keyboard.up('Control');
  await page.locator('.drawer .article-read').waitFor();
  expect(`no tab opened for Ctrl with a click, the setting the browser (${opened.length})`, opened.length === 0);
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ---- viewing a page asks the site nothing more than the tabs did; turned off, a plain mark --------------------
  expect(`the site asked by the drawer once and the two tabs, never for its icon by the page (${asked - askedBefore} asked)`, asked - askedBefore === 3);
  const off = await asking('/icons/fetching', { method: 'PUT', body: JSON.stringify({ on: false }) });
  if (!off.ok) throw new Error('fetching icons was not turned off');
  await page.waitForFunction(() => document.querySelector('.ProseMirror .link-site') !== null && document.querySelector('.ProseMirror .link-site img') === null);
  const mark = await writer.locator('.link-site').boundingBox();
  expect('a plain mark before the link, with the setting off', mark && mark.width > 4);
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('linkclicks: the icon before the link, a click opening it, the caret placed where it was, Ctrl choosing nothing whole');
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
