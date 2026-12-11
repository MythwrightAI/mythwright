// A menu that opens at the caret is never cut off by the window's foot (card 1216), as Notion's: it measures the
// room below the line it opens at, opens above the line where it does not fit there (on the side with more room
// where it fits on neither, held to that room and scrolling inside itself), and the page does not scroll to make room.
//
//   DAEMON=../target/debug/factory node scripts/caretmenu.mjs [out-dir]
//
// Ada's long page, scrolled to its foot: `/` typed on a line of its own after the last opens its menu above the line,
// all of it within the window, the page not scrolled by it, the line the keys choose (the last, by Up) whole in it;
// `[[` the same. Scrolled to its top, `/` on a line before the first opens it below the line. The page's Comments in
// its drawer: `@` in the box to reply to the page. A channel's composer at the window's foot: `@` and `:` (an emoji's
// shortcode). At 1280 and at a phone's 390 across. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const own = `caretmenu-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const LONG = Array.from({ length: 40 }, (_, nth) => `Paragraph ${nth + 1} of a long day's notes, long enough to be read as one.`).join('\n\n') + '\n\nThe last line.\n';

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Long', '--body', LONG);
  await cli('page', 'make', 'Other page', '--body', 'Another page, to be linked.\n');
  await cli('channel', 'create', 'general');
  // Somebody to name: an agent, in the channel, and offered in a page's Comments too.
  await cli('agent', 'add', 'helper', '--template', 'helper', '--yes');
  await cli('channel', 'add', 'general', 'agent:helper');
  await cli('agent', 'invite', 'scout', '--template', 'helper');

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
  const signedIn = async (width) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    // The channel opened in its tab where the side panel shows it, then the window as wide as asked.
    await page.getByRole('navigation', { name: 'Channels' }).getByText('general', { exact: true }).first().click();
    await page.getByRole('heading', { name: '# general' }).waitFor();
    await page.setViewportSize({ width, height: 860 });
    return page;
  };
  /** Where a menu is, against the window and the line it opened at; and whether the line the keys chose is whole in it. */
  const standing = (page, menu, line) =>
    page.evaluate(
      ([menu, line]) => {
        const box = document.querySelector(menu).getBoundingClientRect();
        const at = (typeof line === 'string' ? document.querySelector(line) : null)?.getBoundingClientRect() ?? null;
        const shown = document.querySelector(menu);
        const chosen = shown.querySelector('.chosen, [aria-selected="true"]')?.getBoundingClientRect() ?? null;
        const inner = shown.getBoundingClientRect();
        return {
          top: box.top,
          bottom: box.bottom,
          window: document.documentElement.clientHeight,
          line: at && { top: at.top, bottom: at.bottom },
          chosenWhole: chosen === null || (chosen.top >= inner.top - 0.5 && chosen.bottom <= inner.bottom + 0.5),
        };
      },
      [menu, line],
    );
  /** The caret at the start or the end of `line` (a paragraph), read by the editor at once, as a click puts it. */
  const caretAt = (line, where) =>
    line.evaluate((block, where) => {
      block.closest('.ProseMirror').focus();
      const range = document.createRange();
      range.selectNodeContents(block);
      range.collapse(where === 'start');
      document.getSelection().removeAllRanges();
      document.getSelection().addRange(range);
      document.dispatchEvent(new Event('selectionchange'));
    }, where);
  const within = (said) => said.top >= 0 && said.bottom <= said.window + 0.5;
  const scrollerTop = (page) => page.evaluate(() => {
    for (let at = document.querySelector('.topic-post .ProseMirror'); at; at = at.parentElement) if (at.scrollHeight > at.clientHeight + 1 && getComputedStyle(at).overflowY !== 'visible') return at.scrollTop;
    return document.scrollingElement.scrollTop;
  });

  for (const width of [1280, 390]) {
    const page = await signedIn(width);
    let said = null;
    // ── A channel's composer at the window's foot: `@` and `:` ───────────────────────────────────────────────────
    const message = page.getByLabel('Message');
    await message.waitFor();
    await message.click();
    await page.keyboard.type('@');
    await page.locator('.mentions').waitFor();
    said = await standing(page, '.mentions', null);
    expect(`who may be named, offered in the composer within the window at ${width}, got ${JSON.stringify(said)}`, within(said));
    await page.screenshot({ path: `${out}/caretmenu-4-mention-${width}-${scheme}.png` });
    await page.keyboard.press('Escape');
    await message.fill('');
    await message.click();
    await page.keyboard.type(':smil');
    await page.locator('.emoji-codes').waitFor();
    said = await standing(page, '.emoji-codes', null);
    expect(`the emoji offered for a shortcode within the window at ${width}, got ${JSON.stringify(said)}`, within(said));
    await page.screenshot({ path: `${out}/caretmenu-5-emoji-${width}-${scheme}.png` });
    await page.keyboard.press('Escape');
    await message.fill('');

    await page.goto(`${url}/topic/Long`);
    const writer = page.locator('.topic-post .ProseMirror');
    await writer.locator('p', { hasText: 'The last line.' }).waitFor();
    await page.locator('.topic-doc-joining').waitFor({ state: 'detached' });

    // ── At the page's foot: `/` opens its menu above the line, within the window ──────────────────────────────────
    const last = writer.locator('p', { hasText: 'The last line.' });
    await last.evaluate((line) => line.scrollIntoView({ block: 'end' }));
    await caretAt(last, 'end');
    await page.keyboard.press('Enter');
    await last.evaluate((line) => line.nextElementSibling?.scrollIntoView({ block: 'end' }));
    const before = await scrollerTop(page);
    await page.keyboard.type('/');
    const menu = '.block-menu:not(.page-menu):not([hidden])';
    await page.locator(menu).waitFor();
    const line = '.topic-post .ProseMirror > p:last-of-type';
    said = await standing(page, menu, line);
    await page.screenshot({ path: `${out}/caretmenu-1-slash-foot-${width}-${scheme}.png` });
    expect(`the / menu at the foot within the window at ${width}, got ${JSON.stringify(said)}`, within(said));
    expect(`the / menu at the foot above its line at ${width}, got ${JSON.stringify(said)}`, said.bottom <= said.line.top + 0.5);
    expect(`the page not scrolled to make room at ${width}, ${before} then ${await scrollerTop(page)}`, Math.abs((await scrollerTop(page)) - before) <= 1);
    await page.keyboard.press('ArrowUp');
    said = await standing(page, menu, line);
    expect(`the line the keys chose (the last) whole in the menu at ${width}`, said.chosenWhole && within(said));
    await page.keyboard.press('Escape');
    await page.keyboard.press('Backspace');

    // ── `[[` at the foot: the pages offered above the line ───────────────────────────────────────────────────────
    await page.keyboard.type('[[Oth');
    const pagesMenu = '.page-menu:not([hidden])';
    await page.locator(pagesMenu).waitFor();
    said = await standing(page, pagesMenu, line);
    expect(`the pages offered at the foot within the window and above the line at ${width}, got ${JSON.stringify(said)}`, within(said) && said.bottom <= said.line.top + 0.5);
    await page.keyboard.press('Escape');
    for (let nth = 0; nth < 5; nth += 1) await page.keyboard.press('Backspace');

    // ── At the page's top: `/` opens it below the line ─────────────────────────────────────────────────────────────
    const first = writer.locator('p', { hasText: 'Paragraph 1 of' });
    await first.evaluate((line) => line.scrollIntoView({ block: 'start' }));
    await caretAt(first, 'start');
    await page.keyboard.press('Enter');
    await page.keyboard.press('ArrowUp');
    await page.keyboard.type('/');
    await page.locator(menu).waitFor();
    said = await standing(page, menu, '.topic-post .ProseMirror > p:first-of-type');
    await page.screenshot({ path: `${out}/caretmenu-2-slash-top-${width}-${scheme}.png` });
    expect(`the / menu at the top within the window and below its line at ${width}, got ${JSON.stringify(said)}`, within(said) && said.top >= said.line.bottom - 0.5);
    await page.keyboard.press('Escape');
    await page.keyboard.press('Backspace');
    await page.keyboard.press('Backspace');

    // ── The page's Comments: `@` in the box to reply to the page ─────────────────────────────────────────────────
    if (width === 1280) {
      await page.locator('.topic-top').getByRole('button', { name: 'Details, comments and history' }).click();
      await page.getByRole('tab', { name: /Comments/ }).click();
      const reply = page.getByRole('textbox', { name: 'Reply to the page' });
      await reply.click();
      await reply.pressSequentially('@sc');
      const offered = page.getByRole('listbox').first();
      await offered.waitFor();
      const box = await offered.boundingBox();
      await page.screenshot({ path: `${out}/caretmenu-3-reply-${width}-${scheme}.png` });
      expect(`who may be named, offered in the page's Comments within the window, got ${JSON.stringify(box)}`, box.y >= 0 && box.y + box.height <= 860.5);
      await page.keyboard.press('Escape');
    }

  }

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  console.log('caretmenu: the / and [[ menus above the line at a page\'s foot and below it at its top, @ and : in the composer and @ in a page\'s Comments, each within the window, at 1280 and 390');
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/caretmenu-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
