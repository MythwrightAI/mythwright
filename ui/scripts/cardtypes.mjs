// A board's card types, listed in its Settings the way a code host lists a repository's issue types.
//
//   DAEMON=../target/debug/factory node scripts/cardtypes.mjs [out-dir]
//
// The board's gear has Settings where it had Layout, and no line of the types' own. Settings hangs under the gear
// with the card types first: a row each, in the table's order (Feature, Task, Bug, Issue), with its mark in its own
// colour, its name and the line that says what it is for, and a ⋯ at its end; and under them the layout of the view,
// headed so, with its Group by. New type opens a form (name, description, colour): Epic is made with a description
// and the colour rose, and is the last row. Its ⋯ has Edit and Delete: edited, its description is changed in place;
// Bug deleted goes to the Trash and is offered back, and restored with one press, the till of that type is of it
// again. Open in the panel puts the same in the Tools panel, whose first tab is Settings. Nothing is wider than the
// window. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { gearLine, linesOf, menuOf, openGear } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'cardtypes-data');
const home = join(out, 'cardtypes-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const typesOf = async () => JSON.parse((await cli('board', 'kinds', 'shop', '--json')).stdout).kinds;

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'docs');
  await cli('board', 'add', 'shop', 'Fix the till', '--field', 'kind=Bug');
  await cli('board', 'add', 'shop', 'A cart', '--field', 'kind=Feature');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1400, height: 1000 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }).click();
  await page.locator('.board .card').first().waitFor();
  const face = (title) => page.locator('.board .card', { has: page.locator('.card-name', { hasText: new RegExp(`^${title}$`) }) });
  await face('Fix the till').locator('.card-kind .tag', { hasText: 'Bug' }).waitFor();

  // The gear: Settings where Layout was, saying how the view is laid out, and no line of the types' own.
  await openGear(page);
  const lines = await linesOf(page);
  expect(`the gear to have Settings, saying the view is laid out as a board, and no Layout or kinds line, got ${lines.join(' | ')}`, lines.includes('Settings Board') && !lines.some((one) => /^(Layout|Change the kinds)/.test(one)));
  await page.keyboard.press('Escape');
  await menuOf(page).waitFor({ state: 'detached' });

  // Settings: the card types first, a row each in the table's order, then the layout under its heading.
  await gearLine(page, /^Settings/);
  const settings = page.getByRole('dialog', { name: 'Settings', exact: true });
  const types = settings.getByRole('region', { name: 'Card types', exact: true });
  const rows = types.locator('.type-list li.type-row');
  await rows.nth(3).waitFor();
  const said = async () => rows.evaluateAll((all) => all.map((one) => [one.querySelector('.type-name')?.textContent ?? '', one.querySelector('.type-description')?.textContent ?? ''].join(': ')));
  const four = ['Feature: A new capability or request', 'Task: A specific piece of work', "Bug: Something isn't working", 'Issue: A problem or question to look into'];
  expect(`the four types with what each is for, in order, got ${JSON.stringify(await said())}`, JSON.stringify(await said()) === JSON.stringify(four));
  // Each drawn in its own colour, and the layout under them, headed.
  const colours = await rows.locator('.type-mark').evaluateAll((all) => all.map((one) => getComputedStyle(one).color));
  expect(`each type's mark in a colour of its own, got ${colours.join(' ')}`, new Set(colours).size === 4);
  const order = await settings.evaluate((box) => {
    const at = (selector) => box.querySelector(selector)?.getBoundingClientRect().top ?? -1;
    return { types: at('.card-types'), heading: at('.settings-layout'), group: at('select[aria-label="Group by"]') };
  });
  expect(`the types first, then the layout's heading, then its Group by, got ${JSON.stringify(order)}`, order.types >= 0 && order.types < order.heading && order.heading < order.group);
  expect('the layout headed Layout', (await settings.locator('.settings-layout').textContent()).trim().startsWith('Layout'));
  const room = page.viewportSize();
  const box = await settings.boundingBox();
  expect(`the settings inside the window, got ${JSON.stringify(box)}`, box.x >= 0 && box.x + box.width <= room.width + 0.5);
  await page.screenshot({ path: `${out}/cardtypes-1-settings.png`, animations: 'disabled' });

  // New type: a form of name, description and colour; created, it is the last row, as the table keeps it.
  await types.getByRole('button', { name: 'New type', exact: true }).click();
  const form = types.getByRole('form', { name: 'New type', exact: true });
  await form.waitFor();
  expect('the name to have the keyboard', await form.getByLabel('Name', { exact: true }).evaluate((one) => one === document.activeElement));
  await form.getByLabel('Name', { exact: true }).fill('Epic');
  await form.getByLabel('Description', { exact: true }).fill('A large body of work');
  await form.getByRole('radio', { name: 'rose', exact: true }).click();
  expect('the colour chosen', (await form.getByRole('radio', { name: 'rose', exact: true }).getAttribute('aria-checked')) === 'true');
  await page.screenshot({ path: `${out}/cardtypes-2-new.png`, animations: 'disabled' });
  await form.getByRole('button', { name: 'Create', exact: true }).click();
  await form.waitFor({ state: 'detached' });
  await rows.nth(4).waitFor();
  expect(`Epic to be the last row, got ${JSON.stringify(await said())}`, (await said()).at(-1) === 'Epic: A large body of work');
  const epic = (await typesOf()).find((one) => one.data.title === 'Epic');
  expect(`Epic kept with its description and colour, got ${JSON.stringify(epic?.data)}`, epic?.data.description === 'A large body of work' && epic?.data.colour === 'rose');

  // Its ⋯: Edit, in the row's place, with what it says; saved, the row says the new words.
  const more = (title) => types.getByRole('button', { name: `More for ${title}`, exact: true });
  await more('Epic').click();
  const rowMenu = types.getByRole('menu');
  const items = await rowMenu.getByRole('menuitem').allInnerTexts();
  expect(`the row's menu to have Edit and Delete, got ${items.join()}`, items.map((one) => one.trim()).join() === 'Edit,Delete');
  const [menuBox, panelBox] = [await rowMenu.boundingBox(), await settings.boundingBox()];
  expect(`the row's menu inside the settings, got ${JSON.stringify(menuBox)} in ${JSON.stringify(panelBox)}`, menuBox.x >= panelBox.x - 0.5 && menuBox.x + menuBox.width <= panelBox.x + panelBox.width + 0.5);
  await page.screenshot({ path: `${out}/cardtypes-3-menu.png`, animations: 'disabled' });
  await rowMenu.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  const editing = types.getByRole('form', { name: 'Edit Epic', exact: true });
  await editing.waitFor();
  expect('the form to hold what Epic says', (await editing.getByLabel('Name', { exact: true }).inputValue()) === 'Epic' && (await editing.getByLabel('Description', { exact: true }).inputValue()) === 'A large body of work');
  await editing.getByLabel('Description', { exact: true }).fill('Many cards that make one thing');
  await editing.getByRole('button', { name: 'Save', exact: true }).click();
  await editing.waitFor({ state: 'detached' });
  await types.locator('.type-row', { hasText: 'Many cards that make one thing' }).waitFor();
  expect('the description kept', (await typesOf()).find((one) => one.data.title === 'Epic')?.data.description === 'Many cards that make one thing');

  // Delete: Bug goes to the Trash and is offered back; restored, the till is a bug again.
  await more('Bug').click();
  await types.getByRole('menu').getByRole('menuitem', { name: 'Delete', exact: true }).click();
  const offer = types.locator('.type-offer', { hasText: 'Bug was a default and you removed it. Restore?' });
  await offer.waitFor();
  expect(`Bug gone from the list, got ${JSON.stringify(await said())}`, !(await said()).some((one) => one.startsWith('Bug')));
  expect('Bug in the Trash', (await cli('trash')).stdout.includes('Bug'));
  await face('Fix the till').locator('.card-kind .tag', { hasText: 'Bug' }).waitFor({ state: 'detached' });
  await page.screenshot({ path: `${out}/cardtypes-4-offered.png`, animations: 'disabled' });
  await offer.getByRole('button', { name: 'Restore', exact: true }).click();
  await offer.waitFor({ state: 'detached' });
  await types.locator('.type-row', { hasText: "Something isn't working" }).waitFor();
  await face('Fix the till').locator('.card-kind .tag', { hasText: 'Bug' }).waitFor();

  // Open in the panel: the same beside the board, in the Tools panel's first tab, Settings.
  await settings.getByRole('button', { name: 'Open in the panel', exact: true }).click();
  const tools = page.locator('.table-tools');
  await tools.getByRole('tab', { name: 'Settings', exact: true, selected: true }).waitFor();
  await tools.getByRole('region', { name: 'Card types', exact: true }).locator('.type-row').nth(4).waitFor();
  await page.screenshot({ path: `${out}/cardtypes-5-panel.png`, animations: 'disabled' });

  // A phone's width: nothing wider than the screen.
  await tools.getByRole('button', { name: 'Close the tools panel', exact: true }).click();
  await tools.waitFor({ state: 'detached' });
  await page.setViewportSize({ width: 390, height: 844 });
  await gearLine(page, /^Settings/);
  await settings.locator('.type-row').nth(4).waitFor();
  const narrow = await settings.boundingBox();
  expect(`the settings on the screen at a phone's width, got ${JSON.stringify(narrow)}`, narrow.x >= 0 && narrow.x + narrow.width <= 390.5);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(`the page not to scroll sideways, ${wide} wider`, wide <= 0);
  await page.screenshot({ path: `${out}/cardtypes-6-phone.png`, animations: 'disabled' });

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
console.log(`pictures are in ${out}`);
