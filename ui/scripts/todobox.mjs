// A to-do's box stands on the middle of its first line (card 958; the owner, 2026-12-05: an empty item's box was drawn
// above the line being typed).
//
//   DAEMON=../target/debug/factory node scripts/todobox.mjs [out-dir]
//
// Ada's page Tasks holds a to-do list: a short thing to do, one long enough to wrap, and a third she begins with Enter
// and leaves empty, the caret in it. At every text size and density the client offers (`looks.ts`), the middle of each
// item's box is within a pixel of the middle of its first line of words, and of the caret's for the empty one: in the
// writer, and where the page is read by one who may not change it (`.prose-todo`). Measured by element boxes: the box
// by its checkbox, a line by its first letter, the caret by the selection's own rectangle. Pictures are
// `todobox-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { LOOKS } from '../src/looks.ts';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `todobox-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

/** Every way the client offers to draw text: each size with each density, as `looks.ts` says them. */
const valuesOf = (setting) => LOOKS.find((one) => one.setting === setting).words.map((word) => ({ word: word.word, value: word.value }));
const looks = valuesOf('size').flatMap((size) => valuesOf('density').map((density) => ({ size, density })));
const LONG = 'Write to the landlord about the boiler, the window in the back room that will not shut, and the gate that the wind keeps opening at night, then ask when somebody can come';

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const id = JSON.parse((await cli('page', 'make', '--discussion', 'Tasks', '--body', `Today.\n\n- [ ] Buy milk\n- [x] ${LONG}\n`, '--json')).stdout).id;

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const misses = [];
  /** A page signed in as Ada; one that `reads` is told she holds no `records:write`, as one who may only read. */
  const signedIn = async (reads = false) => {
    const page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' })).newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (reads) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(`${url}/topic/Tasks`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };

  /**
   * Under each look, how far the middle of each item's box is from the middle of its first line (or of the caret, for
   * an item with no words), in pixels, and how many lines each item's words take: `items` finds the items in `root`,
   * as `[box, words]` pairs of selectors within one.
   */
  const measured = async (page, root, items, name) => {
    for (const { size, density } of looks) {
      const said = await page.evaluate(
        async ({ root, items, size, density }) => {
          const top = document.documentElement;
          for (const [property, value] of [['--size', size], ['--density', density]]) {
            if (value === null) top.style.removeProperty(property);
            else top.style.setProperty(property, value);
          }
          await new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn)));
          const middle = (rect) => (rect.top + rect.bottom) / 2;
          return [...document.querySelectorAll(`${root} ${items.item}`)].map((item) => {
            const box = item.querySelector(items.box).getBoundingClientRect();
            const words = item.querySelector(items.words);
            const text = document.createTreeWalker(words, NodeFilter.SHOW_TEXT, { acceptNode: (node) => (node.textContent.length ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP) }).nextNode();
            let line;
            let lines = 0;
            if (text) {
              const first = document.createRange();
              first.setStart(text, 0);
              first.setEnd(text, 1);
              line = first.getClientRects()[0];
              const all = document.createRange();
              all.selectNodeContents(words);
              lines = new Set([...all.getClientRects()].filter((rect) => rect.width > 0).map((rect) => Math.round(rect.top))).size;
            } else if (item.contains(getSelection()?.anchorNode ?? null)) {
              // No words, the caret in them: where it stands, which is where the first of them will. A caret in an
              // empty line has no rectangle of its own in Chromium; the line's break, which it stands before, has.
              const at = getSelection().getRangeAt(0);
              line = [...at.getClientRects()].find((rect) => rect.height > 0) ?? words.querySelector('br')?.getBoundingClientRect();
              if (!line || line.height === 0) return { words: '', off: null, why: 'the caret has no rectangle' };
            } else {
              // No words and no caret, as where the page is read: the empty line they would stand on.
              line = [...words.getClientRects()].find((rect) => rect.height > 0);
              if (!line) return { words: '', off: null, why: 'the empty item has no line' };
            }
            return { words: text ? text.textContent.slice(0, 12) : '', off: middle(box) - middle(line), lines };
          });
        },
        { root, items, size: size.value, density: density.value },
      );
      for (const one of said) {
        const where = `${name}, ${size.word} text, ${density.word} density, the item ${one.words ? `"${one.words}…"` : 'with no words'}`;
        if (one.off === null) misses.push(`${where}: ${one.why}`);
        else if (Math.abs(one.off) > 1) misses.push(`${where}: its box's middle ${one.off > 0 ? 'below' : 'above'} its first line's by ${Math.abs(one.off).toFixed(2)} px`);
      }
      const long = said.find((one) => one.words === LONG.slice(0, 12));
      if (!long || long.lines < 2) misses.push(`${name}, ${size.word} text, ${density.word} density: the long item to wrap, got ${long?.lines ?? 'none'} line(s)`);
      if (said.length !== 3 && name === 'the writer') misses.push(`${name}: three items, got ${said.length}`);
    }
  };

  // ---- the writer: two items written, a third begun with Enter and left empty, the caret in it
  const page = await signedIn();
  const writer = `.topic-page[data-topic="${id}"] .topic-post .ProseMirror`;
  await page.locator(`${writer} li.todo-item`, { hasText: 'Buy milk' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  await page.locator(`${writer} li.todo-item > .todo-words > p`, { hasText: 'landlord' }).click();
  await page.keyboard.press('End');
  await page.keyboard.press('Control+End');
  await page.keyboard.press('Enter');
  await page.waitForFunction((writer) => document.querySelectorAll(`${writer} li.todo-item`).length === 3, writer);
  await measured(page, writer, { item: 'li.todo-item', box: ':scope > .todo-box input', words: ':scope > .todo-words > p' }, 'the writer');
  await page.screenshot({ path: `${out}/todobox-1-writer.png` });

  // ---- read by whoever may not change it: the same list as prose
  const reader = await signedIn(true);
  const read = '.topic-post .topic-doc-read';
  await reader.locator(`${read} .prose-todo input[type="checkbox"]`).first().waitFor();
  await measured(reader, read, { item: '.prose-todo', box: ':scope > .prose-mark input', words: ':scope > span:last-child' }, 'the page read');
  await reader.screenshot({ path: `${out}/todobox-2-read.png` });

  if (misses.length) throw new Error(`expected each to-do's box on the middle of its first line:\n${misses.join('\n')}`);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`each to-do's box stands on the middle of its first line, written, wrapped and empty, at ${looks.length} sizes and densities, in the writer and read; pictures are in ${out}`);
