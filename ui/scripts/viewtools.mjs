// A view's own search, Filter and Sort, in a row of their own under its tabs
// and on the left, as Notion has them (`views/viewfind.tsx`, kept per view
// by `ui/src/viewtools.ts`); and what a board's Doing says in its head of
// the rule that brings it cards (`deciding::rules::said`).
//
//   DAEMON=../target/debug/factory node scripts/viewtools.mjs [out-dir]
//
// A shop with a fleet whose worker is the stand-in program (`STANDIN`,
// built with `cargo build -p cli --bins`), held where this check listens;
// no agent's real program is started. Held here, by element boxes:
//
//   - the board's tools sit directly under its tabs, on the left, with Add
//     card still at the right of the row of tabs and the page's own buttons
//     above them;
//   - a filter set on Board is not on Table, nor Table's on Board, a search
//     typed on Board narrows Board alone, and each is as it was after
//     switching views and after the page is read again; Board's filter is
//     the reader's own change to a view everybody sees, said so by its bar;
//   - a project's table has the same row under its tabs, its search there,
//     and its Filter drops its panel down under it (`viewtune.tsx`); a
//     column hidden from its head, the view's draft note comes at the right
//     end of that row, its words, Reset and Save on one line, over none of the
//     row's own, and the table's head row does not move by a pixel as it
//     comes or goes; a filter's chip coming under the row leaves the note
//     where it was; with the Tools panel open it stays at the narrower
//     row's end while it has room there, and where the row has none (the
//     window narrower too) it folds into a … at the row's end, still
//     over none of it;
//   - Doing's head says nothing while nothing is at work or waiting, then
//     a few words on a line of its own: "Paused",
//     and "The worker is busy" once the bot gave one;
//   - at a phone's width nothing in the head or a column's head overlaps,
//     and everything is inside the screen.
//
// Pictures in the dark and the light theme. The environment variables are
// those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a view's search, Filter and Sort in a row of their own under its tabs, by
// element boxes: directly under the tabs and on the left, Add card still at the
// right of the row of tabs and Analytics and Follow above; a filter set on
// Board (label ui, a change kept as the reader's draft) and a search typed
// there ("cart") are not on Table, and Table's own filter (label ops) is not on
// Board, each as it was after switching views and after a reload; a project's
// table (`stages`) has the same row, its search there and Filter dropping its
// panel down under it; a column hidden from its head brings the view's draft
// note at the right end of that row, its words, Reset and Save on one line
// (card 1113), over none of the row's own, and the table's head row does not
// move by a pixel as it comes or goes; a filter added from the dropdown puts
// its chip under the row and leaves the note where it stood; with the Tools
// panel open it stays at the narrower row's end, whole where it has room and
// else folded into a …, and at 840 px wide with the panel open (no room) it is
// the … on the row's line, nothing wrapped; a list view of it searched in its
// own box narrows the list and not the table's view; Doing's head says nothing
// while nothing is at work or waiting, then "Paused" on a line of its own under
// the name, and "The worker is busy" once the bot gave the held stand-in worker
// a card; at 390 px the tabs, Add card, Search, Filter and Sort are apart and
// inside the screen, and Doing's sentence apart from its name and count
// (`viewtools-*-dark.png`, `viewtools-*-light.png`).
import { execFile, spawn } from 'node:child_process';
import { access, chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'viewtools-data');
const home = join(out, 'viewtools-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo build -p cli --bins\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

/** A place the stand-in waits at until it is let go (`held` of the stand-in). */
async function holdAt() {
  const came = [];
  let heard = null;
  const server = createServer((socket) => {
    socket.once('data', () => {
      came.push(socket);
      heard?.();
    });
  });
  await new Promise((listening) => server.listen(0, '127.0.0.1', listening));
  const next = (what) =>
    came.length
      ? Promise.resolve(came.shift())
      : new Promise((there, failed) => {
          const late = setTimeout(() => failed(new Error(`timed out waiting for ${what}`)), 30_000);
          heard = () => {
            heard = null;
            clearTimeout(late);
            there(came.shift());
          };
        });
  return { server, at: `127.0.0.1:${server.address().port}`, next };
}
const work = await holdAt();
const path = join(home, 'writer');
await writeFile(path, `#!/bin/sh\nexec '${standin}' swallow held ${work.at} worker append CHANGES.md changed say 'I changed it.'\n`);
await chmod(path, 0o755);

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `writer=${path}`], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const git = (dir, ...args) => run('git', args, { cwd: dir, env });

let failed = null;
let page = null;
let held = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout);
  const dir = (projects.projects ?? projects).find((one) => one.id === 'shop').path;
  await git(dir, 'init', '--quiet', '.');
  await git(dir, 'config', 'user.name', 'Ada');
  await git(dir, 'config', 'user.email', 'ada@example.com');
  await git(dir, 'commit', '--quiet', '--allow-empty', '-m', 'first');
  await cli('apply', 'std/board', '--project', 'shop', '--param', 'columns=["draft","ready","doing","review","done"]');
  const agents = [
    { title: 'worker', role: 'worker', count: 1, adapter: 'writer' },
    { title: 'reviewer', role: 'reviewer', count: 0 },
  ];
  const stages = [
    { title: 'work', column: 'ready', does: 'work', role: 'worker', pass: 'review', asks_first: 'channel' },
    { title: 'review', column: 'review', does: 'review', role: 'reviewer', pass: 'done', fail: 'doing', merge: true },
  ];
  await cli('apply', 'std/fleet', '--project', 'shop', '--param', 'project=shop', '--param', `agents=${JSON.stringify(agents)}`, '--param', `stages=${JSON.stringify(stages)}`, '--param', 'push=false');
  await cli('board', 'add', 'shop', 'Add a cart', '--status', 'draft', '--label', 'ui');
  await cli('board', 'add', 'shop', 'Fix the till', '--status', 'draft', '--label', 'ops');
  await cli('board', 'add', 'shop', 'Paint the door', '--status', 'draft', '--label', 'ui');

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
  const shoot = async (target, name, scheme) => {
    for (const one of scheme ? [scheme] : ['dark', 'light']) {
      await page.emulateMedia({ colorScheme: one });
      await target.screenshot({ path: `${out}/viewtools-${name}-${one}.png`, animations: 'disabled' });
    }
    await page.emulateMedia({ colorScheme: 'dark' });
  };
  const signIn = async (on) => {
    on.setDefaultTimeout(20_000);
    on.on('pageerror', (err) => problems.push(err.message));
    await on.goto(url);
    await on.locator('.panes').or(on.getByLabel('Email')).first().waitFor();
    if (await on.getByLabel('Email').count()) {
      await on.getByLabel('Email').fill('ada@example.com');
      await on.getByLabel('Password').fill('correct horse');
      await on.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await on.locator('.rail').first().waitFor({ state: 'attached' });
  };
  const box = async (locator) => {
    const got = await locator.boundingBox();
    if (!got) throw new Error(`expected ${locator} to be drawn`);
    return got;
  };
  const right = (one) => one.x + one.width;
  const bottom = (one) => one.y + one.height;
  const apart = (a, b) => right(a) <= b.x + 0.5 || right(b) <= a.x + 0.5 || bottom(a) <= b.y + 0.5 || bottom(b) <= a.y + 0.5;
  const said = (one) => `${Math.round(one.x)},${Math.round(one.y)} ${Math.round(one.width)}×${Math.round(one.height)}`;

  page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: 'dark' })).newPage();
  await signIn(page);
  await page.evaluate(() => (location.hash = '#/board/shop'));

  const head = page.locator('.view .split > .view-head').first();
  const tools = head.locator('.view-tools');
  const tabs = head.locator('.view-bar > .view-tabs');
  const tabOf = (name) => tabs.getByRole('tab', { name, exact: true });
  const column = (name) => page.locator(`.board .column[data-column="${name}"]`);
  const menu = page.locator('.row-menu').first();
  const chips = page.getByRole('group', { name: 'How this view is filtered and sorted' });
  const chipsSaid = async () => ((await chips.count()) === 0 ? '' : (await chips.locator('.view-chip-said').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label')))).join(' | '));
  const findBox = page.getByRole('searchbox', { name: 'Search the cards of this view' });
  const cards = async () => (await page.locator('.board .card').evaluateAll((all) => all.map((one) => one.getAttribute('data-card')))).sort().join(' ');
  const rows = async () => (await page.locator('table.grid tbody tr[data-row]').allInnerTexts()).length;
  const shown = async (want, what) => {
    await page.waitForFunction((ids) => [...document.querySelectorAll('.board .card')].map((one) => one.getAttribute('data-card')).sort().join(' ') === ids, want, { timeout: 10_000 }).catch(() => undefined);
    expect(`${what}: the cards ${want}, got ${await cards()}`, (await cards()) === want);
  };
  const rowsAre = async (want, what) => {
    await page.waitForFunction((count) => document.querySelectorAll('table.grid tbody tr[data-row]').length === count, want, { timeout: 10_000 }).catch(() => undefined);
    expect(`${what}: ${want} rows, got ${await rows()}`, (await rows()) === want);
  };
  const dropdown = page.locator('.dropdown[role="dialog"]');
  const filterBy = async (field, thing) => {
    await tools.getByRole('button', { name: 'Filter', exact: true }).click();
    await dropdown.locator('.tune-pick-box').fill(field);
    await page.keyboard.press('Enter');
    await dropdown.locator('.tune-thing', { hasText: new RegExp(`^${thing}$`) }).locator('input').check();
    await page.keyboard.press('Escape');
    await dropdown.waitFor({ state: 'detached' });
  };
  const doingSays = () => column('doing').locator('.column-head > .column-rule');
  await column('draft').locator('.card[data-card="shop-3"]').waitFor();

  // ── Doing says nothing in its head while nothing is at work or waiting ──
  await column('doing').locator('button.column-menu').click();
  await menu.locator('.rule-said', { hasText: 'Shop conductor brings cards here from Ready (0 at work, 1 worker free)' }).waitFor();
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  expect('nothing said in Doing’s head while it is idle', (await doingSays().count()) === 0);

  // ── The tools sit under the tabs, on the left; Add card and the page's buttons stay where they were ──
  const [tabsAt, toolsAt, firstTab, firstTool, act, acts] = [await box(tabs), await box(tools), await box(tabs.getByRole('tab').first()), await box(tools.locator('button').first()), await box(head.locator('.view-bar .board-acts')), await box(head.locator('.head-acts'))];
  expect(`the tools under the tabs with a little room between: tabs ${said(tabsAt)}, tools ${said(toolsAt)}`, toolsAt.y - bottom(tabsAt) >= 6 && toolsAt.y - bottom(tabsAt) <= 16);
  expect(`the tools on the left, under the first tab: ${said(firstTab)}, ${said(firstTool)}`, Math.abs(firstTool.x - firstTab.x) <= 2);
  for (const name of ['Search cards', 'Filter', 'Sort']) expect(`${name} in the row under the tabs`, (await tools.getByRole('button', { name, exact: true }).count()) === 1);
  expect('no search, Filter or Sort left beside Add card', (await head.locator('.board-acts').getByRole('button', { name: /Search|Filter|Sort/ }).count()) === 0);
  expect(`Add card still at the right of the row of tabs: ${said(act)} beside ${said(tabsAt)}`, act.x >= right(tabsAt) && Math.abs(bottom(act) - bottom(tabsAt)) <= 2);
  expect(`the page's own buttons above the tools: ${said(acts)}`, bottom(acts) <= toolsAt.y);

  // ── Board's filter and search are Board's ──
  await filterBy('Labels', 'ui');
  await shown('shop-1 shop-3', 'Board held to the label ui');
  // The magnifier opens the box, pressed again puts it away, and again opens it.
  const magnifier = tools.getByRole('button', { name: 'Search cards', exact: true });
  await magnifier.click();
  await findBox.waitFor();
  await magnifier.click();
  await findBox.waitFor({ state: 'detached' });
  await magnifier.click();
  await findBox.fill('cart');
  await shown('shop-1', 'Board searched for "cart"');
  expect(`Board's chip, got ${await chipsSaid()}`, (await chipsSaid()) === 'Labels: ui');
  // Board is everybody's view: the filter is the reader's own change to it, said so, until saved for everybody.
  await page.locator('.view-drafted').getByText('Only you see these changes').waitFor();
  await shoot(page, 'board');

  // ── Table has nothing of them, and its own filter is its own ──
  await page.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^Table/ }).click();
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  await rowsAre(3, 'Table, with nothing of Board’s filter or search');
  expect(`no chip on Table, got ${await chipsSaid()}`, (await chipsSaid()) === '');
  expect('Table’s search closed and empty', (await findBox.count()) === 0);
  expect('Table’s Filter not marked', !(await tools.getByRole('button', { name: 'Filter', exact: true }).evaluate((one) => one.classList.contains('on'))));
  await filterBy('Labels', 'ops');
  await rowsAre(1, 'Table held to the label ops');
  await shoot(page, 'table', 'dark');

  // ── Back on Board, and back on Table: each as it was left ──
  const each = async (when) => {
    await tabOf('Board').click();
    await shown('shop-1', `Board ${when}`);
    expect(`Board's chip ${when}, got ${await chipsSaid()}`, (await chipsSaid()) === 'Labels: ui');
    expect(`Board's search ${when}`, (await findBox.inputValue()) === 'cart');
    await tabOf('Table').click();
    await rowsAre(1, `Table ${when}`);
    expect(`Table's chip ${when}, got ${await chipsSaid()}`, (await chipsSaid()) === 'Labels: ops');
    expect(`Table's search empty ${when}`, (await findBox.count()) === 0);
  };
  await each('after switching views');
  await page.reload();
  await page.locator('.rail').first().waitFor({ state: 'attached' });
  await tabs.waitFor();
  await each('after a reload');

  // ── Board's search and filter put away, for what Doing says ──
  await tabOf('Board').click();
  await findBox.press('Escape');
  await page.locator('.view-drafted').getByRole('button', { name: 'Reset', exact: true }).click();
  await shown('shop-1 shop-2 shop-3', 'Board as it is saved');

  // ── Paused, with cards waiting: one plain sentence, on a line of its own ──
  await column('ready').locator('button.column-menu').click();
  await menu.getByRole('menuitem', { name: /Pause the rule for Ready/ }).click();
  await column('ready').locator('button.column-menu .column-set-dot').waitFor();
  for (const id of ['shop-1', 'shop-2', 'shop-3']) await cli('board', 'move', id, 'ready');
  await doingSays().filter({ hasText: /^Paused$/ }).waitFor();
  const [name, rule, colAt, count] = [await box(column('doing').locator('.column-head > .column-name')), await box(doingSays()), await box(column('doing')), await box(column('doing').locator('.column-head > .column-count'))];
  expect(`the sentence under the column's name: ${said(name)}, ${said(rule)}`, rule.y >= bottom(name) - 1 && apart(rule, count));
  expect(`the sentence inside its column: ${said(rule)} in ${said(colAt)}`, rule.x >= colAt.x && right(rule) <= right(colAt) + 0.5);

  // ── Resumed: the bot gives the worker a card, and Doing says it is busy ──
  await column('ready').locator('button.column-menu').click();
  await menu.getByRole('menuitem', { name: /Resume the rule for Ready/ }).click();
  held = await work.next('the worker to be given the card');
  await column('doing').locator('.card').first().waitFor();
  await doingSays().filter({ hasText: /^The worker is busy$/ }).waitFor();
  await shoot(page, 'hint');

  // ── A project's table has the same row under its tabs ──
  await page.evaluate(() => (location.hash = '#/table/shop/stages'));
  const table = page.locator('.view .split > .view-head').filter({ has: page.locator('.view-tabs') }).first();
  await table.locator('.view-tools .rows-find .view-find-button').waitFor();
  const [tTabs, tTools, tFirstTab, tFirstTool] = [await box(table.locator('.view-tabs')), await box(table.locator('.view-tools')), await box(table.locator('.view-tabs').getByRole('tab').first()), await box(table.locator('.view-tools > *').first())];
  expect(`the table's tools directly under its tabs: ${said(tTabs)}, ${said(tTools)}`, tTools.y >= bottom(tTabs) - 1 && tTools.y - bottom(tTabs) <= 12);
  expect(`the table's tools on the left: ${said(tFirstTab)}, ${said(tFirstTool)}`, Math.abs(tFirstTool.x - tFirstTab.x) <= 2);
  await table.locator('.view-tools').getByRole('button', { name: 'Filter', exact: true }).click();
  await dropdown.locator('.tune-pick-box').waitFor();
  await shoot(page, 'records', 'dark');
  await page.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });
  expect('the Tools panel not open beside the table', (await page.locator('.table-with > .table-tools').count()) === 0);
  // A column hidden from its head's menu, the view everybody sees is the reader's own change, said at the right end of
  // the row of tools over that row's own room: the table's head row does not move by even a pixel as it comes, nor as
  // it goes. (A view's filter is a chip in a line of its own under the tools, which is not this.)
  const headRow = page.locator('table.grid thead tr').first();
  const drafted = table.locator('.view-drafted');
  const rowOfTools = table.locator('.view-tools');
  const headBefore = await box(headRow);
  await page.locator('table.grid thead th[data-column]').nth(1).locator('.grid-head').click();
  await page.locator('.headmenu').getByRole('menuitem', { name: 'Hide', exact: true }).click();
  await page.locator('.headmenu').waitFor({ state: 'detached' });
  await drafted.getByText('Only you see these changes').waitFor();
  const headDrafted = await box(headRow);
  expect(`the table's head row not to move as the draft's note came: ${said(headBefore)} then ${said(headDrafted)}`, headDrafted.y === headBefore.y && headDrafted.x === headBefore.x && headDrafted.height === headBefore.height);
  await shoot(page, 'records-drafted', 'dark');
  // Over the row's own room at its right end, apart from every one of its own, its words over Reset and Save.
  const apartFromTools = async () => {
    const note = await box(drafted);
    const own = await rowOfTools.locator(':scope > :not(.view-drafted)').evaluateAll((all) => all.map((one) => one.getBoundingClientRect()).map(({ x, y, width, height }) => ({ x, y, width, height })));
    return { note, own, clear: own.every((one) => apart(note, one)) };
  };
  // Where the note's right end stands: the row's, or just before the table's New at the row's very end (card 885).
  const noteEnd = async () => {
    const adds = rowOfTools.locator(':scope > .view-new');
    return (await adds.count()) ? (await box(adds)).x - 8 : right(await box(rowOfTools));
  };
  const wide = await apartFromTools();
  expect(`the note at the right end of the row of tools, over none of its own: ${said(wide.note)} in ${said(await box(rowOfTools))}, beside ${wide.own.map(said).join(' | ')}`, Math.abs(right(wide.note) - (await noteEnd())) <= 1 && wide.clear);
  // One line (card 1113): Reset and Save for everyone after what it says, their middles level with it.
  const [saidBox, resetBox] = [await box(drafted.locator('.view-drafted-said')), await box(drafted.getByRole('button', { name: 'Reset', exact: true }))];
  expect(`Reset beside what it says, on its line: ${said(saidBox)} then ${said(resetBox)}`, resetBox.x >= right(saidBox) - 0.5 && Math.abs(resetBox.y + resetBox.height / 2 - (saidBox.y + saidBox.height / 2)) <= 1);
  // A filter added from the dropdown puts its chip under the row of tools; the note stays where it stood, at the row's
  // right end and over none of it.
  await rowOfTools.getByRole('button', { name: 'Filter', exact: true }).click();
  await dropdown.locator('.tune-pick-line').first().click();
  await dropdown.locator('.tune-editor').waitFor();
  await page.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });
  const chip = table.locator('.view-chips .view-chip').first();
  await chip.waitFor();
  const filtered = await apartFromTools();
  expect(`the note where it stood as a chip came under the row: ${said(wide.note)} then ${said(filtered.note)}`, Math.abs(filtered.note.y - wide.note.y) <= 0.5 && Math.abs(right(filtered.note) - right(wide.note)) <= 0.5 && filtered.clear && (await box(chip)).y >= bottom(filtered.note) - 0.5);
  await chip.locator('.view-chip-out').click();
  await chip.waitFor({ state: 'detached' });
  // With the Tools panel beside the table, the row narrower, the note stays at its right end while it has the room
  // there beside the row's own, over none of them.
  await page.locator('.view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true }).click();
  await page.locator('.table-with > .table-tools[data-rest]').waitFor();
  // Whole where the narrower row has room for its line, folded into a … where it has not (card 1113): at its end either way.
  await table.locator('.view-drafted').waitFor();
  const beside = await apartFromTools();
  expect(`the note at the narrower row's right end with the panel open, over none of its own: ${said(beside.note)} in ${said(await box(rowOfTools))}, beside ${beside.own.map(said).join(' | ')}`, Math.abs(right(beside.note) - (await noteEnd())) <= 1 && beside.clear);
  // Narrower still, the row has no room for it beside its own: it folds into a … at the row's end, on the row's line
  // and over none of its own (it once hid Sort; card 1113: nothing of the row wraps).
  // (The table's search is a magnifier, as a chart's, since card 877: the row is narrower by a field than it was.)
  await page.setViewportSize({ width: 840, height: 860 });
  await table.locator('.view-drafted.view-drafted-folded').waitFor();
  const narrow = await apartFromTools();
  expect(`the note folded on the row's line with no room beside its own, over none of them: ${said(narrow.note)} beside ${narrow.own.map(said).join(' | ')}`, narrow.clear && narrow.own.every((one) => narrow.note.y < bottom(one) && bottom(narrow.note) > one.y) && Math.abs(right(narrow.note) - (await noteEnd())) <= 1);
  await shoot(page, 'records-drafted-narrow', 'dark');
  await page.setViewportSize({ width: 1280, height: 860 });
  await table.locator('.view-drafted').waitFor();
  await page.locator('.view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true }).click();
  await page.locator('.table-with > .table-tools').waitFor({ state: 'detached' });
  await table.locator('.view-drafted:not(.view-drafted-folded)').waitFor();
  expect(`the head row where it was once the panel is put away again: ${said(headBefore)} then ${said(await box(headRow))}`, (await box(headRow)).y === headBefore.y);
  await drafted.getByRole('button', { name: 'Reset', exact: true }).click();
  await drafted.waitFor({ state: 'detached' });
  const headAfter = await box(headRow);
  expect(`the table's head row not to move as the draft's note went: ${said(headBefore)} then ${said(headAfter)}`, headAfter.y === headBefore.y && headAfter.x === headBefore.x);
  // Laid out as a list in a view of its own, the rows in hand are searched there, and the table's view is not.
  await table.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^List/ }).click();
  await page.locator('.rows-list .rows-line').nth(1).waitFor();
  await table.locator('.view-tools').getByRole('button', { name: 'Search stages', exact: true }).click();
  await page.getByRole('searchbox', { name: 'Search the stages of this view' }).fill('reviewer');
  await page.waitForFunction(() => document.querySelectorAll('.rows-list .rows-line').length === 1);
  expect('the row found the reviewers’ stage', (await page.locator('.rows-list .rows-line').first().innerText()).includes('review'));
  await table.locator('.view-tabs').getByRole('tab', { name: 'Stages', exact: true }).click();
  await rowsAre(2, 'the table’s view, not searched by the list’s words');
  // Nothing typed, the table's search is its magnifier alone, as a chart's is (card 877).
  expect('the table’s search empty', (await table.locator('.view-tools .rows-find .view-find-box').count()) === 0);

  // ── At a phone's width nothing overlaps, and everything is inside the screen ──
  const phone = await (await browser.newContext({ viewport: { width: 390, height: 844 }, colorScheme: 'dark', hasTouch: true, isMobile: true })).newPage();
  const was = page;
  page = phone;
  await signIn(phone);
  await phone.evaluate(() => (location.hash = '#/board/shop'));
  const small = phone.locator('.view .split > .view-head').first();
  await small.locator('.view-tools').waitFor();
  const parts = [
    ['the tabs', small.locator('.view-bar > .view-tabs')],
    ['Add card', small.locator('.view-bar .board-acts')],
    ['Search', small.locator('.view-tools').getByRole('button', { name: 'Search cards', exact: true })],
    ['Filter', small.locator('.view-tools').getByRole('button', { name: 'Filter', exact: true })],
    ['Sort', small.locator('.view-tools').getByRole('button', { name: 'Sort', exact: true })],
  ];
  const drawnAt = [];
  for (const [what, locator] of parts) drawnAt.push([what, await box(locator)]);
  for (const [what, at] of drawnAt) expect(`${what} inside the screen: ${said(at)}`, at.x >= 0 && right(at) <= 390.5);
  for (let a = 0; a < drawnAt.length; a += 1) for (let b = a + 1; b < drawnAt.length; b += 1) expect(`${drawnAt[a][0]} and ${drawnAt[b][0]} apart: ${said(drawnAt[a][1])}, ${said(drawnAt[b][1])}`, apart(drawnAt[a][1], drawnAt[b][1]));
  const doing = phone.locator('.board .column[data-column="doing"]');
  await doing.scrollIntoViewIfNeeded();
  await doing.locator('.column-head > .column-rule').filter({ hasText: 'The worker is busy' }).waitFor();
  const [pName, pRule, pCount, pColumn] = [await box(doing.locator('.column-head > .column-name')), await box(doing.locator('.column-head > .column-rule')), await box(doing.locator('.column-head > .column-count')), await box(doing)];
  expect(`Doing's sentence apart from its name and count at a phone's width: ${said(pName)}, ${said(pRule)}, ${said(pCount)}`, apart(pRule, pName) && apart(pRule, pCount));
  expect(`Doing's sentence inside its column at a phone's width: ${said(pRule)} in ${said(pColumn)}`, pRule.x >= pColumn.x && right(pRule) <= right(pColumn) + 0.5);
  await shoot(phone, 'phone');
  page = was;

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/viewtools-failed.png` }).catch(() => {});
} finally {
  held?.write('go\n');
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  work.server.close();
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
