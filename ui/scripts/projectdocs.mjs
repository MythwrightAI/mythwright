// The projects' documents in the Pages panel (card 787, card 1167): a line a
// project beside the wikis, at the panel's top level, called by the project.
//
//   DAEMON=../target/debug/factory node scripts/projectdocs.mjs [out-dir]
//
// Ada owns the factory, with a wiki and four projects: Shop and Till, each
// with one library; Life, with three, Days, Weeks and Diary, the diary kept
// private; and Safe, with one, kept private. Nell is a member, who holds
// nothing private. Ada's panel has the wiki and beside it Life, Safe, Shop
// and Till by name, each a line of the panel's own, folded; nothing called
// Docs and no Project documents (card 1167: the owner wanted no such fold,
// each project's library a line beside the wikis). Shop's
// line has its documents directly under it and opens its library; Life's
// folds its libraries, each opening its own. A document's crumbs, a library's
// line pointed at, its tab and its tip, and the pages offered for a link say
// the project, so that no two read the same. What was open is open after the
// page is loaded again; the panel's box finds a project's documents by the
// project; Expand all and Collapse all have every line; a document is
// carried under another by keys and back, unfolded as it was, and a wiki is
// offered no library to be moved into. Neither a reload while the pages are being
// read nor a reading that is not answered lets go of what was open, or of a page
// lately opened. A project called something else is called so there at once.
// Nell's panel says nothing of Safe or of the diary. At 390 wide, Ada's panel
// has the same lines at its top level. The environment
// variables are those of walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { side } from './sidefolds.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'projectdocs-data');
const home = join(out, 'projectdocs-home');
const hers = join(out, 'projectdocs-home-nell');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const shown = async (locator, what, state = 'visible') => {
  await locator.waitFor({ state, timeout: 10000 }).catch(() => {
    throw new Error(`expected ${what}`);
  });
};
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const libraries = (name, all) =>
  blueprint({
    name,
    holds: ['projects'],
    steps: all.map(([library, more]) => ({ key: library, do: 'collection.ensure', with: { name: library, store: 'documents', at: library, ...more, fields: { title: { type: 'text', required: true }, body: { type: 'text' }, path: { type: 'text' } } } })),
  });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  for (const name of ['Shop', 'Till', 'Life', 'Safe']) await cli('project', 'create', '--bare', name);
  const written = {
    shop: { 'docs/about.md': '# About it\n\nA shop.\n', 'docs/welcome.md': '# Welcome\n\nTo the shop.\n', 'docs/welcome/hours.md': '# The hours\n\nNine to five.\n', 'docs/guides/install.md': '# Installing it\n\nRun it.\n' },
    till: { 'docs/welcome.md': '# Welcome\n\nTo the till.\n' },
    life: { 'days/monday.md': '# Monday\n\nIt rained.\n', 'weeks/first.md': '# The first week\n\nShort.\n', 'diary/told.md': '# Told nobody\n\nNothing.\n' },
    safe: { 'ledger/sums.md': '# Sums\n\nMany.\n' },
  };
  for (const [project, files] of Object.entries(written)) {
    // A project is made with a docs folder of its own: only what is written here is in it.
    await rm(join(data, 'projects', project, 'docs'), { recursive: true, force: true });
    for (const [path, text] of Object.entries(files)) {
      await mkdir(join(data, 'projects', project, path, '..'), { recursive: true });
      await writeFile(join(data, 'projects', project, path), text);
    }
  }
  for (const project of ['shop', 'till']) await cli('apply', 'std/docs', '--project', project);
  await loaded(cli, home, libraries('life-libraries', [['days'], ['weeks'], ['diary', { reads: 'private:journal' }]]));
  await cli('apply', 'life-libraries', '--project', 'life');
  await loaded(cli, home, libraries('safe-libraries', [['ledger', { reads: 'private:journal' }]]));
  await cli('apply', 'safe-libraries', '--project', 'safe');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const signedIn = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await side(page, 'Pages');
    const panel = page.getByRole('navigation', { name: 'Pages', exact: true });
    await shown(panel.locator('.wikis > .topic-line[data-topic="till-docs"]'), `${email} shown Till's documents at the panel's top level`);
    expect(`${email} shown no Project documents`, (await panel.getByText('Project documents', { exact: true }).count()) === 0);
    return { page, panel };
  };
  /** The lines of the panel as they read, each a dash in for each line it is under. */
  const linesOf = (panel) =>
    panel.locator('.wikis').evaluate((wikis) =>
      [...wikis.querySelectorAll('.nav-item')].map((item) => {
        let depth = 0;
        for (let at = item.parentElement; at !== wikis; at = at.parentElement) if (at.classList.contains('tree')) depth += 1;
        return `${'-'.repeat(depth)}${item.querySelector('.truncate').textContent.trim()}`;
      }),
    );
  const reads = async (panel, lines, what) => {
    const now = async () => (await linesOf(panel)).join(' | ');
    const until = Date.now() + 10000;
    while ((await now()) !== lines.join(' | ')) {
      if (Date.now() > until) throw new Error(`expected ${what}: ${lines.join(' | ')}, got ${await now()}`);
      await panel.page().evaluate(() => new Promise((done) => requestAnimationFrame(done)));
    }
  };
  const unfold = (panel, name) => panel.getByRole('button', { name: `Unfold ${name}`, exact: true }).click();

  // ── Closed to begin with, after the wiki, and nothing of it called Docs ─
  const { page, panel } = await signedIn('ada@example.com');
  await reads(panel, ['Handbook', 'Life', 'Safe', 'Shop', 'Till'], 'the wiki, and beside it a line a project, by name, each folded');
  await unfold(panel, 'Shop');
  await unfold(panel, 'Life');
  await reads(
    panel,
    ['Handbook', 'Life', '-Days', '-Diary', '-Weeks', 'Safe', 'Shop', '-About it', '-guides', '-Welcome', 'Till'],
    'the documents of a project of one library directly under it, and a line for each library of one of several',
  );
  const crowded = await pageCrowded(page, '.sidebar');
  expect(`nothing of the panel over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/projectdocs-01-panel${looked}.png` });

  // ── A project's line opens its library; of several, each opens its own ──
  const line = (id) => panel.locator(`.topic-line[data-topic="${id}"] > .nav-row .nav-item`).first();
  // Read before either is pressed: what is said where a line is pointed at is drawn apart from it while it is.
  expect('its line pointed at to say the library and the project', (await line('shop-docs').getAttribute('title')) === 'Shop Docs');
  expect('a library of several to say its project where it is pointed at', (await line('life-days').getAttribute('title')) === 'Life Days');
  await line('shop-docs').click();
  await page.waitForFunction(() => location.pathname === '/shop/docs');
  const tab = page.locator('.tab[aria-selected="true"]');
  expect(`the library's tab to say its project, got ${await tab.innerText()}`, (await tab.innerText()).includes('Shop docs'));
  expect('its line the one open', (await line('shop-docs').getAttribute('aria-current')) === 'true');
  await line('life-days').click();
  await page.waitForFunction(() => location.pathname === '/life/days');
  const life = panel.locator('[data-documents="life"] > .nav-row .nav-item');
  await life.click();
  await shown(line('life-days'), "Life's libraries folded by its name", 'detached');
  expect("Life's name to open nothing", (await page.evaluate(() => location.pathname)) === '/life/days');
  await life.click();
  await shown(line('life-days'), "Life's libraries unfolded by its name");

  // ── A document says the project: its crumbs, and its tab's tip ──────────
  await line('shop-docs:welcome').click();
  const welcome = page.locator('.topic-page[data-file="docs/welcome.md"]');
  await shown(welcome.locator('.topic-post', { hasText: 'To the shop.' }), "Shop's welcome opened");
  const crumbs = (await welcome.locator('.topic-path .topic-path-page').allTextContents()).map((one) => one.trim());
  expect(`where it is said with its project, got ${crumbs.join(' › ')}`, crumbs.join() === 'Shop Docs');
  expect("its tab's tip to say the project", (await tab.getAttribute('title')) === 'docs/welcome.md, of Shop');

  // ── Pages offered for a link say which project's ───────────────────────
  await line(await panel.locator('.topic-line', { hasText: 'Handbook' }).first().getAttribute('data-topic')).click();
  const post = page.locator('.topic-post', { hasText: 'Where everything is.' });
  await shown(post, 'the handbook opened');
  await post.locator('.ProseMirror p').first().click();
  await page.keyboard.press('End');
  await page.keyboard.type(' [[welc');
  const offered = post.locator('.page-menu').getByRole('option');
  await shown(offered.first(), 'pages offered for a link');
  const said = (await offered.allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim()).sort();
  expect(`both welcomes offered, each with its project, got ${said.join('; ')}`, said.length === 2 && said[0].endsWith('in Shop Docs') && said[1].endsWith('in Till Docs'));
  await page.keyboard.press('Escape');
  for (let typed = 0; typed < ' [[welc'.length; typed += 1) await page.keyboard.press('Backspace');

  // ── A wiki is offered no library to be moved into ──────────────────────
  const handbook = panel.locator('.topic-line', { hasText: 'Handbook' }).first();
  await handbook.locator(':scope > .nav-row').hover();
  await panel.getByRole('button', { name: 'Handbook: more', exact: true }).click();
  await page.getByRole('menu').getByRole('menuitem', { name: 'Move to…', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await shown(dialog.locator('.wiki-move:not(.wiki-owner)').first(), 'the places offered');
  const places = (await dialog.locator('.wiki-move:not(.wiki-owner)').allInnerTexts()).join(' | ');
  expect(`no library among the places, got ${places}`, !/Docs|Days|Diary|Ledger|Welcome/.test(places));
  await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();

  // ── A document is carried under another by keys, and back, as it was ────
  // Its tab follows it each time, opened where it went and left before its file is read there: nothing is written to it.
  await page.route(/\/api\/projects\/shop\/file\?/, () => {});
  await unfold(panel, 'Welcome');
  await shown(line('shop-docs:welcome:hours'), 'the page under the welcome');
  await line('shop-docs:welcome').focus();
  await page.keyboard.press('Alt+ArrowRight');
  await shown(line('shop-docs:about:welcome'), 'the welcome carried under the document above it, its file with it');
  await shown(line('shop-docs:about:welcome:hours'), 'the welcome unfolded where it went, as it was');
  await line('shop-docs:about:welcome').focus();
  await page.keyboard.press('Alt+ArrowLeft');
  await shown(line('shop-docs:welcome'), "the welcome carried back to the project's line");
  await shown(line('shop-docs:welcome:hours'), 'and unfolded there');

  // ── What was open is open again, and the panel's buttons have it ────────
  const open = ['Handbook', 'Life', '-Days', '-Diary', '-Weeks', 'Safe', 'Shop', '-About it', '-guides', '-Welcome', '--The hours', 'Till'];
  await reads(panel, open, 'the welcome directly under Shop');
  // The page is loaded again while the pages are being read: that reading is given up as the page goes, and says nothing
  // of which pages there are, so what was open is not let go of for it.
  let began;
  const beginning = new Promise((done) => (began = done));
  await page.route('**/api/pages', () => began());
  await cli('page', 'icon', 'shop-docs:about', '📘');
  await beginning;
  await page.reload({ waitUntil: 'commit' });
  await page.unroute('**/api/pages');
  await page.unroute(/\/api\/projects\/shop\/file\?/);
  await page.reload();
  await side(page, 'Pages');
  await reads(panel, open, 'the section, and what was open in it, as it was left');
  expect('the welcome as it was written', (await readFile(join(data, 'projects', 'shop', 'docs', 'welcome.md'), 'utf8')) === written.shop['docs/welcome.md']);
  // A reading the daemon did not answer is no reading either: the next that is says what there is, and it is as it was.
  const recents = () => page.evaluate(() => Object.values(localStorage).filter((kept) => kept.includes('"topic"') && kept.includes('@-topics-')).length);
  expect('the handbook among what was lately opened', (await recents()) > 0);
  await page.route('**/api/pages', (route) => route.abort());
  const refused = page.waitForEvent('requestfailed', (request) => request.url().endsWith('/api/pages'));
  await cli('page', 'icon', 'shop-docs:about', 'none');
  await refused;
  await page.unroute('**/api/pages');
  await cli('page', 'icon', 'shop-docs:about', '📘');
  await reads(panel, open, 'what was open, after a reading that was not answered');
  expect('the handbook still among what was lately opened', (await recents()) > 0);

  await panel.getByRole('button', { name: 'Collapse all', exact: true }).click();
  await reads(panel, ['Handbook', 'Life', 'Safe', 'Shop', 'Till'], 'every line folded by Collapse all');
  await panel.getByRole('button', { name: 'Expand all', exact: true }).click();
  await reads(
    panel,
    ['Handbook', 'Life', '-Days', '--Monday', '-Diary', '--Told nobody', '-Weeks', '--The first week', 'Safe', '-Sums', 'Shop', '-About it', '-guides', '--Installing it', '-Welcome', '--The hours', 'Till', '-Welcome'],
    'every line of it unfolded by Expand all',
  );
  await panel.getByRole('button', { name: 'Collapse all', exact: true }).click();

  // ── The panel's box finds a project's documents by the project ─────────
  const box = panel.getByRole('searchbox');
  await box.fill('till welcome');
  await reads(panel, ['Till', '-Welcome'], "Till's welcome found by its project, held open");
  await box.fill('weeks');
  await reads(panel, ['Life', '-Weeks'], 'a library of several found by its name');
  await box.fill('');
  await reads(panel, ['Handbook', 'Life', 'Safe', 'Shop', 'Till'], 'folded again once nothing is typed');

  // ── A project called something else is called so there at once ─────────
  await cli('project', 'rename', 'shop', 'The stall');
  await reads(panel, ['Handbook', 'Life', 'Safe', 'The stall', 'Till'], 'the project by its new name, in its place');
  await page.waitForFunction(() => document.querySelector('.topic-line[data-topic="shop-docs"] > .nav-row .nav-item')?.title === 'The stall Docs');

  // ── Nell is told nothing of what is kept private ───────────────────────
  const other = await signedIn('nell@example.com');
  await reads(other.panel, ['Handbook', 'Life', 'The stall', 'Till'], "Nell's panel");
  await unfold(other.panel, 'Life');
  await reads(other.panel, ['Handbook', 'Life', '-Days', '-Weeks', 'The stall', 'Till'], 'no line for Safe and none for the diary');
  expect('three projects beside the wiki', (await other.panel.locator('.wikis > :is(.topic-line, .documents-project)').count()) === 4);
  await other.page.screenshot({ path: `${out}/projectdocs-02-nell${looked}.png` });

  // ── On a phone, the same lines at the panel's top level ───────────────
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, colorScheme: process.env.SCHEME ?? 'dark', hasTouch: true, isMobile: true });
  const small = await phone.newPage();
  shownLast = small;
  small.on('pageerror', (err) => problems.push(`390: ${err.message}`));
  await small.goto(url);
  await small.getByLabel('Email').fill('ada@example.com');
  await small.getByLabel('Password').fill('correct horse');
  await small.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  // The panel starts put away on a phone.
  await small.getByRole('button', { name: 'Expand the side panel', exact: true }).click();
  await small.locator('.rail').waitFor();
  await side(small, 'Pages');
  const narrow = small.getByRole('navigation', { name: 'Pages', exact: true });
  await reads(narrow, ['Handbook', 'Life', 'Safe', 'The stall', 'Till'], 'the wiki and a line a project at 390');
  await small.screenshot({ path: `${out}/projectdocs-03-phone${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/projectdocs-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`projectdocs: all good; pictures in ${out}`);
