// A board of one card type, and the board's hierarchy of card types in its Settings (card 1032).
//
//   DAEMON=../target/debug/factory node scripts/kindboards.mjs [out-dir]
//
// A new project's board holds a feature and a bug, each with a task part of it. Its Card types settings say any card
// may be part of any other, and offer the hierarchy the factory ships with one press: pressed, Task's row says it is
// part of Feature, Bug or Issue, as the terminal does. Epic is made, and Feature's form given Part of Epic, which its
// row then says. Add a view offers a board of each type under the ways a view is laid out: Tasks is a view laid out as
// a board, holding the two tasks alone, in a band under the feature and the bug each is part of, each naming it as
// its breadcrumb; Features holds the feature alone, saying how many of its parts are done. Asked again, Add a view
// opens Tasks rather than making a second. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { closeTools, openTypes } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'kindboards-data');
const home = join(out, 'kindboards-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'docs');
  await cli('board', 'add', 'shop', 'Checkout', '--field', 'kind=Feature');
  await cli('board', 'add', 'shop', 'Paint the till', '--field', 'kind=Task', '--field', 'part_of=shop-1');
  await cli('board', 'add', 'shop', 'The till sticks', '--field', 'kind=Bug');
  await cli('board', 'add', 'shop', 'Oil it', '--field', 'kind=Task', '--field', 'part_of=shop-3');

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
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 4);
  const face = (title) => page.locator('.board .card', { has: page.locator('.card-name', { hasText: new RegExp(`^${title}$`) }) });

  // The hierarchy, in the card types: none to begin with, and the one offered taken with one press.
  const types = (await openTypes(page)).getByRole('region', { name: 'Card types', exact: true });
  const tree = types.getByLabel('Hierarchy', { exact: true });
  await tree.locator('.card-tree-says', { hasText: 'Any card may be part of any other.' }).waitFor();
  expect('no type to say what it is part of', (await types.locator('.type-part-of').count()) === 0);
  await page.screenshot({ path: `${out}/kindboards-1-none.png`, animations: 'disabled' });
  await tree.getByRole('button', { name: 'Tasks under features, bugs and issues', exact: true }).click();
  await types.locator('.type-row', { hasText: 'Task' }).locator('.type-part-of', { hasText: 'Part of Feature, Bug or Issue' }).waitFor();
  await tree.locator('.card-tree-says', { hasText: 'Task is part of only Feature, Bug or Issue.' }).waitFor();
  expect('the offer gone once taken', (await tree.locator('[data-preset="tasks"]').count()) === 0);
  const said = (await cli('board', 'hierarchy', 'shop')).stdout;
  expect(`the terminal to say the same, got ${said}`, said.includes('Task: part of only Feature, Bug or Issue') && said.includes('(chosen)'));
  await page.screenshot({ path: `${out}/kindboards-2-taken.png`, animations: 'disabled' });

  // Epic made, and Feature given Part of Epic in its form.
  await types.getByRole('button', { name: 'New type', exact: true }).click();
  const made = types.getByRole('form', { name: 'New type', exact: true });
  await made.getByLabel('Name', { exact: true }).fill('Epic');
  await made.getByRole('button', { name: 'Create', exact: true }).click();
  await made.waitFor({ state: 'detached' });
  await types.locator('.type-row', { hasText: 'Epic' }).waitFor();
  await types.getByRole('button', { name: 'More for Feature', exact: true }).click();
  await types.getByRole('menu').getByRole('menuitem', { name: 'Edit', exact: true }).click();
  const editing = types.getByRole('form', { name: 'Edit Feature', exact: true });
  const partOf = editing.getByRole('group', { name: 'Part of', exact: true });
  const toggles = await partOf.getByRole('checkbox').allInnerTexts();
  expect(`a toggle for each type, got ${toggles.join()}`, toggles.map((one) => one.trim()).join() === 'Feature,Task,Bug,Issue,Epic');
  await partOf.getByRole('checkbox', { name: 'Epic', exact: true }).click();
  expect('Epic pressed', (await partOf.getByRole('checkbox', { name: 'Epic', exact: true }).getAttribute('aria-checked')) === 'true');
  await page.screenshot({ path: `${out}/kindboards-3-form.png`, animations: 'disabled' });
  await editing.getByRole('button', { name: 'Save', exact: true }).click();
  await editing.waitFor({ state: 'detached' });
  await types.locator('.type-row', { hasText: 'Feature' }).locator('.type-part-of', { hasText: 'Part of Epic' }).waitFor();
  expect('the terminal to say Feature is part of only Epic', (await cli('board', 'hierarchy', 'shop')).stdout.includes('Feature: part of only Epic'));
  await closeTools(page);

  // A board of one type, from Add a view: Tasks, the two tasks alone, in a band under what each is part of.
  const tabs = page.locator('.view-tab');
  const before = await tabs.count();
  const adding = async () => {
    await page.getByRole('button', { name: 'Add a view', exact: true }).click();
    const menu = page.locator('.view-add');
    await menu.waitFor();
    return menu;
  };
  let menu = await adding();
  expect('a heading for the boards of one type', (await menu.locator('.view-add-heading').innerText()).trim() === 'A board of one type');
  const offered = await menu.locator('[data-more]').evaluateAll((all) => all.map((one) => one.querySelector('strong').textContent));
  expect(`a board of each type, got ${offered.join()}`, offered.join() === 'Features,Tasks,Bugs,Issues,Epics');
  await page.screenshot({ path: `${out}/kindboards-4-offered.png`, animations: 'disabled' });
  await menu.locator('[data-more]', { hasText: 'Tasks' }).click();
  await page.locator('.view-tab', { hasText: 'Tasks' }).waitFor();
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 2);
  const shown = await page.locator('.board .card .card-name').allInnerTexts();
  expect(`the two tasks alone, got ${shown.join()}`, shown.sort().join() === 'Oil it,Paint the till');
  const heads = await page.locator('.bands-head').allInnerTexts();
  expect(`a band under the feature and one under the bug, got ${JSON.stringify(heads)}`, heads.some((one) => /Checkout/.test(one)) && heads.some((one) => /The till sticks/.test(one)));
  await face('Paint the till').locator('.card-crumb', { hasText: 'Checkout' }).waitFor();
  await face('Oil it').locator('.card-crumb', { hasText: 'The till sticks' }).waitFor();
  expect('the view to be laid out as a board, the reader\'s own', (await page.locator('.view-tab', { hasText: 'Tasks' }).locator('.view-tab-lock').count()) === 1);
  await page.screenshot({ path: `${out}/kindboards-5-tasks.png`, animations: 'disabled' });

  // Features: the feature alone, saying how many of its parts are done.
  menu = await adding();
  await menu.locator('[data-more]', { hasText: 'Features' }).click();
  await page.locator('.view-tab', { hasText: 'Features' }).waitFor();
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 1);
  await face('Checkout').locator('.card-parts', { hasText: '0 of 1 done' }).waitFor();
  await page.screenshot({ path: `${out}/kindboards-6-features.png`, animations: 'disabled' });

  // Asked again, Tasks is opened, not made twice.
  menu = await adding();
  const again = menu.locator('[data-more]', { hasText: 'Tasks' });
  expect('Tasks offered to be opened', (await again.innerText()).includes('Open your view of Task cards'));
  await again.click();
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 2);
  expect(`two views more than before, got ${await tabs.count()} from ${before}`, (await tabs.count()) === before + 2);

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
