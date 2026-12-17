// A to-do list in a page (card 924; the owner, 2026-12-04, as Notion's to-do block): `write/todo.ts`.
//
//   DAEMON=../target/debug/factory node scripts/todo.mjs [out-dir]
//
// Ada writes in her page Tasks: `[] ` at a line's start makes a to-do list; Enter makes the next item, a thing to do
// not yet done; Tab nests it; Enter on an empty item takes it out a step, and again ends the list. `- [ ] ` at a line's
// start makes one too, and so do To-do list in the `/` menu and in Turn into on the bar over words chosen, where Text
// takes it away again. A press
// on a box ticks it, its words drawn struck and faint; Ctrl and Enter in an item ticks it by the keyboard. The page is
// kept as a task list of Markdown is written (`- [x] Buy milk`), read so by the daemon; reloaded, the boxes are as they were
// left. Read by whoever may not change it, the boxes are there, ticked as they are, and a press on one changes
// nothing. Pictures are `todo-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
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
const own = `todo-${process.pid}`;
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

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const id = JSON.parse((await cli('page', 'make', '--discussion', 'Tasks', '--body', 'Plan.\n', '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', id, '--json')).stdout).page?.data?.body ?? '';
  /** The page's body as the daemon keeps it, once it holds what `holds` asks: asked again as each answer comes. */
  const kept = async (holds, what) => {
    let body = '';
    for (let asked = 0; asked < 150; asked += 1) {
      body = await bodyNow();
      if (holds(body)) return body;
    }
    throw new Error(`expected the daemon to keep ${what}, got ${JSON.stringify(body)}`);
  };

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

  const page = await signedIn();
  const writer = page.locator(`.topic-page[data-topic="${id}"] .topic-post .ProseMirror`);
  await writer.locator('p', { hasText: 'Plan.' }).waitFor();
  // Every document of the page has joined its room: none still drawn while it joins.
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  /** The item of the editor's lists whose own first line says `words`. */
  const item = (words) => writer.locator('li', { has: page.locator(':scope > .todo-words > p, :scope > p', { hasText: new RegExp(`^${words}$`) }) });
  /** Whether that item is a thing to do, and whether it is done: `null` for a plain item, `undefined` for none. */
  const todoOf = (words) =>
    writer.evaluate((root, words) => {
      const line = [...root.querySelectorAll('li > .todo-words > p, li > p')].find((one) => one.textContent === words);
      const li = line?.closest('li');
      if (!li) return undefined;
      return li.classList.contains('todo-item') ? li.dataset.checked === 'true' : null;
    }, words);
  /** Which list item has the caret, by its first line's words, and how deep it is. */
  const caretAt = () =>
    page.evaluate(() => {
      const at = getSelection()?.anchorNode;
      const el = at instanceof Element ? at : at?.parentElement;
      const li = el?.closest('li');
      let depth = 0;
      for (let up = li; up; up = up.parentElement?.closest('li')) depth += 1;
      return { words: li ? (li.querySelector(':scope > .todo-words > p, :scope > p')?.textContent ?? '') : null, todo: li?.classList.contains('todo-item') ?? false, depth };
    });

  // ---- `[] ` makes a to-do list; Enter the next thing to do; Tab nests; Enter on an empty one takes it out, then ends the list
  await writer.locator('p', { hasText: 'Plan.' }).click();
  await page.keyboard.press('End');
  await page.keyboard.press('Enter');
  await page.keyboard.type('[] Buy milk');
  await item('Buy milk').waitFor();
  expect('`[] ` to make a thing to do, not done', (await todoOf('Buy milk')) === false);
  await page.keyboard.press('Enter');
  await page.keyboard.type('Call Ada');
  await item('Call Ada').waitFor();
  expect('Enter to make the next thing to do', (await todoOf('Call Ada')) === false);
  await page.keyboard.press('Tab');
  await page.waitForFunction(() => getSelection()?.anchorNode?.parentElement?.closest('li li') !== null);
  const nested = await caretAt();
  expect(`Tab to nest the item under the one before, got ${JSON.stringify(nested)}`, nested.words === 'Call Ada' && nested.depth === 2 && nested.todo);
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => {
    const li = getSelection()?.anchorNode instanceof Element ? getSelection().anchorNode.closest('li') : getSelection()?.anchorNode?.parentElement?.closest('li');
    return li && !li.parentElement?.closest('li');
  });
  const outer = await caretAt();
  expect(`Enter on an empty nested item to take it out a step, a thing to do still, got ${JSON.stringify(outer)}`, outer.depth === 1 && outer.todo);
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => {
    const at = getSelection()?.anchorNode;
    const el = at instanceof Element ? at : at?.parentElement;
    return el && !el.closest('li') && el.closest('.ProseMirror');
  });
  await page.keyboard.type('After.');
  await writer.locator(':scope > p', { hasText: 'After.' }).waitFor();

  // ---- To-do list in the `/` menu; `- [ ] ` at a line's start
  await page.keyboard.press('Enter');
  await page.keyboard.type('/to-do');
  const offered = page.locator('.block-menu button.chosen', { hasText: 'To-do list' });
  await offered.waitFor();
  await page.keyboard.press('Enter');
  await page.keyboard.type('Fourth');
  await item('Fourth').waitFor();
  expect('To-do list in the / menu to make a thing to do', (await todoOf('Fourth')) === false);
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await page.keyboard.type('Then.');
  await writer.locator(':scope > p', { hasText: 'Then.' }).waitFor();
  await page.keyboard.press('Enter');
  await page.keyboard.type('- [ ] Third');
  await item('Third').waitFor();
  expect('`- [ ] ` to make a thing to do', (await todoOf('Third')) === false);

  // ---- To-do list in Turn into on the bar over words chosen: on a line of text it makes one, and Text takes it away
  const turnInto = async (words, name) => {
    // The line's words chosen by the keyboard, as the bar is shown for words chosen however they were.
    await writer.locator('p', { hasText: words }).last().click();
    await page.keyboard.press('End');
    await page.keyboard.press('Shift+Home');
    const bar = page.locator('.select-bar:not([hidden])');
    await bar.waitFor();
    await bar.getByRole('button', { name: 'Turn into', exact: true }).click();
    await bar.getByRole('menu', { name: 'Turn into' }).getByRole('menuitemradio', { name, exact: true }).click();
  };
  await turnInto('After.', 'To-do list');
  await item('After.').waitFor();
  expect('To-do list in Turn into to make the line a thing to do', (await todoOf('After.')) === false);
  await turnInto('After.', 'Text');
  await writer.locator(':scope > p', { hasText: 'After.' }).waitFor();
  expect('Text in Turn into to make it text again', (await todoOf('After.')) === undefined);
  // The words still chosen keep the bar over them: Escape puts it away, as it is put away anywhere.
  await page.keyboard.press('Escape');
  await page.locator('.select-bar:not([hidden])').waitFor({ state: 'detached' });
  await page.screenshot({ path: `${out}/todo-1-made.png` });

  // ---- ticked by a press on its box, and by Ctrl and Enter; its words struck and faint
  await item('Buy milk').locator(':scope > .todo-box input').click();
  await writer.locator('li.todo-item[data-checked="true"]', { hasText: 'Buy milk' }).first().waitFor();
  const struck = await item('Buy milk').locator(':scope > .todo-words > p').evaluate((one) => getComputedStyle(one).textDecorationLine);
  expect(`a ticked item's words struck, got ${struck}`, struck.includes('line-through'));
  expect('the caret not taken by the box', (await page.evaluate(() => document.activeElement?.classList.contains('ProseMirror'))) === true);
  await item('Call Ada').locator(':scope > .todo-words > p').click();
  await page.keyboard.press('Control+Enter');
  await page.waitForFunction(() => [...document.querySelectorAll('li.todo-item[data-checked="true"] > .todo-words > p')].some((one) => one.textContent === 'Call Ada'));
  expect('Ctrl and Enter to tick the thing to do the caret is in', (await todoOf('Call Ada')) === true);
  await page.screenshot({ path: `${out}/todo-2-ticked.png` });

  // ---- kept as a task list of Markdown is written, and as it was left once reloaded
  const body = await kept((text) => text.includes('- [x] Buy milk') && text.includes('  - [x] Call Ada'), 'the list as a task list');
  expect(`the page kept as a task list, got ${JSON.stringify(body)}`, body === 'Plan.\n\n- [x] Buy milk\n  - [x] Call Ada\n\nAfter.\n\n- [ ] Fourth\n\nThen.\n\n- [ ] Third\n');
  await page.reload();
  await writer.locator('li.todo-item').first().waitFor();
  expect('Buy milk ticked once reloaded', (await todoOf('Buy milk')) === true && (await item('Buy milk').locator(':scope > .todo-box input').isChecked()));
  expect('Third not ticked once reloaded', (await todoOf('Third')) === false);

  // ---- read by whoever may not change it: the boxes there, ticked as they are, and a press changes nothing
  const reader = await signedIn(true);
  const read = reader.locator('.topic-post .topic-doc-read');
  await read.locator('input[type="checkbox"]').first().waitFor();
  const boxes = await read.locator('input[type="checkbox"]').evaluateAll((all) => all.map((one) => ({ checked: one.checked, disabled: one.disabled })));
  expect(`four boxes for the reader, two ticked, none to be ticked, got ${JSON.stringify(boxes)}`, boxes.length === 4 && boxes.filter((one) => one.checked).length === 2 && boxes.every((one) => one.disabled));
  await read.locator('input[type="checkbox"]').last().click({ force: true });
  expect('a press by the reader ticking nothing', !(await read.locator('input[type="checkbox"]').last().isChecked()));
  await reader.screenshot({ path: `${out}/todo-3-reader.png` });
  expect('the page as Ada left it', (await bodyNow()) === body);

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
console.log(`a to-do list made four ways, ticked by a press and by the keys, kept as a task list and read back; a reader sees the boxes and cannot tick them; pictures are in ${out}`);
