// What a card waits on and what it is a fix for, in its form: each a relation to the cards of its board.
//
//   DAEMON=../target/debug/factory node scripts/waitson.mjs [out-dir]
//
// A new project's board, three cards. One is opened from the board: its form has Waits on and Fixes, each with a
// line under it saying what it does. A card is added to Waits on from its Add box, which offers the other cards last
// edited by their titles and never the card itself, and searches them by part of a title; saved, the card waits on
// it, as the terminal reads it, and opened again its form says so once, by the other card's title listed in the
// picker, with no line of links beside
// it: pressed, that title opens a menu that says Go to card and nothing more, put away by Escape with the form as it
// was; Space and Enter open it from the keyboard, Enter on Go to card opens that card with a way back to the one it
// was gone to from, and the press does the same once gone back. The card's own review fields
// are empty, and each says what applies instead and where that comes from: the column's where the review stage's
// row says one, the default otherwise. The environment variables are those of walkthrough.mjs.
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

/** Turns the side panel to a view on the rail, unless it is showing already: Resources with what it has read unfolded, as everything there starts folded (`folded.mjs`). */
async function side(page, name) {
  // The rail's: the Resources panel has lines called Channels and Settings too.
  const button = page.locator('.rail').getByRole('button', { name, exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  if (name === 'Resources') await unfoldAll(page);
}

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'waitson-data');
const home = join(out, 'waitson-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // A project as it is made, with its fleet, whose review stage says how many have to approve.
  await cli('project', 'create', 'Shop', '--without', 'docs');
  for (const title of ['Lay the floor', 'Put the shelves up', 'Paint the walls']) await cli('board', 'add', 'shop', title);
  const { stdout: stages } = await cli('record', 'list', 'shop', 'stages');
  const review = stages.split('\n').find((line) => /title review\b/.test(line))?.split(/\s+/)[0];
  if (!review) throw new Error(`expected a review stage among\n${stages}`);
  await cli('record', 'set', review, 'needed=1');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 1000 }, colorScheme: process.env.SCHEME ?? 'dark' });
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

  await side(page, 'Resources');
  await page.locator('.nav').getByText('Shop', { exact: true }).click();
  await page.getByRole('heading', { name: 'Shop', level: 1 }).waitFor();
  await page.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }).click();
  await page.locator('.card', { hasText: 'Put the shelves up' }).click();
  let drawer = drawerAtRest(page);
  await drawer.getByLabel('Title', { exact: true }).waitFor();
  expect('the card opened to be the shelves', (await drawer.getByLabel('Title', { exact: true }).inputValue()) === 'Put the shelves up');

  // Waits on and Fixes, in people's words, each saying what it does.
  const relation = (name) => drawer.locator('.field-relation', { has: page.getByRole('combobox', { name, exact: true }) });
  for (const [name, says] of [
    ['Waits on', 'This card is blocked until these are done: the fleet begins it only then.'],
    ['Fixes', 'This card is a fix for these.'],
  ]) {
    await relation(name).waitFor();
    const said = (await relation(name).locator('.field-says').innerText()).trim();
    expect(`${name} to say "${says}", got "${said}"`, said === says);
    const box = await relation(name).locator('.field-says').boundingBox();
    const field = await relation(name).locator('.link-pick').boundingBox();
    expect(`what ${name} does to be said under it`, box && field && box.y >= field.y + field.height - 1);
  }
  expect('no field headed After any more', (await drawer.getByRole('combobox', { name: 'After', exact: true }).count()) === 0);

  // The card's own review fields, in its Stages tab, left empty, say what applies and where that comes from.
  await drawer.locator('[role="tab"][data-tab="@process"]').click();
  const placeholder = async (name) => {
    const input = drawer.getByLabel(new RegExp(`^${name}`)).first();
    return (await input.getAttribute('placeholder')) ?? '';
  };
  await drawer.locator('.card-fields input[placeholder$="the column\'s"]').first().waitFor();
  const saying = {};
  for (const name of ['Seats', 'Needed', 'Picks', 'Seating', 'Decides']) saying[name] = await placeholder(name);
  expect(`Needed to say the column's 1, got ${JSON.stringify(saying)}`, saying.Needed === "1, the column's");
  expect(
    `each of the others to say what applies by default, got ${JSON.stringify(saying)}`,
    ['Seats', 'Picks', 'Seating', 'Decides'].every((name) => /^\S.*, by default$/.test(saying[name])),
  );
  await drawer.getByLabel(/^Decides/).first().scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/waitson-review-fields.png`, animations: 'disabled' });
  await drawer.locator('[role="tab"][data-tab="details"]').click();
  await drawer.getByLabel('Title', { exact: true }).scrollIntoViewIfNeeded();

  // A card for Waits on, from the Add box: the other cards are offered by their titles, never this one, and found by typing part of one.
  const waits = relation('Waits on');
  const choice = waits.getByRole('combobox', { name: 'Waits on', exact: true });
  const placed = (await choice.getAttribute('placeholder')) ?? '';
  expect(`the picker to say a card is added there, got "${placed}"`, placed === 'Add a card');
  await choice.click();
  const options = waits.getByRole('listbox', { name: 'Waits on options', exact: true }).getByRole('option');
  await options.first().waitFor();
  const offered = (await options.locator('.truncate').allInnerTexts()).map((one) => one.trim()).sort();
  expect(`the other cards to be offered by their titles, got ${offered.join()}`, offered.join() === 'Lay the floor,Paint the walls');
  await choice.fill('flo');
  await waits.locator('.link-pick-hint', { hasText: 'Found' }).waitFor();
  await options.filter({ hasText: 'Lay the floor' }).first().click();
  await waits.locator('.link-pick-one', { hasText: 'Lay the floor' }).waitFor();
  await page.screenshot({ path: `${out}/waitson-0-chosen.png`, animations: 'disabled' });
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.waitFor({ state: 'detached' });
  const { stdout: held } = await cli('record', 'show', 'shop-2', '--json');
  const after = JSON.parse(held).data.after;
  expect(`the card to wait on shop-1, got ${JSON.stringify(after)}`, JSON.stringify(after) === '["shop-1"]');

  // Opened again, it says what it waits on once, by its title listed in the picker, and that title is pressed for a menu
  // that goes to it (`src/views/relation.tsx`).
  await page.locator('.card', { hasText: 'Put the shelves up' }).click();
  drawer = drawerAtRest(page);
  await drawer.getByLabel('Title', { exact: true }).waitFor();
  const chip = relation('Waits on').locator('.link-pick-linked').getByRole('button', { name: 'Lay the floor', exact: true });
  await chip.waitFor();
  const said = await relation('Waits on').getByText('Lay the floor', { exact: true }).count();
  expect(`the card it waits on to be said once, got ${said} times`, said === 1);
  expect('no line of links beside the field', (await relation('Waits on').locator('.relation-links').count()) === 0 && (await relation('Waits on').getByRole('button', { name: 'Open Lay the floor' }).count()) === 0);
  expect('its title to say it opens a menu', (await chip.getAttribute('aria-haspopup')) === 'menu');
  await page.screenshot({ path: `${out}/waitson-1-waits.png`, animations: 'disabled' });
  const menu = page.locator('.row-menu[role="menu"]');
  const offeredThere = async () => (await menu.getByRole('menuitem').allInnerTexts()).map((one) => one.trim());
  await chip.click();
  await menu.waitFor();
  expect(`the menu to offer Go to card alone, got ${(await offeredThere()).join()}`, (await offeredThere()).join() === 'Go to card');
  expect('the options not to have opened under it', (await relation('Waits on').getByRole('combobox', { name: 'Waits on', exact: true }).getAttribute('aria-expanded')) === 'false');
  await page.screenshot({ path: `${out}/waitson-2-menu.png`, animations: 'disabled' });
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  expect('Escape to have put the menu away and left the card open', (await drawer.getByLabel('Title', { exact: true }).inputValue()) === 'Put the shelves up');
  const tagsNow = async () => (await relation('Waits on').locator('.link-pick-linked .link-pick-name').allInnerTexts()).map((one) => one.trim()).join();
  expect(`what it waits on to be as it was, got ${await tagsNow()}`, (await tagsNow()) === 'Lay the floor');

  // From the keyboard: Space opens the menu, and so does Enter, which then goes to the card, with a way back.
  await chip.focus();
  await page.keyboard.press('Space');
  await menu.waitFor();
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await chip.focus();
  await page.keyboard.press('Enter');
  await menu.waitFor();
  expect('the menu to have the keyboard', await page.evaluate(() => document.activeElement?.closest('.row-menu') != null && document.activeElement?.textContent?.trim() === 'Go to card'));
  await page.keyboard.press('Enter');
  const gone = drawerAtRest(page);
  await gone.getByText('shop-1', { exact: true }).waitFor();
  expect('the card it waits on to be the one opened', (await gone.getByLabel('Title', { exact: true }).inputValue()) === 'Lay the floor');
  const back = gone.locator('.tools-back');
  await back.waitFor();
  await page.screenshot({ path: `${out}/waitson-3-opened.png`, animations: 'disabled' });

  // Gone back, the press goes to it as the keys did.
  await back.click();
  drawer = drawerAtRest(page);
  await drawer.getByText('shop-2', { exact: true }).waitFor();
  await chip.click();
  await menu.getByRole('menuitem', { name: 'Go to card', exact: true }).click();
  await drawerAtRest(page).getByText('shop-1', { exact: true }).waitFor();
  expect('the card it waits on to be opened by the press', (await drawerAtRest(page).getByLabel('Title', { exact: true }).inputValue()) === 'Lay the floor');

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
