// A page written in two windows at once, typed in at the edges of its blocks
// (card 1209).
//
//   DAEMON=../target/debug/factory node scripts/togetherlines.mjs [out-dir]
//
// Ada opens a page of a heading, a to-do list, paragraphs, a bulleted and a
// numbered list in two windows of her own, as the owner had a daily note
// open in a browser and in the desktop window. In the first she makes an
// empty to-do item (Enter at the end of one), then types at the start of
// the item after it, as the owner did; then at the start and at the end of
// list items, to-do items, headings and paragraphs, in empty ones, and on
// the empty line between two paragraphs; and some of it again in the
// second window. After each, both windows hold the same document, block for
// block (read from each editor's own document, not its text alone), the
// words landed in the block they were typed in, and the other window's
// caret is drawn in that block. Then the second window is opened again,
// from what was saved, and still holds what the first does, as does what
// the daemon keeps. The environment variables are those of walkthrough.mjs.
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
const data = join(out, 'togetherlines-data');
const home = join(out, 'togetherlines-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const BODY = [
  'Weather: high 46°F, low 27°F.',
  '',
  '## Today',
  '',
  '- [ ] Dishes',
  '- [ ] Clean litter box',
  '- [ ] Post on LinkedIn',
  '',
  'The first paragraph.',
  '',
  '&nbsp;',
  '',
  'The second paragraph.',
  '',
  '- A bullet',
  '- Another bullet',
  '',
  '1. One',
  '2. Two',
  '',
].join('\n');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Lines', '--body', BODY, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.body ?? '';

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  // Each window a browser of its own, signed in as Ada: two windows of one person, as the owner's were.
  const opened = async (name) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${name}: ${err.message}`));
    await page.goto(`${url}/topic/Lines`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await writerOf(page).locator('li', { hasText: 'Post on LinkedIn' }).waitFor({ timeout: 15000 });
    return page;
  };
  const writerOf = (page) => page.locator(`.topic-page[data-topic="${topic}"] .topic-post .ProseMirror`);
  // What a window's editor holds: its own document, each text block's kind and words, and its whole shape (the lists and
  // items round them), so that two windows that show the same words in other blocks, or the same blocks in other
  // lists, are told apart: where the shapes differ, a place in one is another place in the other.
  const heldBy = (page) =>
    writerOf(page).evaluate((root) => {
      const doc = root.pmViewDesc?.node;
      if (!doc) throw new Error('no editor document');
      const lines = [];
      doc.descendants((node) => {
        if (!node.isTextblock) return true;
        lines.push(`${node.type.name}: ${node.textContent}`);
        return false;
      });
      return { lines, shape: doc.toString() };
    });
  const blocksOf = async (page) => (await heldBy(page)).lines;
  // Where the editor's blocks are on the page and which holds the caret of the other window, by its flag.
  const caretBlock = (page) =>
    writerOf(page).evaluate((root) => {
      const caret = root.querySelector('.live-caret');
      if (!caret) return null;
      const block = caret.closest('p, h1, h2, h3, h4, h5, h6');
      return block ? block.textContent.replace(/\s+$/, '') : null;
    });
  /** Waits until both windows hold the same document and `holds` says it is the one: asked a fifth of a second apart, fifteen seconds at most. */
  const agreed = async (holds, what) => {
    let said = [];
    for (let asked = 0; asked < 75; asked += 1) {
      said = [await heldBy(one), await heldBy(two)];
      if (said[0].shape === said[1].shape && holds(said[0].lines)) return said[0].lines;
      await new Promise((then) => setTimeout(then, 200));
    }
    throw new Error(`expected both windows to hold the same document, ${what}; got\n  first:  ${said[0].shape}\n  second: ${said[1].shape}`);
  };
  /** Waits until the caret of the window that typed is drawn in the other in the block saying `words`. */
  const caretIn = async (page, words, what) => {
    let block = null;
    for (let asked = 0; asked < 75; asked += 1) {
      block = await caretBlock(page);
      if (block === words) return;
      await new Promise((then) => setTimeout(then, 200));
    }
    throw new Error(`expected the other window's caret ${what} in the block saying ${JSON.stringify(words)}, got it in ${JSON.stringify(block)}`);
  };
  /**
   * Puts the caret at the start or the end of the `nth` text block (of the editor's own document) whose words are
   * `words` exactly, by the browser's selection, as a click there puts it.
   */
  const putIn = (page, words, where, nth = 0) =>
    writerOf(page).evaluate(
      (root, [words, where, nth]) => {
        root.focus();
        const blocks = [...root.querySelectorAll('p, h1, h2, h3, h4, h5, h6')].filter((block) => {
          const copy = block.cloneNode(true);
          for (const flag of copy.querySelectorAll('.live-caret')) flag.remove();
          return copy.textContent === words;
        });
        const block = blocks[nth];
        if (!block) throw new Error(`no block saying ${JSON.stringify(words)} among ${JSON.stringify([...root.querySelectorAll('p, h1, h2, h3, h4, h5, h6')].map((b) => b.textContent))}`);
        const range = document.createRange();
        const text = [...block.childNodes].find((child) => child.nodeType === Node.TEXT_NODE);
        if (text) range.setStart(text, where === 'start' ? 0 : text.length);
        else range.setStart(block, where === 'start' ? 0 : block.childNodes.length);
        range.collapse(true);
        document.getSelection().removeAllRanges();
        document.getSelection().addRange(range);
        // Read by the editor now, as it reads the browser's own word that the selection changed: that word comes as a
        // task of its own, and a key pressed before it went where the editor's caret was before.
        document.dispatchEvent(new Event('selectionchange'));
      },
      [words, where, nth],
    );
  /** The caret put there, and drawn there in the other window: what is typed next goes where it was put. */
  const put = async (page, words, where, nth = 0) => {
    await putIn(page, words, where, nth);
    await caretIn(page === one ? two : one, words, `put at the ${where} of it`);
  };
  const line = (lines, kind, words) => lines.includes(`${kind}: ${words}`);

  const one = await opened('the first window');
  const two = await opened('the second window');
  await agreed(() => true, 'as both are opened');

  // ── The owner's: an empty to-do item made, then typed at the start of the item after it ──
  await put(one, 'Clean litter box', 'end');
  await one.keyboard.press('Enter');
  await agreed((lines) => line(lines, 'paragraph', '') && lines.indexOf('paragraph: ') === lines.indexOf('paragraph: Clean litter box') + 1, 'with an empty to-do item after Clean litter box');
  await put(one, 'Post on LinkedIn', 'start');
  await one.keyboard.type('dsfdsfd', { delay: 20 });
  const owners = await agreed((lines) => line(lines, 'paragraph', 'dsfdsfdPost on LinkedIn'), 'with dsfdsfd at the start of Post on LinkedIn');
  expect(`the empty item still empty, before it, got ${JSON.stringify(owners)}`, owners.indexOf('paragraph: ') === owners.indexOf('paragraph: dsfdsfdPost on LinkedIn') - 1);
  await caretIn(two, 'dsfdsfdPost on LinkedIn', 'after what was typed');
  await two.screenshot({ path: `${out}/togetherlines-01-owners${looked}.png` });

  // ── At the start and the end of each kind of block, in the first window ──
  const typedAt = [
    ['Dishes', 'start', 'S1 ', 'S1 Dishes'],
    ['S1 Dishes', 'end', ' E1', 'S1 Dishes E1'],
    ['Today', 'start', 'H ', 'H Today'],
    ['H Today', 'end', ' h', 'H Today h'],
    ['The second paragraph.', 'start', 'P ', 'P The second paragraph.'],
    ['The first paragraph.', 'end', ' p', 'The first paragraph. p'],
    ['Another bullet', 'start', 'B ', 'B Another bullet'],
    ['A bullet', 'end', ' b', 'A bullet b'],
    ['Two', 'start', 'N ', 'N Two'],
    ['One', 'end', ' n', 'One n'],
  ];
  for (const [words, where, typed, comes] of typedAt) {
    await put(one, words, where);
    await one.keyboard.type(typed, { delay: 10 });
    await agreed((lines) => lines.some((said) => said.endsWith(`: ${comes}`)), `with ${JSON.stringify(typed)} typed at the ${where} of ${JSON.stringify(words)}`);
    await caretIn(two, comes, `after ${JSON.stringify(typed)}`);
  }

  // ── In the empty to-do item, and on the empty line between two paragraphs ──
  await put(one, '', 'start');
  await one.keyboard.type('Filled', { delay: 10 });
  await agreed((lines) => lines.includes('paragraph: Filled') && lines.indexOf('paragraph: Filled') === lines.indexOf('paragraph: dsfdsfdPost on LinkedIn') - 1, 'with the empty to-do item filled');
  await put(one, '', 'start');
  await one.keyboard.type('Between', { delay: 10 });
  await agreed((lines) => lines.indexOf('paragraph: Between') === lines.indexOf('paragraph: The first paragraph. p') + 1, 'with the empty line between two paragraphs written in');
  await caretIn(two, 'Between', 'after Between');

  // ── Empty blocks made one after another, and typed at the start of the block after them ──
  await put(one, 'A bullet b', 'end');
  await one.keyboard.press('Enter');
  await one.keyboard.press('Enter');
  await one.keyboard.press('Enter');
  await put(one, 'B Another bullet', 'start');
  await one.keyboard.type('After empties ', { delay: 10 });
  const empties = await agreed((lines) => line(lines, 'paragraph', 'After empties B Another bullet'), 'with words at the start of a bullet after empty lines');
  await caretIn(two, 'After empties B Another bullet', 'after it');
  await put(one, 'S1 Dishes E1', 'end');
  await one.keyboard.press('Enter');
  await one.keyboard.press('Enter');
  await put(one, 'Clean litter box', 'start');
  await one.keyboard.type('X ', { delay: 10 });
  await agreed((lines) => line(lines, 'paragraph', 'X Clean litter box'), 'with words at the start of a to-do item after the list was left and an empty line made');

  // ── The owner's other way to a new to-do: `[] ` typed on the line left between two items ──
  // Enter twice in the middle of a list leaves it, the list cut in two round an empty line; `[] ` typed there makes that
  // line a to-do list of its own between the two. Three lists one after another, which Markdown has no way to write:
  // the text saved is read back as one list.
  await put(one, '', 'start');
  await one.keyboard.type('[] Typed box', { delay: 10 });
  await agreed((lines) => lines.indexOf('paragraph: Typed box') === lines.indexOf('paragraph: S1 Dishes E1') + 1, 'with a to-do item made by [] between two items');

  // ── The second window types too, at the start of a block after an empty one ──
  await put(two, 'P The second paragraph.', 'start');
  await two.keyboard.press('Enter');
  await put(two, 'P The second paragraph.', 'start');
  await two.keyboard.type('From two ', { delay: 10 });
  await agreed((lines) => line(lines, 'paragraph', 'From two P The second paragraph.'), 'with what the second window typed');
  await caretIn(one, 'From two P The second paragraph.', 'of the second window');
  await one.screenshot({ path: `${out}/togetherlines-02-blocks${looked}.png` });

  // ── Opened again from what was saved: the same document, and typed in at the starts of blocks after it ──
  let body = '';
  const keeps = (text) => text.includes('From two P The second paragraph.') && text.includes('Typed box');
  for (let asked = 0; asked < 75 && !keeps(body); asked += 1) {
    body = await bodyNow();
    if (!keeps(body)) await new Promise((then) => setTimeout(then, 200));
  }
  expect(`the daemon to keep what was typed, got ${JSON.stringify(body)}`, keeps(body) && body.includes('dsfdsfdPost on LinkedIn'));
  const now = await heldBy(one);
  await two.reload();
  await writerOf(two).locator('p', { hasText: 'From two' }).waitFor({ timeout: 15000 });
  const again = await heldBy(two);
  expect(`the window opened again to hold the document the other holds, got\n  ${again.shape}\n  ${now.shape}`, again.shape === now.shape);
  // As the owner did: typed at the start of an item after the new one, in the window that made it.
  await put(one, 'X Clean litter box', 'start');
  await one.keyboard.type('Z ', { delay: 10 });
  await agreed((lines) => line(lines, 'paragraph', 'Z X Clean litter box'), 'with what was typed at the start of the item after the new one');
  await caretIn(two, 'Z X Clean litter box', 'after Z');
  await put(two, 'Typed box', 'start');
  await two.keyboard.type('Y ', { delay: 10 });
  await agreed((lines) => line(lines, 'paragraph', 'Y Typed box'), 'with what the window opened again typed');
  await caretIn(one, 'Y Typed box', 'of the window opened again');
  await two.screenshot({ path: `${out}/togetherlines-03-again${looked}.png` });
  void empties;

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`togetherlines: both windows held the same document throughout; pictures are in ${out}`);
