// Switching workspaces by the keyboard (card 783; the owner, 2026-12-02: "do we have a hotkey for switching
// workspaces?"): `workspace.choose` (Alt, Shift and W) opens the menu of workspaces at the side panel's foot with the
// keyboard in it, and each workspace is a command of the palette of its own (Switch to workspace <name>,
// `src/spacecommands.ts`), which does what choosing it in that menu does.
//
//   DAEMON=../target/debug/factory node scripts/spacekeys.mjs [out-dir]
//
// Ada has her own workspace, holding Shop, and a second, Yard, holding Depot. Alt, Shift and W opens the menu over the
// foot, the keyboard on Ada's workspace, marked in grey; Down and Enter choose Yard, and the foot says Yard and the panel lists Depot, not
// Shop. The palette offers Switch to workspace Ada's workspace and not Yard's (the one showing), by its name; Enter on it
// has the foot say Ada's workspace and the panel list Shop again. With the side panel folded away, Alt, Shift and W
// brings it back with the menu open; Escape puts the menu away. Alt, Shift and H opens the Start page once it was closed.
// System › Hotkeys lists both keys, with no clash. Pictures are `spacekeys-*.png`. The environment variables are those of
// walkthrough.mjs; several may run at once.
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
const own = `spacekeys-${process.pid}`;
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
  await cli('project', 'create', '--bare', 'Depot', '--workspace', 'yard');
  // Ada's own is known by the id it was made with (as she was before she said her name), which its command says.
  const listed = JSON.parse((await cli('workspace', 'list', '--json')).stdout);
  const spaces = listed.workspaces ?? listed;
  const adas = spaces.find((one) => one.name === "Ada's workspace")?.id;
  if (!adas) throw new Error(`expected Ada's workspace among ${JSON.stringify(listed)}`);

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
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await sideAtRest(page).waitFor();
  // Resources, where the panel lists the workspace's projects.
  await page.locator('.rail').getByRole('button', { name: 'Resources', exact: true }).click();
  const foot = page.locator('.sidebar .space-pick');
  /** The panel is of workspace `name`, listing `has` and not `not`. */
  const showing = (name, has, not) =>
    until(
      `the side panel of ${name}, listing ${has} and not ${not}`,
      ([name, has, not]) => {
        const pick = document.querySelector('.sidebar .space-pick');
        const nav = document.querySelector('.sidebar');
        const listed = (project) => Boolean(nav?.querySelector(`[data-project="${project}"]`));
        return pick?.getAttribute('aria-label') === `Workspace: ${name}` && listed(has) && !listed(not);
      },
      [name, has, not],
    );
  await showing("Ada's workspace", 'shop', 'depot');
  const menu = page.getByRole('menu', { name: 'Workspace' });
  /** The words of the line of the menu that has the keyboard. */
  const focusedLine = () => page.evaluate(() => document.activeElement?.closest('[role="menu"]') ? document.activeElement.textContent : null);

  // ---- Alt, Shift and W: the menu at the foot, the keyboard on the workspace showing; Down and Enter choose Yard
  await page.keyboard.press('Alt+Shift+W');
  await menu.waitFor();
  await until('the keyboard in the menu, on the workspace showing', () => document.activeElement?.closest('[role="menu"]') && document.activeElement.textContent.includes("Ada's workspace"));
  const [box, at] = [await menu.boundingBox(), await foot.boundingBox()];
  expect(`the menu over the foot, got the menu ${JSON.stringify(box)} and the foot ${JSON.stringify(at)}`, Math.abs(box.y + box.height - at.y) < 12 && Math.abs(box.x - at.x) < 4);
  // The workspace showing is marked in grey, never the accent (the bell's dot, the rail's mark and a chosen tab's underline alone).
  const marked = await menu.evaluate((root) => {
    const probe = document.createElement('span');
    probe.style.color = 'var(--accent)';
    document.body.append(probe);
    const accent = getComputedStyle(probe).color;
    probe.remove();
    const mark = root.querySelector('[aria-checked="true"] .mark');
    return { colour: mark ? getComputedStyle(mark).color : null, accent };
  });
  expect(`the workspace showing marked in grey, got ${JSON.stringify(marked)}`, marked.colour !== null && marked.colour !== marked.accent);
  await page.screenshot({ path: `${out}/spacekeys-1-menu.png` });
  let moved = 0;
  while (!(await focusedLine())?.includes('Yard') && moved < 6) {
    await page.keyboard.press('ArrowDown');
    moved += 1;
  }
  expect(`Yard reached by Down, got ${await focusedLine()}`, (await focusedLine())?.includes('Yard'));
  await page.keyboard.press('Enter');
  await menu.waitFor({ state: 'detached' });
  await showing('Yard', 'depot', 'shop');

  // ---- the palette: each workspace a command of its own, the one showing not offered; Enter switches
  await page.keyboard.press('Control+Shift+P');
  const palette = page.locator('.commands-dialog');
  await palette.waitFor();
  await palette.locator('.palette-input').fill('Switch to workspace');
  const lines = palette.locator('.command-line');
  await lines.first().waitFor();
  const offered = await lines.evaluateAll((all) => all.map((one) => one.dataset.command));
  expect(`the palette to offer Ada's workspace and not Yard, the one showing, got ${offered}`, offered.includes(`workspace.to-${adas}`) && !offered.includes('workspace.to-yard'));
  await palette.locator('.palette-input').fill("Switch to workspace Ada");
  await until('Switch to workspace Ada\'s workspace first in the palette', (id) => document.querySelector('.commands-dialog .command-line')?.dataset.command === `workspace.to-${id}`, adas);
  await page.screenshot({ path: `${out}/spacekeys-2-palette.png` });
  await page.keyboard.press('Enter');
  await palette.waitFor({ state: 'detached' });
  await showing("Ada's workspace", 'shop', 'depot');

  // ---- with the side panel folded away, Alt, Shift and W brings it back with the menu open; Escape puts it away
  await page.keyboard.press('Control+Backslash');
  await page.locator('.sidebar').waitFor({ state: 'detached' });
  await page.keyboard.press('Alt+Shift+W');
  await menu.waitFor();
  expect('the side panel back with the menu', (await page.locator('.sidebar .space-pick').count()) === 1);
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await showing("Ada's workspace", 'shop', 'depot');

  // ---- Alt, Shift and H: the Start page, once it was closed
  const startTab = page.locator('.tabs .tab[data-key="home"]');
  await startTab.hover();
  await startTab.locator('.close').click();
  await page.locator('.view-bare .start-screen').waitFor();
  await page.keyboard.press('Alt+Shift+H');
  await page.locator('.tabs .tab[data-key="home"][aria-selected="true"]').waitFor();

  // ---- System › Hotkeys: both keys listed, and no clash anywhere
  await page.keyboard.press('Control+Shift+P');
  await palette.waitFor();
  await palette.locator('.palette-input').fill('Open System at Hotkeys');
  await palette.locator('.command-line[data-command="settings.keys"]').waitFor();
  await page.keyboard.press('Enter');
  const keys = page.locator('.keys-panel');
  await keys.waitFor();
  for (const [command, said] of [['workspace.choose', 'Alt Shift W'], ['start.open', 'Alt Shift H']]) {
    const row = keys.locator(`[data-command="${command}"]`);
    await row.waitFor();
    const caps = await row.locator('.keys').first().getAttribute('aria-label');
    expect(`${command} bound to ${said} in System › Hotkeys, got ${caps}`, caps === said);
  }
  expect('no clash in System › Hotkeys', (await keys.locator('.keys-clash, .keys-line.clashing').count()) === 0);
  await page.screenshot({ path: `${out}/spacekeys-3-keys.png` });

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
console.log(`workspaces switched by Alt, Shift and W and by the palette, each as choosing in the menu does; pictures are in ${out}`);
