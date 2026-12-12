// A view read a page at a time, its load limit (`ui/src/paging.ts`,
// `views/pagedrows.tsx`, `views/boardpages.tsx`), 50 rows a page where it
// says nothing, and a window at a time where it says Off.
//
//   DAEMON=../target/debug/factory node scripts/paged.mjs [out-dir]
//
// A project has a table of runs (`ROWS` of them, six thousand where nothing
// is said: more than a page reads whole) whose view everybody sees, and a
// board one column of which has `CARDS` cards. Held here, by what the page
// shows and what it asks of the daemon:
//
//   - a view that says nothing is paged, 50 rows: "Page 1 of 120" at its
//     foot, no more than a page drawn, every reading held inside the page,
//     and no draft; a table with fewer rows than a page shows no pager, and
//     a board laid out as a table is paged alike;
//   - the Tools panel's Load limit line says so; Off in it is the reader's
//     own draft, said as nought, and the table then asks for its rows a
//     window at a time, never more than a reading answers, and never the
//     whole table, also as it is scrolled to its middle; Default in it is
//     the view saying nothing again, and no draft;
//   - the control beside the pager says 50 per page and drops down the same
//     choices: 75 chosen by the pointer, 100 by the keys (which are on the
//     control again after), another number typed, and Off;
//   - the reader's own setting (Rows per page) says what a view that says
//     nothing shows: Off and 75 of it worn at once;
//   - chosen at 50 a page, the view is the reader's own draft;
//   - a row added from page one of a table with two pages is brought into
//     view on the second; a row opened by its address, on no page shown, is
//     opened into its form over the table;
//   - Next and Previous by their buttons and by Alt and Page Down or Page Up
//     turn a page: its rows the page's, from its top, and what is asked
//     inside the page alone; words searched for go back to the first page;
//   - the page's number is a small field with no edge at rest: 37 typed and
//     Enter goes to page 37, read inside its ends; 500, 0, "ten" and 2.5
//     go nowhere and the field says 37 again; Escape lets a half typed
//     number go; 120 is the last page, Next closed there (card 878);
//   - saved for everyone, the size survives the page read again, at page one;
//   - the board laid out in columns with 25 a page: the board read with each
//     column's first 25, the long column's pager at its foot, its next page
//     read by itself by the rank of its first card, by the button and by the
//     keys from one of its cards; a card added while page 2 shows, ranked
//     onto page 1, not shown there and one placed among page 2's cards
//     shown in its place, the column counting both;
//   - at a phone's width the table's pager in the window, a page turned and
//     a size chosen beside it by touch, nothing wider than the screen.
//
// The environment variables are those of walkthrough.mjs. Several may be
// run at once, each with a folder of its own under `out-dir`.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a view read a page at a time (`paging.ts`, `views/pagedrows.tsx`,
// `views/pagesize.tsx`, `views/boardpages.tsx`): a table of six thousand runs
// whose view says nothing paged at 50 with no draft, every reading held inside
// the page; Off in the Tools panel kept as nought and read a window at a time
// as it is scrolled, never whole; Default there saying nothing again; the
// control beside the pager by the pointer (75) and the keys (100, the keyboard
// on it again), a number typed and Off; the reader's own setting (Rows per
// page) worn at once by a view that says nothing; no pager on a table of fewer
// rows than a page; a row added from page one of two brought into view on the
// second; a row opened by its address over the table, the table turned to its
// page and the row marked (card 976); 50 a page chosen, a draft; Next and
// Previous by their buttons and by Alt and Page Down or Page Up, each page from
// its top and read inside its ends; the page's number typed (card 878): a small
// field with no edge at rest, 37 and Enter going to page 37 from its top and
// read inside its ends, 500, 0, "ten" and 2.5 going nowhere, Escape letting a
// half typed number go, 120 the last with Next closed, 1 the first again
// (`paged-2-typed-*.png`, `SCHEME=light` too); saved for everyone and read
// again at page one; words searched for going back to page one; a board laid
// out as a table paged, and its columns not until the view says 25: the board
// read with each column's first 25, the long column's next pages read by the
// rank of their first card by the button and by the keys from a card; a card
// added while a column shows page 2 and ranked onto page 1 not shown there, and
// one placed among page 2's cards shown in its place, the column counting both;
// and on a phone the pager in the window, a page turned and a size chosen by
// touch (`paged-*.png`). `ROWS=<n>` and `CARDS=<n>` set how many. A check of a
// table drawn as it is scrolled turns pages off first for who looks
// (`scripts/unpaged.mjs`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';
import { draftDo } from './drafted.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const ROWS = Number(process.env.ROWS ?? 6_000);
const CARDS = Number(process.env.CARDS ?? 130);
const own = `paged-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'runs',
  description: "A table of runs whose view everybody sees, a row for each, as a script's command keeps them; tasks of two pages, and a few notes.",
  holds: ['projects'],
  steps: [
    { key: 'runs', do: 'collection.ensure', with: { name: 'runs', fields: { title: { type: 'text', required: true }, seconds: { type: 'number' } }, views: { runs: { kind: 'table' } } } },
    { key: 'tasks', do: 'collection.ensure', with: { name: 'tasks', fields: { title: { type: 'text', required: true } }, views: { tasks: { kind: 'table' } } } },
    { key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true } }, views: { notes: { kind: 'table' } } } },
  ],
});
const pad = (n) => String(n).padStart(6, '0');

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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'runs', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const send = (path, body) =>
    fetch(`${url}/api${path}`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(body) }).then(async (answer) => {
      if (!answer.ok) throw new Error(`${path} was refused: ${answer.status} ${await answer.text()}`);
      return answer.json();
    });
  const fill = async (count, one) => {
    let next = 0;
    await Promise.all(
      Array.from({ length: 16 }, async () => {
        while (next < count) await one(next++);
      }),
    );
  };
  await fill(ROWS, (nth) => send('/collections/shop/runs/records', { fields: { title: `Run ${pad(nth + 1)}`, seconds: (nth * 37) % 1000 } }));
  for (let nth = 0; nth < 60; nth += 1) await send('/collections/shop/tasks/records', { fields: { title: `Task ${pad(nth + 1)}` } });
  for (let nth = 0; nth < 12; nth += 1) await send('/collections/shop/notes/records', { fields: { title: `Note ${pad(nth + 1)}` } });
  const columns = (await (await fetch(`${url}/api/board/shop`, { headers: { authorization: `Bearer ${key}` } })).json()).columns;
  const long = columns[0];
  // Added one after another, so that the column's order is the order they were added in.
  for (let nth = 0; nth < CARDS; nth += 1) await send('/board/shop/items', { title: `Card ${pad(nth + 1)}`, status: long });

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
  /** What the page asked of the daemon, in order. */
  const asked = [];

  const opened = async (context, touch = false) => {
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (request) => asked.push(request.url()));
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
  /** Opens one of the project's things from the side panel: its runs, or its board. */
  const show = async (page, name, touch = false) => {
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
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name, exact: true }).first());
  };
  const grid = (page) => page.locator('.split table.grid').first();
  const rows = (page) => grid(page).locator('tbody tr[data-row]');
  /** The windows of the runs asked for since `from`: where each is read from and how many. */
  const readings = (from) =>
    asked
      .slice(from)
      .filter((one) => /\/api\/collections\/shop\/runs\/rows\?/.test(one))
      .map((one) => new URL(one).searchParams)
      .filter((said) => !said.has('ids'))
      .map((said) => ({ at: said.has('at') ? Number(said.get('at')) : said.has('after') || said.has('before') ? null : 0, limit: Number(said.get('limit') ?? 100), on: said.has('after'), back: said.has('before') }));
  const wholeReads = (from) => asked.slice(from).filter((one) => /\/api\/collections\/shop\/runs\/records(\?|$)/.test(one));
  /**
   * Waits for the table's rows drawn to be the runs numbered `first` to `last`, in order, every one between read: the
   * view goes by the order rows were added in, each a number after the last (made sixteen at once, their titles are
   * not in that order).
   */
  const pageIs = (page, first, last, what) =>
    page
      .waitForFunction(
        ([first, last]) => {
          const numbers = [...document.querySelectorAll('.split table.grid tbody tr[data-row]')].map((one) => Number(one.dataset.row.split('-').at(-1)));
          return numbers.length === last - first + 1 && numbers.every((number, nth) => number === first + nth) && !document.querySelector('.split table.grid tbody tr.grid-room');
        },
        [first, last],
        { timeout: 15_000 },
      )
      .catch(async () => {
        const ids = await page.locator('.split table.grid tbody tr[data-row]').evaluateAll((all) => all.map((one) => one.dataset.row));
        expect(`${what}: runs ${first} to ${last}, got ${ids[0]} to ${ids.at(-1)} (${ids.length} rows)`, false);
      });
  // What the pager says, its page's number being a field (card 878): the words, with what the field holds where it stands.
  const pagerSaid = (said) => [...said.childNodes].map((one) => (one.tagName === 'INPUT' ? one.value : one.textContent)).join('').replace(/\s+/g, ' ').trim();
  const pagerSays = (page, words, of = '*') =>
    page
      .waitForFunction(
        ([of, words, said]) => [...document.querySelectorAll(`.split [data-pager="${of}"] .pager-said`)].some((one) => new RegExp(`^${words}$`).test(new Function('said', `return (${said})(said)`)(one))),
        [of, words, pagerSaid.toString()],
        { timeout: 15_000 },
      )
      .catch(async () => expect(`the pager to say ${words}, it says ${await page.locator(`.split [data-pager="${of}"] .pager-said`).first().evaluate((one, said) => new Function('said', `return (${said})(said)`)(one), pagerSaid.toString()).catch(() => 'nothing')}`, false));
  /** Every window asked since `from` held inside `[start, end)`, at most `size` each. */
  const heldTo = (from, start, end, size, what) => {
    const got = readings(from);
    const outside = got.filter((one) => one.limit > size || (one.at !== null && (one.at < start || one.at + one.limit > end)));
    expect(`${what}: every reading inside rows ${start} to ${end}, got ${JSON.stringify(outside)}`, outside.length === 0);
    expect(`${what}: nothing read whole`, wholeReads(from).length === 0);
    return got;
  };
  const panel = (page) => page.locator('.table-with > .table-tools');
  const line = (page, at) => panel(page).locator(`.table-details .table-detail[data-line="${at}"]`);
  const toolsShown = async (page) => {
    await page.locator('.view .view-head h1').first().click();
    await page.keyboard.press('Control+Shift+P');
    await page.locator('.commands-dialog').waitFor();
    await page.keyboard.type('Settings of this page');
    await page.keyboard.press('Enter');
    await page.locator('.table-with > .table-tools[data-rest]').waitFor();
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context);
  await show(page, 'Runs');
  await page.getByRole('heading', { name: 'Runs', level: 1 }).waitFor();
  await grid(page).locator('tfoot .grid-count[data-counted="whole"]').waitFor();
  await rows(page).first().waitFor();

  // ---- a view that says nothing: 50 rows a page, and nothing of the view changed
  const pager = (of = '*') => page.locator(`.split [data-pager="${of}"]`);
  const hint = async () => (await line(page, 'load').locator('.hint').textContent()) ?? '';
  const draft = async () => (await (await fetch(`${url}/api/collections/shop/runs/views`, { headers: { authorization: `Bearer ${key}` } })).json()).drafts?.find((one) => one.name === 'runs');
  await pagerSays(page, 'Page 1 of 120');
  await pageIs(page, 1, 50, 'the first page of a view that says nothing');
  heldTo(0, 0, 50, 50, 'the first page of a view that says nothing');
  expect('no draft of a view nobody changed', (await page.locator('.view-drafted').count()) === 0);
  expect(`the control beside the pager to say 50 per page, got ${await pager().locator('.pager-size').innerText()}`, (await pager().locator('.pager-size').innerText()).startsWith('50 per page'));

  // ---- Off, from the Tools panel: a draft that says so, a window at a time, the whole table never
  await toolsShown(page);
  expect(`the Load limit line to say 50 per page, got ${await hint()}`, (await hint()) === '50 per page');
  await line(page, 'load').click();
  await panel(page).locator('.tools-title', { hasText: 'Load limit' }).waitFor();
  const radio = (within, name) => within.getByRole('radio', { name, exact: true });
  expect('Default chosen where the view says nothing', (await radio(panel(page), 'Default: 50 per page').getAttribute('aria-checked')) === 'true');
  await page.screenshot({ path: `${out}/paged-1-load.png` });
  let from = asked.length;
  await radio(panel(page), 'Off').click();
  await page.locator('.view-drafted').waitFor();
  await pager().waitFor({ state: 'detached' });
  expect(`Off kept as said, got ${JSON.stringify(await draft())}`, (await draft())?.pages === 0);
  expect(`at most two hundred rows drawn, got ${await rows(page).count()}`, (await rows(page).count()) <= 200);
  await page.locator('.split .grid-scroll').evaluate((box) => (box.scrollTop = box.scrollHeight / 2));
  await page.waitForFunction(() => Number(document.querySelector('.split table.grid tbody tr[data-row]')?.dataset.rank ?? 0) > 1000);
  const windows = readings(from);
  expect(`windows read as scrolled, at most a hundred each, got ${JSON.stringify(windows)}`, windows.length >= 1 && windows.every((one) => one.limit <= 100) && windows.some((one) => one.at !== null && one.at > 1000));
  expect('the table never read whole', wholeReads(0).length === 0);
  // Default: the view says nothing again, which is the view as it is saved.
  await radio(panel(page), 'Default: 50 per page').click();
  await page.locator('.view-drafted').waitFor({ state: 'detached' });
  await pagerSays(page, 'Page 1 of 120');
  await pageIs(page, 1, 50, 'the first page, nothing said again');

  // ---- the control beside the pager: the same choices, by the pointer and by the keys
  const sizes = page.getByRole('dialog', { name: 'How many a page shows' });
  const size = () => pager().locator('.pager-size');
  await size().click();
  await sizes.waitFor();
  const offered = await sizes.getByRole('radio').allInnerTexts();
  expect(`Default, Off, 25, 50, 75 and 100 offered at the pager, got ${offered.join(' | ')}`, ['Default: 50 per page', 'Off', '25 per page', '50 per page', '75 per page', '100 per page'].every((word, nth) => offered[nth]?.startsWith(word)) && offered.length === 6);
  await page.screenshot({ path: `${out}/paged-1-sizes.png` });
  await radio(sizes, '75 per page').click();
  await sizes.waitFor({ state: 'detached' });
  await pagerSays(page, 'Page 1 of 80');
  await pageIs(page, 1, 75, 'a page of 75');
  await page.locator('.view-drafted').waitFor();
  await size().focus();
  await page.keyboard.press('Enter');
  await sizes.waitFor();
  await page.waitForFunction(() => document.activeElement?.textContent?.startsWith('75 per page'));
  await page.keyboard.press('Tab');
  await page.keyboard.press('Enter');
  await sizes.waitFor({ state: 'detached' });
  await pagerSays(page, 'Page 1 of 60');
  expect('the keyboard on the control again', await size().evaluate((one) => one === document.activeElement));
  await page.locator('.split .grid-scroll').evaluate((box) => (box.scrollTop = 0));
  await page.waitForFunction(() => document.querySelector('.split table.grid tbody tr[data-row]')?.dataset.rank === '0');
  expect(`a page of 100 from its first row, got ${await rows(page).first().getAttribute('data-row')}`, (await rows(page).first().getAttribute('data-row')) === 'shop-runs-1');
  await page.keyboard.press('Enter');
  await sizes.waitFor();
  await page.keyboard.press('Escape');
  await sizes.waitFor({ state: 'detached' });
  expect('the keyboard on the control once it is put away by Escape', await size().evaluate((one) => one === document.activeElement));
  await size().click();
  await sizes.getByLabel('Rows a page shows').fill('40');
  await sizes.getByLabel('Rows a page shows').press('Enter');
  await sizes.waitFor({ state: 'detached' });
  await pagerSays(page, 'Page 1 of 150');
  await pageIs(page, 1, 40, 'a page of a number typed');
  await size().click();
  await radio(sizes, 'Off').click();
  await pager().waitFor({ state: 'detached' });
  expect(`Off kept from the pager too, got ${JSON.stringify(await draft())}`, (await draft())?.pages === 0);
  expect('the keyboard in the table once the pager is gone', await page.locator('.split .grid-scroll').evaluate((box) => box.contains(document.activeElement)));
  await draftDo(page, 'Reset');
  await pagerSays(page, 'Page 1 of 120');

  // ---- the reader's own setting says what a view that says nothing shows
  const setting = async (rows) => {
    const kept = await fetch(`${url}/api/appearance`, { method: 'PUT', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ rows }) });
    expect(`the setting kept, got ${kept.status}`, kept.ok);
  };
  await setting('off');
  await pager().waitFor({ state: 'detached' });
  await setting('75');
  await pagerSays(page, 'Page 1 of 80');
  expect(`the panel to say the setting's, got ${await panel(page).getByRole('radio').first().innerText()}`, (await panel(page).getByRole('radio').first().innerText()).startsWith('Default: 75 per page'));
  await setting('50');
  await pagerSays(page, 'Page 1 of 120');

  // ---- fewer rows than a page: no pager; two pages, and a row added from the first brought into view on the second
  await show(page, 'Notes');
  await page.getByRole('heading', { name: 'Notes', level: 1 }).waitFor();
  await grid(page).locator('tfoot .grid-count[data-counted="whole"]').waitFor();
  await page.waitForFunction(() => document.querySelectorAll('.split table.grid tbody tr[data-row]').length === 12);
  expect('no pager where there are fewer rows than a page', (await page.locator('.split [data-pager]').count()) === 0);
  await show(page, 'Tasks');
  await page.getByRole('heading', { name: 'Tasks', level: 1 }).waitFor();
  await pagerSays(page, 'Page 1 of 2');
  await pageIs(page, 1, 50, 'the first tasks');
  await page.locator('.split .grid-new').click();
  const writing = grid(page).locator('tbody td.editing input');
  await writing.fill('Task written here');
  await writing.press('Enter');
  await pagerSays(page, 'Page 2 of 2');
  await pageIs(page, 51, 61, 'the second page, with the row added');
  const seenRow = await rows(page).last().evaluate((one) => {
    const [row, box] = [one.getBoundingClientRect(), one.closest('.grid-scroll').getBoundingClientRect()];
    return { words: one.textContent, in: row.top >= box.top && row.bottom <= box.bottom + 0.5 };
  });
  expect(`the row added in view, got ${JSON.stringify(seenRow)}`, seenRow.words.includes('Task written here') && seenRow.in);

  // ---- a row opened by its address, on no page shown, is opened into its form over the table, and the table turned to
  // the page it is on, marking it (card 976)
  await page.goto(`${url}/shop/runs#shop-runs-5000`);
  await page.locator('.drawer').getByText('Run ', { exact: false }).first().waitFor();
  await pagerSays(page, 'Page 100 of 120');
  await page.locator('.split table.grid tbody tr[data-row="shop-runs-5000"][aria-current="true"]').waitFor();
  // Put away, and the table opened afresh at its first page.
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.main > .drawer').waitFor({ state: 'detached' });
  await page.goto(`${url}/shop/runs`);

  // ---- Load limit, from the Tools panel: 50 a page, a draft of the reader's
  await show(page, 'Runs');
  await page.getByRole('heading', { name: 'Runs', level: 1 }).waitFor();
  await pagerSays(page, 'Page 1 of 120');
  await toolsShown(page);
  if (await line(page, 'load').count()) await line(page, 'load').click();
  from = asked.length;
  await radio(panel(page), '50 per page').click();
  await page.locator('.view-drafted').waitFor();
  await pagerSays(page, 'Page 1 of 120');
  await pageIs(page, 1, 50, 'the first page');
  expect(`no more than a page drawn, got ${await rows(page).count()}`, (await rows(page).count()) === 50);
  heldTo(from, 0, 50, 50, 'the first page');
  await page.screenshot({ path: `${out}/paged-2-first.png` });

  // ---- Next and Previous, by their buttons and by the keys
  from = asked.length;
  await page.locator('.split [data-pager="*"] .pager-next').click();
  await pagerSays(page, 'Page 2 of 120');
  await pageIs(page, 51, 100, 'the second page, by Next');
  expect('the second page from its top', (await page.locator('.split .grid-scroll').evaluate((box) => box.scrollTop)) === 0);
  heldTo(from, 50, 100, 50, 'the second page');
  from = asked.length;
  await page.locator('.split .grid-scroll').focus();
  await page.keyboard.press('Alt+PageDown');
  await pagerSays(page, 'Page 3 of 120');
  await pageIs(page, 101, 150, 'the third page, by the keys');
  heldTo(from, 100, 150, 50, 'the third page');
  await page.keyboard.press('Alt+PageUp');
  await pagerSays(page, 'Page 2 of 120');
  await pageIs(page, 51, 100, 'the second page again, by the keys');
  await page.locator('.split [data-pager="*"] .pager-prev').click();
  await pagerSays(page, 'Page 1 of 120');
  await pageIs(page, 1, 50, 'the first page again, by Previous');
  expect('Previous closed on the first page', await page.locator('.split [data-pager="*"] .pager-prev').isDisabled());

  // ---- the page's number typed (card 878): Enter goes there, a page there is not is let go of quietly
  const typedAt = page.locator('.split [data-pager="*"] input.pager-at');
  const atRest = await typedAt.evaluate((one) => ({ border: getComputedStyle(one).borderTopColor, width: one.getBoundingClientRect().width }));
  expect(`the page's number a small field with no edge at rest, got ${JSON.stringify(atRest)}`, atRest.border === 'rgba(0, 0, 0, 0)' && atRest.width < 60);
  from = asked.length;
  await typedAt.click();
  await typedAt.fill('37');
  const foot = await page.locator('.split table.grid tfoot tr').first().boundingBox();
  await page.screenshot({ path: `${out}/paged-2-typed-${scheme}.png`, clip: { x: foot.x, y: foot.y - 40, width: foot.width, height: foot.height + 48 } });
  await typedAt.press('Enter');
  await pagerSays(page, 'Page 37 of 120');
  await pageIs(page, 1801, 1850, 'page 37, typed');
  expect('page 37 from its top', (await page.locator('.split .grid-scroll').evaluate((box) => box.scrollTop)) === 0);
  heldTo(from, 1800, 1850, 50, 'page 37, typed');
  for (const wrong of ['500', '0', 'ten', '2.5']) {
    await typedAt.fill(wrong);
    await typedAt.press('Enter');
    await pagerSays(page, 'Page 37 of 120');
  }
  await pageIs(page, 1801, 1850, 'still page 37 after pages there are not');
  // Half typed and let go of (Escape, or the keyboard elsewhere), the field shows the page it is on.
  await typedAt.fill('9');
  await typedAt.press('Escape');
  await pagerSays(page, 'Page 37 of 120');
  await typedAt.fill('120');
  await typedAt.press('Enter');
  await pagerSays(page, 'Page 120 of 120');
  expect('Next closed on the last page', await page.locator('.split [data-pager="*"] .pager-next').isDisabled());
  await typedAt.fill('1');
  await typedAt.press('Enter');
  await pagerSays(page, 'Page 1 of 120');
  await pageIs(page, 1, 50, 'the first page, typed');

  // ---- saved for everyone: the view says 50 a page when it is read again
  await draftDo(page, 'Save for everyone');
  await page.locator('.view-drafted').waitFor({ state: 'detached' });
  const kept = await (await fetch(`${url}/api/collections/shop/runs/views`, { headers: { authorization: `Bearer ${key}` } })).json();
  expect(`the view kept with 50 a page, got ${JSON.stringify(kept.views)}`, kept.views.find((one) => one.name === 'runs')?.pages === 50);
  from = asked.length;
  await page.reload();
  await page.getByRole('heading', { name: 'Runs', level: 1 }).waitFor();
  await pagerSays(page, 'Page 1 of 120');
  await pageIs(page, 1, 50, 'the first page, read again');
  // Read afresh, a page is asked for and nothing past it: each page as it is turned, by the rank its first row has.
  expect('the first page read afresh', readings(from).length >= 1);
  heldTo(from, 0, 50, 50, 'the first page read again');
  from = asked.length;
  await page.locator('.split [data-pager="*"] .pager-next').click();
  await pagerSays(page, 'Page 2 of 120');
  await pageIs(page, 51, 100, 'the second page read afresh');
  expect(`the second page read, got ${JSON.stringify(readings(from))}`, readings(from).some((one) => one.at === 50 || one.on));
  heldTo(from, 50, 100, 50, 'the second page read afresh');
  // Words searched for show other rows: the first page of them, as another filter or sort would.
  await page.locator('.split .view-tools .rows-find .view-find-button').click();
  await page.getByRole('searchbox', { name: 'Search this table' }).fill('Run 0059');
  await pagerSays(page, 'Page 1 of [1-9]');
  await page.getByRole('searchbox', { name: 'Search this table' }).press('Escape');
  await pagerSays(page, 'Page 1 of 120');
  await pageIs(page, 1, 50, 'the first page once the words are gone');

  // ---- a board laid out as a table is paged as any table; its columns are not until its view says a size
  await send('/collections/shop/board/views', { name: 'Rows', kind: 'table' });
  await show(page, 'Board');
  await page.locator('.board .card').first().waitFor();
  expect('no pager in a board whose view says nothing', (await page.locator('.split [data-pager]').count()) === 0);
  const tabs = page.locator('.view-head');
  await tabs.getByText('Rows', { exact: true }).first().click();
  await pagerSays(page, `Page 1 of ${Math.ceil(CARDS / 50)}`);
  expect(`a page of cards drawn, got ${await rows(page).count()}`, (await rows(page).count()) === 50);
  await tabs.getByText('Board', { exact: true }).first().click();

  // ---- a board's columns, 25 a page
  await page.locator('.board .card').first().waitFor();
  await toolsShown(page);
  from = asked.length;
  await line(page, 'load').click();
  // The board is read again a moment after the view changes, with each column's first page.
  const boardRead = page.waitForRequest((request) => /\/api\/board\/shop\?.*first=25/.test(request.url()));
  await radio(panel(page), '25 per page').click();
  await boardRead;
  const column = page.locator(`.board > .column[data-column="${long}"]`);
  const pages = Math.ceil(CARDS / 25);
  await pagerSays(page, `Page 1 of ${pages}`, long);
  const cardsAre = (first, what) =>
    page
      .waitForFunction(([long, first]) => document.querySelector(`.board > .column[data-column="${long}"] .card .card-name`)?.textContent === first, [long, first], { timeout: 15_000 })
      .catch(async () => expect(`${what}: the column to begin with ${first}, it begins with ${await column.locator('.card .card-name').first().textContent()}`, false));
  // A long column as placed is shown from where cards arrive: the last added first.
  await cardsAre(`Card ${pad(CARDS)}`, 'the first page of the column');
  expect(`no more than a page in the column, got ${await column.locator('.cards').getAttribute('data-shown')}`, Number(await column.locator('.cards').getAttribute('data-shown')) === 25);
  expect('no Show more where the column is paged', (await column.locator('.cards-more').count()) === 0);
  const held = await column.evaluate((one) => ({ column: one.getBoundingClientRect(), pager: one.querySelector('.pager').getBoundingClientRect() }));
  expect(`the pager inside its column, got ${JSON.stringify(held)}`, held.pager.left >= held.column.left - 0.5 && held.pager.right <= held.column.right + 0.5);
  await page.screenshot({ path: `${out}/paged-3-board.png` });
  from = asked.length;
  await column.locator('.pager-next').click();
  await pagerSays(page, `Page 2 of ${pages}`, long);
  await cardsAre(`Card ${pad(CARDS - 25)}`, 'the second page of the column');
  const turned = asked.slice(from).filter((one) => /\/columns\/[^/]+\/cards\?/.test(one));
  expect(`the second page read by itself by its rank, got ${turned.join(' ')}`, turned.length >= 1 && turned.every((one) => new URL(one).searchParams.get('at') === '25' && new URL(one).searchParams.get('limit') === '25'));
  expect('the board not read whole for a page', !asked.slice(from).some((one) => /\/api\/board\/shop(\?|$)/.test(one) && !/first=/.test(one)));
  from = asked.length;
  await column.locator('.card').first().focus();
  await page.keyboard.press('Alt+PageDown');
  await pagerSays(page, `Page 3 of ${pages}`, long);
  await cardsAre(`Card ${pad(CARDS - 50)}`, 'the third page of the column, by the keys');
  expect('the third page read at 50', asked.slice(from).some((one) => /\/columns\/[^/]+\/cards\?/.test(one) && new URL(one).searchParams.get('at') === '50'));
  await page.screenshot({ path: `${out}/paged-4-board-turned.png` });

  // ---- a card that comes to a column read a page at a time is shown where its rank puts it
  await column.locator('.pager-prev').click();
  await pagerSays(page, `Page 2 of ${pages}`, long);
  await cardsAre(`Card ${pad(CARDS - 25)}`, 'the second page of the column again');
  const settled = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  // The cards drawn (a column draws those in sight and a margin), and how many the page holds.
  const names = () => column.locator('.card .card-name').allTextContents();
  const holds = async () => Number(await column.locator('.cards').getAttribute('data-shown'));
  // Added from a terminal, it comes at the column's foot, which a long column shows first: its rank is on page one.
  let read = page.waitForResponse((answer) => answer.url().endsWith(`/api/board/items/shop-${CARDS + 1}`));
  await cli('board', 'add', 'shop', 'Arrived on top', '--status', long);
  await read;
  await column.locator('.column-count').filter({ hasText: new RegExp(`^${CARDS + 1}$`) }).waitFor();
  await settled();
  let shown = await names();
  expect(`a card ranked onto page one not on page two, which is as it was, got ${shown.join(', ')} of ${await holds()}`, !shown.includes('Arrived on top') && shown[0] === `Card ${pad(CARDS - 25)}` && (await holds()) === 25);
  // One placed among page two's cards is shown there, in its place, and the page still holds 25.
  read = page.waitForResponse((answer) => answer.url().endsWith(`/api/board/items/shop-${CARDS + 2}`));
  await cli('board', 'add', 'shop', 'Ranked into page two', '--status', columns[1]);
  await read;
  const placedAt = await fetch(`${url}/api/board/items/shop-${CARDS + 2}`, { method: 'PATCH', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ status: long, before: 'shop-95' }) });
  expect(`the card placed in the column, got ${placedAt.status}`, placedAt.ok);
  await column.locator('.card .card-name').filter({ hasText: /^Ranked into page two$/ }).waitFor({ timeout: 15_000 });
  await column.locator('.column-count').filter({ hasText: new RegExp(`^${CARDS + 2}$`) }).waitFor();
  await settled();
  shown = await names();
  const at = shown.indexOf('Ranked into page two');
  expect(`a card ranked into page two shown there between 95 and 94, the page still 25, got ${shown.join(', ')}`, at > 0 && shown[at - 1] === 'Card 000095' && shown[at + 1] === 'Card 000094' && (await holds()) === 25 && !shown.includes('Arrived on top'));
  await page.screenshot({ path: `${out}/paged-5-board-came.png` });
  await context.close();

  // ---- a phone's width: the table's pager in the window, a page turned by touch
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, true);
  await show(small, 'Runs', true);
  await small.getByRole('heading', { name: 'Runs', level: 1 }).waitFor();
  await pagerSays(small, 'Page 1 of 120');
  // The side panel goes once a thing is opened from it; the table is scrolled down to its foot, not sideways.
  await sideSettled(small);
  await small.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await small.locator('.split .grid-scroll').evaluate((box) => (box.scrollTop = box.scrollHeight));
  const fits = await small.evaluate(() => {
    const pager = document.querySelector('.split [data-pager="*"]').getBoundingClientRect();
    return { left: pager.left, right: pager.right, top: pager.top, bottom: pager.bottom, width: window.innerWidth, height: window.innerHeight, wide: document.documentElement.scrollWidth };
  });
  expect(`the pager in the window on a phone, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width + 0.5 && fits.top >= 0 && fits.bottom <= fits.height + 0.5 && fits.wide <= fits.width);
  await small.locator('.split [data-pager="*"] .pager-next').tap();
  await pagerSays(small, 'Page 2 of 120');
  await pageIs(small, 51, 100, 'the second page on a phone');
  await small.locator('.split .grid-scroll').evaluate((box) => (box.scrollTop = box.scrollHeight));
  const crowded = await pageCrowded(small, 'body');
  expect(`nothing of the page over anything else or past the window on a phone: ${crowded.join('; ')}`, crowded.length === 0);
  await small.screenshot({ path: `${out}/paged-6-phone.png` });
  // How many a page shows, chosen beside the pager by touch.
  await small.locator('.split [data-pager="*"] .pager-size').tap();
  const choices = small.getByRole('dialog', { name: 'How many a page shows' });
  await choices.waitFor();
  const box = await choices.boundingBox();
  expect(`the choices in the window on a phone, got ${JSON.stringify(box)}`, box.x >= 0 && box.x + box.width <= 390.5 && box.y >= 0 && box.y + box.height <= 844.5);
  await small.screenshot({ path: `${out}/paged-7-phone-sizes.png` });
  await choices.getByRole('radio', { name: '25 per page', exact: true }).tap();
  await pagerSays(small, 'Page 1 of 240');
  await phone.close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a table of ${ROWS} rows read a window at a time with no load limit and a page at a time with one, turned by buttons and keys, saved for everyone; a board's column paged; a phone; pictures are in ${out}`);
