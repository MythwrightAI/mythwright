// An address pasted on a line of its own in a note (card 1217), as Notion has it: a small menu at the caret, headed
// Paste as, offers Mention, Bookmark, Embed and URL, chosen by the arrows and Enter or the pointer; Escape, or any key
// that is not the menu's, leaves it the plain address it is (URL). Bookmark asks the factory to fetch the page once
// (the same fetch, the same rules and the same setting as a blueprint's picks: `POST /api/bookmarks`, by whoever may
// write the note) and the line is drawn as the card of what the page says of itself, with its picture; Mention is a
// chip among the words, the site's icon and the page's headline; Embed the page itself in a frame in the note, through
// the factory's sandboxed page for it, where the page lets itself be framed, and where it refuses the menu says so and
// offers Bookmark instead; a page that gives nothing is a plain card that says why where it is pointed at. A line
// holding only a link is turned into any of the four from its block's menu, and `/bookmark` asks for an address. Each
// page is fetched by the factory once, and nothing is asked of it as the note is viewed again. The note is a document
// of a project's library written by a person, as LifeOS's daily note is. At 1280 and at a phone's 390 across. The site
// is on the machine's own loopback, which the `offline` gate lets be asked.
//
//   DAEMON=../target/debug/factory node scripts/pasteas.mjs [out-dir]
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
const data = join(out, 'pasteas-data');
const home = join(out, 'pasteas-home');

/** A small blue PNG, the bookmarked article's picture; and a PNG of one pixel, the site's icon. */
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

// The site: pages that say what they are, each refusing frames elsewhere but one, a page that is not there, and its
// icon. What the factory asked is counted apart from what the browser asked (a frame), by who said they were asking.
const story = (title, more) =>
  `<!doctype html><html><head><title>${title} | Example</title><meta property="og:title" content="${title}"><meta property="og:site_name" content="Example Journal">${more}</head>` +
  `<body><article><h1>${title}</h1><p>The first paragraph of ${title.toLowerCase()}.</p></article></body></html>`;
const REFUSES = { 'x-frame-options': 'DENY', 'content-security-policy': "frame-ancestors 'none'" };
const pages = {
  '/queues': { head: REFUSES, body: story('Queues in practice', `<meta property="og:description" content="Why the slowest one sets the pace."><meta property="og:image" content="/queues.png{search}">`) },
  '/pools': { head: REFUSES, body: story('Connection pools, sized', '<meta property="og:description" content="Why the pool that is too large is slower.">') },
  '/framed': { head: {}, body: story('Pools that frame', '<meta property="og:description" content="A page that may be shown anywhere.">') },
  '/refuses': { head: REFUSES, body: story('A page that refuses frames', '<meta property="og:description" content="Shown nowhere but here.">') },
  '/plain': { head: REFUSES, body: story('Plainly put', '<meta property="og:description" content="A link left plain, then turned.">') },
  '/asked': { head: REFUSES, body: story('Asked for by address', '<meta property="og:description" content="Put in by /bookmark.">') },
};
const factoryAsked = {};
const browserAsked = {};
const site = createServer((request, answer) => {
  const fromFactory = !String(request.headers['user-agent'] ?? '').includes('Mozilla');
  const counted = fromFactory ? factoryAsked : browserAsked;
  counted[request.url] = (counted[request.url] ?? 0) + 1;
  const { pathname: path, search } = new URL(request.url, 'http://site');
  if (path === '/favicon.ico') return answer.writeHead(200, { 'content-type': 'image/png' }).end(ICON);
  if (path === '/queues.png') return answer.writeHead(200, { 'content-type': 'image/png' }).end(PICTURE);
  const page = pages[path];
  if (!page) return answer.writeHead(404).end();
  // Each page's picture is its own, as each width's page is a page of its own.
  answer.writeHead(200, { 'content-type': 'text/html; charset=utf-8', ...page.head }).end(page.body.replace('{search}', search));
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'pasteas', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const turned = await asking('/icons/fetching', { method: 'PUT', body: JSON.stringify({ on: true }) });
  if (!turned.ok) throw new Error(`fetching was not turned on: ${await turned.text()}`);
  await cli('project', 'create', '--bare', 'Lifeos');
  await cli('apply', 'std/docs', '--project', 'lifeos');
  const written = await asking('/projects/lifeos/file', { method: 'PUT', body: JSON.stringify({ path: 'docs/days/monday.md', content: '# Monday\n\n## Notes\n\nWhat I read today.\n' }) });
  if (!written.ok) throw new Error(`the note was not written: ${await written.text()}`);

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
  const note = `${url}/lifeos/docs/days/monday.md`;
  await page.goto(note);
  const writer = page.locator('.topic-page .ProseMirror');
  await writer.locator('p', { hasText: 'What I read today.' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  const menu = page.locator('.paste-as');
  const settled = () => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
  const drawnOf = async () => writer.evaluate((editor) => editor.innerHTML.slice(0, 4000));

  /** A new empty line after the note's first words, with the keyboard in it: each thing pasted goes above the last. */
  let lines = 0;
  const emptyLine = async () => {
    // Pressed past the end of its words, never twice in the same place within half a second, which the editor takes
    // for a double press that chooses the line.
    const first = writer.locator('p', { hasText: 'What I read today.' });
    const box = await first.boundingBox();
    lines += 1;
    await first.click({ position: { x: box.width - 6 - (lines % 2) * 24, y: box.height / 2 }, timeout: 5000 }).catch(async (err) => {
      throw new Error(`${err.message}; the page drew: ${await drawnOf()}`);
    });
    await page.keyboard.press('End');
    await page.keyboard.press('Enter');
  };
  /** The address pasted where the caret is, as the browser hands a paste of words. */
  const paste = (text) =>
    page.evaluate((text) => {
      const carried = new DataTransfer();
      carried.setData('text/plain', text);
      document.activeElement.dispatchEvent(new ClipboardEvent('paste', { clipboardData: carried, bubbles: true, cancelable: true }));
    }, text);
  const offered = async () => {
    await menu.waitFor().catch(async (err) => {
      throw new Error(`${err.message}; no Paste as menu after the paste; the page drew: ${await drawnOf()}`);
    });
    return menu.getByRole('menuitem').allTextContents();
  };
  const clipOf = async (box, width, below = 60) => ({ x: Math.max(0, box.x - 16), y: Math.max(0, box.y - 40), width: Math.min(width - Math.max(0, box.x - 16), Math.max(box.width + 32, 360)), height: box.height + below });

  const atWidth = async (width) => {
    const at = (path) => `${where}${path}?w=${width}`;

    // ---- pasted on an empty line: the offer at the caret, headed Paste as, the four in Notion's order ------------------------
    await emptyLine();
    await paste(at('/plain'));
    const lines = await offered();
    expect(`the four ways, Mention first and URL last (${JSON.stringify(lines)})`, lines.length === 4 && ['Mention', 'Bookmark', 'Embed', 'URL'].every((name, nth) => lines[nth].startsWith(name)));
    expect('the menu headed Paste as', (await menu.locator('.paste-as-head').textContent()) === 'Paste as');
    const line = writer.locator('p', { hasText: at('/plain') });
    const [menuBox, lineBox] = [await menu.boundingBox(), await line.boundingBox()];
    expect(`the menu at the caret, under the line pasted (${JSON.stringify([menuBox, lineBox])})`, menuBox.y >= lineBox.y + lineBox.height - 2 && menuBox.y - (lineBox.y + lineBox.height) < 40 && menuBox.x < lineBox.x + lineBox.width + 8);
    expect(`the menu whole on the screen (${JSON.stringify(menuBox)})`, menuBox.x >= 0 && menuBox.x + menuBox.width <= width + 1);
    expect('nothing asked of the site as the offer is shown', !factoryAsked[`/plain?w=${width}`]);
    await settled();
    await page.screenshot({ path: `${out}/pasteas-1-offer-${width}.png`, clip: await clipOf({ x: Math.min(lineBox.x, menuBox.x), y: lineBox.y, width: Math.max(lineBox.width, menuBox.width), height: menuBox.y + menuBox.height - lineBox.y }, width, 70) });

    // ---- Escape: URL, the usual: the address stays the plain line it was, and nothing is fetched -----------------------------
    await page.keyboard.press('Escape');
    await menu.waitFor({ state: 'hidden' });
    expect('the address left as its words', (await line.count()) === 1 && (await line.locator('a, .link-mention').count()) === 0);
    expect('no card of the plain address', (await writer.locator(`.bookmark[data-bookmark="${at('/plain')}"]`).count()) === 0);

    // ---- Bookmark, by the keys: one fetch, and the card of what the page says of itself, with its picture -------------------
    await emptyLine();
    await paste(at('/queues'));
    await offered();
    await page.keyboard.press('ArrowDown');
    expect('Bookmark chosen by the arrow', (await menu.locator('.chosen').textContent()).startsWith('Bookmark'));
    await page.keyboard.press('Enter');
    await menu.waitFor({ state: 'hidden' });
    const queues = writer.locator(`.bookmark[data-bookmark="${at('/queues')}"]`);
    await page.waitForFunction((address) => {
      const card = document.querySelector(`.ProseMirror .bookmark[data-bookmark="${address}"]:not(.plain)`);
      return card?.querySelector('.bookmark-title')?.textContent === 'Queues in practice' && card.querySelector('.bookmark-picture')?.naturalWidth > 0;
    }, at('/queues')).catch(async (err) => {
      throw new Error(`${err.message}; no card with its headline and picture; the page drew: ${await drawnOf()}`);
    });
    expect(`the page fetched once (${JSON.stringify(factoryAsked)})`, factoryAsked[`/queues?w=${width}`] === 1);
    await settled();
    await page.screenshot({ path: `${out}/pasteas-2-bookmark-${width}.png`, clip: await clipOf(await queues.boundingBox(), width) });

    // ---- Mention, by the pointer: a chip among the words, the site's icon and the page's headline ----------------------------
    await emptyLine();
    await page.keyboard.type('Also: ');
    await page.keyboard.press('Enter');
    await paste(at('/pools'));
    await offered();
    await menu.getByRole('menuitem', { name: /^Mention/ }).click();
    await menu.waitFor({ state: 'hidden' });
    const chip = writer.locator(`.link-mention[data-mention="${at('/pools')}"]`);
    const chipLine = writer.locator('p', { has: page.locator(`.link-mention[data-mention="${at('/pools')}"]`) });
    await page.waitForFunction((address) => {
      const chip = document.querySelector(`.ProseMirror .link-mention[data-mention="${address}"]`);
      return chip?.querySelector('.link-mention-title')?.textContent === 'Connection pools, sized' && chip.querySelector('img.link-mention-icon')?.naturalWidth > 0;
    }, at('/pools')).catch(async (err) => {
      throw new Error(`${err.message}; no chip with the site's icon and the page's headline; the page drew: ${await drawnOf()}`);
    });
    const chipBox = await chip.boundingBox();
    expect(`the chip a line's height (${JSON.stringify(chipBox)})`, chipBox.height < 34);
    await page.keyboard.type(' and more.');
    expect('writing going on after the chip on its line', (await chipLine.textContent()).endsWith('and more.'));
    expect(`the page fetched once (${JSON.stringify(factoryAsked)})`, factoryAsked[`/pools?w=${width}`] === 1);
    await settled();
    await page.screenshot({ path: `${out}/pasteas-3-mention-${width}.png`, clip: await clipOf(await chipLine.boundingBox(), width, 50) });

    // ---- Embed, where the page lets itself be framed: the page itself in the note, through the factory's sandboxed page -----
    await emptyLine();
    await paste(at('/framed'));
    await offered();
    await menu.getByRole('menuitem', { name: /^Embed/ }).click();
    await menu.waitFor({ state: 'hidden' });
    const framing = `.embed-frame[src*="${encodeURIComponent(at('/framed'))}"]`;
    const frame = writer.locator(framing);
    await frame.waitFor().catch(async (err) => {
      throw new Error(`${err.message}; no frame; the page drew: ${await drawnOf()}`);
    });
    const [src, sandbox] = [await frame.getAttribute('src'), await frame.getAttribute('sandbox')];
    expect(`the frame the factory's own page for it, sandboxed (${src}, ${sandbox})`, src.startsWith(`/api/bookmarks/framed?url=${encodeURIComponent(at('/framed'))}`) && sandbox !== null && !sandbox.includes('allow-top-navigation'));
    await page.frameLocator(`.ProseMirror ${framing}`).frameLocator('iframe').locator('h1', { hasText: 'Pools that frame' }).waitFor();
    const frameBox = await frame.boundingBox();
    expect('nothing said of a picture where the press that chose Embed ended', !(await page.getByText('A picture takes no comment').isVisible()));
    expect(`the frame as wide as the note and tall enough to read (${JSON.stringify(frameBox)})`, frameBox.height >= 240 && frameBox.width >= Math.min(300, width - 60));
    await settled();
    await page.screenshot({ path: `${out}/pasteas-4-embed-${width}.png`, clip: await clipOf(frameBox, width, 50) });

    // ---- Embed, where the page refuses frames: said so, and Bookmark offered instead -----------------------------------------
    await emptyLine();
    await paste(at('/refuses'));
    await offered();
    await menu.getByRole('menuitem', { name: /^Embed/ }).click();
    await menu.locator('.paste-as-said:not(.paste-as-asking)').waitFor();
    const said = await menu.locator('.paste-as-said').textContent();
    expect(`the menu saying the page refuses frames (${said})`, /frame/i.test(said));
    const instead = await menu.getByRole('menuitem').allTextContents();
    expect(`Bookmark offered instead (${JSON.stringify(instead)})`, instead[0].startsWith('Bookmark') && !instead.some((one) => one.startsWith('Embed')));
    await settled();
    await page.screenshot({ path: `${out}/pasteas-5-refused-${width}.png`, clip: await clipOf(await menu.boundingBox(), width, 50) });
    await page.keyboard.press('Enter');
    await page.waitForFunction((address) => document.querySelector(`.ProseMirror .bookmark[data-bookmark="${address}"]:not(.plain) .bookmark-title`)?.textContent === 'A page that refuses frames', at('/refuses'));
    expect(`the refusing page fetched once (${JSON.stringify(factoryAsked)})`, factoryAsked[`/refuses?w=${width}`] === 1);

    // ---- a page that gives nothing: a plain card of the link's words, saying why where it is pointed at -----------------------
    await emptyLine();
    await paste(at('/gone'));
    await offered();
    await menu.getByRole('menuitem', { name: /^Bookmark/ }).click();
    const gone = writer.locator(`.bookmark.plain[data-bookmark="${at('/gone')}"]`);
    await page.waitForFunction((address) => /once/.test(document.querySelector(`.ProseMirror .bookmark.plain[data-bookmark="${address}"]`)?.getAttribute('title') ?? ''), at('/gone')).catch(async (err) => {
      throw new Error(`${err.message}; no plain card saying why; the page drew: ${await drawnOf()}`);
    });
    const why = await gone.getAttribute('title');
    expect(`the card saying why (${why})`, /nothing|answer/i.test(why));
    expect(`the missing page asked once (${JSON.stringify(factoryAsked)})`, factoryAsked[`/gone?w=${width}`] === 1);
  };

  await atWidth(1280);

  // ---- a line holding only a link, turned into a bookmark from its block's menu ------------------------------------------------
  const plain = writer.locator('p', { hasText: `${where}/plain?w=1280` });
  // From the keyboard, as the page's column leaves the grip no room at its side here: Ctrl and / opens the block's menu.
  await plain.click();
  await page.keyboard.press('Control+/');
  const blockMenu = page.getByRole('menu', { name: 'Block' });
  await blockMenu.waitFor();
  const turns = await blockMenu.locator('button, .menu-said').allInnerTexts();
  const named = turns.map((one) => one.replace('✓', '').trim());
  expect(`the four offered first in its menu, under Turn link into, URL marked (${JSON.stringify(turns)})`, JSON.stringify(named.slice(0, 5)) === JSON.stringify(['Turn link into', 'Mention', 'Bookmark', 'Embed', 'URL']) && turns[4].includes('✓'));
  await settled();
  const blockBox = await blockMenu.boundingBox();
  await page.screenshot({ path: `${out}/pasteas-6-turn-1280.png`, clip: await clipOf(blockBox, 1280, 50) });
  await blockMenu.locator('button', { hasText: /^Bookmark$/ }).click();
  await page.waitForFunction((address) => document.querySelector(`.ProseMirror .bookmark[data-bookmark="${address}"]:not(.plain) .bookmark-title`)?.textContent === 'Plainly put', `${where}/plain?w=1280`).catch(async (err) => {
    throw new Error(`${err.message}; the plain line was not turned into a card; the page drew: ${await drawnOf()}`);
  });

  // ---- `/bookmark` asks for an address ---------------------------------------------------------------------------------------
  await emptyLine();
  await page.keyboard.type('/bookmark');
  await page.locator('.block-menu button.chosen', { hasText: 'Bookmark' }).waitFor();
  await page.keyboard.press('Enter');
  const address = menu.getByRole('textbox', { name: 'Address' });
  await address.waitFor();
  await address.fill(`${where}/asked?w=1280`);
  await settled();
  await page.screenshot({ path: `${out}/pasteas-7-asked-1280.png`, clip: await clipOf(await menu.boundingBox(), 1280, 50) });
  await page.keyboard.press('Enter');
  await page.waitForFunction((address) => document.querySelector(`.ProseMirror .bookmark[data-bookmark="${address}"]:not(.plain) .bookmark-title`)?.textContent === 'Asked for by address', `${where}/asked?w=1280`).catch(async (err) => {
    throw new Error(`${err.message}; /bookmark made no card; the page drew: ${await drawnOf()}`);
  });

  // ---- at a phone's width --------------------------------------------------------------------------------------------------
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(note);
  await writer.locator('p', { hasText: 'What I read today.' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.ProseMirror')?.clientWidth < 400 && document.querySelector('.topic-doc-joining') === null);
  await atWidth(390);

  // ---- what the note says, as its file keeps it, and viewing it again asks the factory nothing ------------------------------
  // Saved as it is written, a moment after: read until it says the last of it.
  const fileSays = async () => {
    const kept = await (await asking('/projects/lifeos/file?path=docs/days/monday.md')).json();
    return kept.content ?? kept.text ?? JSON.stringify(kept);
  };
  let text = await fileSays();
  for (let tries = 0; !text.includes(`${where}/gone?w=390`) && tries < 100; tries += 1) {
    await new Promise((then) => setTimeout(then, 100));
    text = await fileSays();
  }
  for (const width of [1280, 390]) {
    const at = (path) => `${where}${path}?w=${width}`;
    expect(`the plain address a line of its own at 390 (${text})`, width === 1280 || text.includes(`\n${at('/plain')}\n`));
    expect(`the bookmark a line that is only its link (${text})`, new RegExp(`\\n\\[[^\\]]+\\]\\(${at('/queues').replace(/[.?]/g, '\\$&')}\\)\\n`).test(text));
    expect(`the mention written as one (${text})`, text.includes(`@[`) && text.includes(`](${at('/pools')})`));
    expect(`the embed a block of its own (${text})`, text.includes('```embed\n' + at('/framed') + '\n```'));
  }
  const before = JSON.stringify(factoryAsked);
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto(note);
  await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 6 && document.querySelectorAll('.ProseMirror .bookmark.plain').length === 2 && document.querySelectorAll('.ProseMirror .link-mention').length === 2 && document.querySelectorAll('.ProseMirror .embed-frame').length === 2).catch(async (err) => {
    throw new Error(`${err.message}; the note drawn again: ${await drawnOf()}`);
  });
  await settled();
  expect(`nothing asked by the factory as the note is viewed again (${before} then ${JSON.stringify(factoryAsked)})`, JSON.stringify(factoryAsked) === before);
  for (const [path, times] of Object.entries(factoryAsked)) expect(`each page asked by the factory once (${path}: ${times})`, times === 1);
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('pasteas: an address pasted on its own line offered as Mention, Bookmark, Embed or URL at the caret; Escape left it plain; Bookmark, Mention and Embed each fetched once and drawn; a refusing page said so and was bookmarked; a missing one a plain card saying why; a link line turned from its menu; /bookmark asked for an address; at 1280 and 390');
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
