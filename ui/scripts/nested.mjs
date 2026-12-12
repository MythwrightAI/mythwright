// Notes by the period they are of, and a year opened into what is in it:
// its quarters, their months, their weeks, their days. Each is a table of
// its own (a library, a folder of files), and what puts one inside another
// is only that it names it.
//
//   DAEMON=../target/debug/factory node scripts/nested.mjs [out-dir]
//
// The project is made by the example blueprint `period-notes`
// (`examples/period-notes/period-notes.js`, loaded into the factory), which keeps
// the days private; a key that holds what an agent holds is then shown
// that there are no days. The environment variables are those of
// walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// notes by period, each table naming the one above; private days. A shop's
// listings naming its products (card 1185): a product opened in its table, its
// Etsy listing opened in place with its fields in the order of the listings'
// first view (but its name, card 1186), its long description folded to four lines with Show all, read there, its title
// changed in its details opened from it with Enter and seen saved, in its drawer and its History; what is open kept after a
// reload; the view changed to leave out the tags, and the section set to another
// view from its menu; at a phone's width within the window; the same open in the
// product's drawer and on a page showing the products; a reader who may not
// change the listings reads them.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { unfold, unfoldAll } from './folded.mjs';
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
const data = join(out, 'nested-data');
const home = join(out, 'nested-home');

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
  await cli('project', 'create', '--bare', 'Life');
  await cli('blueprint', 'load', join(repo, 'examples/period-notes/period-notes.js'));
  await cli('apply', 'period-notes', '--project', 'life');
  const add = (table, ...fields) => cli('record', 'add', 'life', table, ...fields);
  await add('years', 'title=2025', 'path=2025');
  await add('years', 'title=2026', 'path=2026');
  await add('quarters', 'title=2026 Q3', 'path=2026-q3', 'year=life-years:2026');
  await add('quarters', 'title=2026 Q4', 'path=2026-q4', 'year=life-years:2026');
  await add('months', 'title=October 2026', 'path=2026-10', 'quarter=life-quarters:2026-q4');
  await add('months', 'title=November 2026', 'path=2026-11', 'quarter=life-quarters:2026-q4');
  await add('weeks', 'title=Week 46', 'path=2026-w46', 'month=life-months:2026-11');
  await add('days', 'title=Friday', 'path=2026-11-13', 'day=2026-11-13', 'week=life-weeks:2026-w46');
  await add('days', 'title=Saturday', 'path=2026-11-14', 'day=2026-11-14', 'week=life-weeks:2026-w46');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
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
  const nav = page.locator('.nav');
  const project = nav.locator(':scope > .tree > [data-project]', { has: page.locator(':scope > .nav-row', { hasText: 'Life' }) });

  // The five tables are one tree in the side panel (`notestree.mjs`), called by the folder they are kept in; a table of
  // the database that names the years beside the quarters is linked to it, which leaves its name as it is, and is said
  // "(linked)" among the tree's own tables (card 1021).
  const table = async (name) => {
    const tree = project.locator('[data-related="years"]');
    await unfold(page, tree.locator(':scope > .nav-row > .nav-twist'));
    await unfold(page, tree.getByRole('button', { name: 'Tables', exact: true }));
    await tree.getByRole('button', { name, exact: true }).click();
  };

  // The years, as a table: a row a year, and each can be opened.
  await table('Years');
  await page.getByRole('heading', { name: 'Years', level: 1 }).waitFor();
  const grid = page.locator('table.grid');
  await grid.locator('tbody tr[data-row]').nth(1).waitFor();
  const turn = (called) => page.getByRole('button', { name: `Open what is in ${called}`, exact: true });
  await turn('2026').waitFor();
  await page.screenshot({ path: `${out}/nested-0-years.png` });

  // Opened, a year is its quarters; one of them its months; and so on down to the days.
  await turn('2026').click();
  const within = grid.locator('tr.grid-within');
  const names = async () => (await within.locator('.within-name').allTextContents()).map((name) => name.trim());
  await within.locator('.within-name', { hasText: '2026 Q4' }).waitFor();
  expect(`the year's quarters under it, got ${await names()}`, (await names()).join() === '2026 Q3,2026 Q4');
  await turn('2026 Q4').click();
  await within.locator('.within-name', { hasText: 'November 2026' }).waitFor();
  await turn('November 2026').click();
  await within.locator('.within-name', { hasText: 'Week 46' }).waitFor();
  await turn('Week 46').click();
  await within.locator('.within-name', { hasText: 'Saturday' }).waitFor();
  expect(`every period down to the days, each under what it names, got ${await names()}`, (await names()).join() === '2026 Q3,2026 Q4,October 2026,November 2026,Week 46,Friday,Saturday');
  // A day says the day it is of. Nothing names a day, so opened in place it is its own fields alone (card 1185): its day,
  // not what it is called, which its line says (card 1186), the week it names, which it is under already, nor its text,
  // which is its page.
  const saturday = within.locator('.within-row', { hasText: 'Saturday' }).last();
  expect('a day to say which day it is', (await saturday.innerText()).includes('2026-11-14'));
  await turn('Saturday').click();
  const sat = saturday.locator('.within-props');
  await sat.locator('[data-prop="day"]').waitFor();
  const satProps = await sat.locator('[data-prop]').evaluateAll((all) => all.map((one) => one.dataset.prop));
  expect(`a day opened in place to show its day alone, got ${satProps}`, satProps.join() === 'day');
  expect('nothing under a day but its fields', (await saturday.locator('.within-table').count()) === 0);
  await page.getByRole('button', { name: 'Close what is in Saturday', exact: true }).click();
  await sat.waitFor({ state: 'detached' });
  await page.screenshot({ path: `${out}/nested-1-opened.png` });

  // A quarter with nothing in it says so, and closing a year puts everything under it away.
  await turn('2026 Q3').click();
  await within.getByText('no months', { exact: true }).waitFor();
  await page.getByRole('button', { name: 'Close what is in 2026', exact: true }).click();
  await within.waitFor({ state: 'detached' });
  await turn('2025').click();
  await within.getByText('no quarters', { exact: true }).waitFor();
  await page.screenshot({ path: `${out}/nested-2-empty.png` });

  // A quarter written while the year is open is under it without anybody reading again.
  await add('quarters', 'title=2025 Q1', 'path=2025-q1', 'year=life-years:2025');
  await within.locator('.within-name', { hasText: '2025 Q1' }).waitFor();

  // One is written from under what it is in, and names it without being told to.
  await within.getByRole('button', { name: '+ New quarter', exact: true }).click();
  await within.getByLabel('What the new quarter is called').fill('2025 Q2');
  await page.waitForTimeout(150);
  await page.keyboard.press('Enter');
  await within.locator('.within-name', { hasText: '2025 Q2' }).waitFor();
  const written = (await cli('record', 'show', 'life-quarters:2025-q2', '--json')).stdout;
  expect(`the new quarter to name its year, got ${written}`, JSON.parse(written).data.year === 'life-years:2025');

  // A table whose records name several: a goal that spans two years is under each of them.
  const goals = blueprint({
    name: 'goals',
    holds: ['projects'],
    steps: [{ key: 'goals', do: 'collection.ensure', with: { name: 'goals', fields: { title: { type: 'text', required: true }, spans: { type: 'records', of: 'years' } } } }],
  });
  await loaded(cli, home, goals);
  await cli('apply', 'goals', '--project', 'life');
  await add('goals', 'title=Learn to sail', 'spans=life-years:2025,life-years:2026');
  await within.locator('.within-name', { hasText: 'Learn to sail' }).waitFor();
  expect(`what names the year to be said a table at a time, got ${await within.locator('.within-head').allInnerTexts()}`, (await within.locator('.within-head').allInnerTexts()).map((one) => one.trim().toLowerCase()).join() === 'goals,quarters');
  await page.screenshot({ path: `${out}/nested-3-several.png` });

  // In its own table it says each it names, by what that is called, and one is removed in its picker.
  // A goal names the years, so its table is of their tree.
  await table('Goals (linked)');
  await page.getByRole('heading', { name: 'Goals', level: 1 }).waitFor();
  const spans = page.locator('tr[data-row="life-goals-1"] td').nth(1);
  await spans.locator('.cell-names').nth(1).waitFor();
  // What the records it names are called is read beside its rows, and comes a moment after them: waited for, and said where it never comes.
  await page.waitForFunction(() => [...document.querySelectorAll('tr[data-row="life-goals-1"] td:nth-child(2) .cell-names')].map((one) => one.textContent).join() === '2025,2026', null, { timeout: 10000 }).catch(() => undefined);
  expect(`the goal to say both years, got ${await spans.locator('.cell-names').allInnerTexts()}`, (await spans.locator('.cell-names').allInnerTexts()).join() === '2025,2026');
  await page.getByRole('button', { name: 'Spans of Learn to sail' }).click();
  await page.locator('.link-pick').getByRole('button', { name: 'Remove 2025', exact: true }).click();
  await page.locator('.link-pick-one', { hasText: '2025' }).waitFor({ state: 'detached' });
  await page.getByRole('heading', { name: 'Goals', level: 1 }).click();
  await page.waitForFunction(() => document.querySelectorAll('tr[data-row="life-goals-1"] .cell-names').length === 1);
  const now = JSON.parse((await cli('record', 'show', 'life-goals-1', '--json')).stdout).data.spans;
  expect(`the goal to name the one year left, got ${JSON.stringify(now)}`, JSON.stringify(now) === '["life-years:2026"]');
  await page.screenshot({ path: `${out}/nested-4-goals.png` });

  // The same in the library's own list: a line is opened into what names it.
  await page.locator('.tab', { hasText: 'Life years' }).first().click();
  await page.getByRole('tab', { name: 'List' }).click();
  await page.locator('.library-line').nth(1).waitFor();
  await page.locator('.library-line').getByRole('button', { name: 'Open what is in 2026', exact: true }).click();
  const under = page.locator('.rows-within');
  await under.locator('.within-name', { hasText: '2026 Q4' }).waitFor();
  // What was opened under the year in its table is open here too: it is the reader's, kept in the browser (card 1185).
  const top = await under.locator(':scope > .within > .within-table > .within-row > .within-line .within-name').allInnerTexts();
  expect(`the goal that still names 2026 to be under it, and the quarters, got ${top}`, top.map((one) => one.trim()).join() === 'Learn to sail,2026 Q3,2026 Q4');
  expect('2026 Q4 still open in place, as it was left in the table', (await under.getByRole('button', { name: 'Close what is in 2026 Q4', exact: true }).count()) === 1);
  await page.screenshot({ path: `${out}/nested-5-list.png` });
  await page.getByRole('tab', { name: 'All' }).click();
  await turn('2025').click();

  // What is shown there is opened from there: a document as its file.
  await within.locator('.within-name', { hasText: '2025 Q1' }).click();
  await page.locator('.tab', { hasText: '2025-q1.md' }).first().waitFor();
  await page.screenshot({ path: `${out}/nested-6-document.png` });

  // The days are kept private. To a key that holds what an agent holds
  // there is no such table, no such folder, and nothing under a week.
  const helper = (await cli('key', 'helper', '--scope', 'projects', '--scope', 'records', '--scope', 'search')).stdout.match(/key_[A-Za-z0-9]+/)?.[0];
  expect('a key to have been made', Boolean(helper));
  const asked = async (path) => {
    const answer = await fetch(`${url}${path}`, { headers: { authorization: `Bearer ${helper}` } });
    return [answer.status, await answer.json()];
  };
  const [, tables] = await asked('/api/collections?project=life');
  const shown = tables.collections.map((table) => table.name).sort().join();
  expect(`the days not to be among the tables a helper is shown, got ${shown}`, shown === 'goals,months,quarters,weeks,years');
  const [status] = await asked('/api/collections/life/days/records');
  expect(`the days to be refused to it, got ${status}`, status === 403);
  const [, tree] = await asked('/api/projects/life/tree');
  expect('none of the days\' files to be listed for it', !tree.entries.some((entry) => entry.path.startsWith('notes/days')) && tree.entries.some((entry) => entry.path === 'notes/weeks/2026-w46.md'));

  await linkedInPlace(browser, problems, expect);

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

/**
 * A row opened in place under the row it names (card 1185): a shop's listings name its products, and a product opened
 * in its table lists its listings; one of them opened there shows its fields, as its drawer shows them, in the order of
 * the listings' first view, each changed where it is, a long description folded with Show all. What is open is kept
 * in the browser; a view of the listings changed changes what shows; a reader who may not change the listings reads them.
 */
async function linkedInPlace(browser, problems, expect) {
  await cli('project', 'create', '--bare', 'Shop');
  const shop = blueprint({
    name: 'shop-listings',
    holds: ['projects'],
    steps: [
      { key: 'products', do: 'collection.ensure', with: { name: 'products', fields: { name: { type: 'text', required: true, calls: 1 }, artist: { type: 'text' } } } },
      {
        key: 'listings',
        do: 'collection.ensure',
        with: {
          name: 'listings',
          fields: {
            name: { type: 'text', required: true, calls: 1 },
            product: { type: 'record', of: 'products' },
            title: { type: 'text' },
            description: { type: 'text' },
            tags: { type: 'list' },
            status: { type: 'choice', of: ['draft', 'active'] },
          },
          views: { All: { kind: 'table' }, Short: { kind: 'table', hides: ['description', 'tags'] } },
          // Its rows' changes kept as their history, each saying what changed.
          history: { 'record.updated': '{actor} {changes}' },
        },
      },
    ],
  });
  await loaded(cli, home, shop);
  await cli('apply', 'shop-listings', '--project', 'shop');
  const add = (table, ...fields) => cli('record', 'add', 'shop', table, ...fields);
  await add('products', 'name=A Creek in St. Thomas', 'artist=Camille Pissarro');
  const about =
    'A museum quality matte print of A Creek in St. Thomas, painted by Camille Pissarro in 1856 while he lived on the island. ' +
    'Printed on heavy archival paper with pigment inks that hold their colour for a lifetime, trimmed by hand and shipped flat ' +
    'in a rigid sleeve. The greens of the creek bed and the light through the trees are kept as the painting has them, and ' +
    'every print is checked against the original scan before it leaves the studio. Frames are not included.';
  await add('listings', 'name=Etsy', 'product=shop-products-1', 'title=A Creek in St. Thomas by Camille Pissarro, 1856', `description=${about}`, 'tags=pissarro,landscape,impressionism', 'status=active');
  // A page of the shop's, which has the keeper give its tables the rows a page shows one by (`pageblocks.mjs`).
  await cli('page', 'make', 'Shop notes', '--body', 'What the shop sells.');
  await add('listings', 'name=Shopify', 'product=shop-products-1', 'title=A Creek in St. Thomas, Pissarro', 'description=A matte print.', 'status=draft');

  const signedIn = async (context, holds = null) => {
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    if (holds) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (me.principal) me.principal.scopes = holds;
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(`${url}/shop/products`);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await page.locator('table.grid tbody tr[data-row="shop-products-1"]').waitFor();
    return page;
  };
  const turn = (page, called) => page.getByRole('button', { name: `Open what is in ${called}`, exact: true });
  const listing = (page, called) => page.locator('tr.grid-within .within-row', { has: page.locator(':scope > .within-line .within-name', { hasText: called }) });
  const product = async (page) => {
    await turn(page, 'A Creek in St. Thomas').click();
    await listing(page, 'Shopify').waitFor();
  };

  // A product opened in its table: its listings, each by its name.
  const desk = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await signedIn(desk);
  await product(page);
  await page.screenshot({ path: `${out}/nested-7-linked.png` });
  // And at a phone's width.
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const small = await signedIn(phone);
  await product(small);
  await small.screenshot({ path: `${out}/nested-8-linked-phone.png` });

  // Etsy opened in place, there: its fields as its drawer has them, in the order the listings' first view stands its
  // columns, but the product it names, which it is under, and its name, which its line says (card 1186).
  await turn(page, 'Etsy').click();
  const etsy = listing(page, 'Etsy').locator('.within-props');
  await etsy.locator('[data-prop="tags"]').waitFor();
  const shown = await etsy.locator('[data-prop]').evaluateAll((all) => all.map((one) => one.dataset.prop));
  expect(`Etsy's fields in the order of the listings' table, but its product and its name, got ${shown}`, shown.join() === 'status,tags,description,title');
  expect('its tags as chips', (await etsy.locator('[data-prop="tags"] .tag').allInnerTexts()).map((one) => one.trim()).join() === 'pissarro,landscape,impressionism');
  // Shopify is not opened with it.
  expect('Shopify still closed', (await listing(page, 'Shopify').locator('.within-props').count()) === 0);

  // The long description shows its first four lines, cut at a line and never inside a word, with Show all (card 1186).
  const words = etsy.locator('[data-prop="description"] .doc-prop-words');
  const folded = await words.evaluate((one) => ({ height: one.clientHeight, whole: one.scrollHeight, line: parseFloat(getComputedStyle(one).lineHeight) }));
  expect(`the description folded to four whole lines, got ${JSON.stringify(folded)}`, Math.abs(folded.height - 4 * folded.line) <= 1 && folded.whole > folded.height + folded.line);
  await page.screenshot({ path: `${out}/nested-9-in-place.png` });
  await etsy.getByRole('button', { name: 'Show all', exact: true }).click();
  await etsy.getByRole('button', { name: 'Show less', exact: true }).waitFor();
  const unfolded = await words.evaluate((one) => ({ height: one.clientHeight, whole: one.scrollHeight }));
  expect(`the description whole once Show all is pressed, got ${JSON.stringify(unfolded)}`, unfolded.whole <= unfolded.height + 1);

  // At a phone's width, opened by a tap: the same, within the window.
  await turn(small, 'Etsy').tap();
  await listing(small, 'Etsy').locator('.within-props [data-prop="description"]').waitFor();
  const wide = await small.evaluate(() => document.documentElement.scrollWidth);
  expect(`the page no wider than the phone, got ${wide}`, wide <= 390);
  await listing(small, 'Etsy').locator('.within-props').scrollIntoViewIfNeeded();
  await small.screenshot({ path: `${out}/nested-10-in-place-phone.png` });
  const inSight = await listing(small, 'Etsy').locator('.within-props').evaluate((one) => one.getBoundingClientRect().right);
  expect(`its properties within the phone's width, to ${inSight}`, inSight <= 390);
  await phone.close();

  // Read in place, changed in its details (card 1186): Enter on its title opens them at it, its editor open, where the
  // change is saved; the value in place says it, the drawer shows it, and its History says it.
  await etsy.locator('[data-prop="title"] .doc-prop-value').focus();
  await page.keyboard.press('Enter');
  const drawer = page.locator('.drawer[data-rest]');
  const box = drawer.locator('.row-props [data-prop="title"] input');
  await box.fill('A Creek in St. Thomas, a Pissarro print');
  await box.press('Enter');
  expect('no editor in place', (await etsy.locator('.doc-prop-pick').count()) === 0);
  await etsy.locator('[data-prop="title"] .doc-prop-value', { hasText: 'a Pissarro print' }).waitFor();
  await drawer.locator('.row-props [data-prop="title"]', { hasText: 'a Pissarro print' }).waitFor();
  const saved = JSON.parse((await cli('record', 'show', 'shop-listings-1', '--json')).stdout).data.title;
  expect(`the title saved, got ${saved}`, saved === 'A Creek in St. Thomas, a Pissarro print');
  await drawer.getByRole('tab', { name: 'History' }).click();
  const history = drawer.getByRole('tabpanel', { name: 'History' });
  await history.getByText(/title/i).first().waitFor().catch(async (err) => {
    await page.screenshot({ path: `${out}/nested-history-failed.png` });
    throw new Error(`expected the row's History to say its title changed, got ${await history.innerText().catch(() => 'nothing')}: ${err.message}`);
  });
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // What is open is kept in the browser: the product opened again after a reload has Etsy open in place, and not Shopify.
  // (Its name opened its row over the listings in the table's place, as a relation's link does: back to the products.)
  await page.goto(`${url}/shop/products`);
  await page.locator('table.grid tbody tr[data-row="shop-products-1"]').waitFor();
  await product(page);
  await listing(page, 'Etsy').locator('.within-props [data-prop="tags"]').waitFor();
  expect('Shopify closed after a reload', (await listing(page, 'Shopify').locator('.within-props').count()) === 0);

  // The listings' first view changed to leave out the tags: gone in place.
  await page.goto(`${url}/shop/listings`);
  await page.locator('thead th[data-column="tags"] .grid-head').waitFor();
  const columns = await page.locator('thead th[data-column]').evaluateAll((all) => all.map((one) => one.dataset.column));
  expect(`the fields in place in the order the listings' table stands them, got ${shown} beside ${columns}`, shown.join() === columns.filter((one) => one !== 'product' && shown.includes(one)).join() && columns.filter((one) => ['title', 'description', 'tags', 'status'].includes(one)).length === shown.length);
  await page.locator('thead th[data-column="tags"] .grid-head').click();
  await page.getByRole('button', { name: 'Hide', exact: true }).or(page.getByRole('menuitem', { name: 'Hide', exact: true })).first().click();
  await page.locator('thead th[data-column="tags"]').waitFor({ state: 'detached' });
  await page.goto(`${url}/shop/products`);
  await page.locator('table.grid tbody tr[data-row="shop-products-1"]').waitFor();
  await product(page);
  await listing(page, 'Etsy').locator('.within-props [data-prop="description"]').waitFor();
  expect('no tags once the view leaves them out', (await listing(page, 'Etsy').locator('.within-props [data-prop="tags"]').count()) === 0);

  // The section set to the listings' other view, from its menu: what that view shows, kept after a reload.
  const section = page.locator('tr.grid-within .within-table[aria-label="listings"]');
  await section.getByRole('button', { name: 'Fields of listings shown', exact: true }).click();
  await page.getByRole('menuitemradio', { name: 'Short' }).click();
  await listing(page, 'Etsy').locator('.within-props [data-prop="description"]').waitFor({ state: 'detached' });
  await page.reload();
  await page.locator('table.grid tbody tr[data-row="shop-products-1"]').waitFor();
  await product(page);
  await listing(page, 'Etsy').locator('.within-props [data-prop="status"]').waitFor();
  const short = await listing(page, 'Etsy').locator('.within-props [data-prop]').evaluateAll((all) => all.map((one) => one.dataset.prop));
  expect(`the Short view's fields after a reload, got ${short}`, short.join() === 'status,title');
  await section.getByRole('button', { name: 'Fields of listings shown', exact: true }).click();
  await page.getByRole('menuitemradio', { name: /^All/ }).click();
  await listing(page, 'Etsy').locator('.within-props [data-prop="description"]').waitFor();


  // The same in the product's drawer, where its listings are shown on it: Etsy open there as it is in the table.
  await cli('table', 'column', 'shop', 'listings', 'product', '--show-on', 'on');
  await page.locator('tr[data-row="shop-products-1"] td').first().hover();
  await page.locator('tr[data-row="shop-products-1"]').getByRole('button', { name: 'Open A Creek in St. Thomas', exact: true }).click();
  const own = page.locator('.drawer[data-rest] .row-props');
  await own.locator('[data-named="listings:product"] .relation-link', { hasText: 'Shopify' }).waitFor();
  const there = own.locator('[data-named-opened="listings:product"] .within-props');
  await there.locator('[data-prop="description"]').waitFor();
  const inDrawer = await there.locator('[data-prop]').evaluateAll((all) => all.map((one) => one.dataset.prop));
  expect(`Etsy open in the drawer with the fields it shows in the table, got ${inDrawer}`, inDrawer.join() === 'status,description,title');
  await own.getByRole('button', { name: 'Open what is in Shopify', exact: true }).click();
  await own.locator('[data-named-opened="listings:product"] .within-props').nth(1).locator('[data-prop="status"]').waitFor();
  await page.screenshot({ path: `${out}/nested-12-drawer.png` });
  await own.getByRole('button', { name: 'Close what is in Shopify', exact: true }).click();
  await page.keyboard.press('Escape');

  // And on a page that shows the products: the product opened there, Etsy open in place under it.
  const owner = JSON.parse((await cli('key', 'shopper', '--json')).stdout).token;
  let part = null;
  for (let tries = 0; tries < 200 && !part; tries += 1) {
    const answer = await fetch(`${url}/api/collections/shop/products/page`, { headers: { authorization: `Bearer ${owner}` } });
    part = answer.ok ? ((await answer.json()).page ?? null) : null;
  }
  expect('the products to be given a row to be shown on a page by', Boolean(part));
  const catalogue = (await cli('page', 'make', 'Catalogue', '--body', `\`\`\`table\npage: ${part}\nlayout: table\n\`\`\``)).stdout.match(/@-topics-\d+/)[0];
  await page.goto(`${url}/topic/${encodeURIComponent(catalogue)}`);
  const block = page.locator('.table-block[data-table-block="products"]');
  await block.getByRole('button', { name: 'Open what is in A Creek in St. Thomas', exact: true }).click();
  await block.locator('.within-row', { hasText: 'Etsy' }).locator('.within-props [data-prop="description"]').waitFor();
  const fits = await block.evaluate((one) => ({ block: one.getBoundingClientRect().right, props: one.querySelector('.within-props').getBoundingClientRect().right }));
  expect(`Etsy's properties within the page's table, got ${JSON.stringify(fits)}`, fits.props <= fits.block);
  await page.screenshot({ path: `${out}/nested-13-page.png` });
  await desk.close();

  // A reader who may not change the listings reads them there, each value saying why it is not theirs to change, and
  // pressed opens the listing's details, where it is not theirs to change either.
  const reader = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const theirs = await signedIn(reader, ['projects:read', 'records:read', 'channels', 'search', 'inbox', 'themes']);
  await product(theirs);
  await turn(theirs, 'Etsy').click();
  const read = listing(theirs, 'Etsy').locator('.within-props');
  await read.locator('[data-prop="title"]').waitFor();
  const why = await read.locator('[data-prop="title"] .doc-prop-value').getAttribute('title');
  expect(`it to say why, got ${why}`, /records:write/.test(why ?? ''));
  await read.locator('[data-prop="title"] .doc-prop-value').click();
  const details = theirs.locator('.drawer[data-rest] .row-props [data-prop="title"] .doc-prop-value');
  await details.waitFor();
  expect('the title not theirs to change in its details', (await details.getAttribute('aria-disabled')) === 'true');
  expect('no box to change it in, there or in place', (await theirs.locator('[data-prop="title"] input').count()) === 0);
  await theirs.screenshot({ path: `${out}/nested-11-reader.png` });
  await reader.close();
}
