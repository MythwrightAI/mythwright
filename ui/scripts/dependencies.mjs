// A board's dependencies (card 726): what a card waits on and what it blocks, each the other's reverse.
//
//   DAEMON=../target/debug/factory node scripts/dependencies.mjs [out-dir]
//
// A project with a board and no fleet, three cards. Shelves is given Lay the floor to wait on from its drawer: the
// floor then says it blocks the shelves (in its drawer, as Blocking, and as the terminal reads it), and on the board the
// shelves carry a quiet mark, `blocked`, that names the floor as it is pointed at and as it has the keyboard; its drawer
// says it is blocked and by what. Moved to Doing by keys, as the board's Dependencies say in the Tools panel: allowed
// (the usual), it is moved and a notice says it waits; Ask first, it is asked about first, and Cancel leaves it where it
// was while Move it anyway moves it; Refuse, the daemon refuses it with a sentence naming the floor, and it is put back.
// The floor made to wait on the shelves is refused, the ring said. At a phone's width the mark and its names stay
// within the card, and the Dependencies part within the screen. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { closeTools, openPart, partOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'dependencies-data');
const home = join(out, 'dependencies-home');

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
const held = async (id) => JSON.parse((await cli('record', 'show', id, '--json')).stdout).data;

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // No fleet: nothing but whoever moves a card here moves it.
  await cli('project', 'create', 'Shop', '--without', 'fleet', '--without', 'docs');
  for (const title of ['Lay the floor', 'Put the shelves up', 'Paint the walls']) await cli('board', 'add', 'shop', title);
  await cli('board', 'move', 'shop-2', 'ready');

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
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('Shop', { exact: true }).click();
  await page.getByRole('heading', { name: 'Shop', level: 1 }).waitFor();
  await page.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }).click();
  const card = (id) => page.locator(`.board .card[data-card="${id}"]`);
  await card('shop-2').waitFor();

  // ---- A blocker set from the card's drawer: Waits on, found by part of its title, and saved.
  const opened = async (id, title) => {
    await card(id).click();
    const drawer = drawerAtRest(page);
    await drawer.getByLabel('Title', { exact: true }).waitFor();
    expect(`the drawer to be ${title}'s`, (await drawer.getByLabel('Title', { exact: true }).inputValue()) === title);
    return drawer;
  };
  const relation = (drawer, name) => drawer.locator('.field-relation', { has: page.getByRole('combobox', { name, exact: true }) });
  const pick = async (drawer, name, typed, title) => {
    const box = relation(drawer, name).getByRole('combobox', { name, exact: true });
    await box.click();
    await box.fill(typed);
    await relation(drawer, name).locator('.link-pick-hint', { hasText: 'Found' }).waitFor();
    await relation(drawer, name).getByRole('listbox').getByRole('option').filter({ hasText: title }).first().click();
    await relation(drawer, name).locator('.link-pick-one', { hasText: title }).waitFor();
  };
  let drawer = await opened('shop-2', 'Put the shelves up');
  await pick(drawer, 'Waits on', 'flo', 'Lay the floor');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.waitFor({ state: 'detached' });
  expect('the shelves to wait on the floor', JSON.stringify((await held('shop-2')).after) === '["shop-1"]');
  expect('the floor to say it blocks the shelves, as the daemon keeps it', JSON.stringify((await held('shop-1')).blocking) === '["shop-2"]');

  // ---- The mark on the board, quiet, naming the floor on hover and as it has the keyboard.
  const mark = card('shop-2').locator('.card-blocked');
  await mark.waitFor();
  expect('the floor and the walls to carry no mark', (await card('shop-1').locator('.card-blocked').count()) === 0 && (await card('shop-3').locator('.card-blocked').count()) === 0);
  const names = card('shop-2').locator('.card-blocked-by');
  expect('the names hidden until it is pointed at', !(await names.isVisible()));
  expect('no tooltip saying the names again', (await mark.getAttribute('title')) === null);
  const shut = await card('shop-2').boundingBox();
  await mark.hover();
  await names.waitFor({ state: 'visible' });
  // Eased open by its rows, not shown at once: the line's height grows over its 180 ms, and the mark keeps its box.
  const eased = await names.evaluate((line) => getComputedStyle(line).transitionDuration.split(',').map((one) => one.trim()));
  expect(`the line eased open over 180 ms (${eased})`, eased.every((one) => one === '0.18s'));
  await page.waitForFunction((line) => line.getBoundingClientRect().height >= line.firstElementChild.scrollHeight - 0.5 && getComputedStyle(line).opacity === '1', await names.elementHandle());
  const [open, markOpen] = [await card('shop-2').boundingBox(), await mark.boundingBox()];
  expect(`the card let down by the line alone (${shut.height} to ${open.height})`, open.height > shut.height && Math.abs(open.width - shut.width) < 0.5);
  expect(`the mark kept its own box (${JSON.stringify(markOpen)})`, markOpen.height < 30);
  expect(`the names to say the floor, got "${await names.innerText()}"`, /shop-1 Lay the floor \(backlog\)/.test(await names.innerText()));
  await page.screenshot({ path: `${out}/dependencies-0-mark.png`, animations: 'disabled' });
  await page.mouse.move(5, 5);
  await names.waitFor({ state: 'hidden' });
  await mark.focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await names.waitFor({ state: 'visible' });
  expect('the mark to say what it is to the keyboard', /^Blocked by shop-1 Lay the floor/.test((await mark.getAttribute('aria-label')) ?? ''));
  // Where less motion is asked for, it opens at once.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  const still = await names.evaluate((line) => getComputedStyle(line).transitionDuration.split(',').map((one) => one.trim()));
  expect(`the line opened at once with less motion (${still})`, still.every((one) => parseFloat(one) < 0.001));
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  const within = async (what, inner, outer) => {
    const [a, b] = [await inner.boundingBox(), await outer.boundingBox()];
    expect(`${what} within its box (${JSON.stringify(a)} in ${JSON.stringify(b)})`, a && b && a.x >= b.x - 0.5 && a.x + a.width <= b.x + b.width + 0.5);
  };
  await within('the named mark', mark, card('shop-2'));

  // ---- The reverse, in the floor's drawer; and what blocks the shelves, in theirs.
  drawer = await opened('shop-1', 'Lay the floor');
  await relation(drawer, 'Blocking').locator('.link-pick-one', { hasText: 'Put the shelves up' }).waitFor();
  const says = (await relation(drawer, 'Blocking').locator('.field-says').innerText()).trim();
  expect(`Blocking to say what it does, got "${says}"`, says === 'These cards wait on this one.');
  await page.screenshot({ path: `${out}/dependencies-1-blocking.png`, animations: 'disabled' });
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });
  drawer = await opened('shop-2', 'Put the shelves up');
  const line = drawer.locator('.card-blocked-line');
  await line.waitFor();
  expect(`the drawer to say it is blocked by the floor, got "${await line.innerText()}"`, /Blocked: it waits on a card not done yet[\s\S]*shop-1\s+Lay the floor/.test(await line.innerText()));
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // ---- Moved to Doing by keys, under each of the board's three ways.
  const inColumn = (id, column) => page.locator(`[data-column="${column}"] .card[data-card="${id}"]`);
  const byKeys = async (id) => {
    await card(id).focus();
    await page.keyboard.press('m');
    const key = page.locator('[data-column="doing"] .column-key').first();
    await key.waitFor();
    await page.keyboard.press((await key.innerText()).trim());
  };
  const back = async () => {
    await cli('board', 'move', 'shop-2', 'ready');
    await inColumn('shop-2', 'ready').waitFor();
  };
  const way = async (name) => {
    await openPart(page, /^Dependencies$/);
    const choice = partOf(page).getByRole('radio', { name: new RegExp(`^${name}`) });
    await choice.click();
    // Checked once the page has the board as the daemon then says it is.
    await partOf(page).locator('[role="radio"][aria-checked="true"]', { hasText: name }).waitFor();
    expect(`${name} chosen`, (await choice.getAttribute('aria-checked')) === 'true');
    return choice;
  };

  // Allowed, the usual: moved, and a notice says it waits.
  await byKeys('shop-2');
  await inColumn('shop-2', 'doing').waitFor();
  await page.locator('.toast', { hasText: 'shop-2 was moved to doing while it waits on shop-1 Lay the floor' }).waitFor();
  expect('the daemon to have it in doing', (await held('shop-2')).status === 'doing');
  await page.screenshot({ path: `${out}/dependencies-2-allowed.png`, animations: 'disabled' });
  await back();

  // Ask first: Cancel leaves it, Move it anyway moves it.
  await way('Ask first');
  await page.screenshot({ path: `${out}/dependencies-3-ways.png`, animations: 'disabled' });
  await closeTools(page);
  const asking = page.locator('.blocked-ask[role="alertdialog"]');
  await byKeys('shop-2');
  await asking.waitFor();
  expect(`the question to name the floor, got "${await asking.innerText()}"`, /Move shop-2 to doing\?[\s\S]*shop-1\s+Lay the floor/.test(await asking.innerText()));
  await page.screenshot({ path: `${out}/dependencies-4-asked.png`, animations: 'disabled' });
  await asking.getByRole('button', { name: 'Cancel', exact: true }).click();
  await asking.waitFor({ state: 'detached' });
  expect('Cancel to have left it in ready', (await inColumn('shop-2', 'ready').count()) === 1 && (await held('shop-2')).status === 'ready');
  await byKeys('shop-2');
  await asking.getByRole('button', { name: 'Move it anyway', exact: true }).click();
  await inColumn('shop-2', 'doing').waitFor();
  expect('the daemon to have it in doing once asked', (await held('shop-2')).status === 'doing');
  await back();

  // Refused: the daemon says why, naming the floor, and it is put back.
  await way('Refuse');
  await closeTools(page);
  await byKeys('shop-2');
  await page.locator('.toast.bad', { hasText: 'shop-2 waits on shop-1 (Lay the floor), not done yet' }).waitFor();
  await inColumn('shop-2', 'ready').waitFor();
  expect('the daemon to have kept it in ready', (await held('shop-2')).status === 'ready');
  await page.screenshot({ path: `${out}/dependencies-5-refused.png`, animations: 'disabled' });

  // ---- A ring refused: the floor made to wait on the shelves, which wait on it.
  drawer = await opened('shop-1', 'Lay the floor');
  await pick(drawer, 'Waits on', 'shel', 'Put the shelves up');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await page.locator('.toast.bad', { hasText: 'shop-1 cannot wait on what waits on it' }).waitFor();
  expect('the floor to wait on nothing still', ((await held('shop-1')).after ?? []).length === 0);
  await page.screenshot({ path: `${out}/dependencies-6-ring.png`, animations: 'disabled' });
  await page.keyboard.press('Escape');

  // ---- At a phone's width: the mark and its names within the card, the part within the screen.
  await page.setViewportSize({ width: 390, height: 800 });
  await card('shop-2').scrollIntoViewIfNeeded();
  await mark.waitFor();
  await mark.focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await names.waitFor({ state: 'visible' });
  await within('the named mark at a phone width', mark, card('shop-2'));
  await page.screenshot({ path: `${out}/dependencies-7-phone.png`, animations: 'disabled' });
  await openPart(page, /^Dependencies$/);
  const part = partOf(page);
  await part.getByRole('radio', { name: /^Refuse/ }).waitFor();
  const box = await part.boundingBox();
  expect(`the Dependencies part within the screen, got ${JSON.stringify(box)}`, box && box.x >= -0.5 && box.x + box.width <= 390.5);
  expect('no page wider than the screen', await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1));
  await page.screenshot({ path: `${out}/dependencies-8-phone-part.png`, animations: 'disabled' });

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
