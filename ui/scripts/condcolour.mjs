// A view's rows and cells coloured by rules (`tinting.ts`,
// `views/colourpart.tsx`), as Notion's conditional colour is.
//
//   DAEMON=../target/debug/factory node scripts/condcolour.mjs [out-dir]
//
// A project has a table of builds: a title, how many seconds each took, its
// result and the host it ran on, with three views everybody sees (a table, a
// list and a board by result). Held here, by what the page shows and by the
// boxes:
//
//   - from Details, Conditional colour opens a part that says nothing is
//     coloured; Add a rule, Result chosen by typing, failed ticked and Red
//     chosen colours each failed build's row red at once, the reader's
//     draft; a second rule, Seconds > 300 typed, colouring the Seconds cell
//     amber, colours each slow build's cell and no other cell;
//   - each coloured row and cell says by which rule in its accessible
//     description, and a row nothing colours says nothing;
//   - first match wins: a third rule (Seconds > 100, blue, the row) colours
//     the passed slow builds blue and leaves the failed ones red; moved up
//     to the first, the failed slow builds are blue; taken away, red again;
//   - the tints in dark and in light: quiet (the row's words read on them),
//     not the accent, each colour its own;
//   - by keys: a rule's line opened by Enter and left by Escape, the keyboard
//     back on it;
//   - Save for everyone keeps the two rules with the view, in order, and
//     after the page is read again the rows and cells are coloured as before
//     with no draft; the list's lines and the board's cards are coloured too,
//     and a card of the project's board by its own view's rule;
//   - at a phone's width the table's rows coloured, and the part opened by
//     touch inside the screen with nothing over anything.
//
// The environment variables are those of walkthrough.mjs. Several may be
// run at once, each with a folder of its own under `out-dir`.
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

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `condcolour-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'builds',
  description: 'A table of builds, laid out as a table, a list and a board by result.',
  holds: ['projects'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, seconds: { type: 'number' }, result: { type: 'choice', of: ['passed', 'failed'] }, host: { type: 'text' } },
        views: { all: { kind: 'table' }, lines: { kind: 'list' }, results: { kind: 'board', by: 'result' } },
      },
    },
  ],
});

/** The builds, each with what it is to be coloured by: red rows are failed, amber Seconds cells over 300. */
const BUILDS = [
  { title: 'quick pass', seconds: 40, result: 'passed', host: 'ci-1' },
  { title: 'quick fail', seconds: 50, result: 'failed', host: 'ci-1' },
  { title: 'middle pass', seconds: 150, result: 'passed', host: 'ci-2' },
  { title: 'middle fail', seconds: 180, result: 'failed', host: 'ci-2' },
  { title: 'slow pass', seconds: 420, result: 'passed', host: 'ci-3' },
  { title: 'slow fail', seconds: 610, result: 'failed', host: 'ci-3' },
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

let failure = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'builds', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const send = (path, body) =>
    fetch(`${url}/api${path}`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(body) }).then(async (answer) => {
      if (!answer.ok) throw new Error(`${path} was refused: ${answer.status} ${await answer.text()}`);
      return answer.json();
    });
  for (const fields of BUILDS) await send('/collections/shop/builds/records', { fields });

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

  const opened = async (context, touch = false) => {
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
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
  /** Opens the project's builds from the side panel. */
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
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name: 'Builds', exact: true }).first());
    await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  };
  const panel = (page) => page.locator('.table-with > .table-tools');
  const line = (page, at) => panel(page).locator(`.table-detail[data-line="${at}"]`);
  const shows = (page, name) => panel(page).locator('.tools-title').filter({ hasText: new RegExp(`^${name}$`) }).waitFor();
  const toolsShown = async (page) => {
    await page.locator('.view .view-head h1').first().click();
    await page.keyboard.press('Control+Shift+P');
    await page.locator('.commands-dialog').waitFor();
    await page.keyboard.type('Settings of this page');
    await page.keyboard.press('Enter');
    await page.locator('.table-with > .table-tools[data-rest]').waitFor();
  };
  const back = (page) => panel(page).locator('.tools-back').click();
  const views = async () => (await (await fetch(`${url}/api/collections/shop/builds/views`, { headers: { authorization: `Bearer ${key}` } })).json()).views;

  /** Of each build's row in the table: its colour, what it says of it, and of its Seconds cell the same. */
  const rowsSaid = (page) =>
    page.locator('.table-main table.grid tbody tr[data-row]').evaluateAll((rows) =>
      Object.fromEntries(
        rows.map((row) => {
          const title = row.querySelector('td.grid-title .cell-words')?.textContent?.trim() ?? '';
          const tint = (one) => [...(one?.classList ?? [])].find((name) => name.startsWith('tint-'))?.slice(5) ?? null;
          const cells = [...row.querySelectorAll('td')];
          const seconds = cells.find((cell) => /^\d+$/.test(cell.textContent?.trim() ?? ''));
          const others = cells.filter((cell) => cell !== seconds && cell.classList.contains('tinted-cell'));
          return [title, { row: tint(row), said: row.getAttribute('aria-description'), seconds: tint(seconds), secondsSaid: seconds?.getAttribute('aria-description') ?? null, others: others.length }];
        }),
      ),
    );
  /** Waits until every build's row is coloured as `want` says (`{ title: [row colour, Seconds cell colour] }`). */
  const coloured = async (page, want, what) => {
    const ok = (got) => Object.entries(want).every(([title, [row, cell]]) => got[title]?.row === row && got[title]?.seconds === cell && got[title]?.others === 0);
    let got = {};
    for (let tries = 0; tries < 300; tries += 1) {
      got = await rowsSaid(page);
      if (ok(got)) return got;
      await page.waitForTimeout(50);
    }
    expect(`${what}: ${JSON.stringify(want)}, got ${JSON.stringify(got)}`, false);
  };
  const FIRST = { 'quick pass': [null, null], 'quick fail': ['red', null], 'middle pass': [null, null], 'middle fail': ['red', null], 'slow pass': [null, 'amber'], 'slow fail': ['red', 'amber'] };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context);
  await show(page);
  await page.locator('.table-main table.grid tbody tr[data-row]').nth(BUILDS.length - 1).waitFor();

  // ---- from Details: Conditional colour, nothing coloured yet
  await toolsShown(page);
  const opener = line(page, 'colours');
  expect(`a Conditional colour line saying None, got ${await opener.innerText()}`, /Conditional colour\s*None/.test(await opener.innerText()));
  await opener.click();
  await shows(page, 'Conditional colour');
  await panel(page).getByText('No rule: nothing is coloured.').waitFor();

  // ---- a first rule: Result is failed colours the row red
  await line(page, 'colours/add').click();
  await panel(page).getByRole('combobox', { name: 'Colour by' }).fill('Resu');
  await page.keyboard.press('Enter');
  await panel(page).getByRole('checkbox', { name: 'failed' }).check();
  await panel(page).getByRole('radio', { name: 'Red', exact: true }).click();
  await page.locator('.view-drafted').waitFor();
  await coloured(page, { 'quick fail': ['red', null], 'quick pass': [null, null] }, 'the failed builds red at once');
  await back(page);

  // ---- a second rule: Seconds > 300 colours the Seconds cell amber
  await line(page, 'colours/add').click();
  await panel(page).getByRole('combobox', { name: 'Colour by' }).fill('Seco');
  await page.keyboard.press('Enter');
  await panel(page).getByLabel('What Seconds is to be').selectOption('gt');
  await panel(page).getByLabel('The number Seconds is compared to').fill('300');
  await page.keyboard.press('Enter');
  await panel(page).getByLabel('Colours').selectOption('seconds');
  await panel(page).getByRole('radio', { name: 'Amber', exact: true }).click();
  const two = await coloured(page, FIRST, 'failed rows red and slow Seconds cells amber');
  expect(`a red row to say its rule, got ${two['quick fail'].said}`, two['quick fail'].said === 'Row coloured red: Result is failed');
  expect(`an amber cell to say its rule, got ${two['slow pass'].secondsSaid}`, two['slow pass'].secondsSaid === 'Seconds coloured amber: Seconds > 300');
  expect(`a row nothing colours to say nothing, got ${two['quick pass'].said}`, two['quick pass'].said === null && two['quick pass'].secondsSaid === null);
  await back(page);
  const listed = await panel(page).locator('.tools-rule .table-detail').allInnerTexts();
  expect(`two lines, in order, got ${JSON.stringify(listed)}`, listed.length === 2 && /Result is failed/.test(listed[0]) && /Whole row/.test(listed[0]) && /Seconds > 300/.test(listed[1]) && /Seconds cell/.test(listed[1]));
  await page.screenshot({ path: `${out}/condcolour-1-rules.png` });

  // ---- first match wins: a third rule after them, then moved first, then taken away
  await line(page, 'colours/add').click();
  await panel(page).getByRole('combobox', { name: 'Colour by' }).fill('Seco');
  await page.keyboard.press('Enter');
  await panel(page).getByLabel('What Seconds is to be').selectOption('gt');
  await panel(page).getByLabel('The number Seconds is compared to').fill('100');
  await page.keyboard.press('Enter');
  await panel(page).getByRole('radio', { name: 'Blue', exact: true }).click();
  await coloured(page, { ...FIRST, 'middle pass': ['blue', null], 'slow pass': ['blue', 'amber'] }, 'the third rule colouring only what the first left');
  await back(page);
  const up = panel(page).getByRole('button', { name: 'Move the rule Seconds > 100 up', exact: true });
  await up.click();
  await up.click();
  await coloured(page, { ...FIRST, 'middle pass': ['blue', null], 'middle fail': ['blue', null], 'slow pass': ['blue', 'amber'], 'slow fail': ['blue', 'amber'] }, 'moved first, the third rule colouring the failed slow builds before the red one');
  await panel(page).getByRole('button', { name: 'Remove the rule Seconds > 100', exact: true }).click();
  await coloured(page, FIRST, 'taken away, the rows as the two rules colour them');

  // ---- dark and light: quiet tints, not the accent, each its own
  const looks = async () =>
    page.evaluate(() => {
      // A colour mixed is said as `color(srgb 0.9 0.8 0.8)`, its parts from 0 to 1; any other as `rgb(230, 204, 204)`.
      const rgb = (said) => (said.match(/[\d.]+/g) ?? []).slice(0, 3).map((one) => Number(one) * (said.startsWith('color(') ? 255 : 1));
      const lum = ([r, g, b]) => [r, g, b].map((v) => { const c = v / 255; return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; }).reduce((sum, c, n) => sum + c * [0.2126, 0.7152, 0.0722][n], 0);
      const contrast = (a, b) => { const [x, y] = [lum(rgb(a)), lum(rgb(b))].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
      const probe = document.createElement('span');
      probe.style.backgroundColor = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).backgroundColor;
      probe.remove();
      const row = (title) => [...document.querySelectorAll('.table-main table.grid tbody tr[data-row]')].find((one) => one.querySelector('td.grid-title')?.textContent?.includes(title));
      const red = row('quick fail').querySelector('td.grid-title');
      const plain = row('quick pass').querySelector('td.grid-title');
      const amber = row('slow pass').querySelector('td.tinted-cell');
      const said = (cell) => ({ ground: getComputedStyle(cell).backgroundColor, ink: getComputedStyle(cell.querySelector('.cell-words') ?? cell).color });
      return { accent, red: said(red), plain: said(plain), amber: said(amber), redReads: contrast(said(red).ink, said(red).ground), amberReads: contrast(said(amber).ink, said(amber).ground) };
    });
  const other = scheme === 'dark' ? 'light' : 'dark';
  const seen = {};
  for (const one of [scheme, other]) {
    await page.emulateMedia({ colorScheme: one });
    await page.waitForTimeout(100);
    seen[one] = await looks();
    const got = seen[one];
    expect(`in ${one}, red, amber and plain rows three grounds, got ${JSON.stringify(got)}`, new Set([got.red.ground, got.amber.ground, got.plain.ground]).size === 3);
    expect(`in ${one}, no tint the accent ${got.accent}, got ${JSON.stringify(got)}`, got.red.ground !== got.accent && got.amber.ground !== got.accent);
    expect(`in ${one}, the words read on the tints (4.5 to 1 or more), got ${got.redReads.toFixed(2)} and ${got.amberReads.toFixed(2)}`, got.redReads >= 4.5 && got.amberReads >= 4.5);
    await page.screenshot({ path: `${out}/condcolour-2-${one}.png` });
  }
  expect(`the tints drawn for each scheme, got ${JSON.stringify(seen)}`, seen.dark.red.ground !== seen.light.red.ground);
  await page.emulateMedia({ colorScheme: scheme });

  // ---- by keys: a rule's line opened by Enter, left by Escape, the keyboard back on it
  await line(page, 'colours/0').focus();
  await page.keyboard.press('Enter');
  await panel(page).getByRole('radio', { name: 'Red', exact: true }).waitFor();
  expect('the opened rule saying Red is chosen', (await panel(page).getByRole('radio', { name: 'Red', exact: true }).getAttribute('aria-checked')) === 'true');
  await panel(page).getByRole('radio', { name: 'Red', exact: true }).focus();
  await page.keyboard.press('Escape');
  await line(page, 'colours/0').waitFor();
  await page.waitForFunction(() => document.activeElement?.getAttribute('data-line') === 'colours/0', null, { timeout: 5_000 }).catch(() => expect('the keyboard back on the rule it opened', false));

  // ---- Save for everyone: kept in order, coloured after the page is read again
  await page.getByRole('button', { name: 'Save for everyone' }).click();
  await page.locator('.view-drafted').waitFor({ state: 'detached' });
  const all = (await views()).find((one) => one.name === 'all');
  const rules = (all?.colours ?? []).map((one) => `${one.field} ${one.is} ${JSON.stringify(one.value)} ${one.colour} ${one.cell ?? 'row'}`);
  expect(`the two rules kept with the view in order, got ${JSON.stringify(all?.colours)}`, rules.join(' | ') === 'result any ["failed"] red row | seconds gt 300 amber seconds');
  await page.reload();
  await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  await coloured(page, FIRST, 'after the page is read again');
  expect('no draft after the page is read again', (await page.locator('.view-drafted').count()) === 0);
  await page.screenshot({ path: `${out}/condcolour-3-kept.png` });

  // ---- a list's lines and a board's cards, coloured by their own view's rules
  for (const [tab, view] of [['Lines', 'lines'], ['Results', 'results']]) {
    await send(`/collections/shop/builds/views`, { name: view, kind: view === 'lines' ? 'list' : 'board', ...(view === 'results' ? { by: 'result' } : {}), colours: all.colours });
  }
  await page.reload();
  await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  await page.getByRole('tab', { name: /Lines/ }).click();
  const redLine = page.locator('.table-main .rows-line.tinted.tint-red').filter({ hasText: 'quick fail' });
  await redLine.waitFor();
  expect(`the line to say its rule, got ${await redLine.getAttribute('aria-description')}`, (await redLine.getAttribute('aria-description')) === 'Row coloured red: Result is failed');
  expect('a passed line plain', (await page.locator('.table-main .rows-line.tinted').filter({ hasText: 'quick pass' }).count()) === 0);
  await page.getByRole('tab', { name: /Results/ }).click();
  const card = page.locator('.table-main .board .card.tinted.tint-red').filter({ hasText: 'quick fail' });
  await card.waitFor();
  expect(`the card to say its rule, got ${await card.getAttribute('aria-description')}`, (await card.getAttribute('aria-description')) === 'Row coloured red: Result is failed');
  // A card shows its Seconds, and says what colours it there too.
  const both = page.locator('.table-main .board .card').filter({ hasText: 'slow fail' });
  expect(`the slow failed card to say both rules, got ${await both.getAttribute('aria-description')}`, (await both.getAttribute('aria-description')) === 'Row coloured red: Result is failed. Seconds coloured amber: Seconds > 300');
  expect('its Seconds amber on it', (await both.locator('.tinted-cell.tint-amber').count()) === 1);
  expect('every failed card red, no passed one', (await page.locator('.table-main .board .card.tinted.tint-red').count()) === 3 && (await page.locator('.table-main .board .card.tinted').count()) === 3);
  await page.screenshot({ path: `${out}/condcolour-4-board.png` });

  // ---- the project's board: a card tinted by its view's rule
  await cli('apply', 'std/board', '--project', 'shop');
  const board = await (await fetch(`${url}/api/board/shop`, { headers: { authorization: `Bearer ${key}` } })).json();
  for (const title of ['An urgent fix', 'A quiet change']) await send('/board/shop/items', { title, status: board.columns[0] });
  const read = async (path) => (await fetch(`${url}/api${path}`, { headers: { authorization: `Bearer ${key}` } })).json();
  const first = (await read('/collections/shop/board/views')).views[0];
  await send('/collections/shop/board/views', { ...first, colours: [{ field: 'title', is: 'contains', value: 'urgent', colour: 'green' }] });
  const nav = page.locator('.nav');
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  const urgent = page.locator('.board .card.tinted.tint-green').filter({ hasText: 'An urgent fix' });
  await urgent.waitFor();
  expect(`the board's card to say its rule, got ${await urgent.getAttribute('aria-description')}`, (await urgent.getAttribute('aria-description')) === 'Row coloured green: Title contains urgent');
  expect('the other card plain', (await page.locator('.board .card.tinted').filter({ hasText: 'A quiet change' }).count()) === 0);
  await page.screenshot({ path: `${out}/condcolour-5-cards.png` });
  await context.close();

  // ---- a phone's width: rows coloured, the part opened by touch inside the screen
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await opened(phone, true);
  await show(small, true);
  await sideSettled(small);
  await small.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await small.getByRole('tab', { name: /All/ }).tap();
  await coloured(small, FIRST, 'on a phone');
  await small.screenshot({ path: `${out}/condcolour-6-phone.png` });
  if ((await panel(small).count()) === 0) await small.locator('.view .split > .view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true }).tap();
  await small.locator('.table-with > .table-tools[data-rest]').waitFor();
  await line(small, 'colours').tap();
  await shows(small, 'Conditional colour');
  await line(small, 'colours/1').tap();
  await panel(small).getByRole('radio', { name: 'Amber', exact: true }).waitFor();
  const fits = await small.evaluate(() => {
    const box = document.querySelector('.table-with > .table-tools').getBoundingClientRect();
    return { left: box.left, right: box.right, width: window.innerWidth, wide: document.documentElement.scrollWidth };
  });
  expect(`the panel inside the screen on a phone, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width + 0.5 && fits.wide <= fits.width);
  const crowded = await pageCrowded(small, '.table-with > .table-tools');
  expect(`nothing of the part over anything else or past the window on a phone: ${crowded.join('; ')}`, crowded.length === 0);
  await small.screenshot({ path: `${out}/condcolour-7-phone-part.png` });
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
console.log(`a view's rows and cells coloured by two rules made from Details, first match first, said in words, in dark and light, saved for everyone, a list and a board too, on a phone; pictures are in ${out}`);
