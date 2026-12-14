// Every action is a command, and the keys are a keymap the person may change (`commands.ts`, `keyed.ts`).
//
// Ctrl, Shift and P opens the palette of commands; typing "bold" finds Bold, and Enter with words chosen in a
// page's text makes them bold. A key rebound in System › Hotkeys is heard at once, the key it replaced is not, and
// both stay so after a reload, kept with the account (the terminal's `keymap` lists it). A key given a command that
// another has where it is heard is shown as a clash. Every key the client had before still does what it did: Ctrl
// and K, Ctrl, Shift and /, Ctrl and Page Down, Ctrl, Shift and J or K, Alt and a figure, the slash for the
// composer, and Ctrl and \ for the side panel. At a phone's width the palette and System › Hotkeys fit, nothing over
// anything else. Screenshots in dark and light.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// every action a command (`commands.ts`): Ctrl, Shift and P opens the palette of commands, apart from Search
// everything; "bold" finds Bold first with its keys, and Enter on words chosen in a page's text makes them bold;
// Bold first again as run lately; nothing found said; the keys the client had before still heard (Ctrl and K both
// ways, the shortcuts with Ctrl, Shift and /, listed from the keymap, Ctrl, Shift and J or K, Alt and 2, 5 and 1,
// Ctrl and \\ both ways, Ctrl and Page Down and Up, the slash to the composer and a slash typed there a slash);
// System › Hotkeys reached from the palette, Search everything given Ctrl, Alt and K by pressing them, heard at once
// and Ctrl and K no more, Italic given Ctrl and B said as a clash with both lines marked, the terminal's `keymap`
// reading what was kept, and after a reload and in another browser the keys the same; the keymap written as JSON
// refused in the daemon's sentence; at 390 px the palette and System › Hotkeys with nothing over anything else;
// pictures dark and light.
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
const data = join(out, 'palette-data');
const home = join(out, 'palette-home');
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
/** Waits, a frame at a time, for `ok` to be true in the page; says what was expected where it never is. */
async function until(page, what, ok, arg) {
  for (let n = 0; n < 120; n += 1) {
    if (await page.evaluate(ok, arg)) return;
    await frames(page);
  }
  throw new Error(`expected ${what}`);
}
/** Boxes of what is in `selector` that lie over one another, or out of the window sideways. */
const overlaps = (page, selector) =>
  page.evaluate((selector) => {
    const found = [];
    const width = document.documentElement.clientWidth;
    if (document.documentElement.scrollWidth > width + 1) found.push(`the page scrolls sideways: ${document.documentElement.scrollWidth} > ${width}`);
    for (const line of document.querySelectorAll(selector)) {
      const parts = [...line.children].filter((one) => one.getBoundingClientRect().width > 0);
      for (const [n, a] of parts.entries()) {
        const box = a.getBoundingClientRect();
        if (box.right > width + 1 || box.left < -1) found.push(`${a.className} out of the window`);
        for (const b of parts.slice(n + 1)) {
          const other = b.getBoundingClientRect();
          const over = Math.min(box.right, other.right) - Math.max(box.left, other.left) > 1 && Math.min(box.bottom, other.bottom) - Math.max(box.top, other.top) > 1;
          if (over) found.push(`${a.className} over ${b.className} in ${line.getAttribute('data-command')}`);
        }
      }
    }
    return found;
  }, selector);

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  const body = Array.from({ length: 60 }, (_, n) => (n === 0 ? 'Make this word stand out.' : `## Part ${n}\n\nA paragraph long enough to take a line or two, so that the page has a long way to scroll.`)).join('\n\n');
  await cli('page', 'make', '--discussion', 'Keys', '--body', body);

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
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const page = await signedIn({ width: 1280, height: 800 });
  globalThis.lastPage = page;
  const palette = page.locator('.commands-dialog');

  // ── The palette: Bold found by its name, and run on the words chosen in a page ──
  const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await page.getByRole('navigation', { name: 'Pages', exact: true }).getByText('Keys').click();
  const text = page.locator('.ProseMirror', { hasText: 'Make this word stand out.' }).first();
  await text.waitFor();
  // The word chosen as the browser's selection, the keyboard in the editor (as `selectbar.mjs` chooses words), and
  // known to the editor by the bar it shows over them.
  await page.evaluate(() => {
    // The article's editor: a page that may be changed has its summary's band, and its editor, over it.
    const root = document.querySelector('.topic-post .ProseMirror');
    const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let text = walk.nextNode(); text; text = walk.nextNode()) {
      const at = text.textContent.indexOf('this');
      if (at < 0) continue;
      root.focus();
      const range = document.createRange();
      range.setStart(text, at);
      range.setEnd(text, at + 'this'.length);
      document.getSelection().removeAllRanges();
      document.getSelection().addRange(range);
      return;
    }
  });
  await page.locator('.select-bar:not([hidden])').waitFor();
  const word = (await page.evaluate(() => window.getSelection().toString())).trim();
  await page.keyboard.press('Control+Shift+P');
  await palette.waitFor();
  expect('the palette apart from Search everything', (await page.locator('.search-dialog:not(.commands-dialog)').count()) === 0);
  await page.keyboard.type('bold');
  const first = palette.locator('.command-line').first();
  await until(page, 'Bold first for "bold", with its keys', () => document.querySelector('.command-line[aria-selected="true"]')?.getAttribute('data-command') === 'format.bold');
  expect(`Bold shown with Ctrl B, got ${await first.innerText()}`, /Bold[\s\S]*format\.bold[\s\S]*Ctrl\s*\+\s*B/.test(await first.innerText()));
  await page.screenshot({ path: `${out}/palette-1-bold-dark.png` });
  await page.keyboard.press('Enter');
  await until(page, `"${word}" made bold`, (word) => [...document.querySelectorAll('.ProseMirror strong')].some((one) => one.textContent.trim() === word), word);
  expect('the palette closed', (await palette.count()) === 0);
  await page.keyboard.press('Control+Shift+P');
  await palette.waitFor();
  expect('Bold first, as run lately, with nothing typed', (await palette.locator('.command-line').first().getAttribute('data-command')) === 'format.bold');
  await page.keyboard.type('zzzz');
  await palette.getByText('No command here matches that.').waitFor();
  await page.keyboard.press('Escape');
  await palette.waitFor({ state: 'detached' });

  // ── Every key the client had before ──
  await page.mouse.click(1200, 400);
  await page.keyboard.press('Control+k');
  await page.locator('.search-dialog').getByRole('textbox', { name: 'Search', exact: true }).waitFor();
  await page.keyboard.press('Control+k');
  await page.locator('.search-dialog').waitFor({ state: 'detached' });
  await page.keyboard.press('Control+Shift+?');
  await page.locator('.shortcuts').waitFor();
  const listed = (await page.locator('.shortcut').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim());
  // The keys of one press joined by +, a command's bindings by "or" (card 1054).
  for (const line of ['Search everything Ctrl + K', 'Show all commands Ctrl + Shift + P or F1', 'Bold Ctrl + B']) expect(`"${line}" among the shortcuts, got ${listed.slice(0, 6).join(' | ')}`, listed.includes(line));
  await page.keyboard.press('Escape');
  await page.locator('.shortcuts').waitFor({ state: 'detached' });
  const scrolled = () => page.evaluate(() => Math.max(...[document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].map((one) => one.scrollTop)));
  await page.mouse.click(1200, 400);
  await page.keyboard.press('Control+Shift+J');
  await until(page, 'Ctrl, Shift and J to move the page down', () => [document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].some((one) => one.scrollTop > 0));
  const down = await scrolled();
  await page.keyboard.press('Control+Shift+K');
  await until(page, 'Ctrl, Shift and K to move it up', (was) => Math.max(...[document.querySelector('.view[data-focused="true"]'), ...document.querySelectorAll('.view[data-focused="true"] *')].map((one) => one.scrollTop)) < was, down);
  await page.keyboard.press('Alt+3');
  await page.getByRole('navigation', { name: 'Resources' }).waitFor();
  await page.keyboard.press('Alt+2');
  await page.getByRole('navigation', { name: 'Pages', exact: true }).waitFor();
  await page.keyboard.press('Control+\\');
  await until(page, 'Ctrl and \\ to fold the side panel away', () => document.querySelector('.shell.side-closed') !== null);
  await page.keyboard.press('Control+\\');
  await until(page, 'Ctrl and \\ to bring it back', () => document.querySelector('.shell.side-closed') === null);
  await page.keyboard.press('Alt+1');
  // The project's channel, under the project's group, which is folded at first.
  const channelsNav = page.getByRole('navigation', { name: 'Channels' });
  if ((await channelsNav.getByText('shop', { exact: true }).count()) < 2) await channelsNav.getByText('shop', { exact: true }).first().click();
  await channelsNav.getByText('shop', { exact: true }).nth(1).click();
  await page.locator('.view textarea[aria-label="Message"]').first().waitFor();
  const tabs = () => page.evaluate(() => document.querySelector('.tabs .tab[aria-selected="true"]')?.textContent?.trim());
  const before = await tabs();
  await page.mouse.click(1200, 120);
  await page.keyboard.press('Control+PageDown');
  await until(page, `Ctrl and Page Down to turn to another tab than ${before}`, (was) => document.querySelector('.tabs .tab[aria-selected="true"]')?.textContent?.trim() !== was, before);
  await page.keyboard.press('Control+PageUp');
  await until(page, `Ctrl and Page Up to turn back to ${before}`, (was) => document.querySelector('.tabs .tab[aria-selected="true"]')?.textContent?.trim() === was, before);
  await page.getByRole('navigation', { name: 'Channels' }).getByText('shop', { exact: true }).nth(1).click();
  await page.keyboard.press('/');
  await until(page, 'the slash to give the composer the keyboard', () => document.activeElement?.getAttribute('aria-label') === 'Message');
  await page.keyboard.type('/still a slash');
  expect('a slash typed in the composer is a slash', (await page.locator('.view textarea[aria-label="Message"]').first().inputValue()) === '/still a slash');

  // ── System › Hotkeys: rebound by pressing, heard at once, and a clash said ──
  await page.mouse.click(1200, 120);
  await page.keyboard.press('Control+Shift+P');
  await palette.waitFor();
  await page.keyboard.type('settings keys');
  await page.keyboard.press('Enter');
  const panel = page.locator('.keys-panel');
  await panel.waitFor();
  const searchLine = panel.locator('[data-command="search.everything"]');
  await searchLine.getByRole('button', { name: 'Change the keys of Search everything' }).click();
  await until(page, 'the keys waited for', () => document.activeElement?.classList.contains('keys-pressing'));
  await page.keyboard.press('Control+Alt+K');
  await until(page, 'Search everything bound to Ctrl Alt K', () => document.querySelector('[data-command="search.everything"] .keys')?.getAttribute('aria-label') === 'Ctrl Alt K');
  expect('a Reset offered for what was changed', await searchLine.getByRole('button', { name: 'Reset the keys of Search everything' }).isVisible());
  await page.mouse.click(1200, 120);
  await page.keyboard.press('Control+k');
  await frames(page);
  expect('Ctrl and K to do nothing now', (await page.locator('.search-dialog').count()) === 0);
  await page.keyboard.press('Control+Alt+K');
  await page.locator('.search-dialog').getByRole('textbox', { name: 'Search', exact: true }).waitFor();
  await page.keyboard.press('Escape');
  // Italic given Bold's keys: both where something is written, which is a clash.
  await panel.locator('[data-command="format.italic"]').getByRole('button', { name: 'Change the keys of Italic' }).click();
  await until(page, 'the keys waited for', () => document.activeElement?.classList.contains('keys-pressing'));
  await page.keyboard.press('Control+b');
  const clashes = panel.locator('.keys-clashes');
  await clashes.waitFor();
  expect(`the clash said, got ${await clashes.innerText()}`, /Ctrl B, writing: Bold and Italic\. Italic is heard\./.test(await clashes.innerText()));
  expect('both lines marked', (await panel.locator('.keys-line.clashing').count()) === 2);
  await panel.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/palette-2-keys-dark.png` });
  const kept = (await cli('keymap', '--json')).stdout;
  expect(`the terminal to read what was kept, got ${kept}`, kept.includes('"mod+alt+k": "search.everything"') && kept.includes('"mod+k": null') && kept.includes('"mod+b": "format.italic"'));
  const said = (await cli('keymap')).stdout;
  expect(`the terminal's list, got ${said}`, /anywhere\s+mod\+alt\+k\s+search\.everything/.test(said) && /anywhere\s+mod\+k\s+\(nothing: unbound\)/.test(said));

  // Kept with the account: after a reload, and in another browser, the same.
  await page.reload();
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.mouse.click(1200, 120);
  // Read again once the page follows the daemon: pressed a frame at a time until it is heard, and never by a wait.
  for (let n = 0; n < 60 && (await page.locator('.search-dialog').count()) === 0; n += 1) {
    await page.keyboard.press('Control+Alt+K');
    await frames(page);
  }
  await page.locator('.search-dialog').getByRole('textbox', { name: 'Search', exact: true }).waitFor();
  await page.keyboard.press('Escape');
  const light = await signedIn({ width: 1280, height: 800 }, 'light');
  await light.mouse.click(1200, 120);
  for (let n = 0; n < 60 && (await light.locator('.search-dialog').count()) === 0; n += 1) {
    await light.keyboard.press('Control+Alt+K');
    await frames(light);
  }
  await light.locator('.search-dialog').waitFor();
  await light.keyboard.press('Escape');
  await light.keyboard.press('Control+Shift+P');
  await light.locator('.commands-dialog').waitFor();
  await light.keyboard.type('colour');
  await light.screenshot({ path: `${out}/palette-3-light.png` });
  await light.keyboard.press('Escape');
  // The JSON of one's own lines is checked before it is kept.
  await light.keyboard.press('F1');
  await light.locator('.commands-dialog').waitFor();
  await light.keyboard.type('settings keys');
  await light.keyboard.press('Enter');
  const lightPanel = light.locator('.keys-panel');
  await lightPanel.getByRole('button', { name: 'Edit as JSON' }).click();
  await lightPanel.locator('#keymap-json').fill('[{ "context": "somewhere", "bindings": {} }]');
  await lightPanel.getByRole('button', { name: 'Save keymap' }).click();
  await lightPanel.getByRole('alert').getByText('"somewhere" is no context keys are bound in').waitFor();
  await light.screenshot({ path: `${out}/palette-4-keys-light.png` });
  await lightPanel.getByRole('button', { name: 'Cancel' }).click();

  // ── At a phone's width: nothing over anything else ──
  for (const scheme of ['dark', 'light']) {
    const phone = await signedIn({ width: 390, height: 800 }, scheme, { hasTouch: true, isMobile: true });
    await phone.keyboard.press('Control+Shift+P');
    await phone.locator('.commands-dialog').waitFor();
    await phone.keyboard.type('side');
    await phone.locator('.command-line').first().waitFor();
    const lines = await overlaps(phone, '.command-line');
    expect(`the palette's lines whole at 390 px (${scheme}), got ${lines.join('; ')}`, lines.length === 0);
    const fits = await phone.locator('.modal.wide').evaluate((one) => one.getBoundingClientRect().right <= document.documentElement.clientWidth + 1 && one.getBoundingClientRect().left >= -1);
    expect('the palette within the screen', fits);
    await phone.screenshot({ path: `${out}/palette-5-phone-${scheme}.png` });
    await phone.keyboard.press('Escape');
    await phone.keyboard.press('Control+Shift+P');
    await phone.locator('.commands-dialog').waitFor();
    await phone.keyboard.type('settings keys');
    await phone.keyboard.press('Enter');
    await phone.locator('.keys-panel').waitFor();
    await phone.locator('.keys-panel').scrollIntoViewIfNeeded();
    const keysLines = await overlaps(phone, '.keys-line');
    expect(`System › Hotkeys whole at 390 px (${scheme}), got ${keysLines.slice(0, 5).join('; ')}`, keysLines.length === 0);
    await phone.screenshot({ path: `${out}/palette-6-keys-phone-${scheme}.png` });
    await phone.context().close();
  }
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await globalThis.lastPage?.screenshot({ path: `${out}/palette-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('palette: commands found and run from the palette, keys rebound and kept, a clash said, the keys there were before still heard, and all of it whole at 390 px');
