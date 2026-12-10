// Vim mode, built in and off until it is turned on (`vim.ts`, `vimkeys.ts`, System › Hotkeys).
//
// Off, `j` in a page's editor types a j. Turned on in System › Hotkeys (and kept: the terminal's `keymap vim` says
// so), a topic's page is written in as Vim writes: `dw` deletes a word, `3j` goes three lines down, `ciw` changes a
// word, `u` and Ctrl and R undo and redo it, `/` finds, `v` and `l l` choose three letters that Ctrl and B makes bold
// and nothing else, `yy p` puts a copy of a line under it. Escape in Insert mode leaves the drawer open, and only
// Escape in Normal mode closes it. Outside the editor j and k move the page, G and `g g` go to its foot and top, and
// `:` opens the commands. In the message box Vim works too, and Enter still sends. Turned off from the terminal,
// `j` types a j again. Pictures dark and light, and at 390 px with the status line inside the window.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { DRAWER_AT_REST, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'vim-data');
const home = join(out, 'vim-home');
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const frames = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
/** Waits, a frame at a time, for `ok` to be true in the page; says what was expected and what there was where it never is. */
async function until(page, what, ok, arg, said = () => '') {
  for (let n = 0; n < 120; n += 1) {
    if (await page.evaluate(ok, arg)) return;
    await frames(page);
  }
  throw new Error(`expected ${what}${await page.evaluate(said, arg).then((one) => (one ? `, got ${one}` : ''))}`);
}

/** The text of each block of the page's editor. */
const blocks = (page) =>
  page.evaluate(() => {
    // A topic's article where there is one: a page that may be changed has its summary's band, and its editor, over it.
    const root = document.querySelector('.topic-post .ProseMirror') ? '.topic-post .ProseMirror' : '.ProseMirror';
    return [...document.querySelectorAll(`${root} p, ${root} h1, ${root} h2, ${root} h3`)].map((one) => one.textContent);
  });
/** Waits, a frame at a time, for the editor's blocks to come to what `ok` says of them. */
async function blocksUntil(page, what, ok) {
  let all = [];
  for (let n = 0; n < 120; n += 1) {
    all = await blocks(page);
    if (ok(all)) return;
    await frames(page);
  }
  throw new Error(`expected ${what}, got ${JSON.stringify(all.slice(0, 8))}`);
}
/** The text of the block the cursor is in. */
const caretBlock = (page) => page.evaluate(() => ((node) => (node?.nodeType === 1 ? node : node?.parentElement))(window.getSelection().anchorNode)?.closest('p, h1, h2, h3, li')?.textContent ?? null);
/** What the status line says. */
const status = (page) => page.evaluate(() => document.querySelector('.vim-line')?.textContent ?? null);
const statusUntil = (page, words) => until(page, `the status line to say ${words}`, (words) => document.querySelector('.vim-line')?.textContent?.startsWith(words), words, () => document.querySelector('.vim-line')?.textContent ?? 'nothing');

/** Puts the caret in the editor at `offset` in the first text that holds `words`, the keyboard in the editor. */
async function caretAt(page, words, offset = 0) {
  // The editor there to put it in: opening the drawer beside the page draws the page again.
  // Written in: not the one drawn while a topic's document joins its room, which takes no keyboard.
  await until(page, `"${words}" in the editor`, (words) => [...document.querySelectorAll('.ProseMirror')].some((one) => one.offsetParent !== null && !one.closest('.topic-doc-joining') && one.textContent.includes(words)), words);
  await page.evaluate(
    ({ words, offset }) => {
      // By the block's words, not one text: Normal mode's cursor is drawn on a letter of its own.
      const root = [...document.querySelectorAll('.ProseMirror')].find((one) => one.offsetParent !== null && !one.closest('.topic-doc-joining') && one.textContent.includes(words));
      const block = root && [...root.querySelectorAll('p, h1, h2, h3, li')].find((one) => one.textContent.includes(words));
      if (!block) throw new Error(`no "${words}" in the editor`);
      let left = block.textContent.indexOf(words) + offset;
      const walk = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
      for (let text = walk.nextNode(); text; text = walk.nextNode()) {
        if (left > text.textContent.length) {
          left -= text.textContent.length;
          continue;
        }
        root.focus();
        const range = document.createRange();
        range.setStart(text, left);
        range.collapse(true);
        document.getSelection().removeAllRanges();
        document.getSelection().addRange(range);
        return;
      }
    },
    { words, offset },
  );
  await until(page, `the caret in "${words}"`, (words) => (((node) => (node?.nodeType === 1 ? node : node?.parentElement))(window.getSelection().anchorNode)?.closest('p')?.textContent ?? '').includes(words), words);
  await frames(page);
}

/** The scroll of the page in the pane with the keyboard. */
const scrolled = (page) => page.evaluate(() => Math.max(...[document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].map((one) => one.scrollTop)));

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  const filler = Array.from({ length: 40 }, (_, n) => `Filler ${n + 1}: a paragraph long enough to take a line or two, so that the page has a long way to scroll.`);
  const body = ['alpha beta gamma', 'line two here', 'line three here', 'line four here', 'Bold these letters.', 'Copy this line.', 'Spare line.', ...filler].join('\n\n');
  await cli('page', 'make', '--discussion', 'Vim', '--body', body);
  // A page of its own to type in with Vim off, so that the page Vim writes in is opened once, by one page.
  await cli('page', 'make', '--discussion', 'Plain', '--body', 'Spare line.');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const signedIn = async (viewport, scheme = 'dark', more = {}) => {
    const page = await (await browser.newContext({ viewport, colorScheme: scheme, ...more })).newPage();
    page.on('pageerror', (err) => problems.push(`${err.message} ${process.env.STACKS ? err.stack : ''}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  /** A topic's page, its editor there. */
  const openTopic = async (page, name = 'Vim', words = 'Bold these letters') => {
    const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    await page.getByRole('navigation', { name: 'Pages', exact: true }).getByText(name, { exact: true }).click();
    await page.locator('.ProseMirror', { hasText: words }).first().waitFor();
  };
  const page = await signedIn({ width: 1280, height: 800 });
  globalThis.lastPage = page;

  // ── Off: nothing changes, and j types a j ──
  await openTopic(page, 'Plain', 'Spare line.');
  await caretAt(page, 'Spare line.');
  await page.keyboard.type('j');
  await blocksUntil(page, 'with Vim off, j to type a j', (all) => all.includes('jSpare line.'));
  expect('no status line with Vim off', (await status(page)) === null);
  await page.keyboard.press('Control+z');
  await blocksUntil(page, 'the j undone', (all) => all.includes('Spare line.'));

  // ── Turned on in System › Hotkeys, and kept ──
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('settings keys');
  await page.keyboard.press('Enter');
  const vimSwitch = page.locator('.keys-vim').getByRole('switch');
  await vimSwitch.waitFor();
  expect('Vim mode off at first', !(await vimSwitch.isChecked()));
  await vimSwitch.check();
  await page.locator('.keys-vim').scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/vim-1-settings-dark.png` });
  for (let n = 0; n < 60 && !(await cli('keymap', 'vim')).stdout.includes('is on'); n += 1) await frames(page);
  expect('the terminal to say Vim mode is on', (await cli('keymap', 'vim')).stdout.includes('Vim mode is on'));

  // ── In a page's editor ──
  await openTopic(page);
  await caretAt(page, 'alpha beta gamma');
  await statusUntil(page, 'NORMAL');
  await page.keyboard.type('dw');
  await blocksUntil(page, 'dw to delete "alpha "', (all) => all[0] === 'beta gamma');
  await page.keyboard.type('3j');
  await until(page, '3j to go three lines down', () => ((node) => (node?.nodeType === 1 ? node : node?.parentElement))(window.getSelection().anchorNode)?.closest('p')?.textContent === 'line four here');
  await page.keyboard.type('ciw');
  await statusUntil(page, 'INSERT');
  await page.keyboard.type('LINE');
  await page.keyboard.press('Escape');
  await statusUntil(page, 'NORMAL');
  await blocksUntil(page, 'ciw to change "line" to "LINE"', (all) => all.includes('LINE four here'));
  await page.keyboard.type('u');
  await blocksUntil(page, 'u to undo the change whole', (all) => all.includes('line four here') && !all.includes('LINE four here') && !all.includes(' four here'));
  await page.keyboard.press('Control+r');
  await blocksUntil(page, 'Ctrl and R to do it again', (all) => all.includes('LINE four here'));
  await page.keyboard.type('/Bold');
  await statusUntil(page, 'NORMAL/Bold');
  await page.keyboard.press('Enter');
  await until(page, '/Bold to find the line', () => ((node) => (node?.nodeType === 1 ? node : node?.parentElement))(window.getSelection().anchorNode)?.closest('p')?.textContent === 'Bold these letters.');
  await page.keyboard.type('wvll');
  await statusUntil(page, 'VISUAL');
  expect(`v and l l to choose "the", got "${await page.evaluate(() => window.getSelection().toString())}"`, (await page.evaluate(() => window.getSelection().toString())) === 'the');
  await page.locator('.select-bar:not([hidden])').waitFor();
  await page.screenshot({ path: `${out}/vim-2-visual-dark.png` });
  await page.keyboard.press('Control+b');
  await until(page, 'Ctrl and B to make bold exactly the letters chosen', () => [...document.querySelectorAll('.ProseMirror strong')].map((one) => one.textContent).join('|') === 'the', undefined, () => [...document.querySelectorAll('.ProseMirror strong')].map((one) => one.textContent).join('|'));
  await page.keyboard.press('Escape');
  await statusUntil(page, 'NORMAL');
  await page.keyboard.type('/Copy');
  await page.keyboard.press('Enter');
  await page.keyboard.type('yyp');
  await blocksUntil(page, 'yy and p to put a copy of the line under it', (all) => all.filter((one) => one === 'Copy this line.').length === 2 && all.indexOf('Copy this line.') + 1 === all.lastIndexOf('Copy this line.'));
  expect('the cursor on the copy', (await caretBlock(page)) === 'Copy this line.');
  await page.screenshot({ path: `${out}/vim-3-normal-dark.png` });

  // ── Escape in Insert mode leaves the drawer; in Normal mode it closes it ──
  await page.locator('.topic-top .topic-drawer-open').click();
  await page.locator(DRAWER_AT_REST).waitFor();
  await caretAt(page, 'Spare line.');
  await page.keyboard.type('ix');
  await statusUntil(page, 'INSERT');
  await page.keyboard.press('Escape');
  await statusUntil(page, 'NORMAL');
  await frames(page);
  expect('the drawer still open after Escape in Insert mode', (await page.locator('.drawer').count()) === 1);
  await blocksUntil(page, 'the x typed in Insert mode', (all) => all.includes('xSpare line.'));
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ── Outside the editor: j and k, G and g g, and : ──
  await page.evaluate(() => document.activeElement?.blur());
  await until(page, 'the status line gone outside the editor', () => document.querySelector('.vim-line') === null);
  await page.evaluate(() => [document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].forEach((one) => (one.scrollTop = 0)));
  await page.keyboard.press('j');
  await until(page, 'j to move the page down', () => [document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].some((one) => one.scrollTop > 0));
  const down = await scrolled(page);
  await page.keyboard.press('k');
  await until(page, 'k to move it up', (was) => Math.max(...[document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].map((one) => one.scrollTop)) < was, down);
  await page.keyboard.press('Shift+G');
  await until(page, 'G to go to the foot of the page', () => [document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].some((one) => one.scrollHeight > one.clientHeight + 1 && one.scrollTop + one.clientHeight >= one.scrollHeight - 2));
  await page.keyboard.type('gg');
  await until(page, 'g g to go to its top', () => Math.max(...[document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].map((one) => one.scrollTop)) === 0);
  await page.keyboard.press('Control+Shift+J');
  await until(page, 'Ctrl, Shift and J to move the page with Vim on', () => [document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].some((one) => one.scrollTop > 0));
  await page.keyboard.press('Shift+Semicolon');
  await page.locator('.commands-dialog').waitFor();
  await page.screenshot({ path: `${out}/vim-4-colon-dark.png` });
  await page.keyboard.press('Escape');
  await page.locator('.commands-dialog').waitFor({ state: 'detached' });

  // ── The message box: Vim's keys, and Enter that still sends ──
  await page.keyboard.press('Alt+1');
  const channelsNav = page.getByRole('navigation', { name: 'Channels' });
  if ((await channelsNav.getByText('shop', { exact: true }).count()) < 2) await channelsNav.getByText('shop', { exact: true }).first().click();
  await channelsNav.getByText('shop', { exact: true }).nth(1).click();
  const box = page.locator('.view textarea[aria-label="Message"]').first();
  await box.click();
  await statusUntil(page, 'NORMAL');
  await page.keyboard.type('ihello world');
  await page.keyboard.press('Escape');
  await page.keyboard.type('bdw');
  await until(page, 'b and dw in the message box', () => document.querySelector('.view textarea[aria-label="Message"]')?.value === 'hello ', undefined, () => document.querySelector('.view textarea[aria-label="Message"]')?.value);
  await page.keyboard.type('Avim');
  await page.screenshot({ path: `${out}/vim-5-composer-dark.png` });
  await page.keyboard.press('Escape');
  await page.keyboard.press('Enter');
  await page.locator('.view .message', { hasText: 'hello vim' }).first().waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.message.sending').waitFor({ state: 'detached', timeout: 10000 });

  // ── Light, and at a phone's width ──
  const light = await signedIn({ width: 1280, height: 800 }, 'light');
  await openTopic(light);
  await caretAt(light, 'Bold these letters.', 0);
  await statusUntil(light, 'NORMAL');
  await light.keyboard.type('Vj');
  await statusUntil(light, 'VISUAL LINE');
  await light.screenshot({ path: `${out}/vim-6-visual-line-light.png` });
  await light.keyboard.press('Escape');
  for (const scheme of ['dark', 'light']) {
    const phone = await signedIn({ width: 390, height: 800 }, scheme, { hasTouch: true, isMobile: true });
    await phone.keyboard.press('Alt+2');
    await phone.getByRole('navigation', { name: 'Pages', exact: true }).getByText('Vim', { exact: true }).click();
    await phone.locator('.ProseMirror', { hasText: 'Bold these letters' }).first().waitFor();
    // The side panel, which lies over the page at a phone's width, put away to write.
    if ((await phone.locator('.sidebar').count()) > 0) await phone.keyboard.press('Control+\\');
    await phone.locator('.sidebar').waitFor({ state: 'detached' });
    await sideSettled(phone);
    await caretAt(phone, 'Bold these letters.', 0);
    await phone.keyboard.type('vll');
    await statusUntil(phone, 'VISUAL');
    const fits = await phone.evaluate(() => {
      const line = document.querySelector('.vim-line').getBoundingClientRect();
      return line.left >= 0 && line.right <= document.documentElement.clientWidth && line.top >= 0 && line.bottom <= window.innerHeight && document.documentElement.scrollWidth <= document.documentElement.clientWidth + 1;
    });
    expect(`the status line inside the window at 390 px (${scheme})`, fits);
    await phone.screenshot({ path: `${out}/vim-7-phone-${scheme}.png` });
    await phone.context().close();
  }

  // ── Turned off from the terminal: j types a j again ──
  await cli('keymap', 'vim', 'off');
  await until(page, 'the page to hear Vim turned off', () => document.querySelector('.vim-line') === null && !document.querySelector('.ProseMirror[data-vim]'));
  await openTopic(page, 'Plain', 'Spare line.');
  await caretAt(page, 'Spare line.');
  await page.keyboard.type('j');
  await blocksUntil(page, 'with Vim off again, j to type a j', (all) => all.includes('jSpare line.'));
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await globalThis.lastPage?.screenshot({ path: `${out}/vim-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('vim: off, j types a j; on, a page is written in as Vim writes and Visual mode chooses what Ctrl and B makes bold; Escape in Insert mode leaves the drawer; outside the editor j, k, G, g g and : do as Vim does; the message box too; and the status line inside the window at 390 px');
