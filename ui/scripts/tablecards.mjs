// Plain tables become cards where their own room is narrow (card 942; the owner, 2026-12-04: "lets make it so tables
// are responsive and become cards when squished / mobile view"): `views/cardable.tsx`, `cardable.css`.
//
//   DAEMON=../target/debug/factory node scripts/tablecards.mjs [out-dir]
//
// Shop has three environments, the board's blueprints applied and its runs. Its Environments page is read at 1280 wide,
// with an environment open in the drawer beside it, at 760 and at 390; its Blueprints page at 1280, 760 (where its
// four columns still fit) and 390; its own page (what was run) at 1280 and 390. Where the table has the room its columns need it is a table; where it
// has not (its own box is narrow: beside the drawer the window is as wide as ever) each row is a card. Either way,
// nothing of the page scrolls sideways, and every cell is inside its row and shows all it says, by its box. Pictures
// are `tablecards-*-<scheme>.png`, dark and light. The environment variables are those of walkthrough.mjs.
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
const own = `tablecards-${process.pid}`;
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
  for (const name of ['staging', 'production-europe-west', 'qa']) await cli('project', 'environment', 'shop', name, 'add');
  await cli('apply', 'std/board', '--project', 'shop', '--environment', 'staging');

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

  /** How a table is drawn in the page: as a table or as cards, and what of it or the page does not fit. */
  const read = (page, selector) =>
    page.evaluate((selector) => {
      const table = document.querySelector(selector);
      if (!table) return null;
      const view = table.closest('.view') ?? document.scrollingElement;
      const wrong = [];
      // Nothing of the page scrolls sideways: not the view the table is in, and not the table's own box.
      for (const box of [view, table.closest('.cardable'), table.parentElement]) {
        if (box && box.scrollWidth > box.clientWidth + 1) wrong.push(`${box.className || box.tagName} scrolls sideways: ${box.scrollWidth} in ${box.clientWidth}`);
      }
      // Every cell inside its row, and showing all it says.
      for (const row of table.tBodies[0]?.rows ?? []) {
        const at = row.getBoundingClientRect();
        for (const cell of row.cells) {
          const box = cell.getBoundingClientRect();
          if (box.width === 0 && (cell.textContent ?? '').trim()) wrong.push(`a cell with nothing of its room: ${cell.textContent.trim().slice(0, 30)}`);
          if (box.left < at.left - 1 || box.right > at.right + 1) wrong.push(`"${cell.textContent.trim().slice(0, 30)}" outside its row: ${Math.round(box.left)}..${Math.round(box.right)} of ${Math.round(at.left)}..${Math.round(at.right)}`);
          if (cell.scrollWidth > cell.clientWidth + 1) wrong.push(`"${cell.textContent.trim().slice(0, 30)}" cut: ${cell.scrollWidth} in ${cell.clientWidth}`);
        }
      }
      const cards = getComputedStyle(table).display === 'block';
      // As cards, each line is said by its column's head.
      const said = cards ? [...(table.tBodies[0]?.rows[0]?.cells ?? [])].slice(1).map((cell) => getComputedStyle(cell, '::before').content) : [];
      return { cards, wrong, said, headed: table.tHead !== null, width: Math.round(table.getBoundingClientRect().width) };
    }, selector);

  for (const scheme of ['dark', 'light']) {
    const page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/shop/environments`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();

    /** The page at `width`, its table read: a table where `wide`, cards where not; and nothing scrolled or cut either way. */
    const looked = async (what, selector, width, wide, shot) => {
      await page.setViewportSize({ width, height: width < 500 ? 844 : 860 });
      // On a phone the side panel lies over the page while it is open: it is put away, as a person would.
      if (width < 500) {
        // Drawn as a phone's once the page has heard the window narrow: the panel over the page, a shade beside it.
        await page.waitForFunction(() => !document.querySelector('.shell > .sidebar') || document.querySelector('.side-under'));
        if ((await page.locator('.side-under').count()) > 0) await page.locator('.side-under').click({ position: { x: width - 8, y: 400 } });
        // Gone, and done sliding away: nothing of a panel left over the page.
        await page.waitForFunction(() => !document.querySelector('.sidebar, .side-leaving'), null, { polling: 'raf' });
      }
      await page.locator(selector).first().waitFor();
      const drawn = await read(page, selector);
      expect(`${what} at ${width} to be read, got nothing`, drawn !== null);
      expect(`${what} at ${width} ${wide ? 'as a table' : 'as cards'}, got ${JSON.stringify(drawn)}`, drawn.cards === !wide);
      expect(`${what} at ${width}: nothing scrolled sideways or cut, got ${drawn.wrong.join('; ')}`, drawn.wrong.length === 0);
      // As cards, a table with heads says each line by its head; one with none is its lines alone.
      if (!wide && drawn.headed) expect(`${what}'s card lines said by their heads, got ${JSON.stringify(drawn.said)}`, drawn.said.some((one) => one !== 'none' && one !== 'normal' && one !== '""'));
      await page.screenshot({ path: `${out}/tablecards-${shot}-${width}-${scheme}.png` });
    };

    // ---- Environments: a table at 1280; cards beside the drawer at 1280, at 760 and at 390
    const envs = '.envs-page table.envs-table';
    await page.locator('tr[data-environment="production-europe-west"]').waitFor();
    await looked('the environments', envs, 1280, true, 'envs');
    await page.locator('tr[data-environment="staging"]').click();
    await drawerAtRest(page).locator('[data-opened="staging"]').waitFor();
    await looked('the environments beside the drawer', envs, 1280, false, 'envs-drawer');
    await looked('the environments', envs, 760, false, 'envs');
    await looked('the environments', envs, 390, false, 'envs');
    await page.keyboard.press('Escape');

    // ---- Blueprints: a table at 1280; cards at 760 and 390
    await page.setViewportSize({ width: 1280, height: 860 });
    await page.goto(`${url}/shop/blueprints`);
    const blueprints = 'table.blueprints-table';
    await page.locator(`${blueprints} tbody tr`).first().waitFor();
    await looked('the blueprints', blueprints, 1280, true, 'blueprints');
    // Its four columns need less than its room at 760: a table still, which fits.
    await looked('the blueprints', blueprints, 760, true, 'blueprints');
    await looked('the blueprints', blueprints, 390, false, 'blueprints');

    // ---- The project's page, what was run: a table at 1280; cards at 390
    await page.setViewportSize({ width: 1280, height: 860 });
    await page.goto(`${url}/shop`);
    const runs = '.view table:has(tr[data-run])';
    await page.locator('tr[data-run]').first().waitFor();
    await looked('what was run', runs, 1280, true, 'runs');
    await looked('what was run', runs, 390, false, 'runs');
    await page.context().close();
  }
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
console.log(`plain tables as cards where their own room is narrow, and tables where it is not; pictures are in ${out}`);
