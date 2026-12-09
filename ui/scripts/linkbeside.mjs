// A daily note's bookmarks opened beside it (cards 1018 and 1019). The note is a document of a project's library written
// by a blueprint through the runner's file action, as LifeOS writes one, and nobody's edit: its bookmarks are still
// fetched once as it is written, each card with its picture, its site's icon and, at the right of the site's line, the
// day the article was written where its page says one. Pressed, a card offers both ways at the pointer, Open in a browser
// tab and Open beside, each with its keys; Open beside shows the page itself in a frame where the site lets itself be
// framed, and otherwise the article as the factory read it, its picture over it, with Open in browser in the drawer's head, and
// nothing said of the page it was opened from. Ctrl with a press opens a browser tab; Alt+Enter on a card opens it
// beside, Alt+Shift+Enter in a tab. Viewing the note asks the site nothing. At 1280 and at a phone's 390 across. The
// site is on the machine's own loopback, which the `offline` gate lets be asked.
//
//   DAEMON=../target/debug/factory node scripts/linkbeside.mjs [out-dir]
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
const data = join(out, 'linkbeside-data');
const home = join(out, 'linkbeside-home');

/** A small blue PNG, the refusing article's picture; and a PNG of one pixel, the site's icon. */
const PICTURE = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAgAAAAGCAIAAABxZ0isAAAAEUlEQVR4nGNwy1uAFTEMpAQAngQ/wf7e24kAAAAASUVORK5CYII=', 'base64');
const ICON = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==', 'base64');

/** The blueprint that writes the note, as LifeOS's does: through the runner's file action, never as a person's edit. */
const DAILY = `
var meta = { name: "daily", takes: [{ name: "note", kind: "text" }], does: ["fs.write"], ends: ["written"] };
function next(view) {
  if ((view.done || []).length) return { end: "written" };
  return { do: [{ key: "note", do: "fs.write", with: { path: "docs/days/sunday.md", content: view.about.note } }] };
}
`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site: an article that refuses to be framed elsewhere, as most news sites do, and one that lets itself be.
const story = (title, more) =>
  `<!doctype html><html><head><title>${title} | Example</title><meta property="og:title" content="${title}"><meta property="og:site_name" content="Example Journal">${more}</head>` +
  `<body><nav>Home · World · Sport</nav><article><h1>${title}</h1><p>The first paragraph of ${title.toLowerCase()}, long enough to be counted as words of an article and read as one.</p>` +
  `<p>A second paragraph, which says more of it in words enough that the factory reads it as the article and not as a menu round it.</p></article><footer><p>The footer of the site.</p></footer></body></html>`;
const pages = {
  '/refuses': {
    head: { 'x-frame-options': 'DENY', 'content-security-policy': "frame-ancestors 'none'" },
    body: story('Queues that refuse', `<meta property="og:description" content="Why the slowest one sets the pace."><meta property="og:image" content="/queues.png"><meta property="article:published_time" content="2026-12-05T08:30:00+01:00">`),
  },
  '/framed': { head: {}, body: story('Pools that frame', `<meta property="og:description" content="A page that may be shown anywhere.">`) },
};
const counted = {};
let asked = 0;
const site = createServer((request, answer) => {
  asked += 1;
  counted[request.url] = (counted[request.url] ?? 0) + 1;
  if (request.url === '/favicon.ico') return answer.writeHead(200, { 'content-type': 'image/png' }).end(ICON);
  if (request.url === '/queues.png') return answer.writeHead(200, { 'content-type': 'image/png' }).end(PICTURE);
  const page = pages[request.url];
  if (!page) return answer.writeHead(404).end();
  answer.writeHead(200, { 'content-type': 'text/html; charset=utf-8', ...page.head }).end(page.body);
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'beside', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const sent = async (path, body) => {
    const answer = await asking(path, { method: 'POST', body: JSON.stringify(body) });
    const said = await answer.json();
    if (!answer.ok) throw new Error(`POST ${path}: ${JSON.stringify(said)}`);
    return said;
  };
  const turned = await asking('/icons/fetching', { method: 'PUT', body: JSON.stringify({ on: true }) });
  if (!turned.ok) throw new Error(`fetching was not turned on: ${await turned.text()}`);
  await cli('project', 'create', '--bare', 'Lifeos');
  await cli('apply', 'std/docs', '--project', 'lifeos');
  // The note, written by a blueprint: a day's Reading, each pick a paragraph that is only its link.
  const loaded = await sent('/blueprints', { source: DAILY, file: 'daily.js' });
  const note = ['# Sunday', '', '## Reading', '', `[Queues](${where}/refuses "The reader’s own line.")`, '', `[Pools](${where}/framed)`, '', 'Read: 2 picked.', ''].join('\n');
  const applied = await sent('/apply', { blueprint: `daily@${loaded.version}`, project: 'lifeos', params: { note }, wait: true });
  if (applied.finished?.status !== 'ok') throw new Error(`the note was not written: ${JSON.stringify(applied)}`);
  // The factory fetches each bookmark and the site's icon once the note is written: that is what is waited for.
  const keptOf = async (path) => (await (await asking(`/bookmarks?url=${encodeURIComponent(where + path)}`)).json());
  for (let tries = 0; ; tries += 1) {
    const [refuses, framed, icon] = [await keptOf('/refuses'), await keptOf('/framed'), await asking(`/icons/${where.slice(7)}`)];
    if (refuses.kept && refuses.picture && framed.kept && icon.ok) {
      if (refuses.framed !== false || framed.framed !== true) throw new Error(`expected the framing each page said kept: ${JSON.stringify([refuses, framed])}`);
      if (refuses.published !== '2026-12-05' || framed.published !== null) throw new Error(`expected the day each page said kept: ${JSON.stringify([refuses, framed])}`);
      break;
    }
    if (tries > 100) throw new Error(`expected the factory to fetch what a blueprint's note bookmarks: ${JSON.stringify([refuses, framed, icon.status])}`);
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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.goto(`${url}/lifeos/docs/days/sunday.md`);
  const writer = page.locator('.topic-page .ProseMirror');
  await writer.locator('p', { hasText: 'Read: 2 picked.' }).waitFor();
  const cards = writer.locator('.writer-drawn[data-drawn="bookmark"] .bookmark');
  await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 2).catch(async (err) => {
    throw new Error(`${err.message}; the page drew: ${await writer.evaluate((editor) => editor.innerHTML.slice(0, 3000))}`);
  });
  const [refuses, framed] = [cards.nth(0), cards.nth(1)];
  const menu = page.getByRole('menu');
  const drawer = page.locator('.drawer');
  // Shown once nothing on the page is moving: the drawer slid in, the menu faded in.
  const settled = () => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
  const close = async () => {
    await page.locator('.drawer .drawer-fold').click();
    await drawer.waitFor({ state: 'detached' });
  };

  const atWidth = async (width) => {
    // ---- each card with its picture, its site's icon and the day it was written -------------------------------------
    await page.waitForFunction(() => document.querySelector('.ProseMirror .bookmark-picture')?.naturalWidth > 0 && [...document.querySelectorAll('.ProseMirror img.bookmark-icon')].length === 2 && [...document.querySelectorAll('.ProseMirror img.bookmark-icon')].every((icon) => icon.naturalWidth > 0));
    expect('the day the article was written, as the page says it', (await refuses.locator('.bookmark-date').textContent()) === '5 Dec 2026');
    expect('no day where the page says none', (await framed.locator('.bookmark-date').count()) === 0);
    const [site, day] = [await refuses.locator('.bookmark-site').boundingBox(), await refuses.locator('.bookmark-date').boundingBox()];
    const words = await refuses.locator('.bookmark-words').boundingBox();
    expect(`the day at the right of the site's line (${JSON.stringify([site, day, words])})`, Math.abs(day.x + day.width - (words.x + words.width)) < 20 && day.y >= site.y - 1 && day.y + day.height <= site.y + site.height + 1);
    await settled();
    const one = await refuses.boundingBox();
    await page.screenshot({ path: `${out}/linkbeside-1-cards-${width}.png`, clip: { x: Math.max(0, one.x - 12), y: Math.max(0, one.y - 12), width: Math.min(width - Math.max(0, one.x - 12), 1000), height: Math.min(one.height * (width < 600 ? 2 : 1) + 60, 520) } });

    // ---- pressed, both ways offered at the pointer, each with its keys --------------------------------------------------
    const title = await refuses.locator('.bookmark-title').boundingBox();
    await page.mouse.click(title.x + 10, title.y + title.height / 2);
    await menu.waitFor();
    const lines = await menu.getByRole('menuitem').allTextContents();
    expect(`the two ways, with their keys (${JSON.stringify(lines)})`, lines.length === 2 && lines[0].startsWith('Open in a browser tab') && lines[0].includes('Alt') && lines[0].includes('Shift') && lines[1].startsWith('Open beside') && lines[1].includes('Alt'));
    await settled();
    const at = await menu.boundingBox();
    expect(`the menu at the pointer (${JSON.stringify([at, title])})`, Math.abs(at.x - (title.x + 10)) < 40 && Math.abs(at.y - (title.y + title.height / 2)) < 60);
    await page.screenshot({ path: `${out}/linkbeside-2-menu-${width}.png`, clip: { x: Math.max(0, at.x - 60), y: Math.max(0, at.y - 60), width: Math.min(420, width - Math.max(0, at.x - 60)), height: at.height + 120 } });

    // ---- Open beside: the article as the factory read it, where the page refuses frames ---------------------------------
    await menu.getByRole('menuitem', { name: /^Open beside/ }).click();
    await drawer.locator('.article-title', { hasText: 'Queues that refuse' }).waitFor();
    await page.waitForFunction(() => document.querySelector('.drawer .article-picture')?.naturalWidth > 0);
    const read = await drawer.locator('.article-words').textContent();
    expect(`its words read (${read})`, read.includes('The first paragraph of queues that refuse'));
    expect('Open in browser at its head', (await drawer.locator('.drawer-head').getByRole('button', { name: 'Open in browser' }).count()) === 1);
    const said = await drawer.textContent();
    expect(`nothing said of the page it was opened from (${said})`, !said.includes('is a document') && !said.includes('a page of a wiki') && (await drawer.locator('.article-said').count()) === 0);
    expect('no frame where the page refuses frames', (await drawer.locator('iframe').count()) === 0);
    await settled();
    let box = await drawer.boundingBox();
    await page.screenshot({ path: `${out}/linkbeside-3-article-${width}.png`, clip: { x: Math.max(0, box.x), y: Math.max(0, box.y), width: Math.min(box.width, width - Math.max(0, box.x)), height: Math.min(box.height, 700) } });
    await close();

    // ---- Open beside: the page itself, framed, where it lets itself be ---------------------------------------------------
    const other = await framed.locator('.bookmark-title').boundingBox();
    await page.mouse.click(other.x + 10, other.y + other.height / 2);
    await menu.getByRole('menuitem', { name: /^Open beside/ }).click();
    const frame = drawer.locator('iframe.beside-frame');
    await frame.waitFor();
    await page.frameLocator('.drawer iframe.beside-frame').frameLocator('iframe').locator('h1', { hasText: 'Pools that frame' }).waitFor();
    const framedBox = await frame.boundingBox();
    await settled();
    expect(`the frame filling the drawer (${JSON.stringify(framedBox)})`, framedBox.height > 300 && framedBox.width > Math.min(300, width - 40));
    box = await drawer.boundingBox();
    await page.screenshot({ path: `${out}/linkbeside-4-framed-${width}.png`, clip: { x: Math.max(0, box.x), y: Math.max(0, box.y), width: Math.min(box.width, width - Math.max(0, box.x)), height: Math.min(box.height, 700) } });
    await close();
  };
  await atWidth(1280);

  // ---- Ctrl with a press opens a browser tab; the keys open the card that has the keyboard -------------------------------
  const tabOf = async (open) => {
    const tab = context.waitForEvent('page');
    await open();
    const opened = await tab;
    await opened.waitForLoadState();
    const at = opened.url();
    await opened.close();
    return at;
  };
  const pressedWith = await tabOf(async () => {
    await page.keyboard.down('Control');
    await refuses.locator('.bookmark-title').click();
    await page.keyboard.up('Control');
  });
  expect(`Ctrl with a press opening a browser tab (${pressedWith})`, pressedWith === `${where}/refuses`);
  expect('no menu for Ctrl with a press', (await menu.count()) === 0);
  await refuses.focus();
  await page.keyboard.press('Alt+Enter');
  await drawer.locator('.article-title', { hasText: 'Queues that refuse' }).waitFor();
  await close();
  await refuses.focus();
  const keyed = await tabOf(() => page.keyboard.press('Alt+Shift+Enter'));
  expect(`Alt+Shift+Enter opening a browser tab (${keyed})`, keyed === `${where}/refuses`);

  // ---- at a phone's width -------------------------------------------------------------------------------------------------
  // Opened again there, as a phone opens it: the side panel folded away.
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(`${url}/lifeos/docs/days/sunday.md`);
  await writer.locator('p', { hasText: 'Read: 2 picked.' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.ProseMirror')?.clientWidth < 400 && document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 2);
  await atWidth(390);

  // ---- viewing asks the site nothing: the factory read the refusing page once as it was opened beside, and the browser
  // asked the framing one for its frames and the tabs -----------------------------------------------------------------------
  expect(`the factory reading the refusing page once, as it was first opened beside (${JSON.stringify(counted)})`, counted['/refuses'] === 1 + 1 + 2);
  expect(`nothing else asked of the site but the frames (${asked - askedBefore} asked, ${JSON.stringify(counted)})`, asked - askedBefore === 1 + 2 + 2);
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('linkbeside: a blueprint\'s note with its bookmarks fetched, the day at the right, both ways offered at the pointer, the article beside where frames are refused and the page framed where they are not, Ctrl and the keys, at 1280 and 390');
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
