// A card that waits on a card of another project's board (card 1079), in its form, at a desk's width and a phone's.
//
//   DAEMON=../target/debug/factory node scripts/waitsacross.mjs [out-dir]
//
// Two projects, Shop and Office, a card on each. Shop's card is opened from its board: its Waits on offers, as part
// of a title is typed, the card of Office's board with the project beside it; chosen and saved, the card waits on it,
// as the terminal reads it, and opened again it lists it by its title with its project beside it. Office's card,
// opened, says it blocks a card of another board, Shop's, by its title and project. Office's card done by the
// terminal, the Shop card, whose board moves a card freed to Ready (`mw table column … --freed ready`), leaves Backlog
// on Shop's board as it is looked at (the fleet takes it on from Ready at once), its history says the bot moved it to
// Ready, and the rules say so. Every part said is within the screen at both widths. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'waitsacross-data');
const home = join(out, 'waitsacross-home');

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
  for (const name of ['Shop', 'Office']) await cli('project', 'create', name, '--without', 'docs');
  await cli('board', 'add', 'shop', 'Ship the release');
  await cli('board', 'add', 'office', 'Sign the contract');
  await cli('table', 'column', 'shop', 'board', 'after', '--freed', 'ready');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** Whether `box` is within a screen `width` wide. */
  const within = (box, width) => box && box.x >= 0 && box.x + box.width <= width + 1;

  for (const [width, height, at] of [
    [1280, 1000, 'desk'],
    [390, 844, 'phone'],
  ]) {
    const page = await browser.newPage({ viewport: { width, height }, colorScheme: process.env.SCHEME ?? 'dark' });
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    const board = async (project) => {
      await page.evaluate((project) => (location.hash = `#/board/${project}`), project);
      await page.locator(`.board [data-card="${project}-1"]`).waitFor();
    };

    // From Shop's board: the card's Waits on offers Office's card, the project beside it.
    await board('shop');
    await page.locator('.board [data-card="shop-1"]').click();
    let drawer = drawerAtRest(page);
    await drawer.getByLabel('Title', { exact: true }).waitFor();
    const waits = drawer.locator('.field-relation', { has: page.getByRole('combobox', { name: 'Waits on', exact: true }) });
    if (at === 'desk') {
      const choice = waits.getByRole('combobox', { name: 'Waits on', exact: true });
      await choice.click();
      await choice.fill('contract');
      const offer = waits.getByRole('option').filter({ hasText: 'Sign the contract' });
      await offer.waitFor();
      const beside = (await offer.locator('.link-pick-beside').innerText()).trim();
      expect(`the card of another board to be offered with its project beside it, got "${beside}"`, beside === 'office');
      await page.screenshot({ path: `${out}/waitsacross-${at}-0-offered.png`, animations: 'disabled' });
      await offer.click();
      await waits.locator('.link-pick-across', { hasText: 'Sign the contract' }).waitFor();
      await drawer.getByRole('button', { name: 'Save', exact: true }).click();
      await drawer.waitFor({ state: 'detached' });
      const { stdout: held } = await cli('record', 'show', 'shop-1', '--json');
      const after = JSON.parse(held).data.after;
      expect(`the card to wait on office-1, got ${JSON.stringify(after)}`, JSON.stringify(after) === '["office-1"]');
      await page.locator('.board [data-card="shop-1"]').click();
      drawer = drawerAtRest(page);
      await drawer.getByLabel('Title', { exact: true }).waitFor();
    }
    // Opened, it lists the card it waits on by its title, its project beside it, within the screen.
    const linked = waits.locator('.link-pick-across', { hasText: 'Sign the contract' });
    await linked.waitFor();
    expect('the project beside the card it waits on', (await linked.locator('.link-pick-beside').innerText()).trim() === 'office');
    await linked.scrollIntoViewIfNeeded();
    expect(`what it waits on to be within the screen at ${width}`, within(await linked.boundingBox(), width));
    await page.screenshot({ path: `${out}/waitsacross-${at}-1-waits.png`, animations: 'disabled' });
    await page.keyboard.press('Escape');

    // Office's card says it blocks Shop's.
    await board('office');
    await page.locator('.board [data-card="office-1"]').click();
    drawer = drawerAtRest(page);
    const across = drawer.locator('.card-across');
    await across.waitFor();
    const said = (await across.innerText()).replace(/\s+/g, ' ');
    expect(`it to say it blocks Shop's card, got "${said}"`, said.includes('Blocking a card of other boards') && said.includes('Ship the release') && said.includes('of shop'));
    await across.scrollIntoViewIfNeeded();
    expect(`what it blocks to be within the screen at ${width}`, within(await across.boundingBox(), width));
    await page.screenshot({ path: `${out}/waitsacross-${at}-2-blocking.png`, animations: 'disabled' });
    await page.keyboard.press('Escape');
    await page.close();
  }

  // Office's card done, Shop's moves to Ready on Shop's board as it is looked at, and its rules say why.
  const page = await browser.newPage({ viewport: { width: 1280, height: 1000 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.evaluate(() => (location.hash = '#/board/shop'));
  await page.locator('.board [data-card="shop-1"]').waitFor();
  await cli('board', 'move', 'office-1', 'done');
  // The bot brings it to Ready, from where the fleet takes it on at once: it leaves Backlog on the page, and its
  // history says the bot moved it to Ready.
  await page.locator('.board > .column[data-column="backlog"] [data-card="shop-1"]').waitFor({ state: 'detached' });
  const { stdout: history } = await cli('board', 'history', 'shop-1');
  expect(`the bot to have moved it to Ready, got\n${history}`, history.includes('Shop conductor moved it from backlog to ready, saying: what it waited on is done, office-1 the last of it'));
  await page.screenshot({ path: `${out}/waitsacross-desk-3-freed.png`, animations: 'disabled' });
  await page.close();
  const { stdout: rules } = await cli('board', 'rules', 'shop');
  expect(`the rules to say a card freed is brought to Ready, got\n${rules}`, rules.includes('once the last card it waits on is done'));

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
