// A channel's line in Resources has the menu its line in the Channels panel has (card 1477; the owner, 2026-12-14, on
// #overnight-trial loose in Resources: "there should also be an option to remove that line item / interact with it like
// you could in the channels panel"). One menu, `forChannel`, drawn at the line's end and by a right press.
//
//   DAEMON=../target/debug/factory node scripts/channelmenu.mjs [out-dir]
//
// Ada has Shop, in a workspace arranged with a folder of its own (`mw tree`), so that its own channels are drawn in
// Resources' Projects; #overnight-trial, the workspace's own, and #trialnotes, Shop's, linked under Shop. At 1280: the
// ⋯ of #overnight-trial in the Channels panel and in Resources offer the same lines in the same order, and a right press
// in Resources the same again; the ⋯ of #trialnotes under Shop begins with its Channels panel's lines and ends with the
// link's own. Move to… Shop from Resources makes it Shop's, as the daemon says; Move to Trash…
// from Resources, said yes to, takes #trialnotes out of both panels at once. Pictures are `channelmenu-*.png`. The
// environment variables are those of walkthrough.mjs; several may run at once.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfold } from './folded.mjs';
import { side } from './sidefolds.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `channelmenu-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
await rm(data, { recursive: true, force: true });
await rm(home, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const waited = (locator, what, state = 'visible') =>
  locator.waitFor({ state, timeout: 10000 }).catch(() => {
    throw new Error(`expected ${what}`);
  });

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', '--bare', 'Shop');
  const workspace = JSON.parse((await cli('workspace', 'list', '--json')).stdout).workspaces[0].id;
  await cli('tree', workspace, 'folder', 'Making');
  await cli('channel', 'create', 'overnight-trial');
  await cli('channel', 'create', 'trialnotes', '--project', 'shop');
  await cli('project', 'outline', 'shop', '--link-to', 'channel:trialnotes');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  last = page;
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  const menu = page.getByRole('menu');
  /** The lines of the menu open now, by their words, in order; put away after. */
  const read = async () => {
    await menu.first().waitFor();
    const lines = (await menu.first().getByRole('menuitem').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim());
    await page.keyboard.press('Escape');
    await menu.first().waitFor({ state: 'detached' });
    return lines;
  };
  /** What the ⋯ of a line offers. */
  const offered = async (line, label) => {
    await line.hover();
    await line.getByRole('button', { name: label, exact: true }).click();
    return read();
  };

  // ── In the Channels panel, as it always was ──
  await side(page, 'Channels');
  const channelsNav = page.getByRole('navigation', { name: 'Channels', exact: true });
  await page.getByRole('button', { name: 'Expand all', exact: true }).first().click().catch(() => {});
  const trialThere = channelsNav.locator('.grouped-channel', { hasText: 'overnight-trial' });
  await waited(trialThere, '#overnight-trial in the Channels panel');
  const there = await offered(trialThere, 'More for #overnight-trial');
  expect(`a menu of some lines in the Channels panel, got ${there.join(', ')}`, there.length > 3 && there.some((one) => one.startsWith('Move to Trash')));

  // ── The same in Resources, by its ⋯ and by a right press ──
  await side(page, 'Resources');
  await unfold(page, 'Projects');
  const tree = page.getByRole('navigation', { name: 'Resources' }).locator('.workspace-tree');
  const trialHere = tree.locator('.tree-line', { hasText: 'overnight-trial' });
  await waited(trialHere, '#overnight-trial in Resources');
  const more = trialHere.getByRole('button', { name: 'More for #overnight-trial', exact: true });
  await trialHere.hover();
  const [row, dots] = [await trialHere.boundingBox(), await more.boundingBox()];
  expect(`the ⋯ at the end of the line, inside it, got ${JSON.stringify(dots)} in ${JSON.stringify(row)}`, dots && dots.y >= row.y - 1 && dots.y + dots.height <= row.y + row.height + 1 && dots.x + dots.width <= row.x + row.width + 1 && dots.x > row.x + row.width / 2);
  const here = await offered(trialHere, 'More for #overnight-trial');
  expect(`the same lines in Resources as in the Channels panel:\n  ${there.join(', ')}\ngot\n  ${here.join(', ')}`, here.join('|') === there.join('|'));
  await trialHere.click({ button: 'right' });
  const pressed = await read();
  expect(`a right press to offer them too, got ${pressed.join(', ')}`, pressed.join('|') === there.join('|'));
  await trialHere.hover();
  await more.click();
  await menu.first().waitFor();
  await page.screenshot({ path: `${out}/channelmenu-1-resources.png` });
  await page.keyboard.press('Escape');

  // ── A channel linked under a project: its channel's lines, then the link's own ──
  await side(page, 'Channels');
  const notesThere = channelsNav.locator('.grouped-channel', { hasText: 'trialnotes' });
  if ((await notesThere.count()) === 0) await channelsNav.getByRole('button', { name: 'Unfold Shop', exact: true }).first().click();
  await waited(notesThere, '#trialnotes in the Channels panel');
  const notesMenu = await offered(notesThere, 'More for #trialnotes');
  await side(page, 'Resources');
  const nav = page.getByRole('navigation', { name: 'Resources' });
  const shopLine = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if ((await shopLine.count()) > 0) await shopLine.first().click();
  const linked = nav.locator('[data-link^="link:channel:"]');
  await waited(linked, "#trialnotes linked under Shop's line");
  const linkMenu = await offered(linked, 'trialnotes: more').catch(async () => offered(linked, '#trialnotes: more'));
  expect(`the link's menu to begin with the channel's:\n  ${notesMenu.join(', ')}\ngot\n  ${linkMenu.join(', ')}`, linkMenu.slice(0, notesMenu.length).join('|') === notesMenu.join('|') && linkMenu.length > notesMenu.length);

  // ── Move to… Shop from Resources: it is Shop's ──
  await trialHere.hover();
  await more.click();
  await page.getByRole('menuitem', { name: 'Move to…' }).click();
  await page.getByRole('menuitemradio', { name: 'Shop', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('button', { name: /^Move/ }).click();
  await waited(dialog, 'the question put away once moved', 'detached');
  const moved = JSON.parse((await cli('api', 'GET', '/api/channels')).stdout).channels.find((one) => one.name === 'overnight-trial');
  expect(`#overnight-trial to be Shop's, got ${JSON.stringify(moved?.project)}`, moved?.project === 'shop');
  await page.screenshot({ path: `${out}/channelmenu-2-moved.png` });

  // ── Move to Trash… from Resources: it leaves both panels at once ──
  await linked.hover();
  await linked.locator('button[aria-haspopup="menu"], button.ghost.icon').last().click();
  await page.getByRole('menuitem', { name: 'Move to Trash…' }).click();
  await dialog.getByRole('button', { name: /Trash/ }).last().click();
  await waited(linked, '#trialnotes gone from Resources once in the Trash', 'detached');
  await side(page, 'Channels');
  await waited(notesThere, '#trialnotes gone from the Channels panel too', 'detached');
  await page.screenshot({ path: `${out}/channelmenu-3-trashed.png` });
  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/channelmenu-failed.png` }).catch(() => {});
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
console.log(`channelmenu: all good; pictures in ${out}`);
