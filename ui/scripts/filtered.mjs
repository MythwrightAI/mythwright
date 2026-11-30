// The search of everything, held to filters typed among its words, and a
// word typed wrong tried as the nearest.
//
//   DAEMON=../target/debug/factory node scripts/filtered.mjs [out-dir]
//
// A factory with a project, Shop, whose board has two cards that say
// checkout, one labelled ui, and a file that says it too. Typed with
// `kind:card label:ui`, the search shows each filter as a chip of its own
// under the box, in the order typed and inside the search across, and
// finds only the card labelled ui; the label's × takes it out of what was
// typed, the caret staying in the box, and both cards are found. A word
// typed wrong (`chekout`) finds the cards all the same, with a line above
// them saying what was searched instead: Showing results for checkout. At
// a phone's width the chips and that line stay inside the search, and
// nothing of it scrolls sideways. The environment variables are those of
// walkthrough.mjs.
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
const own = `filtered-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const folder = join(out, `${own}-shop`);

await mkdir(out, { recursive: true });
for (const dir of [data, home, folder]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(join(folder, 'notes'), { recursive: true });
await writeFile(join(folder, 'notes', 'stock.md'), 'The checkout reserves stock.\n');
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare', '--path', folder);
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Checkout page', '--label', 'ui');
  await cli('board', 'add', 'shop', 'Refund checkout');
  await cli('project', 'scan', 'shop');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (viewport, more = {}) => {
    const opened = await (await browser.newContext({ viewport, colorScheme: scheme, ...more })).newPage();
    opened.on('pageerror', (err) => problems.push(err.message));
    await opened.goto(url);
    await opened.getByLabel('Email').fill('ada@example.com');
    await opened.getByLabel('Password').fill('correct horse');
    await opened.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await opened.locator('.rail').waitFor({ state: 'attached' });
    lastPage = opened;
    return opened;
  };
  /** What the search shows, as the page draws it: each hit's kind and title, the chips, and the line of what was searched instead. */
  const SHOWN = `({
    hits: [...document.querySelectorAll('.palette-results .hit')].map((hit) => [...hit.querySelectorAll('.row > *')].slice(0, 2).map((one) => one.textContent.trim()).join(' | ')),
    chips: [...document.querySelectorAll('.palette-chip')].map((chip) => chip.firstChild.textContent.trim()),
    instead: document.querySelector('.palette-instead')?.textContent.trim() ?? null,
    typed: document.querySelector('.palette-input')?.value ?? null,
  })`;
  const until = async (page, ok, what) => {
    const held = await page.waitForFunction(`(() => { const shown = ${SHOWN}; return (${ok})(shown); })()`, undefined, { timeout: 8000 }).then(
      () => true,
      () => false,
    );
    expect(held ? what : `${what}, got ${JSON.stringify(await page.evaluate(SHOWN))}`, held);
  };

  const desk = await signedIn({ width: 1350, height: 860 });
  await desk.keyboard.press('Control+k');
  const box = desk.getByRole('textbox', { name: 'Search', exact: true });
  await box.waitFor();

  // Each filter typed is a chip, and only what they hold is found.
  await box.fill('checkout kind:card label:ui');
  await until(desk, `(shown) => shown.chips.join(',') === 'kind: card,label: ui' && shown.hits.length === 1 && shown.hits[0].startsWith('card | Checkout page')`, 'the two filters as chips and only the card labelled ui');
  // Under the box, in the order typed, inside the search across.
  const laid = await desk.evaluate(() => {
    const input = document.querySelector('.palette-input').getBoundingClientRect();
    const modal = document.querySelector('.modal.wide').getBoundingClientRect();
    const chips = [...document.querySelectorAll('.palette-chip')].map((chip) => chip.getBoundingClientRect());
    return {
      under: chips.every((chip) => chip.top >= input.bottom - 0.5),
      ordered: chips.every((chip, at) => at === 0 || chip.left > chips[at - 1].right),
      inside: chips.every((chip) => chip.left >= modal.left && chip.right <= modal.right),
    };
  });
  expect(`the chips under the box, in order, inside the search: ${JSON.stringify(laid)}`, laid.under && laid.ordered && laid.inside);
  await desk.screenshot({ path: `${out}/filtered-0-chips.png` });

  // Its × takes a filter out of what was typed, and the caret stays in the box.
  await desk.getByRole('button', { name: 'Remove label: ui' }).click();
  await until(desk, `(shown) => shown.chips.join(',') === 'kind: card' && shown.typed === 'checkout kind:card ' && shown.hits.length === 2`, 'the label taken out, and both cards found');
  expect('the caret still in the box', await box.evaluate((one) => document.activeElement === one));
  await desk.screenshot({ path: `${out}/filtered-1-removed.png` });

  // A word typed wrong is tried as the nearest, and the search says so.
  await box.fill('chekout kind:card ');
  await until(desk, `(shown) => shown.instead === 'Showing results for checkout' && shown.hits.length === 2`, 'the cards found through a word typed wrong, and the line that says so');
  const said = await desk.evaluate(() => {
    const line = document.querySelector('.palette-instead').getBoundingClientRect();
    const first = document.querySelector('.palette-results .hit').getBoundingClientRect();
    return line.bottom <= first.top + 0.5 && line.height > 0;
  });
  expect('the line above what was found', said);
  await desk.screenshot({ path: `${out}/filtered-2-instead.png` });
  // What is typed right says nothing of it.
  await box.fill('checkout kind:card ');
  await until(desk, `(shown) => shown.instead === null && shown.hits.length === 2`, 'no line where nothing was searched instead');
  await desk.keyboard.press('Escape');

  // At a phone's width the chips and the line stay inside, and nothing scrolls sideways.
  const phone = await signedIn({ width: 390, height: 800 }, { hasTouch: true, isMobile: true });
  await phone.keyboard.press('Control+k');
  const phoneBox = phone.getByRole('textbox', { name: 'Search', exact: true });
  await phoneBox.waitFor();
  await phoneBox.fill('chekout kind:card label:ui project:shop ');
  await until(phone, `(shown) => shown.chips.length === 3 && shown.instead === 'Showing results for checkout'`, 'three chips and the line at a phone width');
  const fits = await phone.evaluate(() => {
    const modal = document.querySelector('.modal.wide').getBoundingClientRect();
    const parts = [...document.querySelectorAll('.palette-chip, .palette-instead')];
    const inside = parts.every((part) => {
      const box = part.getBoundingClientRect();
      return box.left >= modal.left - 0.5 && box.right <= modal.right + 0.5;
    });
    return { inside, sideways: document.documentElement.scrollWidth - window.innerWidth };
  });
  expect(`the chips and the line inside at a phone's width: ${JSON.stringify(fits)}`, fits.inside && fits.sideways <= 0);
  await phone.screenshot({ path: `${out}/filtered-3-phone.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/filtered-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('filtered: filters typed as chips, one taken out, a word typed wrong found and said');
