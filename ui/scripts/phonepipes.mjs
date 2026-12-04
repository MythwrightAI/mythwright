// A project's Pipelines by touch at a phone's width and a tablet's (card 823), by the boxes: the Pipelines table,
// smart connect's drawer, a file kept in sync, a round's Diff with Restore, the guarded removals' answer, Pause, and
// the Graph layout.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/phonepipes.mjs [out-dir]
//
// Ada owns the factory; a project of its own for each size (Shop at 390 by 844, Shed at 820 by 1180), each with the
// insights example's Build times and a stand-in scout (`cli-standin`) that proposes a contract keeping a file of
// customers in sync by their email. At each size, touched, in the scheme it runs in (SCHEME), held: nothing over
// anything else or past the window's sides (`crowded.mjs`), the drawer the whole screen on a phone and its head on
// it, and what is pressed in the drawer at least 44 px each way (`touched.mjs`), through:
//
//   - the Pipelines table, its Smart connect… and a row's Sync now on the screen;
//   - smart connect's drawer: a file chosen, Keep in sync, Connect; the proposal and Approve and Decline;
//   - the file changed and synced from its row; the pipeline's drawer and its steps; the round's Diff;
//   - half the file gone: the round that waits, its rows to take away and Take them away;
//   - the Diff of that round with Restore; Pause;
//   - a view laid out as a Graph, its stage in the window.
//
// Pictures `phonepipes-<width>-<n>-<what>-<scheme>.png`. WIDTH goes round at one width only. No agent's real
// program is run.
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { closeTools, openDetails, toolsOf } from './gear.mjs';
import { offScreen, tooSmall } from './touched.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'phonepipes-data');
const home = join(out, 'phonepipes-home');
const scheme = process.env.SCHEME ?? 'dark';

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo build --bin cli-standin\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const old of await readdir(out)) if (old.startsWith('phonepipes-') && old.endsWith(`-${scheme}.png`)) await rm(join(out, old));
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const head = 'name,email,joined,plan,age\n';
const ada = (age) => `Ada,ada@example.com,30/11/2026,pro,${age}\n`;
const grace = 'Grace,grace@example.com,01/12/2026,free,n/a\n';
const edsger = 'Edsger,edsger@example.com,02/12/2026,pro,72\n';
const barbara = 'Barbara,barbara@example.com,03/12/2026,free,51\n';
const answer = join(home, 'answer.txt');
await writeFile(
  answer,
  [
    'A customer is known by their email.',
    '```toml',
    'name = "Clients"',
    'fills = "clients"',
    '[source]',
    'kind = "file"',
    '[sync]',
    'when = "asked"',
    'key = "email"',
    ...[
      ['name', 'text'],
      ['email', 'text'],
      ['joined', 'date', 'change = "date:%d/%m/%Y"'],
      ['plan', 'choice', 'of = ["free", "pro"]'],
      ['age', 'number'],
    ].flatMap(([field, kind, more]) => ['[[fields]]', `from = "${field}"`, `to = "${field}"`, `kind = "${kind}"`, ...(more ? [more] : [])]),
    '```',
    '',
  ].join('\n'),
);

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `proposer=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const file = (project, text) => writeFile(join(data, 'projects', project, 'data', 'customers.csv'), text);

const problems = [];
let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  const sizes = process.env.WIDTH ? [[Number(process.env.WIDTH), Number(process.env.HEIGHT ?? 844), 'shop']] : [[390, 844, 'shop'], [820, 1180, 'shed']];
  for (const [, , project] of sizes) {
    await cli('project', 'create', '--bare', project);
    await cli('agent', 'add', `scout-${project}`, '--adapter', 'proposer', '--project', project, '--template', 'helper', '--yes');
    await cli('pipeline', 'set', project, 'examples/insights/build-times.toml');
    await mkdir(join(data, 'projects', project, 'data'), { recursive: true });
    await file(project, head + ada(36) + grace + edsger);
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });

  for (const [width, height, project] of sizes) {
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
      await page.screenshot({ path: join(out, `phonepipes-${width}-${String(step).padStart(2, '0')}-${what}-${scheme}.png`) });
      console.log(`${width}  ${step}. ${what}`);
    };
    const drawer = page.locator('.drawer[data-rest]');
    /** The drawer: the whole screen on a phone, its head on the screen, and its Close a finger's size. */
    const drawerHeld = async (what) => {
      await drawer.waitFor();
      wrong(what, await offScreen(page, drawer.locator('.drawer-head'), "the drawer's head"));
      if (width < 600) {
        const box = await drawer.boundingBox();
        if (!box || box.x > 0.5 || box.width < width - 0.5) problems.push(`${width}, ${what}: the drawer to have the screen's width, got ${JSON.stringify(box)}`);
      }
      wrong(what, await tooSmall(page, '.drawer[data-rest] .drawer-head'));
    };
    /** The drawer's ways on (a round's Diff ›, its table, the round that waits) and its way back: 44 px tall. */
    const waysOn = async (what) => wrong(what, await tooSmall(page, '.drawer[data-rest] .drawer-body', 44, { wide: 30, except: ':not(.tools-back):not(.link)' }));
    const close = async () => {
      await drawer.getByRole('button', { name: 'Close', exact: true }).first().tap();
      await page.locator('.drawer').waitFor({ state: 'detached' });
    };

    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().tap();
    await page.locator('.panes').waitFor();

    // ── the Pipelines table ──
    await page.evaluate((project) => (location.hash = `/pipelines/${project}`), project);
    const list = page.locator('.view:not([hidden]) .pipelines-page');
    await list.locator('tr[data-row="fill:Build times"]').waitFor();
    await seen('pipelines', { pressed: '.pipelines-page .view-head' });
    // Smart connect… is a line of the page's settings, in the panel its gear opens over the page on a phone (card 883).
    await openDetails(page, 'tap');
    const connect = toolsOf(page).locator('.table-detail').filter({ hasText: 'Smart connect…' });
    wrong('the pipelines', await offScreen(page, connect, 'Smart connect…'));

    // ── smart connect: a file chosen, the proposal, Approve ──
    await connect.tap();
    const form = drawer.locator('.connect-form');
    await form.waitFor();
    await page.waitForFunction(() => [...document.querySelectorAll('.connect-form select option')].some((one) => one.value === 'data/customers.csv'));
    await drawerHeld('connect');
    await form.getByLabel('File').selectOption('data/customers.csv');
    await form.getByLabel(/^Keep in sync/).check();
    await seen('connect-choose', { within: '.drawer', pressed: '.connect-form' });
    await form.getByRole('button', { name: 'Connect', exact: true }).tap();
    const view = drawer.locator('.connect-view');
    await view.locator('.connect-stage', { hasText: 'Waits for you to approve it' }).waitFor();
    await seen('connect-proposal', { within: '.drawer', pressed: '.connect-view' });
    const approve = view.getByRole('button', { name: 'Approve', exact: true });
    await approve.scrollIntoViewIfNeeded();
    wrong('the proposal', await offScreen(page, approve, 'Approve'));
    wrong('the proposal', await offScreen(page, view.getByRole('button', { name: 'Decline', exact: true }), 'Decline'));
    await seen('connect-approve', { within: '.drawer', pressed: '.connect-view' });
    await waysOn('connect-approve');
    await approve.tap();
    await view.locator('.connect-stage', { hasText: 'Made clients' }).waitFor();
    await seen('connect-made', { within: '.drawer', pressed: '.connect-view' });
    await close();
    // Smart connect… was a step into the page's settings: put away, the panel it was pressed in is back over the page (card 881).
    await toolsOf(page).locator('.table-details').waitFor();
    await closeTools(page, 'tap');

    // ── synced from its row: Sync now on the screen, the drawer's steps, the round's Diff ──
    const row = list.locator('tr[data-row="fill:Clients"]');
    await row.waitFor();
    await page.waitForFunction(() => !document.querySelector('.view:not([hidden]) .pipelines-page tr[data-row^="connect:"]'));
    // The first of the row's Actions, an icon called Sync now (card 882).
    const syncRow = row.locator('.grid-button').getByRole('button', { name: /^Sync now, for / });
    // On a phone no button is held at the edge (card 823): each is a column as any other, whole once scrolled to. The
    // row's title has its room, and its Open is an arrow a finger's size at the title's end.
    const open = row.getByRole('button', { name: 'Open Clients', exact: true });
    wrong("the row's Open", await offScreen(page, open, "the row's Open"));
    wrong("the row's Open", await tooSmall(page, '.view:not([hidden]) .pipelines-page tr[data-row="fill:Clients"] td.grid-title', width < 761 ? 44 : 34, { except: ':not(.grid-open)' }));
    const titled = await row.evaluate((tr) => {
      const cell = tr.querySelector('td.grid-title .cell');
      const words = cell?.querySelector('.truncate') ?? cell;
      const open = tr.querySelector('.grid-open')?.getBoundingClientRect();
      return { cut: words ? words.scrollWidth > words.clientWidth + 0.5 : true, over: open && cell ? cell.getBoundingClientRect().right - open.left : 1, held: [...tr.querySelectorAll('td.grid-button')].some((one) => getComputedStyle(one).position === 'sticky') };
    });
    if (titled.cut || titled.over > 0.5) problems.push(`${width}: the title whole and beside its Open, got ${JSON.stringify(titled)}`);
    if (width < 761 && titled.held) problems.push(`${width}: no button held at the edge on a phone`);
    await syncRow.scrollIntoViewIfNeeded();
    wrong("the row's Sync now", await offScreen(page, syncRow, "the row's Sync now, scrolled to"));
    wrong("the row's Sync now", await tooSmall(page, '.view:not([hidden]) .pipelines-page tr[data-row="fill:Clients"] .grid-button', 36));
    const square = await syncRow.boundingBox();
    if (!square || Math.abs(square.width - square.height) > 1) problems.push(`${width}: Sync now an icon as wide as it is tall, got ${JSON.stringify(square)}`);
    await list.locator('.grid-scroll').evaluate((one) => one.scrollTo(0, 0));
    await seen('pipelines-synced', { within: '.view:not([hidden]) .pipelines-page' });
    await file(project, head + ada(40) + grace + edsger + barbara);
    await syncRow.tap();
    await page.locator('.toast', { hasText: 'A round of Clients began' }).first().waitFor();
    await row.locator('.cell-opens').tap();
    const about = drawer.locator('.pipeline-about[data-fill="Clients"]');
    const writes = about.locator('.pipeline-step[data-step="Writes"]');
    await writes.filter({ hasText: '~1 changed' }).waitFor();
    await drawerHeld('the pipeline');
    await seen('pipeline-drawer', { within: '.drawer', pressed: '.pipeline-about' });
    await waysOn('pipeline-drawer');
    await writes.getByRole('button', { name: 'Diff ›', exact: true }).tap();
    const diff = drawer.locator('.round-diff');
    await diff.locator('.diff-row.changed').waitFor();
    await drawerHeld('the round');
    await seen('round-diff', { within: '.drawer', pressed: '.drawer-body' });
    await waysOn('round-diff');
    await close();

    // ── half the file gone: the round waits, its rows to take away ──
    await file(project, head + ada(40) + edsger);
    await row.locator('.cell-opens').tap();
    await about.getByRole('button', { name: 'Sync now', exact: true }).tap();
    await about.getByRole('button', { name: 'A round waits for you ›', exact: true }).tap();
    const waits = drawer.locator('.connect-view[data-stage="waiting"]');
    await waits.locator('.connect-stage', { hasText: 'Waits for you: rows to take away' }).waitFor();
    await drawerHeld('the guarded round');
    await seen('guarded', { within: '.drawer', pressed: '.connect-view' });
    await waits.getByRole('button', { name: 'Take them away', exact: true }).tap();
    await drawer.locator('.connect-view .connect-stage', { hasText: 'Synced clients: +0 added, ~0 changed, −2 removed' }).waitFor();
    await seen('guarded-answered', { within: '.drawer', pressed: '.connect-view' });
    await close();

    // ── the Diff of that round, with Restore ──
    await row.locator('.cell-opens').tap();
    await writes.filter({ hasText: '−2 removed' }).waitFor();
    await writes.getByRole('button', { name: 'Diff ›', exact: true }).tap();
    const gone = diff.locator('.diff-row.removed');
    await gone.first().waitFor();
    await seen('diff-restore', { within: '.drawer', pressed: '.round-diff' });
    await gone.first().getByRole('button', { name: 'Restore', exact: true }).tap();
    await gone.first().getByRole('button', { name: 'Restore', exact: true }).waitFor({ state: 'detached' });
    await close();

    // ── Pause ──
    await row.locator('.cell-opens').tap();
    await about.getByRole('button', { name: 'Pause', exact: true }).tap();
    await about.locator('.pipeline-state[data-state="paused"]').waitFor();
    await seen('paused', { within: '.drawer', pressed: '.pipeline-about' });
    await close();

    // ── a Graph view ──
    await list.getByRole('button', { name: 'Add a view' }).tap();
    const layouts = page.getByRole('menu').first();
    await layouts.waitFor();
    wrong('the layouts', await offScreen(page, layouts, 'the menu of layouts'));
    await seen('add-a-view', { pressed: '[role="menu"]' });
    await page.getByRole('menuitem', { name: /^Graph/ }).tap();
    await page.waitForFunction(() => document.querySelector('.view:not([hidden]) .pipelines-page .graph-stage')?.dataset.settled === 'yes');
    wrong('the graph', await offScreen(page, list.locator('.graph-stage'), 'the graph'));
    await seen('graph', { within: '.view:not([hidden]) .pipelines-page', pressed: '.view:not([hidden]) .pipelines-page .view-bar' });
    wrong('graph', await tooSmall(page, '.view:not([hidden]) .pipelines-page .view-tools', 44));
    await context.close();
  }
  await browser.close();
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: join(out, `phonepipes-failed-${scheme}.png`) }).catch(() => undefined);
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) console.error(failed);
if (problems.length > 0) console.error(`\n${problems.length} thing(s) wrong:\n${problems.join('\n')}`);
if (failed || problems.length > 0) process.exit(1);
console.log(`phonepipes: all good; pictures in ${out}`);
