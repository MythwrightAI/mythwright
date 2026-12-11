// The Tools panel beside a table as one list, Settings, walked by keys and by pointer.
//
//   DAEMON=../target/debug/factory node scripts/toolslist.mjs [out-dir]
//
// A project has a table of stock whose view everybody sees. Held here:
//
//   - the palette's Settings of this page opens the panel at its list with the
//     keyboard on the view's name; the arrows go line by line and stop at
//     either end, Home and End go to the first and the last;
//   - Enter on Filter opens it in the list's place, headed Filter, with the
//     way back at its head; Add a filter, a column typed and Enter make a
//     condition, opened in its editor, and a value chosen holds the table to
//     it: the same condition is a chip under the view at once (one state,
//     never two copies), and the view is the reader's own draft, "Only you
//     see these changes"; Escape goes back a step at a time, the keyboard on
//     the line that opened what it left, which now says what is so;
//   - Enter on Sort, a column typed and its way chosen sort the table, and
//     the line says so; Backspace goes back;
//   - by the pointer: Group gathers the rows in bands, Layout lays the view
//     out as a list and as a table again, and Edit properties calls a column
//     something else and adds one, which the table's heads say at once;
//   - Reset in the draft (its …'s menu with the panel open) takes the draft away, and the panel's
//     lines say None again;
//   - every line and part in the panel, inside it, in dark and in light;
//   - and at a phone's width, the panel over the page: a line tapped, a part
//     opened, a filter made there, its way back at its head, and nothing
//     wider than the screen.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'toolslist-data');
const home = join(out, 'toolslist-home');

const TABLES = blueprint({
  name: 'stock',
  description: 'A table of stock whose view everybody sees, to change from the Tools panel.',
  holds: ['projects', 'board'],
  steps: [
    {
      key: 'stock',
      do: 'collection.ensure',
      with: { name: 'stock', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] }, points: { type: 'number' }, aisle: { type: 'text' } }, views: { stock: { kind: 'table' } } },
    },
  ],
});
/** The stock, by number: what each is called, where it stands and its points. Those doing, most points first, are 3, 1, 5. */
const STOCK = [
  ['Crates', 'doing', 5],
  ['Shelving', 'todo', 9],
  ['Ladders', 'doing', 12],
  ['Boxes', 'done', 3],
  ['Pallets', 'doing', 1],
];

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

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'stock', '--project', 'shop');
  for (const [title, status, points] of STOCK) await cli('record', 'add', 'shop', 'stock', `title=${title}`, `status=${status}`, `points=${points}`, `aisle=A${points}`);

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
  const scheme = process.env.SCHEME ?? 'dark';

  const signIn = async (page) => {
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await page.locator('.panes').waitFor();
  };
  /** Shows the stock from the side panel. */
  const show = async (page, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    if (touch) await press(page.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(resources);
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await press(twist);
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name: 'Stock', exact: true }).first());
    await page.getByRole('heading', { name: 'Stock', level: 1 }).waitFor();
  };
  const panel = (page) => page.locator('.table-with > .table-tools');
  const atRest = (page) => page.locator('.table-with > .table-tools[data-rest]');
  const title = (page) => panel(page).locator('.tools-title');
  /** Waits for the panel's head to say what shows: Settings at its list, else the part's name. */
  const shows = (page, name) =>
    page
      .waitForFunction((name) => document.querySelector('.table-tools .tools-title')?.textContent === name, name, { timeout: 10_000 })
      .catch(async () => expect(`the panel headed ${name}, it says ${await title(page).textContent().catch(() => 'nothing')} with the keyboard on ${await focused(page)}`, false));
  /** What has the keyboard, said as a check reads it: a line by what it opens and says, a box by its name. */
  const focused = (page) =>
    page.evaluate(() => {
      const one = document.activeElement;
      if (!one) return 'nothing';
      const words = one.matches('.table-detail') ? [...one.querySelectorAll('.truncate')].map((bit) => bit.textContent).join(' ') : (one.getAttribute('aria-label') ?? one.textContent ?? '');
      return `${one.dataset.line ?? ''}|${words.replace(/\s+/g, ' ').trim()}`;
    });
  /** Waits for the keyboard to be on what `ok` says of `focused`. */
  const keyedTo = async (page, ok, what) => {
    for (let tries = 0; ; tries += 1) {
      const now = await focused(page);
      if (ok(now)) return now;
      if (tries > 100) throw new Error(`expected the keyboard on ${what}, it is on ${now}`);
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
  };
  /** The list's line that opens `at`, and what its words and its hint say. */
  const line = (page, at) => panel(page).locator(`.table-details .table-detail[data-line="${at}"]`);
  const hint = (page, at) => line(page, at).locator('.hint').textContent();
  /** The rows of the table beside the panel, by their numbers, once they are as wanted. */
  const rowsAre = (page, wanted, what) =>
    page
      .waitForFunction((wanted) => [...document.querySelectorAll('.table-main table.grid tbody tr[data-row]')].map((one) => one.dataset.row.replace(/^shop-stock-/, '')).join(' ') === wanted, wanted.join(' '), { timeout: 10_000 })
      .catch(async () => expect(`${what}: rows ${wanted.join(' ')}, got ${(await page.locator('.table-main table.grid tbody tr[data-row]').evaluateAll((all) => all.map((one) => one.dataset.row))).join(' ')}`, false));
  const heads = (page) => page.locator('.table-main table.grid thead th[data-column] .grid-head .truncate').allInnerTexts();
  /** Everything in the panel inside it, nothing of it past the window's edge, and the page not scrolling sideways. */
  const inside = async (page, where) => {
    const got = await page.evaluate(() => {
      const panel = document.querySelector('.table-with > .table-tools');
      const at = panel.getBoundingClientRect();
      const out = [...panel.querySelectorAll('.table-tools-body *')].filter((one) => {
        const box = one.getBoundingClientRect();
        return box.width > 0 && (box.left < at.left - 0.5 || box.right > at.right + 0.5);
      });
      return { panel: { left: at.left, right: at.right }, out: out.slice(0, 4).map((one) => `${one.className} "${one.textContent.trim().slice(0, 30)}"`), wide: document.documentElement.scrollWidth, window: window.innerWidth };
    });
    expect(`${where}: everything of the panel inside it, got ${got.out.join(' | ')} past ${JSON.stringify(got.panel)}`, got.out.length === 0);
    expect(`${where}: the panel in the window and the page no wider than it, got ${JSON.stringify(got)}`, got.panel.left >= -0.5 && got.panel.right <= got.window + 0.5 && got.wide <= got.window);
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  await signIn(page);
  await show(page);
  await rowsAre(page, ['1', '2', '3', '4', '5'], 'the stock as it was added');

  // ── By keys: the palette opens the list, the keyboard on the view's name ──
  await page.getByRole('heading', { name: 'Stock', level: 1 }).click();
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('Settings of this page');
  await page.keyboard.press('Enter');
  await atRest(page).waitFor();
  await shows(page, 'Settings');
  await keyedTo(page, (now) => now === '|What this view is called', "the view's name");
  expect('no way back at the list, which is where the panel begins', (await panel(page).locator('.tools-back').count()) === 0);
  await page.keyboard.press('ArrowDown');
  await keyedTo(page, (now) => now === 'layout|Layout', 'Layout, under the name');
  await page.keyboard.press('ArrowDown');
  await keyedTo(page, (now) => now === 'properties|Property visibility', 'Property visibility, under Layout');
  await page.keyboard.press('ArrowUp');
  await keyedTo(page, (now) => now === 'layout|Layout', 'Layout again, by the arrow up');
  await page.keyboard.press('End');
  const last = await keyedTo(page, (now) => !now.startsWith('layout'), 'the last line');
  await page.keyboard.press('ArrowDown');
  expect(`the arrow down to stay on the last line, got ${await focused(page)} after ${last}`, (await focused(page)) === last);
  await page.keyboard.press('Home');
  await keyedTo(page, (now) => now === '|What this view is called', "the view's name, by Home");
  await page.screenshot({ path: `${out}/toolslist-1-list.png` });
  await inside(page, 'the list');

  // ── Filter, by keys: a condition made in the panel is a chip under the view, and a draft ──
  while (!(await focused(page)).startsWith('filter|')) await page.keyboard.press('ArrowDown');
  expect(`Filter to say there is none, got ${await hint(page, 'filter')}`, (await hint(page, 'filter')) === 'None');
  await page.keyboard.press('Enter');
  await shows(page, 'Filter');
  expect('the way back at the head of a part', (await panel(page).getByRole('button', { name: 'Back to Settings' }).count()) === 1);
  await keyedTo(page, (now) => now === 'filter/add|Add a filter', 'Add a filter');
  await page.keyboard.press('Enter');
  await keyedTo(page, (now) => now === '|Filter by', 'the box the column is typed in');
  await page.keyboard.type('Status');
  await page.keyboard.press('Enter');
  await panel(page).locator('.tune-editor[data-filter="status"]').waitFor();
  await panel(page).locator('.tune-thing', { hasText: 'doing' }).locator('input').check();
  await rowsAre(page, ['1', '3', '5'], 'held to those doing, from the panel');
  const chip = page.locator('.view-chip[data-chip="status"]');
  await chip.waitFor();
  expect(`the condition made in the panel to be the chip under the view, got ${await chip.innerText()}`, /Status:\s*doing/.test(await chip.innerText()));
  const draft = page.locator('.view-drafted');
  await draft.waitFor();
  // Said in words where the row has room for its line, and else by its … (card 1113), whose menu says it.
  const whose = async () => `${await draft.innerText()} ${(await draft.locator('.view-draft-more').getAttribute('title').catch(() => null)) ?? ''}`;
  expect(`the change to be the reader's own until saved, got ${await whose()}`, (await whose()).includes('Only you see these changes'));
  await page.screenshot({ path: `${out}/toolslist-2-filter.png` });
  await inside(page, 'a condition of the filter');
  await page.keyboard.press('Escape');
  await shows(page, 'Filter');
  await keyedTo(page, (now) => now.startsWith('filter/0|'), 'the condition it came back from');
  expect(`the condition's line to say it, got ${await focused(page)}`, /Status: doing/.test(await focused(page)));
  await page.keyboard.press('Escape');
  await shows(page, 'Settings');
  await keyedTo(page, (now) => now === 'filter|Filter', 'Filter, which it came back from');
  expect(`Filter to say what is held to, got ${await hint(page, 'filter')}`, (await hint(page, 'filter')) === '1 filter');

  // ── Sort, by keys: a column typed and its way chosen, and Backspace back ──
  await page.keyboard.press('ArrowDown');
  await keyedTo(page, (now) => now === 'sort|Sort', 'Sort, under Filter');
  await page.keyboard.press('Enter');
  await shows(page, 'Sort');
  await keyedTo(page, (now) => now === '|Sort by', 'the box the column is typed in');
  await page.keyboard.type('Points');
  await page.keyboard.press('Enter');
  await panel(page).locator('.tune-sort select').nth(1).selectOption('down');
  await rowsAre(page, ['3', '1', '5'], 'sorted by points, most first, from the panel');
  await page.locator('.view-chip[data-chip="sort"]', { hasText: 'Points ↓' }).waitFor();
  await panel(page).getByRole('button', { name: /^Back to Settings/ }).focus();
  await page.keyboard.press('Backspace');
  await shows(page, 'Settings');
  await keyedTo(page, (now) => now === 'sort|Sort', 'Sort, which it came back from');
  expect(`Sort to say what it is sorted by, got ${await hint(page, 'sort')}`, (await hint(page, 'sort')) === 'Points ↓');

  // ── By the pointer: Group, Layout and Edit properties ──
  await line(page, 'group').click();
  await shows(page, 'Group');
  await panel(page).getByRole('radio', { name: 'Status', exact: true }).click();
  await page.locator('.table-main .bands-head').first().waitFor();
  expect('Status to be the group chosen', (await panel(page).getByRole('radio', { name: 'Status', exact: true }).getAttribute('aria-checked')) === 'true');
  await page.screenshot({ path: `${out}/toolslist-3-group.png` });
  await panel(page).getByRole('radio', { name: 'None', exact: true }).click();
  await page.locator('.table-main .bands-head').first().waitFor({ state: 'detached' });
  await panel(page).getByRole('button', { name: 'Back to Settings' }).click();
  await shows(page, 'Settings');

  await line(page, 'layout').click();
  await shows(page, 'Layout');
  await panel(page).getByRole('radio', { name: 'List', exact: true }).click();
  await page.locator('.table-main .rows-list').waitFor();
  const listed = await page.locator('.table-main .rows-list .rows-line .grow').allInnerTexts();
  expect(`the list held and sorted as the table was, got ${listed.join(', ')}`, listed.join(', ') === 'Ladders, Crates, Pallets');
  await page.screenshot({ path: `${out}/toolslist-4-layout.png` });
  await panel(page).getByRole('radio', { name: 'Table', exact: true }).click();
  await rowsAre(page, ['3', '1', '5'], 'a table again');
  await panel(page).getByRole('button', { name: 'Back to Settings' }).click();
  await shows(page, 'Settings');
  expect(`Layout to say it is a table, got ${await hint(page, 'layout')}`, (await hint(page, 'layout')) === 'Table');

  await panel(page).locator('.table-detail', { hasText: 'Edit properties' }).click();
  await shows(page, 'Edit properties');
  const columnsListed = await panel(page).locator('.table-detail[data-line^="edit/"] .truncate').allInnerTexts();
  expect(`every column of the table listed to be changed, got ${columnsListed.join(', ')}`, columnsListed.join(', ') === 'Title, Status, Points, Aisle');
  await panel(page).locator('.table-detail[data-line="edit/points"]').click();
  const name = panel(page).getByRole('textbox', { name: 'Name of Points' });
  await name.fill('Score');
  await name.press('Enter');
  await page.waitForFunction(() => [...document.querySelectorAll('.table-main table.grid thead .grid-head .truncate')].some((one) => one.textContent === 'Score'));
  expect('its type to be offered no change, being declared', (await panel(page).getByRole('button', { name: /^Change type/ }).count()) === 0);
  await page.screenshot({ path: `${out}/toolslist-5-property.png` });
  await page.keyboard.press('Escape');
  await shows(page, 'Edit properties');
  await panel(page).getByRole('button', { name: 'Add a property' }).click();
  const form = page.getByRole('dialog', { name: 'Add a column' });
  await form.getByLabel('What the column is called').fill('Shelf');
  await form.getByRole('button', { name: 'Add column' }).click();
  await form.waitFor({ state: 'detached' });
  await page.waitForFunction(() => [...document.querySelectorAll('.table-main table.grid thead .grid-head .truncate')].some((one) => one.textContent === 'Shelf'));
  await panel(page).locator('.table-detail[data-line="edit/shelf"]').waitFor();
  expect(`the table's heads to say the column called something else and the one added, got ${(await heads(page)).join(', ')}`, (await heads(page)).includes('Score') && (await heads(page)).includes('Shelf'));
  await panel(page).getByRole('button', { name: 'Back to Settings' }).click();
  await shows(page, 'Settings');

  // ── The draft taken away: the panel's lines say so, as the chips do ──
  // From the …'s menu where the draft is folded into one (card 1113).
  if (await draft.locator('.view-draft-more').count()) {
    await draft.locator('.view-draft-more').click();
    await page.locator('.row-menu').getByRole('menuitem', { name: 'Reset', exact: true }).click();
  } else await draft.getByRole('button', { name: 'Reset', exact: true }).click();
  await draft.waitFor({ state: 'detached' });
  await rowsAre(page, ['1', '2', '3', '4', '5'], 'the view as it is saved, once the draft is reset');
  await page.waitForFunction(() => document.querySelector('.table-details .table-detail[data-line="filter"] .hint')?.textContent === 'None');
  expect(`Sort to say None again, got ${await hint(page, 'sort')}`, (await hint(page, 'sort')) === 'None');
  expect('no chip under the view', (await page.locator('.view-chip').count()) === 0);

  // ── Dark and light ──
  await page.screenshot({ path: `${out}/toolslist-6-${scheme}.png` });
  const other = scheme === 'dark' ? 'light' : 'dark';
  await page.emulateMedia({ colorScheme: other });
  await line(page, 'filter').click();
  await panel(page).locator('.table-detail[data-line="filter/add"]').waitFor();
  await page.screenshot({ path: `${out}/toolslist-7-${other}-part.png` });
  await panel(page).getByRole('button', { name: 'Back to Settings' }).click();
  await shows(page, 'Settings');
  await page.screenshot({ path: `${out}/toolslist-8-${other}.png` });
  await page.emulateMedia({ colorScheme: scheme });

  // ── A phone: over the page, a part opened and a filter made by touch, its way back at its head ──
  const phone = await browser.newContext({ storageState: await context.storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await phone.newPage();
  await signIn(small);
  await small.locator('.view .table-main table.grid').or(atRest(small)).first().waitFor();
  if ((await panel(small).count()) === 0) await small.locator('.view .split > .view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true }).tap();
  await atRest(small).waitFor();
  await shows(small, 'Settings');
  const over = await small.evaluate(() => {
    const { left, right, bottom } = document.querySelector('.table-tools').getBoundingClientRect();
    return { left, right, bottom, width: window.innerWidth, height: window.innerHeight };
  });
  expect(`the panel to have the screen at a phone's width, got ${JSON.stringify(over)}`, over.left <= 0.5 && over.right >= over.width - 0.5 && over.bottom >= over.height - 0.5);
  expect('the way back to the table at the head of the list', (await panel(small).getByRole('button', { name: 'Back to the table' }).count()) === 1);
  await inside(small, 'the list on a phone');
  await small.screenshot({ path: `${out}/toolslist-9-phone.png` });
  await line(small, 'filter').tap();
  await shows(small, 'Filter');
  expect('in a part, the way back is to the list alone', (await panel(small).getByRole('button', { name: 'Back to the table' }).count()) === 0 && (await panel(small).getByRole('button', { name: 'Back to Settings' }).count()) === 1);
  await panel(small).locator('.table-detail[data-line="filter/add"]').tap();
  await panel(small).locator('.tune-pick-box').fill('Status');
  await small.keyboard.press('Enter');
  await panel(small).locator('.tune-thing', { hasText: 'todo' }).locator('input').tap();
  await small.locator('.view-drafted').waitFor({ state: 'attached' });
  await inside(small, 'a condition of the filter on a phone');
  await small.screenshot({ path: `${out}/toolslist-10-phone-filter.png` });
  await panel(small).getByRole('button', { name: 'Back to Filter' }).tap();
  await shows(small, 'Filter');
  await panel(small).getByRole('button', { name: 'Back to Settings' }).tap();
  await shows(small, 'Settings');
  expect(`Filter to say what is held to on the phone, got ${await hint(small, 'filter')}`, (await hint(small, 'filter')) === '1 filter');
  await panel(small).getByRole('button', { name: 'Back to the table' }).tap();
  await panel(small).waitFor({ state: 'detached' });
  await small.locator('.table-tools-leaving').waitFor({ state: 'detached' });
  await rowsAre(small, ['2'], 'the phone held to what is to do');
  await small.screenshot({ path: `${out}/toolslist-11-phone-back.png` });
  await phone.close();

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
console.log(`the Tools panel's list was walked by keys and by pointer, its parts opened and a draft made from them, on a phone too; pictures are in ${out}`);
