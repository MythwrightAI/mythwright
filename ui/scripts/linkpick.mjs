// A relation picked from a table of hundreds of rows, by search, never by reading them all.
//
//   DAEMON=../target/debug/factory node scripts/linkpick.mjs [out-dir]
//
// A project has a table of parts (`ROWS` of them, three hundred where nothing is said) and a table of orders, each
// naming several parts. An order's Parts cell is opened: the parts it names are listed plainly by their titles, no
// coloured tags, and the Add box offers the few parts last edited (the one edited after all the others first) before
// anything is typed. Typing searches the parts, and a part's number finds it by its id. A part is added from the
// keyboard (the arrows and Enter), another removed by Backspace in the empty box, and Escape closes the picker with
// what was picked kept, as the terminal reads it. Each linked part's name opens the menu with Go to part. Then the
// same at a phone's width, by touch: the picker lies within the screen, and a search adds a part by a tap. Through all
// of it the page never asked for the parts whole (`/collections/shop/parts/records`), and every reading of them asked
// for a few rows, or for rows by their ids (`/rows`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const ROWS = Number(process.env.ROWS ?? 300);
// A check run several at once is given folders of its own.
const own = `linkpick-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'orders',
  description: 'Parts, and orders that each name several of them.',
  holds: ['projects'],
  steps: [
    { key: 'parts', do: 'collection.ensure', with: { name: 'parts', fields: { title: { type: 'text', required: true }, maker: { type: 'text' } } } },
    { key: 'orders', do: 'collection.ensure', with: { name: 'orders', fields: { title: { type: 'text', required: true }, parts: { type: 'records', of: 'parts' } } } },
  ],
});

const pad = (n) => String(n).padStart(3, '0');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'orders', '--project', 'shop');
  // Made through the route that adds one record, one after another, so that a part's number is the one in its title.
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const send = (method, path, body) =>
    fetch(`${url}/api${path}`, { method, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(body) }).then(async (answer) => {
      if (!answer.ok) throw new Error(`${method} ${path} answered ${answer.status}: ${await answer.text()}`);
      return answer.json();
    });
  for (let n = 1; n <= ROWS; n += 1) await send('POST', '/collections/shop/parts/records', { fields: { title: `Part ${pad(n)}`, maker: n <= 3 ? 'Acme' : 'Bolt & Co' } });
  // Each part asked for by its title, as a search finds it.
  const ids = new Map();
  for (const title of ['Part 001', 'Part 002', 'Part 017', 'Part 293']) ids.set(title, (await send('GET', `/collections/shop/parts/rows?find=${encodeURIComponent(title)}&limit=5`)).rows[0]?.id);
  const idOf = (title) => ids.get(title);
  // One part is edited after every other was made: it is the first offered.
  const gearbox = idOf('Part 017');
  await send('PATCH', `/records/${gearbox}`, { fields: { title: 'Gearbox' } });
  const named = [idOf('Part 001'), idOf('Part 002')];
  await send('POST', '/collections/shop/orders/records', { fields: { title: 'First order', parts: named } });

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
  /** What the page asked of the daemon about the parts. */
  const asked = [];
  const opened = async (context, touch = false) => {
    const page = await context.newPage();
    lastPage = page;
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (request) => request.url().includes('/collections/shop/parts/') && asked.push(request.url()));
    await page.goto(url);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      const signIn = page.getByRole('button', { name: 'Sign in', exact: true }).last();
      await (touch ? signIn.tap() : signIn.click());
    }
    await page.locator('.panes').waitFor();
    return page;
  };
  // Opened by its address: the side panel draws the orders under each part, and unfolding the parts there reads them.
  const show = async (page) => {
    await page.goto(`${url}/shop/orders`);
    await page.getByRole('heading', { name: 'Orders', level: 1 }).waitFor();
    await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  };
  const line = (page) => page.locator('table.grid tbody tr[data-row]', { hasText: 'First order' });
  const cell = (page) => line(page).getByRole('button', { name: /^Parts of/ });
  // Pressed at a desk in its room after the names: a press on a name opens that part (card 1096), and since a table at a
  // desk has its columns as wide as what is in them (card 1315), the names fill the middle of the cell. On a phone's
  // layout the column is wider than its names, and its middle is pressed as before.
  const besideNames = async (page) => {
    const box = await cell(page).boundingBox();
    return { x: box.width - 4, y: box.height / 2 };
  };
  const picker = (page) => line(page).locator('.link-pick');
  const box = (page) => picker(page).getByRole('combobox', { name: 'Parts', exact: true });
  const options = (page) => picker(page).getByRole('listbox', { name: 'Parts options', exact: true }).getByRole('option');
  const offered = async (page) => (await options(page).locator('.truncate').allInnerTexts()).map((one) => one.trim());
  const linked = async (page) => (await picker(page).locator('.link-pick-one .link-pick-name').allInnerTexts()).map((one) => one.trim());
  const kept = async () => JSON.parse((await cli('record', 'show', idOfOrder, '--json')).stdout).data.parts;
  const orders = (await send('GET', '/collections/shop/orders/rows?limit=5')).rows;
  const idOfOrder = orders[0].id;

  // ---- at a desk, by the keyboard -------------------------------------------------------------------------------
  const desk = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  let page = await opened(desk);
  await show(page);
  await line(page).locator('.cell-names', { hasText: 'Part 002' }).waitFor();
  await cell(page).click({ position: await besideNames(page) });
  await box(page).waitFor();
  // What it names, listed plainly by title: no tag, no colour.
  expect(`the parts it names to be listed by title, got ${await linked(page)}`, (await linked(page)).join() === 'Part 001,Part 002');
  expect('no tag drawn in the picker', (await picker(page).locator('.tag').count()) === 0);
  expect('the box to have the keyboard', await box(page).evaluate((input) => document.activeElement === input));
  // Before anything is typed, the few last edited, the one edited after the others first, none it names already.
  await picker(page).locator('.link-pick-hint', { hasText: 'Recently edited' }).waitFor();
  await options(page).first().waitFor();
  const recent = await offered(page);
  expect(`five parts offered, Gearbox first and neither it names, got ${recent}`, recent.length === 5 && recent[0] === 'Gearbox' && !recent.includes('Part 001') && !recent.includes('Part 002'));
  await page.screenshot({ path: `${out}/linkpick-0-recent.png`, animations: 'disabled' });

  // Typed, the parts are searched: a few at a time, by what they are called.
  await box(page).fill('part 12');
  await picker(page).locator('.link-pick-hint', { hasText: 'Found' }).waitFor();
  await options(page).filter({ hasText: 'Part 120' }).first().waitFor();
  const found = await offered(page);
  expect(`at most eight found, each with 12 in its title, got ${found}`, found.length > 0 && found.length <= 8 && found.every((one) => one.includes('12')));
  // A part's number finds it by its id, first.
  await box(page).fill('250');
  await picker(page).locator('.link-pick-hint', { hasText: 'Found' }).waitFor();
  await options(page).first().filter({ hasText: 'Part 250' }).waitFor();
  expect(`the part numbered 250 offered first, got ${await offered(page)}`, (await offered(page))[0] === 'Part 250');
  await page.screenshot({ path: `${out}/linkpick-1-found.png`, animations: 'disabled' });
  // The arrows go through what is offered and Enter adds the one marked: down and back up is the first.
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('Enter');
  await picker(page).locator('.link-pick-one', { hasText: 'Part 250' }).waitFor();
  expect(`the box emptied and offering the recent again, got "${await box(page).inputValue()}"`, (await box(page).inputValue()) === '');
  expect(`Part 250 added at the end, got ${await linked(page)}`, (await linked(page)).join() === 'Part 001,Part 002,Part 250');
  // Backspace in the empty box removes the last; the × removes any.
  await page.keyboard.press('Backspace');
  await picker(page).locator('.link-pick-one', { hasText: 'Part 250' }).waitFor({ state: 'detached' });
  // Enter given at once after typing, before the search is read, adds the first it finds.
  await box(page).fill('gear');
  await page.keyboard.press('Enter');
  await picker(page).locator('.link-pick-one', { hasText: 'Gearbox' }).waitFor();
  await picker(page).getByRole('button', { name: 'Remove Part 001', exact: true }).click();
  await picker(page).locator('.link-pick-one', { hasText: 'Part 001' }).waitFor({ state: 'detached' });
  expect(`Part 002 and Gearbox linked, got ${await linked(page)}`, (await linked(page)).join() === 'Part 002,Gearbox');
  await page.screenshot({ path: `${out}/linkpick-2-changed.png`, animations: 'disabled' });
  // Escape closes it, with what was picked kept.
  await box(page).focus();
  await page.keyboard.press('Escape');
  await picker(page).waitFor({ state: 'detached' });
  await line(page).locator('.cell-names', { hasText: 'Gearbox' }).waitFor();
  const now = await kept();
  expect(`the order to name Part 002 and Gearbox, got ${JSON.stringify(now)}`, JSON.stringify(now) === JSON.stringify([idOf('Part 002'), gearbox]));
  expect('the keyboard back on the cell', await page.evaluate(() => document.activeElement?.closest('td') != null));

  // A linked part's name opens the menu that goes to it.
  await cell(page).click({ position: await besideNames(page) });
  await box(page).waitFor();
  await picker(page).getByRole('button', { name: 'Gearbox', exact: true }).click();
  const menu = page.locator('.row-menu[role="menu"]');
  await menu.waitFor();
  const lines = (await menu.getByRole('menuitem').allInnerTexts()).map((one) => one.trim());
  expect(`the menu to offer Go to part, got ${lines}`, lines.join() === 'Go to part');
  await page.screenshot({ path: `${out}/linkpick-3-menu.png`, animations: 'disabled' });
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await page.close();

  // ---- at a phone's width, by touch -----------------------------------------------------------------------------
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: scheme });
  page = await opened(phone, true);
  await show(page);
  await line(page).locator('.cell-names', { hasText: 'Gearbox' }).waitFor();
  await cell(page).scrollIntoViewIfNeeded();
  await cell(page).tap();
  await options(page).first().waitFor();
  const fits = await picker(page).evaluate((panel) => {
    const at = panel.getBoundingClientRect();
    return at.width <= window.innerWidth - 16 && at.width >= 200;
  });
  expect('the picker as wide as a phone has room for', fits);
  await box(page).fill('part 29');
  await picker(page).locator('.link-pick-hint', { hasText: 'Found' }).waitFor();
  await options(page).filter({ hasText: 'Part 293' }).first().waitFor();
  const onPhone = await offered(page);
  expect(`eight found, each with 29 in its title, got ${onPhone}`, onPhone.length === 8 && onPhone.every((one) => one.includes('29')));
  await page.screenshot({ path: `${out}/linkpick-4-phone.png`, animations: 'disabled' });
  await options(page).filter({ hasText: 'Part 293' }).first().tap();
  await picker(page).locator('.link-pick-one', { hasText: 'Part 293' }).waitFor();
  await page.screenshot({ path: `${out}/linkpick-5-phone-added.png`, animations: 'disabled' });
  await page.locator('h1').first().tap();
  await picker(page).waitFor({ state: 'detached' });
  await line(page).locator('.cell-names', { hasText: 'Part 293' }).waitFor();
  expect(`the order to name Part 293 too, got ${JSON.stringify(await kept())}`, (await kept()).includes(idOf('Part 293')));

  // ---- never the parts whole -------------------------------------------------------------------------------------
  const whole = asked.filter((one) => /\/collections\/shop\/parts\/records(\?|$)/.test(one));
  expect(`the page never to have read the parts whole, got ${whole.join(' ')}`, whole.length === 0);
  const wide = asked.filter((one) => {
    const said = new URL(one).searchParams;
    return !said.has('ids') && !(Number(said.get('limit')) > 0 && Number(said.get('limit')) <= 20);
  });
  expect(`every reading of the parts to ask for a few rows or rows by id, got ${wide.join(' ')}`, wide.length === 0);
  expect(`the parts to have been read at all, got ${asked.length} readings`, asked.length > 0);
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failure = err;
  await lastPage?.screenshot({ path: `${out}/linkpick-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log('linkpick: a relation picked by search from a table of hundreds, never read whole, at a desk and on a phone');
