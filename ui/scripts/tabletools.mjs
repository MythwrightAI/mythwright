// The Tools panel beside a table: its one list, Settings, and the parts its lines open (Layout, Property visibility,
// Chart), from the top of the page.
//
//   DAEMON=../target/debug/factory node scripts/tabletools.mjs [out-dir]
//
// A project has a table of stock, a board and a library. Held here:
//
//   - the head's Tools button opens the panel beside the table, sliding in
//     and taking room, so that the table stays wholly in sight beside it
//     and nothing of the panel lies over it; it is at rest once in place;
//   - it is as tall as the page's area, from its top to its foot, and the
//     page's head narrows beside it, ending before it, whatever is laid out
//     and on a board and a library alike; the row of tabs over the page is
//     as it was;
//   - it opens at its list, Settings (headed so, as the gear's tip
//     says, card 1106), the view's settings first: Layout,
//     Property visibility, Filter, Sort, Load limit, Conditional colour, Chart and a link to the view; a
//     column left out under Property visibility is gone from the table
//     beside it at once, the view laid out as a list under Layout is a list
//     beside it, and laid out as a table again a table;
//   - the view filtered and sorted from the dropdowns under its tabs
//     (`viewtune.tsx`) while the panel is open beside it, in the table and in
//     the list alike;
//   - read again, the page has the panel open on the part it was left on,
//     there at once, and the table filtered and sorted as it was;
//   - its close button puts it away, giving the room back; the head has no
//     Layout button of its own, and the layout is chosen by opening the
//     panel again from Tools, at its Layout line;
//   - its list holds what the head's gear held, which is gone, after the
//     view's settings and the table's: a heading over each group's lines,
//     ending in when it was last edited; a line does what it says; and the
//     command Settings of this page opens the panel at its list, from the
//     palette;
//   - a board's panel stands beside it, the board sorted from its Sort, whose
//     order stands as a chip under its views, and its Settings its A/B testing,
//     its tables and what is done to it; a library's has its layout;
//     (the list walked by keys and by pointer, its parts and a draft made
//     from them, are `toolslist.mjs`'s);
//   - and at a phone's width the panel lies over the page as the drawer
//     does, with the way back at its head, which puts it away.
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// the Tools panel beside a table: opened from the head's Tools button it slides in and takes room, the table wholly
// beside it and nothing over it; it stands from the top of the page's area to its foot, the head level with it and
// ending before it, the row of tabs over both, on a table, a list, a board and a library; it is one list with no
// tabs, headed Settings as the gear's tip says and called so to whoever hears it (the panel Page settings, its list
// Settings, Details nowhere), the view's settings first (Layout, Property visibility, Filter, Sort, Group, Load
// limit, Conditional colour, Chart, Copy link to view), and no gear in the head; Aisle left out under Property
// visibility is gone from the table at once; the view's Filter dropdown holds it to those doing and its Sort orders
// them most points first (the column's head saying so) with the panel open; laid out as a list under Layout, the
// list is held and sorted the same, then a table again; read again, it is open on Chart at once with the rows as
// left; its close button gives the room back, the head has no Layout button, and opened again at its Layout line it
// has the ways to lay the view out; a table's Details in their groups (View settings, Table settings with Rename…,
// Save as type…, Edit properties, Automations and View archived rows, Data, Activity, Last edited; no Copy link but
// the view's), its Automations saying People write its rows and opening what declared it, and the palette's Settings
// of this page opening the panel there; a board sorted by Created, descending, from its Sort with the panel open (a
// chip under its views), and its Details hold its settings, data, tables and tools, Add a column asking about the
// columns; a library's has its layout, and Details with no CSV; at a phone's width it has the screen as the drawer
// does, its Details whole there, and its way back puts it away (`tabletools-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { openDetails, openLayout, openPart, openProperties } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'tabletools-data');
const home = join(out, 'tabletools-home');

const TABLES = blueprint({
  name: 'stock',
  description: 'A table of stock, to lay out, filter and sort from the Tools panel.',
  holds: ['projects', 'board'],
  steps: [{ key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] }, points: { type: 'number' }, aisle: { type: 'text' }, maker: { type: 'text' } } } }],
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
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Basket');
  await cli('board', 'add', 'shop', 'Trolley');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'welcome.md'), '# Welcome\n\nWhere the shop keeps its words.\n');
  await cli('apply', 'std/docs', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'stock', '--project', 'shop');
  for (const [title, status, points] of STOCK) await cli('record', 'add', 'shop', 'stock', `title=${title}`, `status=${status}`, `points=${points}`, `aisle=A${points}`, `maker=Maker ${points}`);
  // A channel of the shop's workspace and one of another, Ada in both: a shop table is pinned only among its own.
  await cli('channel', 'create', 'aisles', '--project', 'shop');
  await cli('workspace', 'create', 'Elsewhere');
  await cli('channel', 'create', 'far', '--workspace', 'elsewhere');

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
  /** Shows one of the project's things from the side panel, by what its line says. */
  const show = async (page, called, touch = false) => {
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
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name: called, exact: true }).first());
  };
  const panel = (page) => page.locator('.table-with > .table-tools');
  const atRest = (page) => page.locator('.table-with > .table-tools[data-rest]');
  const toolsButton = (page) => page.locator('.view .split > .view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true });
  /** The list's groups, each by its heading and what its lines say. */
  const groups = (page) =>
    panel(page)
      .locator('.table-details')
      .evaluate((part) => [...part.querySelectorAll('.tools-group')].map((group) => `${group.dataset.heading}: ${[...group.querySelector('.table-details-lines').children].map((one) => (one.matches('.table-detail') ? [...one.querySelectorAll('.truncate, .hint')].map((bit) => bit.textContent).join(' ') : one.textContent).replace(/\s+/g, ' ').trim()).join(' | ')}`));
  /** The list's groups once `ok` holds of them, as what is read for them comes; what they were, where it never does. */
  const groupsWhen = async (page, ok) => {
    for (let tries = 0; ; tries += 1) {
      const now = await groups(page);
      if (ok(now) || tries > 200) return now;
      await page.evaluate(() => new Promise((done) => setTimeout(done, 50)));
    }
  };
  /**
   * The panel by its boxes against the page's area it is beside (`.view`): from its top to its foot, the page's head
   * ending before it and starting at the top too, and the row of tabs over the page left over it.
   */
  const fromTop = async (page, where) => {
    const at = await page.evaluate(() => {
      const box = (one) => {
        if (!one) return null;
        const { left, top, right, bottom } = one.getBoundingClientRect();
        return { left, top, right, bottom };
      };
      const panel = document.querySelector('.view .table-with > .table-tools');
      const view = panel?.closest('.view');
      // A table's head has its project's path above it (card 1112): the two together are what starts at the top.
      const path = view?.querySelector('.table-main > .sametab-trail');
      return { view: box(view), panel: box(panel), head: box(view?.querySelector('.split > .view-head')), top: box(path ?? view?.querySelector('.split > .view-head')), tabs: box(document.querySelector('.tabs')) };
    });
    const told = JSON.stringify(at);
    expect(`${where}: the panel, its page and its head to be drawn, got ${told}`, at.view && at.panel && at.head);
    expect(`${where}: the panel to start at the top of the page's area, level with its head (its path above it), got ${told}`, Math.abs(at.panel.top - at.view.top) <= 0.5 && Math.abs(at.top.top - at.view.top) <= 0.5);
    expect(`${where}: the panel to reach the foot of the page's area, got ${told}`, Math.abs(at.panel.bottom - at.view.bottom) <= 0.5);
    expect(`${where}: the head's row to end before the panel, got ${told}`, at.head.right <= at.panel.left + 0.5);
    expect(`${where}: the row of tabs to be over the page and the panel, got ${told}`, !at.tabs || at.tabs.bottom <= at.panel.top + 0.5);
  };
  /** Waits for the panel's head to say what shows: Settings at its list, else the part's name. */
  const shownTab = (page, name) => page.waitForFunction((name) => document.querySelector('.table-tools .tools-title')?.textContent === name, name);
  const heads = (page) => page.locator('.table-main table.grid thead th[data-column] .grid-head .truncate').allInnerTexts();
  /** The rows of the table beside the panel, by their numbers, once they are as wanted. */
  const rowsAre = (page, wanted, what) =>
    page
      .waitForFunction((wanted) => [...document.querySelectorAll('.table-main table.grid tbody tr[data-row]')].map((one) => one.dataset.row.replace(/^shop-stock-/, '')).join(' ') === wanted, wanted.join(' '), { timeout: 10_000 })
      .catch(async () => expect(`${what}: rows ${wanted.join(' ')}, got ${(await page.locator('.table-main table.grid tbody tr[data-row]').evaluateAll((all) => all.map((one) => one.dataset.row))).join(' ')}`, false));
  /** The panel beside what the page draws of its records, by their boxes: the two side by side, nothing of either over the other, both in the window. */
  const besideIt = async (page, where, body = '.table-main table.grid') => {
    const at = await page.evaluate((body) => {
      const box = (selector) => {
        const one = document.querySelector(selector);
        if (!one) return null;
        const { left, top, right, bottom, width } = one.getBoundingClientRect();
        return { left, top, right, bottom, width };
      };
      const head = document.querySelector('.table-main table.grid thead th[data-column]');
      const point = head ? head.getBoundingClientRect() : null;
      const under = point ? document.elementFromPoint(point.left + point.width / 2, point.top + point.height / 2) : null;
      return { window: window.innerWidth, wide: document.documentElement.scrollWidth, main: box('.table-with > .table-main'), panel: box('.table-with > .table-tools'), body: box(body), scroller: box('.table-main .grid-scroll'), headSeen: head ? head.contains(under) : null };
    }, body);
    expect(`${where}: the panel and what it is beside to be drawn, got ${JSON.stringify(at)}`, at.main && at.panel && at.body);
    expect(`${where}: the panel to take room beside the table, at its right, and it is at ${JSON.stringify(at.panel)} beside ${JSON.stringify(at.main)}`, at.panel.left >= at.main.right - 0.5 && at.panel.right <= at.window + 0.5);
    expect(`${where}: the table to keep the greater share, got ${at.main.width} beside ${at.panel.width}`, at.main.width > at.panel.width);
    expect(`${where}: what is drawn of the records to be inside the room left to it, and it is at ${JSON.stringify(at.body)} in ${JSON.stringify(at.main)}`, at.body.left >= at.main.left - 0.5 && Math.min(at.body.right, at.scroller?.right ?? at.body.right) <= at.main.right + 0.5);
    expect(`${where}: a column's head to be seen, nothing over it`, at.headSeen !== false);
    expect(`${where}: the page no wider than the window, got ${at.wide} in ${at.window}`, at.wide <= at.window);
    await fromTop(page, where);
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  await signIn(page);
  await show(page, 'Stock');
  await page.getByRole('heading', { name: 'Stock', level: 1 }).waitFor();
  await rowsAre(page, ['1', '2', '3', '4', '5'], 'the stock as it was added');
  expect('no panel before it is asked for', (await panel(page).count()) === 0);

  // Opened from the head, it slides in beside the table and is at rest there, at its list, called what the gear's tip
  // calls it (card 1106: it was Details, under a gear whose tip said Settings).
  expect(`the gear's tip to say Settings, got ${await toolsButton(page).getAttribute('title')}`, (await toolsButton(page).getAttribute('title')) === 'Settings');
  await toolsButton(page).click();
  await panel(page).waitFor();
  expect('the panel to slide in as it is opened', (await page.locator('.table-tools.table-tools-coming').count()) === 1);
  await atRest(page).waitFor();
  expect('the head button to say the panel is open', (await toolsButton(page).getAttribute('aria-pressed')) === 'true');
  await shownTab(page, 'Settings');
  expect('no tabs in the panel: it is one list', (await panel(page).getByRole('tab').count()) === 0);
  expect('the panel and its list called Settings to whoever hears them, and Details nowhere', (await page.getByRole('complementary', { name: 'Page settings', exact: true }).count()) === 1 && (await panel(page).getByRole('region', { name: 'Settings', exact: true }).count()) === 1 && (await panel(page).getByText('Details', { exact: true }).count()) === 0);
  const viewLines = await groupsWhen(page, (now) => now.length > 0);
  expect(`the view's settings first, in Notion's order, got ${viewLines[0]}`, /^View settings: Layout Table \| Property visibility \d+ of \d+ shown \| Filter None \| Sort None( \| Group \S+)? \| Dependencies (On|Off) \| Load limit 50 per page \| Conditional colour None \| Chart \| Copy link to view$/.test(viewLines[0]));
  expect('no gear in the head of a page with a Tools panel', (await page.locator('.view .view-head').getByRole('button', { name: 'More for this page', exact: true }).count()) === 0);
  await besideIt(page, 'opened');
  await page.screenshot({ path: `${out}/tabletools-1-opened.png` });

  // A column left out in the panel, under Property visibility, is gone from the table beside it, the panel still open.
  expect('the column Aisle in the table to begin with', (await heads(page)).includes('Aisle'));
  await openProperties(page);
  await shownTab(page, 'Property visibility');
  await panel(page).getByRole('switch', { name: 'Aisle', exact: true }).click();
  await page.waitForFunction(() => ![...document.querySelectorAll('.table-main table.grid thead .grid-head .truncate')].some((one) => one.textContent === 'Aisle'));
  expect('the switch for Aisle to be off', !(await panel(page).getByRole('switch', { name: 'Aisle', exact: true }).isChecked()));
  await besideIt(page, 'with a column left out');
  await page.screenshot({ path: `${out}/tabletools-2-column.png` });

  // Filter, from its dropdown beside the panel: the view held to those doing.
  const dropdown = (page) => page.locator('.dropdown[role="dialog"]');
  const picked = async (page, button, name) => {
    await page.locator(`.view ${button}`).first().click();
    await dropdown(page).locator('.tune-pick-box').fill(name);
    await page.keyboard.press('Enter');
  };
  await picked(page, '.view-filter-open', 'Status');
  await dropdown(page).locator('.tune-thing', { hasText: 'doing' }).locator('input').check();
  await page.keyboard.press('Escape');
  await rowsAre(page, ['1', '3', '5'], 'held to those doing');
  await besideIt(page, 'filtered');
  await page.screenshot({ path: `${out}/tabletools-3-filtered.png` });

  // Sort, from its dropdown: most points first, which the column's head says too.
  await picked(page, '.view-sort-open', 'Points');
  await dropdown(page).locator('.tune-sort select').nth(1).selectOption('down');
  await page.keyboard.press('Escape');
  await rowsAre(page, ['3', '1', '5'], 'sorted by points, most first');
  const pointsHead = page.locator('.table-main table.grid thead th[data-column]', { has: page.locator('.grid-head .truncate', { hasText: /^Points$/ }) });
  expect('the head of Points to say it is sorted, greatest first', (await pointsHead.getAttribute('aria-sort')) === 'descending');
  await besideIt(page, 'sorted');
  await page.screenshot({ path: `${out}/tabletools-4-sorted.png` });

  // The layout as a list beside the panel, filtered and sorted the same; then a table again.
  await openLayout(page);
  await panel(page).getByRole('radio', { name: 'List', exact: true }).click();
  await page.locator('.table-main .rows-list').waitFor();
  expect('no table drawn once the view is a list', (await page.locator('.table-main table.grid').count()) === 0);
  const lines = await page.locator('.table-main .rows-list .rows-line .grow').allInnerTexts();
  expect(`the list held and sorted as the table was, got ${lines.join(', ')}`, lines.join(', ') === 'Ladders, Crates, Pallets');
  await besideIt(page, 'laid out as a list', '.table-main .rows-list');
  expect('the layout tile List to be chosen', (await panel(page).getByRole('radio', { name: 'List', exact: true }).getAttribute('aria-checked')) === 'true');
  await page.screenshot({ path: `${out}/tabletools-5-list.png` });
  await panel(page).getByRole('radio', { name: 'Table', exact: true }).click();
  await rowsAre(page, ['3', '1', '5'], 'a table again');
  expect('Aisle still left out', !(await heads(page)).includes('Aisle'));

  // Read again on Chart: the panel is open there at once, the table as it was left.
  await openPart(page, /^Chart$/);
  await shownTab(page, 'Chart');
  await page.reload();
  await page.locator('.panes').waitFor();
  await atRest(page).waitFor();
  await shownTab(page, 'Chart');
  expect('the panel there at once, not sliding in, when the page is read again', (await page.locator('.table-tools.table-tools-coming').count()) === 0);
  await rowsAre(page, ['3', '1', '5'], 'read again');
  await besideIt(page, 'read again');
  await page.screenshot({ path: `${out}/tabletools-6-reloaded.png` });

  // Put away by its close button, the room given back; opened again from Tools, at its Layout line, which is where the
  // layout is chosen: the head has no Layout button of its own.
  const wideBefore = await page.locator('.table-with > .table-main').evaluate((one) => one.getBoundingClientRect().width);
  await panel(page).getByRole('button', { name: 'Close settings' }).click();
  await panel(page).waitFor({ state: 'detached' });
  await page.locator('.table-tools-leaving').waitFor({ state: 'detached' });
  const wideAfter = await page.locator('.table-with > .table-main').evaluate((one) => one.getBoundingClientRect().width);
  expect(`the table to have the room back, ${wideBefore} then ${wideAfter}`, wideAfter > wideBefore + 100);
  expect('the head button to say the panel is put away', (await toolsButton(page).getAttribute('aria-pressed')) === 'false');
  expect('no Layout button in the head of a page with a Tools panel', (await page.locator('.view-head').getByRole('button', { name: /^Layout/ }).count()) === 0);
  const laying = await openLayout(page);
  await atRest(page).waitFor();
  await shownTab(page, 'Layout');
  expect('the Layout tab to hold the ways the view can be laid out', (await laying.getByRole('radio').count()) > 1);
  expect('no layout popover anywhere', (await page.getByRole('dialog', { name: 'Layout' }).count()) === 0);
  await besideIt(page, 'opened again on Layout');

  // Settings: the view's settings, the table's, and what the gear held, in groups, ending in when it was last edited; a
  // line does what it says.
  await openDetails(page);
  await shownTab(page, 'Settings');
  // What declared it and who edited it last are read as the list is drawn, and said once they are.
  const stock = await groupsWhen(page, (now) => now.some((one) => one.startsWith('Last edited')));
  expect(`a shop table pinned to a channel of the shop's workspace and none of another's, got ${JSON.stringify(stock.filter((one) => one.startsWith('Pin')))}`, stock.some((one) => one.startsWith('Pin: Pin to #aisles')) && !stock.some((one) => one.includes('#far')));
  expect(
    `the table's Settings in their order, with no Copy link but the view's, got ${stock.join(' || ')}`,
    /^View settings: Layout Table/.test(stock[0]) && stock[1] === 'Table settings: Rename… | Rows written by People | Save as type… | Edit properties 5 properties | Automations | View archived rows | Remove table…' && stock[2] === 'Data: Export as CSV 5 rows | Import or merge a CSV…' && /^Activity: Analytics who looked, who did what \| Activity of Shop \| Measurements of Shop$/.test(stock.at(-2)) && /^Last edited: (Ada · )?\d/.test(stock.at(-1)) && !stock.some((one) => /Copy link(?! to view)/.test(one)),
  );
  await besideIt(page, 'on Settings');
  await page.screenshot({ path: `${out}/tabletools-6b-details.png` });
  await openPart(page, 'Automations');
  await panel(page).getByText('People write its rows', { exact: true }).waitFor();
  // What declared it is shown in the table's place, under a path back to it (card 799), which brings the panel back as it was.
  await panel(page).locator('[data-source]').click();
  await page.locator('.view .blueprint-page[data-blueprint^="stock"]').waitFor();
  await page.locator('.view:not([data-away]) .sametab-trail .sametab-back').click();
  await atRest(page).waitFor();
  await shownTab(page, 'Automations');
  await panel(page).getByRole('button', { name: 'Back to Settings' }).click();
  await shownTab(page, 'Settings');
  // Put away, the command opens it again at Settings, from the palette.
  await panel(page).getByRole('button', { name: 'Close settings' }).click();
  await panel(page).waitFor({ state: 'detached' });
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('Settings of this page');
  await page.keyboard.press('Enter');
  await atRest(page).waitFor();
  await shownTab(page, 'Settings');

  // A board: its own panel, put away; sorted from its Sort, newest first, which stands as a chip under its views.
  await show(page, 'Board');
  await page.locator('.board .card').first().waitFor();
  expect('the board to have its own panel, put away', (await panel(page).count()) === 0);
  await toolsButton(page).click();
  await atRest(page).waitFor();
  await picked(page, '.view-sort-open', 'Created');
  await dropdown(page).locator('.tune-sort select').nth(1).selectOption('down');
  await page.keyboard.press('Escape');
  await page.locator('.view-chip[data-chip="sort"]', { hasText: 'Created ↓' }).waitFor();
  // By what the faces say and not as drawn: a card out of sight is not drawn (`content-visibility`). The chip says
  // the sort as it is chosen; the cards follow once the view is saved so.
  await page.waitForFunction(() => [...document.querySelector('.board .column').querySelectorAll('.card .id')].map((one) => one.textContent).join(' ') === 'shop-2 shop-1', null, { timeout: 10_000 }).catch(() => undefined);
  const order = await page.locator('.board .column').first().locator('.card .id').allTextContents();
  expect(`the board's cards newest first, got ${order.join(' ')}`, order.join(' ') === 'shop-2 shop-1');
  const board = await page.evaluate(() => {
    const [main, tools] = ['.table-with > .table-main', '.table-with > .table-tools'].map((one) => document.querySelector(one).getBoundingClientRect());
    return { main: main.right, tools: tools.left };
  });
  expect(`the board's panel beside it, got ${JSON.stringify(board)}`, board.tools >= board.main - 0.5);
  await fromTop(page, 'beside a board');
  await page.screenshot({ path: `${out}/tabletools-7-board.png` });
  await openDetails(page);
  await panel(page).locator('.table-details .tools-group[data-heading="Last edited"]').waitFor();
  const boardSays = await groups(page);
  const SAYS = "A card worked several ways at once, each contender in a place of its own, judged as its test says, and the winner's work taken on to review.";
  expect(
    `the board's Settings: no A/B testing without a fleet, its data, tables and what is done to it, got ${boardSays.join(' || ')}`,
    boardSays.some((one) => one === 'Data: Export as CSV 2 cards | Import or merge a CSV…') &&
      boardSays.some((one) => /^Tables: /.test(one)) &&
      boardSays.some((one) => one === 'Board: Add a card to backlog | Add a column after done | Arrange the columns | Change their order, or take one away.') &&
      boardSays.some((one) => /^Board settings: (Card types \| )?Edit properties /.test(one)) &&
      !boardSays.some((one) => /Copy link(?! to view)/.test(one)),
  );
  expect('the board\'s A/B testing said to need a fleet, or not offered', !boardSays.some((one) => one.startsWith('A/B testing:')) || boardSays.some((one) => one.startsWith('A/B testing:') && !one.includes(SAYS)));
  await fromTop(page, 'beside a board, on Settings');
  await page.screenshot({ path: `${out}/tabletools-7b-board-details.png` });
  await panel(page).getByRole('button', { name: /^Add a column/ }).click();
  const columns = page.locator('.modal').filter({ has: page.getByRole('button', { name: 'Cancel', exact: true }) });
  await columns.waitFor();
  // It opens with the new column's name being written, its offers open under it: Escape puts those away, and then it.
  for (let tries = 0; (await columns.count()) > 0 && tries < 10; tries += 1) {
    await page.keyboard.press('Escape');
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  }
  await columns.waitFor({ state: 'detached' });

  // A library: its layout in the panel beside its documents.
  await show(page, 'Docs');
  await page.getByRole('heading', { name: /^Shop docs/i, level: 1 }).waitFor();
  await toolsButton(page).click();
  await atRest(page).waitFor();
  await shownTab(page, 'Settings');
  await openLayout(page);
  expect('the library to be laid out as a list in its panel', (await panel(page).getByRole('radio', { name: 'List', exact: true }).getAttribute('aria-checked')) === 'true');
  await fromTop(page, 'beside a library');
  await page.screenshot({ path: `${out}/tabletools-8-library.png` });
  await openDetails(page);
  await panel(page).locator('.table-details .tools-group[data-heading="Activity"]').waitFor();
  const docSays = await groups(page);
  expect(`the library's Settings: what is known of it, with no data to write out, got ${docSays.join(' || ')}`, !docSays.some((one) => one.startsWith('Data:')) && docSays.some((one) => /^Library settings: Edit properties /.test(one)) && docSays.some((one) => /^Activity: Analytics/.test(one)));
  await page.screenshot({ path: `${out}/tabletools-8b-library-details.png` });
  await openLayout(page);

  // A phone: the stock shown last, and so first on the phone, with its panel open as it was left; there it lies over the
  // page as the drawer does, the way back at its head, and the head's button brings it back.
  await page.locator('.tab', { hasText: 'Shop stock' }).click();
  await atRest(page).waitFor();
  const phone = await browser.newContext({ storageState: await context.storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await phone.newPage();
  await signIn(small);
  await atRest(small).waitFor();
  // Left on Settings, where the command opened it.
  await shownTab(small, 'Settings');
  const over = await small.evaluate(() => {
    const { left, top, right, bottom } = document.querySelector('.table-tools').getBoundingClientRect();
    return { left, top, right, bottom, width: window.innerWidth, height: window.innerHeight, position: getComputedStyle(document.querySelector('.table-tools')).position };
  });
  expect(`the panel to have the screen at a phone's width, got ${JSON.stringify(over)}`, over.position === 'fixed' && over.left <= 0.5 && over.right >= over.width - 0.5 && over.bottom >= over.height - 0.5);
  await small.screenshot({ path: `${out}/tabletools-9-phone.png` });
  await panel(small).getByRole('button', { name: 'Back to the table' }).tap();
  await panel(small).waitFor({ state: 'detached' });
  await small.locator('.table-tools-leaving').waitFor({ state: 'detached' });
  await small.locator('.table-main table.grid').waitFor();
  await small.screenshot({ path: `${out}/tabletools-10-phone-back.png` });
  await toolsButton(small).tap();
  await atRest(small).waitFor();
  await openPart(small, /^Chart$/, 'tap');
  await shownTab(small, 'Chart');
  await small.screenshot({ path: `${out}/tabletools-11-phone-chart.png` });
  // Its Settings on a phone, over the page: when it was edited, which the head does not say there, is among them.
  await openDetails(small, 'tap');
  await panel(small).locator('.table-details .tools-group[data-heading="Last edited"]').waitFor();
  const phoneDetails = await small.evaluate(() => {
    const part = document.querySelector('.table-details').getBoundingClientRect();
    return { left: part.left, right: part.right, width: window.innerWidth, wide: document.documentElement.scrollWidth };
  });
  expect(`the Details inside the screen on a phone, got ${JSON.stringify(phoneDetails)}`, phoneDetails.left >= 0 && phoneDetails.right <= phoneDetails.width + 0.5 && phoneDetails.wide <= phoneDetails.width);
  await small.screenshot({ path: `${out}/tabletools-12-phone-details.png` });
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
console.log(`the Tools panel beside a table held its layout, filter, sort and details, from the top of the page; pictures are in ${out}`);
