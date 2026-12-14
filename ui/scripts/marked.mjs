// Every line of a project's tree in the Resources panel has a toggle and a
// mark, each in a column of its own (`src/linemarks.ts`, `Line` in
// `views/navtree.tsx`), as every page of Notion's sidebar has.
//
//   DAEMON=../target/debug/factory node scripts/marked.mjs [out-dir]
//
// Shop is a folder of its own that is a git repository, with a board, a
// table called A/B attempts with one row in an Insights folder of its
// outline, an empty table, a library of documents (Docs) with one in it,
// an environment, and an empty folder of its outline (Later). Unfolded by
// its toggle, every line under it has a toggle and a mark, and by their
// boxes the toggles of one depth stand one under the other, every mark is
// as far from its toggle and every name from its mark, at every depth,
// and the tree's lines join (`joined.mjs`). Environments unfolded holds
// its environment; Git, a repository with nothing committed, and Later
// unfolded say "Nothing inside", as an empty table does once it is read;
// Docs and A/B attempts unfolded are read and show their document and
// their row, and the row opens its form. The Repo unfolds into its files,
// an empty folder of them saying the same. Right and Left fold and unfold
// the line that has the keyboard; folds are as they were after the page is
// opened again; Collapse all folds every one, and Expand all unfolds those
// whose rows (and environments) were read and are some, and leaves Git
// folded. At a phone's width
// the same holds and nothing lies over anything or scrolls sideways.
//
// A reading of Shop's tables that fails is asked again (card 689): failed
// once, its tables come in by themselves; failed every time, Shop says its
// tables could not be read, and they come in at the next event once the
// reading answers, or by Try again. Every page's reads of the API are
// recorded, and a failed check names the reads of tables and those that
// failed or were never answered.
//
// The environment variables are those of walkthrough.mjs; SHOTS names a
// folder the picture of the panel unfolded is put in too.
import { execFile, spawn } from 'node:child_process';
import { copyFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { joined } from './joined.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `marked-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const folder = join(out, `${own}-shop`);

const TABLES = blueprint({
  name: 'shop-things',
  holds: ['projects'],
  steps: [
    { key: 'attempts', do: 'collection.ensure', with: { name: 'ab-attempts', title: 'A/B attempts', fields: { title: { type: 'text', required: true } } } },
    { key: 'ideas', do: 'collection.ensure', with: { name: 'ideas', fields: { title: { type: 'text', required: true } } } },
    {
      key: 'docs',
      do: 'collection.ensure',
      with: { name: 'docs', store: 'documents', at: 'docs', fields: { title: { type: 'text', required: true }, body: { type: 'text' }, path: { type: 'text' } } },
    },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home, folder]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(join(folder, 'docs'), { recursive: true });
await mkdir(join(folder, 'empty'), { recursive: true });
await writeFile(join(folder, 'README.md'), '# Shop\n');
await writeFile(join(folder, 'docs', 'intro.md'), '# Intro\n\nWhere to begin.\n');
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
await run('git', ['init', '-q', folder], { env: as(home) });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

// Every read of the API each page asked, with what came of it: said where the check fails, so that a line that never
// came names the reading it lacked. Outside the try, so that what fails can say it.
const reads = [];
let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', 'Shop', '--bare', '--path', folder);
  await cli('apply', 'std/board', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'shop-things', '--project', 'shop');
  await cli('record', 'add', 'shop', 'ab-attempts', 'title=Blue button');
  await cli('project', 'environment', 'shop', 'dev', 'add');
  await cli('project', 'outline', 'shop', '--folder', 'Insights', '--put', 'table:ab-attempts', '--in', 'Insights');
  await cli('project', 'outline', 'shop', '--folder', 'Later');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const recorded = (page, label) => {
    const of = new Map();
    page.on('request', (asked) => {
      const at = new URL(asked.url());
      if (!at.pathname.startsWith('/api/') || at.pathname === '/api/events') return;
      const one = { page: label, what: `${asked.method()} ${at.pathname}${at.search}`, came: 'never answered' };
      of.set(asked, one);
      reads.push(one);
    });
    page.on('requestfinished', async (asked) => {
      const one = of.get(asked);
      if (one) one.came = String((await asked.response().catch(() => null))?.status() ?? 'answered');
    });
    page.on('requestfailed', (asked) => {
      const one = of.get(asked);
      if (one) one.came = `failed (${asked.failure()?.errorText ?? 'no reason'})`;
    });
  };
  let pages = 0;
  const signedIn = async (how = { viewport: { width: 1280, height: 900 } }, before = async () => {}) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    recorded(page, `page ${++pages}`);
    await before(page);
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    if (how.isMobile) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    await resources.waitFor();
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await (how.isMobile ? resources.tap() : resources.click());
    await resourcesOf(page).waitFor();
    return page;
  };
  const shop = (page) => resourcesOf(page).locator('[data-project="shop"]');
  /** The line under Shop called `name`, by its name's words. */
  const line = (page, name) => shop(page).locator('.nav-row', { has: page.locator(`:scope > .nav-item > .truncate:text-is("${name}")`) }).first();
  /** What is drawn in the tree under the line called `name`. */
  const under = (page, name) => line(page, name).locator('xpath=following-sibling::div[contains(concat(" ", normalize-space(@class), " "), " tree ")]');

  /**
   * Every line of Shop's tree, with the boxes of its toggle (or the room
   * kept for one), its mark and its name, and its depth; read in the page.
   */
  const LINES = () => {
    const top = document.querySelector('nav[aria-label="Resources"] [data-project="shop"]');
    if (!top) return [];
    const rows = [top.querySelector(':scope > .nav-row'), ...top.querySelectorAll(':scope > .tree .nav-row')];
    return rows.map((row) => {
      let depth = 0;
      for (let at = row.parentElement; at && at !== top; at = at.parentElement) if (at.classList.contains('tree')) depth += 1;
      const box = (one) => {
        if (!one) return null;
        const got = one.getBoundingClientRect();
        return { left: got.left, right: got.right, top: got.top, bottom: got.bottom, width: got.width };
      };
      const toggle = row.querySelector(':scope > .nav-twist');
      const twist = toggle?.querySelector('.twist');
      const glyph = row.querySelector(':scope > .nav-item > .glyph');
      return {
        name: row.querySelector(':scope > .nav-item > .truncate')?.textContent.trim() ?? '',
        depth,
        folds: toggle?.matches('button[aria-expanded]') ?? false,
        // Where its toggle is or would be: the toggle's own box, or the room kept for it from where its padding ends.
        toggle: twist ? box(twist) : toggle ? { left: toggle.getBoundingClientRect().left + parseFloat(getComputedStyle(toggle).paddingLeft) } : null,
        mark: box(glyph),
        marked: Boolean(glyph && (glyph.textContent.trim() !== '' || glyph.querySelector('svg'))),
        name_at: box(row.querySelector(':scope > .nav-item > .truncate')),
      };
    });
  };
  const lines = (page) => page.evaluate(LINES);

  /** That every line has a toggle's column and a mark, the same distances apart at every depth, each depth one step in. */
  const aligned = async (page, what) => {
    const all = await lines(page);
    expect(`${what}: lines under Shop, got none`, all.length > 1);
    for (const one of all) {
      expect(`${what}: a toggle's column on ${one.name}`, one.toggle !== null);
      expect(`${what}: a mark on ${one.name}`, one.marked && one.mark !== null && one.mark.width > 0);
    }
    const first = all[0];
    const markFrom = first.mark.left - first.toggle.left;
    const nameFrom = first.name_at.left - first.mark.left;
    const step = new Map();
    for (const one of all) {
      expect(`${what}: ${one.name}'s mark ${markFrom.toFixed(1)} from its toggle, got ${(one.mark.left - one.toggle.left).toFixed(1)}`, Math.abs(one.mark.left - one.toggle.left - markFrom) <= 1);
      expect(`${what}: ${one.name}'s name ${nameFrom.toFixed(1)} from its mark, got ${(one.name_at.left - one.mark.left).toFixed(1)}`, Math.abs(one.name_at.left - one.mark.left - nameFrom) <= 1);
      const at = step.get(one.depth);
      if (at === undefined) step.set(one.depth, one.toggle.left);
      else expect(`${what}: ${one.name}'s toggle under the others of its depth at ${at.toFixed(1)}, got ${one.toggle.left.toFixed(1)}`, Math.abs(one.toggle.left - at) <= 1);
    }
    const depths = [...step.keys()].sort((a, b) => a - b);
    const steps = depths.slice(1).map((depth, nth) => step.get(depth) - step.get(depths[nth]));
    for (const one of steps) expect(`${what}: every depth the same step in, got ${steps.map((each) => each.toFixed(1)).join(', ')}`, Math.abs(one - steps[0]) <= 1);
    const wrong = await joined(page, 'nav[aria-label="Resources"]');
    expect(`${what}: the tree's lines joined, got ${wrong.join('; ')}`, wrong.length === 0);
    return all;
  };
  const nothingInside = (page, name) => under(page, name).locator(':scope > .nav-note', { hasText: 'Nothing inside' });

  // ── Shop unfolded by its toggle ───────────────────────────────────────
  const page = await signedIn();
  await unfold(page, 'Shop');
  for (const name of ['Insights', 'Later', 'Board', 'Ideas', 'Docs', 'Environments', 'Git', 'Repo']) await line(page, name).waitFor();
  const drawn = await aligned(page, 'Shop unfolded');
  for (const name of ['Shop', 'Insights', 'Later', 'Board', 'Ideas', 'Docs', 'Environments', 'Git', 'Repo']) {
    expect(`a toggle on ${name}`, drawn.find((one) => one.name === name)?.folds === true);
  }
  // A project is drawn with the product's mark, a folder with a folder, a table with the table's drawing.
  expect('the product\'s mark on Shop', (await line(page, 'Shop').locator('.glyph svg.mark').count()) === 1);
  expect('a folder on Insights', (await line(page, 'Insights').locator('.glyph svg').count()) === 1);
  expect('the table\'s mark on Ideas', (await line(page, 'Ideas').locator('.glyph svg[data-sign="table"]').count()) === 1);

  // ── Unfolded with nothing inside, and read as unfolded ────────────────
  await unfold(page, 'Environments');
  await line(page, 'dev').waitFor();
  await unfold(page, 'Git');
  await nothingInside(page, 'Git').waitFor();
  await unfold(page, 'Later');
  await nothingInside(page, 'Later').waitFor();
  await unfold(page, 'Ideas');
  await nothingInside(page, 'Ideas').waitFor();
  await unfold(page, 'Insights');
  await unfold(page, 'A/B attempts');
  await line(page, 'Blue button').waitFor();
  await unfold(page, 'Docs');
  await line(page, 'Intro').waitFor();
  await unfold(page, 'Shop repo');
  for (const name of ['README.md', 'docs', 'empty']) await line(page, name).waitFor();
  await unfold(page, 'empty');
  await nothingInside(page, 'empty').waitFor();
  const opened = await aligned(page, 'everything unfolded');
  // What nothing can be in keeps its toggle's room, and has no toggle to press.
  for (const name of ['Blue button', 'Intro', 'README.md', 'dev']) expect(`no toggle on ${name}`, opened.find((one) => one.name === name)?.folds === false);
  // A note of nothing inside stands where the mark of what would be in it would: Later's where the marks in Insights are.
  const inside = await nothingInside(page, 'Later').evaluate((note) => note.getBoundingClientRect().left + parseFloat(getComputedStyle(note).paddingLeft));
  const markIn = opened.find((one) => one.name === 'A/B attempts').mark.left;
  expect(`Nothing inside said where a mark in the folder would stand, at ${markIn.toFixed(1)}, got ${inside.toFixed(1)}`, Math.abs(inside - markIn) <= 1);
  await resourcesOf(page).evaluate((nav) => nav.querySelector('.nav').scrollTo(0, 0));
  await page.screenshot({ path: `${out}/marked-1-unfolded.png` });
  if (process.env.SHOTS) {
    await mkdir(process.env.SHOTS, { recursive: true });
    await resourcesOf(page).screenshot({ path: `${out}/marked-panel.png` });
    await copyFile(`${out}/marked-panel.png`, join(process.env.SHOTS, 'resources-panel-unfolded.png'));
  }

  // A row opens its form, a document its file.
  await line(page, 'Blue button').locator('.nav-item').click();
  await page.locator('.drawer-head h2', { hasText: 'Blue button' }).waitFor();
  await line(page, 'Intro').locator('.nav-item').click();
  await page.locator('.tab', { hasText: 'intro.md' }).first().waitFor();

  // ── The keyboard ──────────────────────────────────────────────────────
  const board = line(page, 'Board');
  const boardToggle = board.locator(':scope > button.nav-twist');
  await board.locator('.nav-item').focus();
  await page.keyboard.press('ArrowRight');
  await boardToggle.and(page.locator('[aria-expanded="true"]')).waitFor();
  await page.keyboard.press('ArrowLeft');
  await boardToggle.and(page.locator('[aria-expanded="false"]')).waitFor();

  // ── Kept as the panel's folds are, and Collapse all and Expand all ────
  await page.reload();
  await resourcesOf(page).waitFor();
  await line(page, 'dev').waitFor();
  await nothingInside(page, 'Git').waitFor();
  await line(page, 'Blue button').waitFor();
  await nothingInside(page, 'empty').waitFor();
  await resourcesOf(page).getByRole('button', { name: 'Collapse all', exact: true }).click();
  await shop(page).locator(':scope > .tree').waitFor({ state: 'detached' });
  await resourcesOf(page).getByRole('button', { name: 'Expand all', exact: true }).click();
  // The rows and environments read on this page are unfolded again; what holds nothing is left folded.
  await line(page, 'Blue button').waitFor();
  await line(page, 'Intro').waitFor();
  await line(page, 'dev').waitFor();
  expect('Git left folded by Expand all', (await line(page, 'Git').locator(':scope > button.nav-twist').getAttribute('aria-expanded')) === 'false');

  // ── A phone's width ───────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  for (const name of ['Shop', 'Insights', 'A/B attempts', 'Later', 'Docs']) await unfold(phone, name);
  await line(phone, 'Blue button').waitFor();
  await line(phone, 'Intro').waitFor();
  await aligned(phone, "at a phone's width");
  const wrong = await pageCrowded(phone, 'nav[aria-label="Resources"]');
  expect(`nothing of the panel over anything else at a phone's width, got ${wrong.join('; ')}`, wrong.length === 0);
  const sideways = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing to scroll sideways at a phone's width, got ${sideways}px`, sideways <= 0);
  await phone.screenshot({ path: `${out}/marked-2-phone.png` });

  // ── A reading of Shop's tables that failed ────────────────────────────
  const shopTables = (asked) => asked.pathname === '/api/collections' && asked.searchParams.get('project') === 'shop';
  // Asked with the page's other reads of the moment, Shop's tables go in one `GET /api/together` (card 1296).
  const gets = (asked) => asked.searchParams.getAll('get').map((one) => new URL(`/api${one}`, asked));
  const withShopTables = (asked) => asked.pathname === '/api/together' && gets(asked).some(shopTables);
  /** Each reading of Shop's tables failing where `fails()` says: alone, its connection cut; asked together, its one answer refused and the others as they came. */
  const failingTables = (page, fails) =>
    Promise.all([
      page.route(shopTables, async (route) => ((await fails()) ? route.abort('connectionreset') : route.continue())),
      page.route(withShopTables, async (route) => {
        if (!(await fails())) return route.continue();
        const came = await route.fetch();
        const { answers } = await came.json();
        const at = gets(new URL(route.request().url())).findIndex(shopTables);
        answers[at] = { get: answers[at].get, status: 503, body: { error: { kind: 'unavailable', message: 'Cut by the check.' } } };
        return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ answers }) });
      }),
    ]);
  const unreadNote = (page) => shop(page).locator('[data-tables-unread="shop"]');
  // Failed once: asked again by itself, and its tables come in with nothing said.
  let failedOnce = 0;
  const once = await signedIn(undefined, (page) => failingTables(page, () => failedOnce++ === 0));
  await unfold(once, 'Shop');
  for (const name of ['Insights', 'Board', 'Ideas', 'Docs']) await line(once, name).waitFor();
  expect(`Shop's tables read again after one failed, got ${failedOnce} readings`, failedOnce >= 2);
  expect('nothing said of tables that came in', (await unreadNote(once).count()) === 0);
  // Failed every time: said under Shop, asked again by itself a few times and then at the next event.
  let failing = true;
  let failures = 0;
  let spent = null;
  const allSpent = new Promise((done) => (spent = done));
  const every = await signedIn(undefined, (page) =>
    failingTables(page, async () => {
      if (failing === 'until Try again') return !(await page.evaluate(() => window.triedAgain === true));
      if (!failing) return false;
      // The first reading and the three it asks again by itself (`TABLE_TRIES`).
      if (++failures >= 4) spent();
      return true;
    }),
  );
  await unfold(every, 'Shop');
  await unreadNote(every).waitFor();
  await allSpent;
  expect("Ideas not listed while Shop's tables could not be read", (await line(every, 'Ideas').count()) === 0);
  // The reading answers again, and the next event asks: a row added to a table.
  failing = false;
  await cli('record', 'add', 'shop', 'ab-attempts', 'title=Red button');
  for (const name of ['Insights', 'Ideas', 'Docs']) await line(every, name).waitFor();
  await unreadNote(every).waitFor({ state: 'detached' });
  // Failed again until it stops trying by itself, and asked for by Try again once it answers.
  failing = true;
  failures = 0;
  const spentAgain = new Promise((done) => (spent = done));
  await every.reload();
  await resourcesOf(every).waitFor();
  await unreadNote(every).waitFor();
  await spentAgain;
  // Answering from the moment Try again is pressed, and not before: any word the stream brings meanwhile (the page's own
  // settings kept as it starts) asks again, and a reading that came in by it took the note and its button away.
  await every.evaluate(() => document.addEventListener('click', (event) => event.target.closest?.('[data-tables-unread]') && (window.triedAgain = true), true));
  failing = 'until Try again';
  await unreadNote(every).getByRole('button', { name: 'Try again', exact: true }).click();
  await line(every, 'Ideas').waitFor();
  await unreadNote(every).waitFor({ state: 'detached' });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  const said = reads.filter((one) => one.what.startsWith('GET /api/collections') || one.what.includes('project%3Dshop') || one.came !== '200');
  if (said.length > 0) console.error(`reads of tables, and reads that failed or were never answered:\n${said.map((one) => `  ${one.page}: ${one.what}: ${one.came}`).join('\n')}`);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, folder]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
