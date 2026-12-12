// What a table's lines open is shown in the table's place, with a path back (card 799).
//
//   DAEMON=../target/debug/factory node scripts/sametab.mjs [out-dir]
//
// A project has a table of builds that a pipeline fills (the insights
// example's Build times, from what a script says). In a browser and in the
// desktop window (`window.desktop`), each held on the same page:
//
//   - the table left searched, scrolled down, its Tools panel open at
//     Automations: How its rows get here's line of the process that fills
//     it (card 904) shows that process's page in its place, on its runs,
//     the same tab (no tab more in the window; one entry more of the
//     browser's history), under `Build times › Build times` (the table, and
//     the process called by what it does), and the address says it
//     (`/instance/<id>?from=/shop/build-times`); a run pressed there (its
//     Runs) goes on along the path (`… › Run`);
//   - its first part brings the table back exactly as it was left: what was
//     searched, where it was scrolled, the panel at Automations;
//   - Analytics, from the panel's list, likewise, gone back from by Alt and
//     the left arrow; Activity and Measurements of its project likewise,
//     back by the part and by the keys; an instance pressed in Activity
//     there goes on along the path (`… › Activity › <its name>`);
//   - what an automation last acted on opens the row in the drawer over the
//     same table, which is as it was once the drawer is closed;
//   - while any of them shows in its place, the side panel keeps the table's
//     line marked as the line showing (the path's first part), and still
//     after the way back;
//   - a line pressed with Ctrl, and by the middle button, opens the thing in
//     a tab of its own instead: a tab of the window, a tab of the browser's,
//     as itself (no path), and the table stays; Activity and Measurements
//     there are narrowed to the table's project, which a browser's address
//     says (`/measurements?project=shop`), read again too, with nothing the
//     browser kept of the narrowing to say it; a process's Open in Activity
//     peeks at it in the drawer, the path as it was (card 1103); the process's line there is
//     its page (`/instance/<id>`);
//   - read again where a run is shown under the path, the same is shown
//     under the same path, its middle part brings back the process's page,
//     and its first part the table;
//   - on a phone's width the panel lies over the table: the line pressed
//     there is shown in its place under the path, which fits, and the path
//     brings back the table with its panel open.
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (cards 799 and 805, a browser's check by `IN_PLACE` in `windowed.ts`, its window told so
// itself) in a browser and in the desktop window, a table of builds the insights example's
// Build times pipeline fills from a script (`--from gate.sh`), left searched, scrolled and
// with its Tools panel at Automations; its line of the process that fills it (card 904)
// showing that process's page in its place under `Shop › Build times › Build times` on its
// Runs (no tab more; one history entry more and the address
// `/instance/<id>?from=/shop/build-times`), a run from its Runs going on along the path (`…
// › Run`, `?from=…&from=/shop/pipelines`), and the path's first part bringing the table back
// exactly as left; Analytics from the list, back by Alt and the left arrow; Activity back by
// the path (its address `?from=` and `?project=shop`, narrowed to Shop), a process there (no
// conductor) opened by its row's Open going on along the path under its blueprint's name,
// Measurements by the keys; the side panel's line of the table marked as the line showing
// while each shows in its place and after going back; Ctrl and the middle button opening
// each as itself in a tab of its own (the window's, not marking the table's line; the
// browser's, at `/measurements?project=shop` and `/activity?project=shop`, narrowed to Shop
// with nothing the browser kept saying so, and again once read again); the process's line
// with Ctrl in the window and by the middle button in a browser opening its page as itself
// (`/instance/<id>`, no path); what an automation last acted on in the drawer over the same
// table, as left once closed; a round's run under its path read again, the same path, its
// middle part bringing back the process's page and its first the table; and on a phone the
// process's path fitting and going back to the table with its panel (`sametab-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { openDetails, openPart, partOf, toolsOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'sametab-data');
const home = join(out, 'sametab-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
let key = '';
/** A build said by a script outside, with a key that says builds and nothing else: the pipeline that fills the table hears it and adds the row. */
const build = async (worktree, seconds) => run(binary, ['emit', 'build.ran', '--from', 'gate.sh', '--data', JSON.stringify({ kind: 'check', built: 'gate', worktree, seconds, result: 'passed', project: 'shop' }), '--token', key, '--url', url], { cwd: repo, env });
/** How many rows the table of builds holds. */
const rowsKept = async () => {
  const listed = JSON.parse((await cli('record', 'list', 'shop', 'build-times', '--json')).stdout);
  return (listed.records ?? listed).length;
};

let failed = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:build.ran', '--json')).stdout).token;
  // Enough rows that the table scrolls: each said is filled as its round ends, which is waited for, round by round.
  for (let at = 1; at <= 48; at += 8) await Promise.all(Array.from({ length: 8 }, (_, one) => build(`w${at + one}`, 100 * (at + one))));
  for (let kept = 0, asked = 0; (kept = await rowsKept()) < 48; asked += 1) if (asked > 600) throw new Error(`expected the pipeline to fill 48 rows, got ${kept}`);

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
  const signedIn = async (windowed, viewport = { width: 1360, height: 900 }) => {
    const context = await browser.newContext({ viewport, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (windowed)
      await page.addInitScript(() => {
        window.ipc = { postMessage: () => undefined };
        window.desktop = { frame: 'page', awake: 0 };
      });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    last = page;
    return page;
  };
  const builds = async (page) => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Build times', exact: true }).first().click();
    await page.getByText('check gate · w2', { exact: true }).first().waitFor();
  };
  const TABLE = '.view[data-tab="table:shop:build-times"]';
  /** How the table is left: what was searched, where it was scrolled, the panel and its part, and the part's place. */
  const leftAs = (page) =>
    page.locator(TABLE).evaluate((view) => {
      const panel = view.querySelector('.table-with > .table-tools');
      const body = panel?.querySelector('.table-tools-body');
      return {
        sought: view.querySelector('.rows-find .view-find-box')?.value ?? null,
        scrolled: Math.round(view.querySelector('.grid-scroll')?.scrollTop ?? -1),
        tools: panel ? (panel.querySelector('.tools-title')?.textContent ?? '') : null,
        part: body?.getAttribute('data-part') ?? null,
        view: view.querySelector('.view-tab[aria-selected="true"]')?.textContent?.trim() ?? null,
      };
    });
  /** Waits for the table to be back as it was left, frame by frame, and says how it was where it is not. */
  const backAs = async (page, was, what) => {
    await page.locator(TABLE).waitFor();
    let now = null;
    for (let frames = 0; frames < 120; frames += 1) {
      now = await leftAs(page);
      if (JSON.stringify(now) === JSON.stringify(was)) return;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
    throw new Error(`expected ${what} to bring the table back as it was left, ${JSON.stringify(was)}, got ${JSON.stringify(now)}`);
  };
  /** The path over what shows: each part's words. */
  const trail = (page) => page.locator('.view:not([data-away]) .sametab-trail').first();
  const parts = async (page) => (await trail(page).locator('.sametab-crumb, .sametab-here').allInnerTexts()).map((one) => one.trim());
  const pathIs = async (page, words, what) => {
    await trail(page).waitFor();
    for (let frames = 0; frames < 120; frames += 1) {
      if (JSON.stringify(await parts(page)) === JSON.stringify(words)) return;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
    throw new Error(`expected ${what} under the path ${words.join(' › ')}, got ${(await parts(page)).join(' › ')}`);
  };
  const tabCount = (page) => page.locator('.panes > .tabs [role="tab"]').count();
  /** The side panel's line of the table, and whether the panel marks it as the line showing. */
  const tableLine = (page) => page.locator('.nav [data-project="shop"]').getByRole('button', { name: 'Build times', exact: true }).first();
  /** The line of the process that fills the table, in its Automations. */
  const fedBy = (page) => partOf(page).locator('.rows-source [data-fed="Build times"]');
  /** The page of the process that fills the table showing, on its runs. */
  const pipelineMarked = (page) => page.locator('.view:not([hidden]) .blueprint-page[data-blueprint="std/fill"] [data-process-tab="runs"][aria-selected="true"]').waitFor();
  /** Opens the latest run of the process from its Runs tab: the newest is its first row. */
  const roundRun = async (page) => {
    await page.locator('.view:not([hidden]) .process-runs tbody tr[data-row]').first().locator('.cell-opens').click();
    await page.locator('.view .pipeline-run').waitFor();
  };
  const marked = async (page, yes, what) => {
    for (let frames = 0; frames < 120; frames += 1) {
      if (((await tableLine(page).getAttribute('aria-current')) === 'true') === yes) return;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
    throw new Error(`expected ${what}: the side panel's line of the table ${yes ? '' : 'not '}marked as the line showing`);
  };
  /** Waits for Activity or Measurements to be narrowed to a project, by its choice over the page. */
  const narrowedTo = async (page, project, what) => {
    const choice = page.locator('.view select.narrow').first();
    await choice.waitFor();
    for (let frames = 0; frames < 120; frames += 1) {
      if ((await choice.inputValue()) === project) return;
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
    throw new Error(`expected ${what} narrowed to ${project}, got "${await choice.inputValue()}"`);
  };
  /** Lets go of what this browser kept of how Activity and Measurements are narrowed, so that only an address can say it. */
  const forgetNarrowing = (page) =>
    page.evaluate(() => {
      for (const key of Object.keys(localStorage)) if (key.startsWith('client.factory.shown')) localStorage.removeItem(key);
    });
  const fitsAcross = async (page, what) => {
    const wide = await page.evaluate(() => ({ page: document.documentElement.scrollWidth, room: innerWidth, trail: document.querySelector('.view:not([data-away]) .sametab-trail')?.getBoundingClientRect().right ?? 0 }));
    expect(`${what}: nothing wider than the screen, got ${JSON.stringify(wide)}`, wide.page <= wide.room && wide.trail <= wide.room + 0.5);
  };

  for (const windowed of [false, true]) {
    const how = windowed ? 'window' : 'browser';
    const page = await signedIn(windowed);
    await builds(page);
    // Left searched, scrolled down and with its panel at Automations.
    // The table's search is a chart's: its magnifier opens the box (card 877).
    await page.locator(TABLE).locator('.rows-find .view-find-button').click();
    await page.locator(TABLE).locator('.rows-find .view-find-box').fill('gate');
    await page.locator(TABLE).getByText('check gate · w2', { exact: true }).first().waitFor();
    await openPart(page, 'Automations');
    await fedBy(page).waitFor();
    await page.locator(TABLE).locator('.grid-scroll').evaluate((box) => (box.scrollTop = 400));
    const was = await leftAs(page);
    expect(`the table to have been left scrolled and searched, got ${JSON.stringify(was)}`, was.scrolled > 100 && was.sought === 'gate' && was.part === 'automations');
    const tabsBefore = windowed ? await tabCount(page) : 0;
    const entries = await page.evaluate(() => history.length);

    // ── The pipeline that fills it, in its place ──
    await fedBy(page).click();
    await pipelineMarked(page);
    await pathIs(page, ['Shop', 'Build times', 'Build times'], `${how}: the process that fills it`);
    expect(`${how}: the table gone from the page`, (await page.locator(TABLE).count()) === 0);
    if (windowed) expect(`${how}: no tab more`, (await tabCount(page)) === tabsBefore);
    else {
      const now = await page.evaluate(() => history.length);
      expect(`${how}: an entry of the history more, ${entries} then ${now}`, now === entries + 1);
      const at = new URL(page.url());
      expect(`${how}: the address to say it, where from and the process, got ${at.pathname}${at.search}${at.hash}`, at.pathname.startsWith('/instance/') && at.search === '?from=/shop/build-times');
    }
    await marked(page, true, `${how}: the process's page shown in the table's place`);
    await page.screenshot({ path: `${out}/sametab-${how}-1-pipeline.png` });
    // A round's run goes on along the path.
    await roundRun(page);
    await pathIs(page, ['Shop', 'Build times', 'Build times', 'Run'], `${how}: a round's run`);
    await marked(page, true, `${how}: a round's run along the path`);
    if (!windowed) expect(`${how}: the run's address to say the path, got ${new URL(page.url()).search}`, /^\?from=\/shop\/build-times&from=\/instance\/[^&]+$/.test(new URL(page.url()).search));
    if (windowed) expect(`${how}: still no tab more, along the path`, (await tabCount(page)) === tabsBefore);
    await page.screenshot({ path: `${out}/sametab-${how}-2-run.png` });
    // Its first part brings the table back.
    await trail(page).getByRole('button', { name: 'Build times' }).first().click();
    await backAs(page, was, `${how}: the path's first part, from a run`);
    await marked(page, true, `${how}: the table back`);
    if (windowed) expect(`${how}: still no tab more`, (await tabCount(page)) === tabsBefore);

    // ── Analytics, from the panel's list, and back by Alt and the left arrow ──
    await openDetails(page);
    const listed = await leftAs(page);
    await toolsOf(page).locator('.table-detail', { hasText: 'Analytics' }).first().click();
    await page.locator('.view .analytics-page').waitFor();
    await pathIs(page, ['Shop', 'Build times', 'Analytics'], `${how}: its Analytics`);
    if (!windowed) expect(`${how}: Analytics' address, got ${new URL(page.url()).pathname}${new URL(page.url()).search}`, `${new URL(page.url()).pathname}${new URL(page.url()).search}` === '/shop/analytics/build-times?from=/shop/build-times');
    await page.keyboard.press('Alt+ArrowLeft');
    await backAs(page, listed, `${how}: Alt and the left arrow, from Analytics`);

    // ── Activity, back by the path; Measurements, back by the keys ──
    await toolsOf(page).locator('.table-detail', { hasText: 'Activity of Shop' }).first().click();
    await page.locator('.view .activity-tabs').waitFor();
    await pathIs(page, ['Shop', 'Build times', 'Activity'], `${how}: Activity of its project`);
    await narrowedTo(page, 'shop', `${how}: Activity in the table's place`);
    await marked(page, true, `${how}: Activity in the table's place`);
    if (!windowed) {
      const at = new URL(page.url());
      expect(`${how}: Activity's address to say the path and the project, got ${at.pathname}${at.search}`, `${at.pathname}${at.search}` === '/activity?from=/shop/build-times&project=shop');
    }
    await page.screenshot({ path: `${out}/sametab-${how}-3-activity.png` });
    // A process opened there (one that is no conductor, whose page is its own) is peeked at in the drawer over Activity
    // (card 1103), the path staying as it was; put away, Activity is as it was.
    const instance = page.locator('.view .processes-body tr[data-row]').filter({ hasNotText: 'std/conductor' }).first();
    // Its Open is shown as the row is pointed at, as any table's is.
    await instance.locator('td.grid-title').hover();
    await instance.locator('.grid-open').click();
    await page.locator('.drawer[data-rest] .process-peek .blueprint-page').waitFor();
    await pathIs(page, ['Shop', 'Build times', 'Activity'], `${how}: a process from Activity, peeked at in the drawer`);
    await page.keyboard.press('Escape');
    await page.locator('.drawer').waitFor({ state: 'detached' });
    await trail(page).getByRole('button', { name: 'Build times' }).first().click();
    await backAs(page, listed, `${how}: the path, from Activity`);
    await toolsOf(page).locator('.table-detail', { hasText: 'Measurements of Shop' }).first().click();
    await page.locator('.view').getByRole('heading', { name: 'Measurements', exact: true }).waitFor();
    await pathIs(page, ['Shop', 'Build times', 'Measurements'], `${how}: Measurements of its project`);
    await page.keyboard.press('Alt+ArrowLeft');
    await backAs(page, listed, `${how}: Alt and the left arrow, from Measurements`);
    await marked(page, true, `${how}: the table back from Measurements`);

    // ── With Ctrl, and by the middle button, a tab of its own ──
    const line = toolsOf(page).locator('.table-detail', { hasText: 'Measurements of Shop' }).first();
    if (windowed) {
      await line.click({ modifiers: ['Control'] });
      await page.locator('.panes > .tabs [role="tab"]', { hasText: 'Measurements' }).first().waitFor();
      expect(`${how}: Ctrl and a press to open a tab more`, (await tabCount(page)) === tabsBefore + 1);
      await page.locator('.view').getByRole('heading', { name: 'Measurements', exact: true }).waitFor();
      expect(`${how}: shown as itself, with no path`, (await page.locator('.view:not([data-away]) .sametab-trail').count()) === 0);
      await narrowedTo(page, 'shop', `${how}: Measurements in a tab of its own`);
      await marked(page, false, `${how}: Measurements in a tab of its own`);
      await page.locator('.panes > .tabs [role="tab"]', { hasText: 'Build times' }).first().click();
      await backAs(page, listed, `${how}: the table's tab shown again after Ctrl`);
      await toolsOf(page).locator('.table-detail', { hasText: 'Activity of Shop' }).first().click({ button: 'middle' });
      await page.locator('.panes > .tabs [role="tab"]', { hasText: 'Activity' }).first().waitFor();
      expect(`${how}: the middle button to open a tab more`, (await tabCount(page)) === tabsBefore + 2);
      await page.locator('.panes > .tabs [role="tab"]', { hasText: 'Activity' }).first().click();
      await narrowedTo(page, 'shop', `${how}: Activity in a tab of its own, by the middle button`);
      await page.locator('.panes > .tabs [role="tab"]', { hasText: 'Build times' }).first().click();
      await backAs(page, listed, `${how}: the table's tab shown again after the middle button`);
    } else {
      // Nothing the browser kept says how they are narrowed: the address alone does.
      await forgetNarrowing(page);
      const [apart] = await Promise.all([page.context().waitForEvent('page'), line.click({ modifiers: ['Control'] })]);
      await apart.waitForLoadState();
      const atApart = () => `${new URL(apart.url()).pathname}${new URL(apart.url()).search}`;
      expect(`${how}: a tab of the browser's at Measurements, as itself, of its project, got ${apart.url()}`, atApart() === '/measurements?project=shop');
      await narrowedTo(apart, 'shop', `${how}: Measurements in a tab of the browser's, by Ctrl`);
      expect(`${how}: no path over it`, (await apart.locator('.view:not([data-away]) .sametab-trail').count()) === 0);
      await forgetNarrowing(apart);
      await apart.reload();
      await narrowedTo(apart, 'shop', `${how}: Measurements in a tab of the browser's, read again`);
      expect(`${how}: the same address read again, got ${apart.url()}`, atApart() === '/measurements?project=shop');
      await apart.close();
      await forgetNarrowing(page);
      const [middle] = await Promise.all([page.context().waitForEvent('page'), toolsOf(page).locator('.table-detail', { hasText: 'Activity of Shop' }).first().click({ button: 'middle' })]);
      await middle.waitForLoadState();
      expect(`${how}: the middle button to open a tab of the browser's at Activity of its project, got ${middle.url()}`, `${new URL(middle.url()).pathname}${new URL(middle.url()).search}` === '/activity?project=shop');
      await narrowedTo(middle, 'shop', `${how}: Activity in a tab of the browser's, by the middle button`);
      await middle.close();
      await backAs(page, listed, `${how}: the table, after opening apart`);
    }

    // ── The process's line with Ctrl in the window, by the middle button in a browser: its page, as itself ──
    await openPart(page, 'Automations');
    if (windowed) {
      await fedBy(page).click({ modifiers: ['Control'] });
      await pipelineMarked(page);
      expect(`${how}: Ctrl and a press on the process's line to open a tab more`, (await tabCount(page)) === tabsBefore + 3);
      expect(`${how}: the process's page as itself, with no path`, (await page.locator('.view:not([data-away]) .sametab-trail').count()) === 0);
      await marked(page, false, `${how}: the process's page in a tab of its own`);
      await page.locator('.panes > .tabs [role="tab"]', { hasText: 'Build times' }).first().click();
      await page.locator(TABLE).waitFor();
    } else {
      const [middle] = await Promise.all([page.context().waitForEvent('page'), fedBy(page).click({ button: 'middle' })]);
      await middle.waitForLoadState();
      const at = new URL(middle.url());
      expect(`${how}: the middle button on the process's line to open a tab of the browser's at its page, as itself, got ${middle.url()}`, at.pathname.startsWith('/instance/') && at.search === '');
      await pipelineMarked(middle);
      expect(`${how}: no path over the process's page apart`, (await middle.locator('.view:not([data-away]) .sametab-trail').count()) === 0);
      await middle.close();
      await page.locator(TABLE).waitFor();
    }

    // ── What an automation last acted on: the row in the drawer over the same table ──
    if (!windowed) {
      const part = await openPart(page, 'Automations');
      await part.getByRole('button', { name: 'New automation' }).click();
      await page.locator('.automation-editor').getByRole('button', { name: 'Save', exact: true }).click();
      // Its line of the panel's one list opens its controls (card 970).
      await part.locator('.automation-line').first().click();
      await part.locator('.automation').first().waitFor();
      await build('w99', 9900);
      await part.locator('.automation').first().getByRole('button', { name: /^Last acted .* on check gate · w99$/ }).waitFor();
    } else {
      const part = await openPart(page, 'Automations');
      if ((await part.locator('section.automation').count()) === 0) await part.locator('.automation-line').first().click();
    }
    await page.locator(TABLE).locator('.grid-scroll').evaluate((box) => (box.scrollTop = 300));
    const acted = await leftAs(page);
    await partOf(page).locator('.automation').first().getByRole('button', { name: /^Last acted .* on check gate · w99$/ }).click();
    await drawerAtRest(page).getByText('check gate · w99', { exact: true }).first().waitFor();
    expect(`${how}: the table still there beside the row`, (await page.locator(TABLE).count()) === 1);
    await page.locator('.drawer').getByRole('button', { name: /^Close/ }).first().click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
    await backAs(page, acted, `${how}: the drawer closed, from what an automation acted on`);

    // ── Read again under a path ──
    // From an automation's controls back to the panel's one list, where what fills the table is (card 970).
    if ((await partOf(page).locator('section.automation').count()) > 0) await page.locator('.view .table-with > .table-tools').first().locator('.tools-back').click();
    await fedBy(page).click();
    await pipelineMarked(page);
    await roundRun(page);
    await pathIs(page, ['Shop', 'Build times', 'Build times', 'Run'], `${how}: a round's run, before the page is read again`);
    const address = page.url();
    await page.reload();
    await page.locator('.view .pipeline-run').waitFor();
    await pathIs(page, ['Shop', 'Build times', 'Build times', 'Run'], `${how}: the round's run, read again`);
    if (!windowed) expect(`${how}: the same address, got ${page.url()}`, page.url() === address);
    await marked(page, true, `${how}: the round's run, read again`);
    await page.screenshot({ path: `${out}/sametab-${how}-4-reloaded.png` });
    await trail(page).getByRole('button', { name: 'Build times' }).nth(1).click();
    await pathIs(page, ['Shop', 'Build times', 'Build times'], `${how}: the path's middle part`);
    await pipelineMarked(page);
    await trail(page).getByRole('button', { name: 'Build times' }).first().click();
    await page.locator(TABLE).waitFor();
    await toolsOf(page).locator('.rows-source [data-fed]').waitFor();
    // The table's own path is its project alone (card 1112).
    await pathIs(page, ['Shop', 'Build times'], `${how}: the table, under its project alone`);
    await page.context().close();
  }

  // ── A phone ──
  // Opened by its address: on a phone the side panel is away.
  const phone = await signedIn(false, { width: 390, height: 844 });
  await phone.goto(`${url}/shop/build-times`);
  await phone.getByText('check gate · w2', { exact: true }).first().waitFor();
  await openPart(phone, 'Automations');
  await fedBy(phone).click();
  await pipelineMarked(phone);
  await pathIs(phone, ['Shop', 'Build times', 'Build times'], 'a phone: the process that fills it');
  await fitsAcross(phone, 'a phone, under the path');
  const crumb = await trail(phone).getByRole('button', { name: 'Build times' }).first().boundingBox();
  expect(`a phone: the path's part tall enough to touch, got ${JSON.stringify(crumb)}`, crumb && crumb.height >= 32);
  await phone.screenshot({ path: `${out}/sametab-phone-1-pipeline.png` });
  await trail(phone).getByRole('button', { name: 'Build times' }).first().click();
  await phone.locator(TABLE).waitFor();
  await fedBy(phone).waitFor();
  await phone.screenshot({ path: `${out}/sametab-phone-2-back.png` });

  expect(`no error on a page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log('sametab: ok');
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/sametab-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
