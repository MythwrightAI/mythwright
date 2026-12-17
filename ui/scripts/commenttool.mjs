// A page has no row of tools over it: Comment is a button of its own in the
// page's head beside Design, what the bar over chosen words does not offer
// is in its Design panel's Writing, and every key still does its work
// (`views/topicpage.tsx`, `views/designpanel.tsx`, `views/topicheld.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/commenttool.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Notes). At
// 1280 wide, with the caret in it, no toolbar stands on the page (the bar
// over words chosen is hidden while none are), and Comment is in the head,
// just before Design, on its line. With words chosen, Comment begins a
// comment on them, as the bar over them and Ctrl, Alt and M do: a card for
// those words. With nothing chosen, it opens the drawer's Comments, its box
// given the keyboard. Ctrl and B makes words bold, Ctrl, Shift and 8 a line
// a bulleted list, and Ctrl, Alt, Shift and C a line a block of code.
// Design opens its panel, whose Writing has Block of code with its keys,
// which makes the line the caret is in a block of code. At a phone's width
// the same: Comment in the head beside Design, the card for the words in
// the drawer, the drawer's box, nothing crowded in the head. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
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
  await cli('page', 'make', '--discussion', 'Notes', '--body', 'Some words worth a comment.\n\nA line for a list.\n\nA line for the keys.\n\nA line for Design.\n\nThe end of it.\n');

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
  // Comment, a button of the page's head (its top row), and Design beside it.
  const tool = (page) => page.locator('.topic-top').getByRole('button', { name: 'Comment', exact: true });
  const design = (page) => page.locator('.topic-top .design-button');
  const card = (page) => page.locator('.topic-margin-card.active .words-thread, .topic-words-aside .words-thread');
  /** Nothing chosen: the caret in the article, at the end of its last line, as the editor has it once Escape puts the bar away. */
  const nothingChosen = async (page) => {
    await page.keyboard.press('Escape');
    await page.locator('.topic-post .ProseMirror p', { hasText: 'The end of it.' }).click();
    await page.keyboard.press('End');
    await page.waitForFunction(() => document.getSelection()?.isCollapsed === true && document.activeElement?.closest('.topic-post .ProseMirror') !== null);
  };
  /** The caret at the end of the line that says `words`, in the article. */
  const caretIn = async (page, words) => {
    await page.locator('.topic-post .ProseMirror p', { hasText: words }).click();
    await page.keyboard.press('End');
    await page.waitForFunction(() => document.getSelection()?.isCollapsed === true && document.activeElement?.closest('.topic-post .ProseMirror') !== null);
  };
  const boxFocused = (page) =>
    page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'Reply to the page', null, { timeout: 10000 }).catch(() => {
      throw new Error("expected the drawer's Comments box given the keyboard");
    });
  /** No toolbar on the page while its article has the keyboard: the bar over words chosen is hidden while none are. */
  const noBar = async (page, what) => {
    const bars = await page.evaluate(() =>
      [...document.querySelectorAll('.topic-page [role="toolbar"], .topic-editing-tools')]
        .filter((one) => !one.closest('[hidden]') && one.getBoundingClientRect().height > 0)
        .map((one) => one.getAttribute('aria-label') ?? one.className),
    );
    expect(`no row of tools on the page ${what}, got ${JSON.stringify(bars)}`, bars.length === 0);
  };
  /** Comment just before Design in the head, on its line, by their boxes. */
  const besideDesign = async (page, what) => {
    const [at, next] = await Promise.all([tool(page).boundingBox(), design(page).boundingBox()]);
    const nextIsDesign = await tool(page).evaluate((one) => one.nextElementSibling?.classList.contains('design-button') === true);
    expect(`Comment just before Design ${what}, got ${JSON.stringify({ at, next, nextIsDesign })}`, at !== null && next !== null && nextIsDesign && Math.abs(at.y + at.height / 2 - (next.y + next.height / 2)) < 3 && next.x >= at.x + at.width - 1 && next.x - (at.x + at.width) < 24);
  };

  // ── No row of tools; Comment beside Design ──────────────────────────────
  const page = await signedIn({ viewport: { width: 1280, height: 900 } });
  await caretIn(page, 'The end of it.');
  await noBar(page, 'with the caret in the article');
  await shown(tool(page), "Comment in the page's head");
  await besideDesign(page, 'at 1280');
  await page.screenshot({ path: `${out}/commenttool-01-head${looked}.png` });

  // ── Words chosen: Comment begins a comment on them ──────────────────────
  await choose(page, 'worth a comment');
  await tool(page).click();
  await shown(card(page).locator('.words-thread-on', { hasText: 'worth a comment' }), "a card for the words chosen, begun by Comment in the head");
  await page.screenshot({ path: `${out}/commenttool-02-words${looked}.png` });

  // ── Nothing chosen: the drawer's Comments, its box given the keyboard ───
  await nothingChosen(page);
  await tool(page).click();
  await shown(page.locator('.topic-drawer[data-pane="comments"]'), 'the drawer open at Comments');
  await boxFocused(page);
  await page.screenshot({ path: `${out}/commenttool-03-page${looked}.png` });

  // ── The keys still do what the row's buttons did ────────────────────────
  await page.keyboard.press('Escape');
  await choose(page, 'Some words');
  await page.keyboard.press('Control+b');
  await shown(page.locator('.topic-post .ProseMirror strong', { hasText: 'Some words' }), 'Ctrl and B making the words chosen bold');
  await caretIn(page, 'A line for a list.');
  await page.keyboard.press('Control+Shift+8');
  await shown(page.locator('.topic-post .ProseMirror ul li', { hasText: 'A line for a list.' }), 'Ctrl, Shift and 8 making the line a bulleted list');
  await caretIn(page, 'A line for the keys.');
  await page.keyboard.press('Control+Alt+Shift+C');
  await shown(page.locator('.topic-post .ProseMirror pre', { hasText: 'A line for the keys.' }), 'Ctrl, Alt, Shift and C making the line a block of code');

  // ── Design holds what moved: Writing's Block of code ────────────────────
  await caretIn(page, 'A line for Design.');
  await design(page).click();
  const writing = page.locator('.design-pane [data-part="Writing"]');
  await shown(writing, "the Design panel's Writing");
  const block = writing.getByRole('button', { name: /^Block of code/ });
  await shown(block, "Block of code in the Design panel's Writing");
  expect(`its keys beside it, got ${await block.innerText()}`, /Ctrl\+Alt\+Shift\+C/i.test(await block.innerText()));
  await page.screenshot({ path: `${out}/commenttool-04-design${looked}.png` });
  await block.click();
  await shown(page.locator('.topic-post .ProseMirror pre', { hasText: 'A line for Design.' }), "Design's Block of code making the line the caret is in a block of code");
  await page.screenshot({ path: `${out}/commenttool-05-designed${looked}.png` });

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await caretIn(phone, 'The end of it.');
  await noBar(phone, "at a phone's width");
  await shown(tool(phone), "Comment in the page's head at a phone's width");
  await besideDesign(phone, 'at 390');
  const crowded = await pageCrowded(phone, '.topic-top');
  expect(`nothing crowded in the head at a phone's width: ${crowded.join('; ')}`, crowded.length === 0);
  await phone.screenshot({ path: `${out}/commenttool-06-phone${looked}.png` });
  await choose(phone, 'worth a comment');
  await tool(phone).tap();
  await shown(phone.locator('.topic-words-aside .words-thread .words-thread-on', { hasText: 'worth a comment' }), 'on a phone, the card for the words in the drawer');
  await phone.screenshot({ path: `${out}/commenttool-07-phone-words${looked}.png` });
  await phone.keyboard.press('Escape');
  await phone.reload();
  await shown(phone.locator('.topic-post .ProseMirror p', { hasText: 'The end of it.' }), 'the article again on a phone');
  await nothingChosen(phone);
  await tool(phone).tap();
  await shown(phone.locator('.topic-drawer[data-pane="comments"]'), 'on a phone, the drawer open at Comments');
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
