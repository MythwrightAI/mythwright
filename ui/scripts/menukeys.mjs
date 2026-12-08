// The menu of workspaces by the keys a menu is gone through with (the owner, 2026-12-04: "when we do ctrl shift w to get
// the workspace menu, can we make it so arrow key up or down rotates through the options as well as tab and shift tab?
// Also can you make it so j and k go up and down like in neovim?").
//
//   DAEMON=../target/debug/factory node scripts/menukeys.mjs [out-dir]
//
// Ada has her own workspace, holding Shop, and two more, Yard and Zoo. The command's key opens the menu of workspaces with
// the keyboard on the one showing; Down goes to the line under it, Up back, k to the line over it and j back, each read
// by which line of the menu has the keyboard; Up from the first line goes round to the last, and Down from the last round
// to the first. Played twice: by the client's key (Alt, Shift and W), and then by a key of Ada's own (Ctrl, Shift and W)
// with Vim mode on, where j and k move the page outside a menu and are the menu's in it (the page under it not moved).
//
// And whichever line the keys are on is drawn chosen (card 943; the owner, in the desktop window: "i might see one
// selected but on the next keystroke the focus outline disappears"): opened by the key, then Down three times, j and k,
// after each exactly one line is drawn chosen, by its computed outline or ground, and it is the one with the keyboard;
// again with the engine's `:focus-visible` drawing nothing (the page's rules rewritten to match no element, the engine's
// own ring put away), so that only the menu's own mark (`data-current`) can show it; and again with the pointer resting
// on another line of it, whose hover then draws nothing beside the line the keys are on.
// Pictures are `menukeys-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `menukeys-${process.pid}`;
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
  await cli('project', 'create', '--bare', 'Shop');
  await cli('workspace', 'create', 'Yard');
  await cli('workspace', 'create', 'Zoo');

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  /** Waits, a frame at a time, for `test` in the page to be true; says `what` was not where it never is. */
  const until = async (what, test, arg) => {
    try {
      await page.waitForFunction(test, arg, { timeout: 20_000, polling: 'raf' });
    } catch (err) {
      throw new Error(`expected ${what} (${err.message.split('\n')[0]})`);
    }
  };
  const signIn = async () => {
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await sideAtRest(page).waitFor();
    await page.locator('.rail').getByRole('button', { name: 'Resources', exact: true }).click();
    await page.locator('.sidebar .space-pick[aria-label="Workspace: Ada\'s workspace"]').waitFor();
  };
  await page.goto(url);
  await signIn();
  const menu = page.getByRole('menu', { name: 'Workspace' });
  /** The words of the menu's lines that can be pressed, in order, and which of them has the keyboard (-1 for none). */
  const lines = () =>
    page.evaluate(() => {
      const box = document.querySelector('.row-menu[aria-label="Workspace"]');
      const all = [...(box?.querySelectorAll(':scope > button') ?? [])];
      return { names: all.map((one) => (one.querySelector('.truncate')?.textContent ?? '').trim()), at: all.indexOf(document.activeElement) };
    });
  /** Presses `key` and waits for the keyboard on the line called `name`. */
  const goes = async (key, name) => {
    await page.keyboard.press(key);
    await until(
      `${key} to have the keyboard on ${name} in the menu`,
      (name) => {
        const line = document.activeElement?.closest('.row-menu[aria-label="Workspace"] > button');
        return (line?.querySelector('.truncate')?.textContent ?? '').trim() === name;
      },
      name,
    );
  };

  /** The menu opened by `keys`, then gone through by the arrows and by j and k, round at both ends; put away by Escape. */
  const play = async (keys, said) => {
    const scrolled = await page.evaluate(() => [...document.querySelectorAll('.view, .main, .scroll')].map((one) => one.scrollTop));
    await page.keyboard.press(keys);
    await menu.waitFor();
    await until('the keyboard on the workspace showing as the menu opens', () => {
      const line = document.activeElement?.closest('.row-menu[aria-label="Workspace"] > button');
      return line?.getAttribute('aria-checked') === 'true' && line.textContent.includes("Ada's workspace");
    });
    const { names, at } = await lines();
    expect(`Ada's workspace, Yard and Zoo among the menu's lines, got ${JSON.stringify(names)}`, ["Ada's workspace", 'Yard', 'Zoo'].every((one) => names.includes(one)));
    const name = (n) => names[(n + names.length) % names.length];
    await goes('ArrowDown', name(at + 1));
    await page.screenshot({ path: `${out}/menukeys-${said}-down.png` });
    await goes('ArrowUp', name(at));
    await goes('k', name(at - 1));
    await goes('j', name(at));
    await goes('j', name(at + 1));
    await goes('k', name(at));
    // Round again at both ends, by the arrows and by the letters.
    await goes('Home', name(0));
    await goes('ArrowUp', name(-1));
    await goes('ArrowDown', name(0));
    await goes('k', name(-1));
    await goes('j', name(0));
    expect('the menu still open after j and k', (await menu.count()) === 1);
    const after = await page.evaluate(() => [...document.querySelectorAll('.view, .main, .scroll')].map((one) => one.scrollTop));
    expect(`nothing under the menu scrolled by j and k, got ${JSON.stringify(scrolled)} then ${JSON.stringify(after)}`, JSON.stringify(after) === JSON.stringify(scrolled));
    await page.keyboard.press('Escape');
    await menu.waitFor({ state: 'detached' });
  };

  /** Which lines of the menu are drawn chosen (an outline, or a ground of their own), and which one has the keyboard. */
  const drawn = () =>
    page.evaluate(() => {
      const all = [...(document.querySelector('.row-menu[aria-label="Workspace"]')?.querySelectorAll(':scope > button') ?? [])];
      const lit = all.flatMap((one, at) => {
        const look = getComputedStyle(one);
        return look.outlineStyle !== 'none' || look.backgroundColor !== 'rgba(0, 0, 0, 0)' ? [at] : [];
      });
      return { lit, at: all.indexOf(document.activeElement) };
    });
  /** After each key, exactly one line drawn chosen, the one the keyboard is on; its picture taken once. */
  const lit = async (keys, said) => {
    await page.keyboard.press(keys);
    await menu.waitFor();
    for (const key of ['open', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'j', 'k']) {
      if (key !== 'open') await page.keyboard.press(key);
      try {
        await page.waitForFunction(
          () => {
            const all = [...(document.querySelector('.row-menu[aria-label="Workspace"]')?.querySelectorAll(':scope > button') ?? [])];
            const lit = all.filter((one) => {
              const look = getComputedStyle(one);
              return look.outlineStyle !== 'none' || look.backgroundColor !== 'rgba(0, 0, 0, 0)';
            });
            return lit.length === 1 && lit[0] === document.activeElement;
          },
          null,
          { timeout: 5_000, polling: 'raf' },
        );
      } catch {
        throw new Error(`expected after ${key} (${said}) exactly one line drawn chosen, the one with the keyboard; got ${JSON.stringify(await drawn())}`);
      }
      if (key === 'j') await page.screenshot({ path: `${out}/menukeys-lit-${said}.png` });
    }
    await page.keyboard.press('Escape');
    await menu.waitFor({ state: 'detached' });
  };

  // ---- the client's key
  await play('Alt+Shift+W', 'client');
  await lit('Alt+Shift+W', 'client');
  // The engine's own `:focus-visible` drawing nothing, as an engine may after a `focus()` from a script: the menu's mark alone.
  const unseen = await page.evaluate(() => {
    let rewritten = 0;
    const walk = (rules) => {
      for (const rule of rules) {
        if (rule.cssRules) walk(rule.cssRules);
        if (rule.selectorText?.includes(':focus-visible')) {
          rule.selectorText = rule.selectorText.replaceAll(':focus-visible', ':is(.no-element-is-this)');
          rewritten += 1;
        }
      }
    };
    for (const sheet of document.styleSheets) walk(sheet.cssRules);
    // And the engine's own sheet's ring (`outline: auto`), which no page can rewrite: put away by a rule of the page's.
    document.head.insertAdjacentHTML('beforeend', '<style data-no-focus-visible>button { outline: none; }</style>');
    return rewritten;
  });
  expect(`the engine's :focus-visible rules rewritten, got ${unseen}`, unseen > 0);
  await lit('Alt+Shift+W', 'no-focus-visible');
  // The pointer resting on a line of the menu: the keys' line is still the one drawn chosen.
  await page.keyboard.press('Alt+Shift+W');
  await menu.waitFor();
  const third = await page.locator('.row-menu[aria-label="Workspace"] > button').nth(2).boundingBox();
  await page.mouse.move(third.x + 20, third.y + third.height / 2);
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await lit('Alt+Shift+W', 'pointer-resting');
  await page.mouse.move(2, 2);
  await page.reload();
  await page.locator('.sidebar .space-pick[aria-label="Workspace: Ada\'s workspace"]').waitFor();

  // ---- a key of Ada's own, with Vim mode on: j and k are the menu's, not the page's
  await cli('keymap', 'set', 'ctrl+shift+w', 'workspace.choose');
  await cli('keymap', 'vim', 'on');
  // Heard by the page as they are kept: System › Hotkeys says both, and the menu is then opened over it.
  await page.keyboard.press('Control+Shift+P');
  const palette = page.locator('.commands-dialog');
  await palette.waitFor();
  await palette.locator('.palette-input').fill('Open System at Hotkeys');
  await palette.locator('.command-line[data-command="settings.keys"]').waitFor();
  await page.keyboard.press('Enter');
  const keys = page.locator('.keys-panel');
  await keys.locator('[data-command="workspace.choose"] .keys[aria-label="Ctrl Shift W"]').waitFor();
  await until('Vim mode on in System › Hotkeys', () => [...document.querySelectorAll('.keys-panel input[role="switch"]')].some((one) => one.checked));
  await play('Control+Shift+W', 'own-vim');
  await lit('Control+Shift+W', 'own-vim');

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
console.log(`the menu of workspaces gone through by the arrows and by j and k, round at both ends; pictures are in ${out}`);
