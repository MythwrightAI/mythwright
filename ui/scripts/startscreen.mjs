// The Start page closes, and a window with no tab open shows the start screen the factory's own file says
// (`src/views/startscreen.tsx`, `shaped::started` in the daemon, `start/screen.toml` of the application project).
//
//   DAEMON=../target/debug/factory node scripts/startscreen.mjs [out-dir]
//
// Ada's new factory is given its workspace. Shop's page is opened beside Start, and both are closed: the row has no tab,
// and the pane shows the start screen: the product's mark in grey, the product's name, buttons that run commands with
// their keys, what was lately opened (Shop), and the Setup Guide; nothing in it in the accent, dark and light. Its
// Open Settings button opens Settings, and closed again the screen is back; its Recent line opens Shop. The file saved
// (as an editor saves it, on disk) changes every open window's screen at once: a header of its own, a button of a
// command the client has not drawn saying so, the Setup Guide gone with its section. A file that cannot be read is
// shown as it ships, with a line saying why, and the Setup Guide back. Read again, the window still has no tab and
// shows the factory's own screen; the palette's Open the Start page brings Start back, nothing of it (its Setup Guide, what
// its search finds) in the accent, and closed again it stays closed.
// Pictures are `startscreen-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 776) Start closes as any tab does and stays closed; with no tab open the pane shows the start screen the
// factory's own `start/screen.toml` says (`views/startscreen.tsx`): the product's mark in grey and its name, buttons
// that run commands with their keys, Recent with Shop, the Setup Guide, nothing in the accent, dark and light; Open
// System run from it and closed again, Recent's Shop opened; the file saved on disk changing the open screen at once
// (a header of its own, a button of a command the client has not saying so, the Setup Guide gone); a file that cannot
// be read shown as it ships with a line saying why; read again, still no tab and the factory's own screen; the
// palette's Open the Start page bringing Start back, nothing of the Start page (its Setup Guide, what its search
// finds) in the accent, dark and light, and closed again staying closed over a reload; `mw part start` saying how it
// stands (`startscreen-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const own = `startscreen-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const SCREEN = 'start/screen.toml';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
// Started as a new factory is: given its workspace, which holds the start screen's file.
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

const OWN = `[header]
mark = true
title = "Bench"
words = "Pick one up where you left it."

[[section]]
kind = "buttons"
title = "Go"
buttons = [
  { command = "graph.open", label = "The graph" },
  { command = "no.such-command", label = "Nothing" },
  { command = "start.open" },
]

[[section]]
kind = "recent"
title = "Lately"
count = 3
`;

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const parts = JSON.parse((await cli('part', '--json')).stdout);
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  expect(`the factory to have been given its workspace, got ${parts.workspace}`, parts.workspace === 'given');
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout).projects;
  const folder = projects.find((one) => one.id === parts.application).path;
  const said = JSON.parse((await cli('part', 'start', '--json')).stdout);
  expect(`mw part start to say the screen is as it ships, got ${JSON.stringify(said)}`, said.standing === 'shipped' && said.path === SCREEN);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: 'dark' });
  const page = await context.newPage();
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
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.tabs .tab[data-key="home"]').waitFor();
  const name = await page.evaluate(() => fetch('/api/meta').then((answer) => answer.json()).then((meta) => meta.name));

  const tabs = () => page.evaluate(() => [...document.querySelectorAll('.panes > .tabs .tab[data-key]')].map((one) => one.dataset.key));
  const screen = page.locator('.view-bare .start-screen');
  /** Closes the tab of `key` by its cross. */
  const close = async (key) => {
    const tab = page.locator(`.tabs .tab[data-key="${key}"]`);
    await tab.hover();
    await tab.locator('.close').click();
    await tab.waitFor({ state: 'detached' });
  };

  // ---- Shop opened beside Start, and both closed: no tab, and the start screen
  await page.goto(`${url}/shop`);
  await page.locator('.tabs .tab[data-key="project:shop"]').waitFor();
  await page.locator('.tabs .tab[data-key="home"]').waitFor();
  await close('project:shop');
  await close('home');
  await screen.waitFor();
  expect(`no tab open once Start is closed, got ${await tabs()}`, (await tabs()).length === 0);
  await until('the start screen read and drawn: its buttons, Recent with Shop, and the Setup Guide', () => {
    const at = document.querySelector('.view-bare .start-screen');
    return at && at.querySelector('[data-command="search.everything"]') && at.querySelector('[data-section="recent"] [data-thing="project:shop"]') && at.querySelector('[data-section="setup"] [data-step]');
  });
  /** What of `on` (the start screen where none is said) is in the accent, and what the screen shows. */
  const looks = (on = screen) =>
    on.evaluate((root) => {
      const probe = document.createElement('span');
      probe.style.color = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).color;
      probe.remove();
      const orange = [];
      for (const one of [root, ...root.querySelectorAll('*')]) {
        const style = getComputedStyle(one);
        for (const [what, colour] of [['colour', style.color], ['ground', style.backgroundColor], ['border', style.borderTopColor], ['fill', style.fill]]) {
          if (colour === accent && !(what === 'border' && style.borderTopWidth === '0px')) orange.push(`${one.tagName.toLowerCase()}.${one.className?.baseVal ?? one.className} ${what}`);
        }
      }
      const mark = root.querySelector('.start-mark svg');
      return {
        orange,
        title: root.querySelector('.start-title')?.textContent,
        mark: mark ? getComputedStyle(mark).color : null,
        keys: root.querySelector('[data-command="search.everything"] .keys')?.getAttribute('aria-label') ?? null,
        width: document.documentElement.scrollWidth <= document.documentElement.clientWidth,
      };
    });
  for (const scheme of ['dark', 'light']) {
    await page.emulateMedia({ colorScheme: scheme });
    await until(`the page in ${scheme}`, (dark) => matchMedia('(prefers-color-scheme: dark)').matches === dark, scheme === 'dark');
    const seen = await looks();
    expect(`the product's name over the start screen (${scheme}), got ${seen.title}`, seen.title === name);
    expect(`the product's mark drawn on it (${scheme})`, seen.mark !== null);
    expect(`Search everything shown with its keys (${scheme}), got ${seen.keys}`, seen.keys !== null && /K/.test(seen.keys));
    expect(`nothing of the start screen in the accent (${scheme}), got ${seen.orange.join('; ')}`, seen.orange.length === 0);
    expect(`nothing scrolling sideways (${scheme})`, seen.width);
    await page.screenshot({ path: `${out}/startscreen-1-shipped-${scheme}.png` });
  }
  await page.emulateMedia({ colorScheme: 'dark' });

  // ---- one of its buttons run: Open Settings opens Settings, and closed the screen is back; Recent opens Shop
  await screen.locator('[data-command="settings.open"]').click();
  await page.locator('.tabs .tab[data-key="settings"]').waitFor();
  expect('the start screen gone while a tab is open', (await screen.count()) === 0);
  await close('settings');
  await screen.waitFor();
  await screen.locator('[data-section="recent"] [data-thing="project:shop"]').click();
  await page.locator('.tabs .tab[data-key="project:shop"][aria-selected="true"]').waitFor();
  await close('project:shop');
  await screen.waitFor();

  // ---- the file saved, as an editor saves it: every open window shows it at once
  await writeFile(join(folder, SCREEN), OWN);
  await until('the start screen the file says: its header, its buttons, and no Setup Guide', () => {
    const at = document.querySelector('.view-bare .start-screen');
    return at?.querySelector('.start-title')?.textContent === 'Bench' && at.querySelector('[data-command="graph.open"]') && !at.querySelector('[data-section="setup"]');
  });
  const missing = screen.locator('[data-command="no.such-command"]');
  expect('a button of a command the client has not drawn saying so', (await missing.getAttribute('aria-disabled')) === 'true' && (await missing.textContent()).includes('no such command'));
  expect('a button said by its label', (await screen.locator('[data-command="graph.open"]').textContent()).includes('The graph'));
  expect(`a section's title as the file says it, got ${await screen.locator('[data-section="recent"] .start-section-title').textContent()}`, (await screen.locator('[data-section="recent"] .start-section-title').textContent()) === 'Lately');
  for (const scheme of ['dark', 'light']) {
    await page.emulateMedia({ colorScheme: scheme });
    await until(`the page in ${scheme}`, (dark) => matchMedia('(prefers-color-scheme: dark)').matches === dark, scheme === 'dark');
    const seen = await looks();
    expect(`nothing of the factory's own start screen in the accent (${scheme}), got ${seen.orange.join('; ')}`, seen.orange.length === 0);
    await page.screenshot({ path: `${out}/startscreen-2-own-${scheme}.png` });
  }
  await page.emulateMedia({ colorScheme: 'dark' });

  // ---- a file that cannot be read: shown as it ships, with why
  await writeFile(join(folder, SCREEN), '[[section]]\nkind = "weather"\n');
  await until('the screen as it ships, saying why the file is not shown', () => {
    const at = document.querySelector('.view-bare .start-screen');
    return at?.querySelector('.start-why')?.textContent.includes('weather') && at.querySelector('[data-section="setup"]');
  });
  await page.screenshot({ path: `${out}/startscreen-3-refused-dark.png` });
  await writeFile(join(folder, SCREEN), OWN);
  await until('the factory\'s own screen again, and no line saying why', () => {
    const at = document.querySelector('.view-bare .start-screen');
    return at?.querySelector('.start-title')?.textContent === 'Bench' && !at.querySelector('.start-why');
  });

  // ---- read again: still no tab, and the factory's own screen
  await page.reload();
  await screen.waitFor();
  await until('the factory\'s own screen after reading the page again', () => document.querySelector('.view-bare .start-screen .start-title')?.textContent === 'Bench');
  expect(`no tab open after reading the page again, got ${await tabs()}`, (await tabs()).length === 0);

  // ---- the palette's Open the Start page brings Start back; closed again, it stays closed
  await screen.locator('.start-title').click();
  await page.keyboard.press('Control+Shift+P');
  const palette = page.locator('.commands-dialog');
  await palette.waitFor();
  await palette.locator('.palette-input').fill('Open the Start page');
  await palette.locator('.command-line[data-command="start.open"]').waitFor();
  await page.keyboard.press('Enter');
  await page.locator('.tabs .tab[data-key="home"][aria-selected="true"]').waitFor();
  // ---- the Start page quiet too: its Setup Guide, and what its search finds, in no accent
  const start = page.locator('.view[data-tab="home"]');
  await start.locator('[data-guide="setup"] [data-step="next"]').waitFor();
  await start.locator('.start-search-box').fill('Shop');
  await start.locator('.start-search-hits .hit mark').first().waitFor();
  for (const scheme of ['dark', 'light']) {
    await page.emulateMedia({ colorScheme: scheme });
    await until(`the page in ${scheme}`, (dark) => matchMedia('(prefers-color-scheme: dark)').matches === dark, scheme === 'dark');
    const seen = await looks(start);
    expect(`nothing of the Start page in the accent (${scheme}), got ${seen.orange.join('; ')}`, seen.orange.length === 0);
    await page.screenshot({ path: `${out}/startscreen-4-start-page-${scheme}.png` });
  }
  await page.emulateMedia({ colorScheme: 'dark' });
  await start.locator('.start-search-box').fill('');
  expect('the start screen gone with Start open', (await screen.count()) === 0);
  await close('home');
  await screen.waitFor();
  await page.reload();
  await screen.waitFor();
  expect(`Start still closed after reading the page again, got ${await tabs()}`, (await tabs()).length === 0);

  await context.close();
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
console.log(`Start closes and stays closed, and a window with no tab shows the factory's own start screen, followed as its file is saved; pictures are in ${out}`);
