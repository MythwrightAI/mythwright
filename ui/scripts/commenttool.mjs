// Comment at the end of the tools of what is being written, under a
// topic's title (`EditingTools` in `views/topicheld.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/commenttool.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Notes). With
// words chosen in it, Comment on the tools line begins a comment on them,
// as the bar over them and Ctrl, Alt and M do: a card for those words. With
// nothing chosen, it opens the drawer's Comments, its box given the
// keyboard, to say something of the page as a whole. At a phone's width the
// same: the card for the words in the drawer, and the drawer's box. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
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
const data = join(out, 'commenttool-data');
const home = join(out, 'commenttool-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Notes', '--body', 'Some words worth a comment.\n\nThe end of it.\n');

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
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/Notes`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'worth a comment' }), 'the article, written in place');
    return page;
  };
  /** Chooses `words` in the article, until the editor has them chosen (the bar over them is drawn from its own selection). */
  const choose = async (page, words) => {
    for (let tries = 0; tries < 3; tries++) {
      await page.evaluate((words) => {
        const root = document.querySelector('.topic-post .ProseMirror');
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let text = walk.nextNode(); text; text = walk.nextNode()) {
          const at = text.textContent.indexOf(words);
          if (at < 0) continue;
          root.focus();
          const range = document.createRange();
          range.setStart(text, at);
          range.setEnd(text, at + words.length);
          document.getSelection().removeAllRanges();
          document.getSelection().addRange(range);
          return;
        }
      }, words);
      const now = await page
        .waitForFunction((words) => document.getSelection()?.toString() === words && document.querySelector('.select-bar:not([hidden])') !== null, words, { timeout: 3000 })
        .then(
          () => true,
          () => false,
        );
      if (now) return;
    }
    throw new Error(`expected “${words}” chosen`);
  };
  const tool = (page) => page.locator('.topic-editing-tools').getByRole('button', { name: 'Comment', exact: true });
  const card = (page) => page.locator('.topic-margin-card.active .words-thread, .topic-words-aside .words-thread');
  /** Nothing chosen: the caret in the article, at the end of its last line, as the editor has it once Escape puts the bar away. */
  const nothingChosen = async (page) => {
    await page.keyboard.press('Escape');
    await page.locator('.topic-post .ProseMirror p', { hasText: 'The end of it.' }).click();
    await page.keyboard.press('End');
    await page.waitForFunction(() => document.getSelection()?.isCollapsed === true && document.activeElement?.closest('.topic-post .ProseMirror') !== null);
  };
  const boxFocused = (page) =>
    page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'Reply to the page', null, { timeout: 10000 }).catch(() => {
      throw new Error("expected the drawer's Comments box given the keyboard");
    });

  // ── Words chosen: Comment on the tools begins a comment on them ─────────
  const page = await signedIn({ viewport: { width: 1440, height: 900 } });
  await choose(page, 'worth a comment');
  await shown(tool(page), 'Comment at the end of the tools line');
  await page.screenshot({ path: `${out}/commenttool-01-tools${looked}.png` });
  await tool(page).click();
  await shown(card(page).locator('.words-thread-on', { hasText: 'worth a comment' }), 'a card for the words chosen, begun by Comment on the tools');

  // ── Nothing chosen: the drawer's Comments, its box given the keyboard ───
  await nothingChosen(page);
  await tool(page).click();
  await shown(page.locator('.topic-drawer[data-pane="comments"]'), "the drawer open at Comments");
  await boxFocused(page);
  await page.screenshot({ path: `${out}/commenttool-02-page${looked}.png` });

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await choose(phone, 'worth a comment');
  await shown(tool(phone), "Comment on the tools line at a phone's width");
  await tool(phone).tap();
  await shown(phone.locator('.topic-words-aside .words-thread .words-thread-on', { hasText: 'worth a comment' }), "on a phone, the card for the words in the drawer");
  await phone.screenshot({ path: `${out}/commenttool-03-phone${looked}.png` });
  await phone.keyboard.press('Escape');
  await phone.reload();
  await shown(phone.locator('.topic-post .ProseMirror p', { hasText: 'The end of it.' }), 'the article again on a phone');
  await nothingChosen(phone);
  await tool(phone).tap();
  await shown(phone.locator('.topic-drawer[data-pane="comments"]'), "on a phone, the drawer open at Comments");
  await boxFocused(phone);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/commenttool-failed${looked}.png` }).catch(() => undefined);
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
