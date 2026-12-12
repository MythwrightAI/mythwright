// A project's tables and what came with them since the last phone pass, by touch at a phone's width and a tablet's
// (card 823), by the boxes.
//
//   DAEMON=../target/debug/factory node scripts/phonetables.mjs [out-dir]
//
// Ada owns the factory. Shop has a board whose cards were moved by hand; a table of builds with a choice coloured by
// its declaration (Kind: check blue), a Result, a log each and a button column that opens it (Logs), seen as a table
// and as a board by result; a channel, #shop, with two agents and a council, review, asked once; and a channel of no
// project, #design, linked under Shop. At 390 by 844 and at 820 by 1180, touched, in the scheme it runs in (SCHEME),
// each of these is gone to and held: nothing over anything else or past the window's sides (`crowded.mjs`), what lies
// over the page (a menu, a picker, a dropdown, the drawer) wholly on the screen, and what is pressed in it at least
// 44 px each way where a finger is all there is to press it with (`touched.mjs`):
//
//   - the rail and its mark, the side panel;
//   - Shop's New… with Link a channel… and Link a page…, the picker; Show in a project… from #design; Linked here on
//     Shop's page;
//   - the table: Filter and Sort as their marks, the Filter dialog; a choice's dropdown with the swatch beside each
//     option, the colours of one; the column's Options with their colours; the board by result, its chips;
//   - the button column held in the window, and the log it opens in the drawer;
//   - a row's drawer, its row of tabs, Comments and History; its properties' grips, each beside its own line;
//   - the board's Analytics: Card times and Who did what as tables;
//   - the council: its face in the thread read about in the Tools panel, its Sessions and Seats, each a table.
//
// Pictures `phonetables-<width>-<n>-<what>-<scheme>.png`. WIDTH goes round at one width only.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 823) the rest that came since the last phone pass, at the same two sizes: the rail's mark (on the screen, in
// the accent), Link a channel… and Link a page… and their picker, Show in a project…, Linked here; a table's Filter
// and Sort (44 px) and the Filter dialog; a choice's dropdown inside the screen with its swatches, an option's
// colours, the column's Options; a board by result; the button column reached by scrolling, whole, the title's Open a
// 44 px arrow on a phone, the log it opens; a row's drawer and its tabs, its properties' grips 34 px each way and
// each beside its own line, clear of its name (card 1223); Card times and Who did what; a council read about in the
// Tools panel, its Sessions and Seats (`phonetables-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { channelsOf, unfoldAll } from './folded.mjs';
import { gripsAstray } from './grips.mjs';
import { offScreen, tooSmall } from './touched.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const scheme = process.env.SCHEME ?? 'dark';
const data = join(out, 'phonetables-data');
const home = join(out, 'phonetables-home');
const runs = join(out, 'phonetables-runs');

const TABLES = blueprint({
  name: 'phonetables',
  description: 'A table of builds, each with its log, seen as a table and as a board by result.',
  holds: ['projects', 'board'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: {
          title: { type: 'text', required: true },
          seconds: { type: 'number' },
          kind: { type: 'choice', of: ['build', 'check'], colours: { check: 'blue' } },
          result: { type: 'choice', of: ['passed', 'failed', 'skipped'] },
          log: { type: 'text' },
          logs: { type: 'button', button: { label: 'Logs', open: 'file', field: 'log', in: 'drawer' } },
        },
        views: { all: { kind: 'table' }, lanes: { kind: 'board', by: 'result' } },
      },
    },
  ],
});

await mkdir(out, { recursive: true });
for (const old of await readdir(out)) if (old.startsWith('phonetables-') && old.endsWith(`-${scheme}.png`)) await rm(join(out, old));
for (const dir of [data, home, runs]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, runs]) await mkdir(dir, { recursive: true });
await writeFile(join(runs, 'nightly.log'), Array.from({ length: 400 }, (_, at) => `${String(at).padStart(4, '0')} ${at % 50 === 7 ? 'ERROR the step failed' : 'ok'} and went on\n`).join(''));

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const problems = [];
let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Bake the bread');
  await cli('board', 'add', 'shop', 'Sell the loaves at the market on Saturday morning');
  for (const column of ['doing', 'review', 'doing', 'done']) await cli('board', 'move', 'shop-1', column);
  await cli('board', 'move', 'shop-2', 'doing');
  await loaded(cli, home, TABLES);
  await cli('apply', 'phonetables', '--project', 'shop');
  await cli('folders', 'add', runs);
  const RESULTS = ['passed', 'failed', 'passed', 'skipped', 'failed'];
  for (const [nth, result] of RESULTS.entries()) {
    await cli('record', 'add', 'shop', 'builds', `title=Build ${nth + 1}`, `seconds=${60 + nth * 30}`, `kind=${nth % 2 ? 'check' : 'build'}`, `result=${result}`, `log=${join(runs, 'nightly.log')}`);
  }
  await cli('channel', 'create', 'shop', '--project', 'shop');
  for (const agent of ['ann', 'bo']) await cli('agent', 'add', agent, '--project', 'shop', '--channel', 'shop', '--template', 'helper', '--yes');
  const agents = JSON.parse((await cli('agent', 'list', '--json')).stdout);
  const seats = (agents.agents ?? agents).filter((one) => ['ann', 'bo'].includes(one.name)).map((one) => `agent:${one.id ?? one.name}`);
  await cli('apply', 'std/council', '--key', 'council-shop-review', '--param', 'channel=shop', '--param', 'name=review', '--param', `seats=${JSON.stringify(seats)}`);
  await cli('channel', 'create', 'design');
  await cli('page', 'make', 'Style', 'guide');
  await cli('project', 'outline', 'shop', '--link-to', 'channel:design');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });

  const sizes = process.env.WIDTH ? [[Number(process.env.WIDTH), Number(process.env.HEIGHT ?? 844)]] : [[390, 844], [820, 1180]];
  for (const [at, [width, height]] of sizes.entries()) {
    const context = await browser.newContext({ viewport: { width, height }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
    const page = await context.newPage();
    shownLast = page;
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(`${width}: an error in the page: ${err.message}`));
    const wrong = (what, said) => {
      for (const one of said) problems.push(`${width}, ${what}: ${one}`);
    };
    let step = 0;
    /** A picture, after holding `within` apart and inside the window, and what is pressed in `pressed` large enough. */
    const seen = async (what, { within = 'body', pressed = null, least = 34 } = {}) => {
      await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running' || one.effect?.getComputedTiming().iterations === Infinity));
      wrong(what, await pageCrowded(page, within));
      if (pressed) wrong(what, await tooSmall(page, pressed, least));
      step += 1;
      await page.screenshot({ path: join(out, `phonetables-${width}-${String(step).padStart(2, '0')}-${what}-${scheme}.png`) });
      console.log(`${width}  ${step}. ${what}`);
    };
    const over = async (locator, what) => {
      await locator.first().waitFor();
      wrong(what, await offScreen(page, locator, what));
    };
    const drawer = page.locator('.drawer[data-rest]');
    const closeDrawer = async () => {
      await drawer.getByRole('button', { name: 'Close', exact: true }).first().tap();
      await page.locator('.drawer').waitFor({ state: 'detached' });
    };
    const nav = page.locator('.nav');
    /** The side panel out, on `rail`'s part of it, its branches unfolded. */
    const side = async (rail) => {
      if (!(await page.locator('.rail').isVisible())) await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
      const button = page.locator('.rail').getByRole('button', { name: rail, exact: true });
      if ((await button.getAttribute('aria-pressed')) !== 'true') await button.tap();
      await sideSettled(page);
    };
    const rowMenu = page.locator('.row-menu:not(.row-beside)');
    const beside = page.locator('.row-menu.row-beside');

    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().tap();
    await page.locator('.panes').waitFor();

    // ── the rail, its mark, and the side panel ──
    await side('Resources');
    await unfoldAll(page);
    await nav.getByText('Shop', { exact: true }).first().waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.tap();
    await seen('side-panel', { within: '.sidebar', pressed: '.rail', least: 44 });
    // The rail's mark of the place shown: on the screen, beside Resources, and drawn in the accent, as the owner asked.
    const mark = page.locator('.rail .slide-mark-y');
    await over(mark, "the rail's mark");
    const marked = await mark.evaluate((one) => {
      const at = one.getBoundingClientRect();
      const place = document.querySelector('.rail .rail-button[aria-pressed="true"]').getBoundingClientRect();
      const probe = document.createElement('span');
      probe.style.color = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).color;
      probe.remove();
      return { width: at.width, beside: at.top >= place.top - 1 && at.bottom <= place.bottom + 1, accent: getComputedStyle(one).backgroundColor === accent };
    });
    if (!(marked.width >= 1 && marked.beside && marked.accent)) problems.push(`${width}: the rail's mark beside the place shown, in the accent, got ${JSON.stringify(marked)}`);

    // ── Shop's New…: Link a channel…, Link a page… ──
    await nav.getByRole('button', { name: 'More for Shop', exact: true }).first().tap();
    await over(rowMenu, "Shop's menu");
    await rowMenu.getByRole('menuitem', { name: 'New…', exact: true }).tap();
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.row-beside')).visibility !== 'hidden');
    await over(beside, 'the menu beside it');
    await seen('new-menu', { within: '.sidebar', pressed: '.row-menu', least: 40 });
    await beside.getByRole('menuitem', { name: 'Link a channel…', exact: true }).tap();
    const picker = page.locator('.modal.link-picker');
    await over(picker, 'the picker of channels');
    await seen('link-channel', { within: '.modal', pressed: '.modal.link-picker' });
    await page.keyboard.press('Escape');
    await picker.waitFor({ state: 'detached' });
    await side('Resources');
    await nav.getByRole('button', { name: 'More for Shop', exact: true }).first().tap();
    await rowMenu.getByRole('menuitem', { name: 'New…', exact: true }).tap();
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.row-beside')).visibility !== 'hidden');
    await beside.getByRole('menuitem', { name: 'Link a page…', exact: true }).tap();
    await over(picker, 'the picker of pages');
    await seen('link-page', { within: '.modal', pressed: '.modal.link-picker' });
    await page.keyboard.press('Escape');
    await picker.waitFor({ state: 'detached' });

    // ── Show in a project… from #design ──
    await side('Channels');
    await page.getByRole('navigation', { name: 'Channels', exact: true }).getByRole('button', { name: 'More for #design', exact: true }).tap();
    await rowMenu.getByRole('menuitem', { name: 'Show in a project…', exact: true }).tap();
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.row-beside')).visibility !== 'hidden');
    await over(beside, 'the projects offered');
    await seen('show-in-project', { within: '.sidebar', pressed: '.row-menu', least: 40 });
    await page.keyboard.press('Escape');

    // ── Linked here, on Shop's page ──
    await side('Resources');
    await nav.locator('[data-project="shop"]').locator(':scope > .nav-row .nav-item, :scope > .nav-line > .nav-item').first().tap();
    const here = page.locator('.view:not([hidden]) .linked-here');
    await here.waitFor();
    await here.scrollIntoViewIfNeeded();
    await seen('linked-here', { pressed: '.view:not([hidden]) .linked-here' });

    // ── the table: Filter and Sort, a choice's dropdown and its colours, Options, the board by result ──
    await page.goto(`${url}/shop/builds`);
    const table = page.locator('.view:not([hidden])');
    await table.locator('tr[data-row="shop-builds-1"]').waitFor();
    await seen('table', { pressed: '.view:not([hidden]) .view-tabs' });
    wrong('table', await tooSmall(page, '.view:not([hidden]) .view-tools', 44));
    await table.getByRole('button', { name: 'Filter', exact: true }).tap();
    const filters = page.getByRole('dialog').first();
    await over(filters, 'the Filter dialog');
    await seen('table-filter', { pressed: '[role="dialog"]' });
    await page.keyboard.press('Escape');
    await filters.waitFor({ state: 'detached' });
    const grid = table.locator('.table-main table.grid');
    await grid.getByRole('button', { name: 'Result of Build 1', exact: true }).tap();
    const dropdown = page.locator('.cell-edit .select-menu');
    await dropdown.getByRole('option', { name: /passed/ }).waitFor();
    await over(dropdown, "the choice's dropdown");
    await seen('choice-dropdown', { within: '.cell-edit', pressed: '.cell-edit .select-menu', least: 36 });
    await dropdown.getByRole('button', { name: 'Colour of passed', exact: true }).tap();
    const colours = dropdown.getByRole('radiogroup', { name: 'Colour of passed' });
    await over(colours, 'the colours of an option');
    await seen('choice-colours', { within: '.cell-edit', pressed: '.cell-edit .select-menu' });
    await page.keyboard.press('Escape');
    await page.keyboard.press('Escape');
    await page.locator('.cell-edit').waitFor({ state: 'detached' }).catch(() => undefined);
    await grid.locator('thead th[data-column="result"] .grid-head').tap();
    const head = page.locator('.headmenu:not(.colform)');
    await head.getByRole('menuitem', { name: /^Options/ }).tap();
    await head.getByRole('button', { name: 'Colour of failed', exact: true }).waitFor();
    await over(head, "the column's options");
    await seen('column-options', { pressed: '.headmenu' });
    await page.keyboard.press('Escape');
    await page.keyboard.press('Escape');
    await table.getByRole('tab', { name: /^Lanes/ }).tap();
    await table.locator('.table-main .column .card').first().waitFor();
    await seen('table-board', { within: '.view:not([hidden])' });
    await table.getByRole('tab', { name: /^All/ }).tap();
    await grid.locator('tr[data-row="shop-builds-1"]').waitFor();

    // ── the button column held in the window, and the log it opens ──
    const logs = grid.locator('tr[data-row="shop-builds-1"] td.grid-button .row-button', { hasText: 'Logs' });
    const opener = grid.locator('tr[data-row="shop-builds-1"]').getByRole('button', { name: 'Open Build 1', exact: true });
    wrong('the Open button', await offScreen(page, opener, "the row's Open"));
    wrong('the Open button', await tooSmall(page, '.view:not([hidden]) tr[data-row="shop-builds-1"] td.grid-title', width < 761 ? 44 : 34, { except: ':not(.grid-open)' }));
    await logs.scrollIntoViewIfNeeded();
    await over(logs, 'the Logs button');
    wrong('the Logs button', await tooSmall(page, '.view:not([hidden]) tr[data-row="shop-builds-1"] td.grid-button', 36));
    await logs.tap();
    await drawer.locator('.machinefile-text').waitFor();
    await over(drawer.locator('.drawer-head'), "the drawer's head");
    await seen('log-drawer', { within: '.drawer', pressed: '.drawer[data-rest] .drawer-head, .drawer[data-rest] .pressed-views, .drawer[data-rest] .machinefile-head' });
    await closeDrawer();

    // ── a row's drawer and its row of tabs ──
    await grid.locator('tr[data-row="shop-builds-2"]').getByRole('button', { name: /^Open/ }).tap();
    await drawer.locator('.record-tabs').waitFor();
    for (const name of ['Details', 'Comments', 'History']) {
      await drawer.getByRole('tab', { name: new RegExp(`^${name}`) }).tap();
      await drawer.locator(`[role="tab"][aria-selected="true"][data-name^="${name}"]`).waitFor();
      await over(drawer.locator('.record-tabs [role="tablist"]'), 'the row of tabs');
      await seen(`row-${name.toLowerCase()}`, { within: '.drawer', pressed: '.drawer[data-rest] .drawer-head, .drawer[data-rest] .record-tabs' });
      // Its properties' grips, shown always to a finger and as large as one (card 1223): each beside its own line,
      // clear of its name and inside the screen, in the gutter made wider for them (`grips.mjs`).
      if (name === 'Details') {
        const props = drawer.locator('.row-props dl');
        wrong('row-details', await gripsAstray(props, width));
        if ((await props.locator('.carry-grip').count()) === 0) wrong('row-details', ['no grip on its properties']);
      }
    }
    await closeDrawer();

    // ── the board's Analytics: Card times and Who did what ──
    await page.goto(`${url}/shop/board`);
    await page.locator('.board .card').first().waitFor();
    await page.locator('.view:not([hidden]) .head-acts button.head-analytics').tap();
    const analytics = page.locator('.view:not([hidden]) .analytics-page');
    for (const [name, rows, called] of [['Card times', '.analytics-times tbody tr[data-row]', 'card-times'], ['Members', '.analytics-counts tbody tr[data-row]', 'who-did-what']]) {
      await analytics.locator('.analytics-tabs').getByRole('tab', { name, exact: true }).tap();
      await analytics.locator(rows).first().waitFor();
      await analytics.locator(rows).first().scrollIntoViewIfNeeded();
      await seen(`analytics-${called}`, { within: '.view:not([hidden])', pressed: '.view:not([hidden]) .analytics-tabs' });
    }

    // ── the council: asked once, its face read about in the Tools panel, its Sessions and Seats ──
    if (at === 0) await cli('post', 'shop', '@review look at the branch shop-12');
    await side('Channels');
    const expand = channelsOf(page).getByRole('button', { name: 'Expand all', exact: true });
    if (await expand.count()) await expand.tap();
    await channelsOf(page).getByText('shop', { exact: true }).first().tap();
    await page.locator('.channel .view-head h1', { hasText: 'shop' }).waitFor();
    const asked = page.locator('.message', { hasText: '@review look at the branch shop-12' }).first();
    await asked.locator('.replies').first().waitFor({ timeout: 60_000 });
    await asked.locator('.replies').first().tap();
    const opening = page.locator('.thread .message', { hasText: 'Asking 2 seats' }).first();
    await opening.waitFor({ timeout: 60_000 });
    await opening.locator('.avatar').first().tap();
    const about = page.locator('.context[data-rest] .council-seen');
    await about.locator('.council-settings li').first().waitFor();
    await seen('council-about', { within: '.context', pressed: '.context[data-rest] .council-seen, .context[data-rest] .context-tabs' });
    await about.locator('button.council-sessions').tap();
    const sessions = page.locator('.view:not([hidden]) .table-body tbody tr[data-row]');
    await sessions.first().waitFor({ timeout: 60_000 });
    await seen('council-sessions', { within: '.view:not([hidden])', pressed: '.view:not([hidden]) .view-tools' });
    await page.evaluate(() => (location.hash = '#/table/shop/council-ballots'));
    await page.locator('.view:not([hidden]) .table-body tbody tr[data-row]').nth(1).waitFor({ timeout: 60_000 });
    await seen('council-seats', { within: '.view:not([hidden])', pressed: '.view:not([hidden]) .view-tools' });
    await context.close();
  }
  await browser.close();
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: join(out, `phonetables-failed-${scheme}.png`) }).catch(() => undefined);
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, runs]) await rm(dir, { recursive: true, force: true });
}
if (failed) console.error(failed);
if (problems.length > 0) console.error(`\n${problems.length} thing(s) wrong:\n${problems.join('\n')}`);
if (failed || problems.length > 0) process.exit(1);
console.log(`phonetables: all good; pictures in ${out}`);
