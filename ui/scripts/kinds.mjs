// A card's kind, and cards that are part of another, on a board.
//
//   DAEMON=../target/debug/factory node scripts/kinds.mjs [out-dir]
//
// A new project's board, which starts with the kinds Feature, Task, Bug and Issue. A card is given the kind Bug in
// its form, chosen by its name; saved, the terminal reads it, and its face says Bug. A cart is a card two others are
// part of: its face says "0 of 2 done", and each part's face says what it is part of, and once one of them is moved to the board's last column, "1 of 2 done",
// without the page being read again; its form lists its parts under the same words, and a part's form says what it
// is part of. Held to the kind Bug from the board's Settings, the board shows that card alone and says so; gathered by
// what cards are part of, the board is a band for the cart and one for what is part of nothing. The gear has no
// Features switch and no line of the kinds' own: its Settings lists them as card types (`cardtypes.mjs`), and offers a
// type taken away back: restored, the card of that kind is of it again. The environment variables
// are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'kinds-data');
const home = join(out, 'kinds-home');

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
  await cli('board', 'add', 'shop', 'A cart');
  await cli('board', 'add', 'shop', "The cart's model", '--field', 'part_of=shop-1');
  await cli('board', 'add', 'shop', "The cart's page", '--field', 'part_of=shop-1', '--field', 'after=shop-2');
  await cli('board', 'add', 'shop', 'Fix the till');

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
  // Every reading of the kinds is held until the till's form is open: a card opened the moment the board is drawn,
  // before the board has read what its cards name, still offers the kinds (the form reads what it was not handed).
  let heldKinds = null;
  const kindsLet = new Promise((go) => (heldKinds = go));
  let kindsAsked = 0;
  await page.route('**/api/collections/shop/kinds/records**', async (route) => {
    kindsAsked += 1;
    await kindsLet;
    // The page may be gone by then, where the check failed while the reading was held.
    await route.continue().catch(() => undefined);
  });
  await page.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }).click();
  await page.locator('.board .card').first().waitFor();
  await page.evaluate(() => (window.asItWas = true));
  const face = (title) => page.locator('.board .card', { has: page.locator('.card-name', { hasText: new RegExp(`^${title}$`) }) });

  // The till is given the kind Bug in its form, chosen by its name.
  await face('Fix the till').click();
  let drawer = drawerAtRest(page);
  await drawer.getByLabel('Title', { exact: true }).waitFor();
  expect(`the kinds to have been asked for and held as the form opened, asked ${kindsAsked} times`, kindsAsked >= 1);
  heldKinds();
  const kindField = drawer.locator('.field-relation', { has: page.getByRole('combobox', { name: 'Kind', exact: true }) });
  await kindField.waitFor();
  const picker = kindField.getByRole('combobox', { name: 'Kind', exact: true });
  await picker.click();
  const options = kindField.getByRole('listbox').getByRole('option');
  await options.first().waitFor({ timeout: 10_000 });
  await page.unroute('**/api/collections/shop/kinds/records**');
  const offered = (await options.allInnerTexts()).map((one) => one.replace('✓', '').trim());
  expect(`the board's four kinds to be offered by name, got ${offered.join()}`, offered.join() === 'Feature,Task,Bug,Issue');
  await options.filter({ hasText: 'Bug' }).first().click();
  await kindField.locator('.select-field .tag', { hasText: 'Bug' }).waitFor();
  await page.screenshot({ path: `${out}/kinds-0-chosen.png`, animations: 'disabled' });
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.waitFor({ state: 'detached' });
  const { stdout: till } = await cli('record', 'show', 'shop-4', '--json');
  expect(`the till to be of the kind Bug, got ${till}`, JSON.parse(till).data.kind === 'shop-kinds-3');
  await face('Fix the till').locator('.card-kind .tag', { hasText: 'Bug' }).waitFor();

  // The cart's face says how far its parts have come, and follows a part being done.
  await face('A cart').locator('.card-parts', { hasText: '0 of 2 done' }).waitFor();
  await face("The cart's page").locator('.card-parent', { hasText: 'Part of A cart' }).waitFor();
  await cli('board', 'move', 'shop-2', 'done');
  await face('A cart').locator('.card-parts', { hasText: '1 of 2 done' }).waitFor();
  expect('the board not to have been read again whole', await page.evaluate(() => window.asItWas === true));
  await page.screenshot({ path: `${out}/kinds-1-board.png`, animations: 'disabled' });

  // Its form lists its parts; a part's form says what it is part of.
  await face('A cart').click();
  drawer = drawerAtRest(page);
  await drawer.locator('.card-parts-list .card-parts-said', { hasText: '1 of 2 done' }).waitFor();
  const parts = await drawer.locator('.card-parts-list [data-part]').allInnerTexts();
  expect(`its parts to be listed by title, got ${parts.join()}`, parts.join() === "The cart's model,The cart's page");
  await page.screenshot({ path: `${out}/kinds-2-parts.png`, animations: 'disabled' });
  await drawer.locator('.card-parts-list [data-part="shop-3"]').click();
  drawer = drawerAtRest(page);
  await drawer.getByText('shop-3', { exact: true }).waitFor();
  const partOf = drawer.locator('.field-relation', { has: page.getByRole('combobox', { name: 'Part of', exact: true }) });
  await partOf.getByRole('button', { name: 'Open A cart', exact: true }).waitFor();
  await page.screenshot({ path: `${out}/kinds-3-part-of.png`, animations: 'disabled' });
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // The gear: no Features switch, and no line of the kinds' own; its Settings.
  const gear = page.locator('.view-head .head-acts').getByRole('button', { name: 'More for this page', exact: true });
  const menu = page.locator('.row-menu');
  await gear.click();
  await menu.waitFor();
  expect('the gear to have no Features switch', (await menu.getByRole('menuitemcheckbox', { name: 'Features' }).count()) === 0 && (await menu.getByText('Features', { exact: true }).count()) === 0);
  await menu.getByRole('menuitem', { name: /^Settings/ }).waitFor();
  expect('the gear to have no line of the kinds\' own', (await menu.getByRole('menuitem', { name: /^Change the kinds/ }).count()) === 0);
  await page.screenshot({ path: `${out}/kinds-4-gear.png`, animations: 'disabled' });

  // Held to the kind Bug from the board's Settings, the till alone is shown, and the head says so.
  await menu.getByRole('menuitem', { name: /^Settings/ }).click();
  const layout = page.getByRole('dialog', { name: 'Settings' });
  await layout.waitFor();
  await layout.getByRole('switch', { name: 'Only Kind Bug', exact: true }).click();
  await page.locator('.view-chips', { hasText: 'Bug' }).waitFor();
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 1);
  expect('the till to be the card shown', (await page.locator('.board .card').innerText()).includes('Fix the till'));
  await page.screenshot({ path: `${out}/kinds-5-held.png`, animations: 'disabled' });
  await layout.getByRole('switch', { name: 'Only Kind Bug', exact: true }).click();
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 4);

  // Gathered by what cards are part of: a band for the cart, with its two parts, and one for the rest.
  await layout.getByLabel('Group by').selectOption('part_of');
  const bands = page.locator('.bands-head');
  await bands.first().waitFor();
  const heads = await bands.allInnerTexts();
  expect(`a band for the cart and one for what is part of nothing, got ${JSON.stringify(heads)}`, heads.length === 2 && /A cart/.test(heads[0]) && /Ungrouped|nothing/i.test(heads[1]));
  await page.keyboard.press('Escape');
  await page.screenshot({ path: `${out}/kinds-6-lanes.png`, animations: 'disabled' });

  // The card types, in the board's Settings: Bug taken away is offered back, and restored with one press.
  const { stdout: kinds } = await cli('board', 'kinds', 'shop', '--json');
  const bug = JSON.parse(kinds).kinds.find((one) => one.data.title === 'Bug').id;
  await cli('record', 'remove', bug);
  await gear.click();
  await menu.getByRole('menuitem', { name: /^Settings/ }).click();
  const dialog = page.getByRole('dialog', { name: 'Settings' }).getByRole('region', { name: 'Card types', exact: true });
  const offer = dialog.locator('.type-offer', { hasText: 'Bug was a default and you removed it. Restore?' });
  await offer.waitFor();
  expect('three types to be listed', (await dialog.locator('.type-list li[data-type]').count()) === 3);
  await page.screenshot({ path: `${out}/kinds-7-offered.png`, animations: 'disabled' });
  await offer.getByRole('button', { name: 'Restore', exact: true }).click();
  await offer.waitFor({ state: 'detached' });
  await dialog.locator('.type-list li[data-type]').nth(3).waitFor();
  // Given back from the Trash, the till is a bug again.
  await face('Fix the till').locator('.card-kind .tag', { hasText: 'Bug' }).waitFor();
  await page.screenshot({ path: `${out}/kinds-8-restored.png`, animations: 'disabled' });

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
