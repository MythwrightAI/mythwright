// A long page's editor given the keyboard where the reader is, and the
// reader's place kept (`write/placed.ts`, card 758).
//
//   DAEMON=../target/debug/factory node scripts/focusplace.mjs [out-dir]
//
// Ada's page Handbook is sixty paragraphs long, written in place. Given
// the keyboard, its editor took up the caret where it last was, the first
// line of an article only read so far, so the next key typed took the page
// back to the top; and the browser, giving it the keyboard by a `focus()`
// with nothing said, brought its top into view first. Here, each time the
// reader has gone far down the article and the editor is given the
// keyboard by keys or by a call, the page does not move, the caret is at
// the start of a paragraph in sight, and what is typed is written there
// with the page still where it was:
//
//   - by Tab, from the page's title at its top with the reader far below;
//   - by F6 round the panes and back to the page, which gives the keyboard
//     back to the editor, the reader having gone further down meanwhile;
//   - by `focus()` called on the editor, as anything may call it.
//
// The page's head, held over it once the editor has the keyboard, covers
// none of the paragraph the caret is put in. A press in the editor still
// puts the caret where it is pressed. The
// environment variables are those of walkthrough.mjs.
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
const data = join(out, 'focusplace-data');
const home = join(out, 'focusplace-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const BODY = Array.from({ length: 60 }, (_, nth) => `Paragraph ${nth + 1}: what is known of it is written here at some length, so that the page scrolls a long way down.`).join('\n\n');

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Handbook', '--body', BODY);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(`${url}/topic/Handbook`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  // The room's editor, which takes keys once it is joined (`topicdoc.tsx`), with the whole article in it.
  const writer = page.locator('.topic-post .ProseMirror[contenteditable="true"]');
  await writer.waitFor();
  await writer.locator('p', { hasText: /^Paragraph 60:/ }).waitFor();

  /** Where the reader is and where the keyboard and the caret are: what scrolls and how far, and the paragraph the caret is in, with whether all of it is in sight. */
  const where = () =>
    page.evaluate(() => {
      const editor = document.querySelector('.topic-post .ProseMirror');
      let scroller = editor.parentElement;
      while (scroller && !(/(auto|scroll)/.test(getComputedStyle(scroller).overflowY) && scroller.scrollHeight > scroller.clientHeight)) scroller = scroller.parentElement;
      const chosen = document.getSelection();
      const node = chosen?.anchorNode ?? null;
      const line = node ? (node.nodeType === 3 ? node.parentElement : node).closest('.topic-post .ProseMirror > p') : null;
      const box = scroller.getBoundingClientRect();
      // What stays in sight over it: the page's top row, and its tools under that while it is written.
      const held = Math.max(0, ...[...document.querySelectorAll('.topic-top, .topic-page-head.is-writing')].map((one) => one.getBoundingClientRect().bottom - box.top));
      const at = line?.getBoundingClientRect();
      return {
        top: scroller.scrollTop,
        editing: document.activeElement === editor,
        line: line?.textContent.slice(0, 40) ?? null,
        start: Boolean(chosen?.isCollapsed && chosen.anchorOffset === 0),
        inSight: Boolean(at && at.top >= box.top + held - 1 && at.top < Math.min(box.bottom, innerHeight)),
      };
    });
  /** The reader far down the article: paragraph `nth` at the top of what is seen. */
  const readAt = async (nth) => {
    await writer.locator('p', { hasText: new RegExp(`^Paragraph ${nth}:`) }).evaluate((line) => line.scrollIntoView({ block: 'start' }));
    return (await where()).top;
  };
  /** The page drawn: two frames. */
  const frames = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
  /** The editor has the keyboard, the page where the reader left it, the caret at the start of a paragraph in sight, and what is typed is written there with the page still where it was. */
  const keptAt = async (top, words, how) => {
    await page.waitForFunction(() => document.activeElement?.matches('.topic-post .ProseMirror'), null, { timeout: 10_000 }).catch(() => {
      throw new Error(`expected the editor to have the keyboard ${how}`);
    });
    // The page's head held over it once a document of it has the keyboard (`topicheld.tsx`), which the caret is put below.
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.topic-page')).getPropertyValue('--held-head').trim() !== '', null, { timeout: 10_000 }).catch(() => {
      throw new Error(`expected the page's head held over it ${how}`);
    });
    await frames();
    const now = await where();
    expect(`the page where the reader was ${how}, ${top}, got ${now.top}`, Math.abs(now.top - top) <= 1);
    expect(`the caret at the start of a paragraph in sight ${how}, got ${JSON.stringify(now)}`, now.line !== null && now.start && now.inSight);
    await page.keyboard.type(words);
    await frames();
    const typed = await where();
    expect(`what was typed ${how} written at the start of that paragraph, ${JSON.stringify(now.line)}, got ${JSON.stringify(typed.line)}`, typed.line?.startsWith(`${words}${now.line}`.slice(0, 40)));
    expect(`the page still where the reader was once typed in ${how}, ${top}, got ${typed.top}`, Math.abs(typed.top - top) <= 1);
    return typed;
  };

  // ---- by Tab, from the title at the top, with the reader far below ---------------------------------------------
  // The keyboard on the title, and the reader gone down to the thirtieth paragraph.
  // What takes the keyboard last before the article (the title is the end of the path, in the top row: card 848).
  await page.evaluate(() => {
    const doc = document.querySelector('.topic-post .ProseMirror');
    const before = [...document.querySelectorAll('.topic-page a[href], .topic-page button, .topic-page input, .topic-page [tabindex="0"]')].filter((one) => one.compareDocumentPosition(doc) & Node.DOCUMENT_POSITION_FOLLOWING && !one.closest('.topic-top') && one.getClientRects().length > 0 && getComputedStyle(one).visibility !== 'hidden');
    before.at(-1).focus();
  });
  const down = await readAt(30);
  expect(`the reader far down the article, got ${down}`, down > 1000);
  await page.keyboard.press('Tab');
  const tabbed = await keptAt(down, 'By Tab. ', 'by Tab from the title');
  await page.screenshot({ path: `${out}/focusplace-1-tab.png` });

  // ---- by F6 round the panes and back, the reader further down meanwhile -----------------------------------------
  const further = await readAt(50);
  await page.keyboard.press('F6');
  await page.waitForFunction(() => !document.activeElement?.closest('.topic-post'));
  await page.keyboard.press('Shift+F6');
  const backed = await keptAt(further, 'By F6. ', 'by F6 and back');
  expect(`the caret further down than where Tab left it, ${tabbed.line} then ${backed.line}`, backed.line !== tabbed.line);
  await page.screenshot({ path: `${out}/focusplace-2-panes.png` });

  // ---- by focus() called on it, the keyboard elsewhere and the reader back up -------------------------------------
  await page.keyboard.press('F6');
  await page.waitForFunction(() => !document.activeElement?.closest('.topic-post'));
  const up = await readAt(12);
  await writer.evaluate((editor) => editor.focus());
  await keptAt(up, 'By focus. ', 'by focus() called on it');

  // ---- a press puts the caret where it is pressed -----------------------------------------------------------------
  const pressedLine = writer.locator('p', { hasText: /^Paragraph 18:/ });
  const at = await pressedLine.evaluate((line) => {
    const range = document.createRange();
    range.setStart(line.firstChild, 'Paragraph 18: what'.length);
    range.collapse(true);
    const box = range.getBoundingClientRect();
    return { x: box.left + 1, y: box.top + box.height / 2 };
  });
  await page.mouse.click(at.x, at.y);
  await frames();
  await page.keyboard.type('[pressed]');
  const pressedNow = (await pressedLine.textContent()) ?? '';
  expect(`what is typed after a press written where it was pressed, got ${JSON.stringify(pressedNow.slice(0, 40))}`, pressedNow.startsWith('Paragraph 18: what[pressed]'));
  await page.screenshot({ path: `${out}/focusplace-3-pressed.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
console.log(`focusplace: a long page's editor given the keyboard by Tab, by F6 and by focus() where the reader is, the page kept where it was; pictures in ${out}`);
