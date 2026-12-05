// Placing a page never changes whose it is (card 905, N1): a page dragged
// over another project's page is not let go there, and Move to… is the one
// way a page is given to another project, behind a question that says it
// leaves the page it was under.
//
//   DAEMON=../target/debug/factory node scripts/pagemoved.mjs [out-dir]
//
// A wiki of Ada's workspace, Handbook, with Deploying under it and To staging
// under that, and a wiki of the project Shop, Payments. On Ada's page, with
// Handbook open (Deploying a block of its body, card 905) and every page
// unfolded: Deploying carried over the middle of Payments is drawn landing
// nowhere and, let go, asks nothing of the daemon and moves nothing. Move
// to… of Deploying offers Handbook's pages and the top, never Payments,
// and Shop apart, under Another project or workspace; pressed, it asks
// whether to move Deploying and its page to Shop, saying it leaves
// Handbook and is a wiki of Shop at the end of it. Moved: Handbook's open
// page no longer lists it, with nothing read again by hand, and a second
// page, never read again, draws Deploying as Shop's wiki at the end with
// To staging under it; the daemon says it is Shop's. The environment
// variables are those of walkthrough.mjs; Shop's parts have rows of the
// pages' table (card 905, B3), each called by its kind's word, and the panel
// draws none of them, nor any page Move to… offers; `LOOK` is worn as every check
// wears it.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pagemoved-data');
const home = join(out, 'pagemoved-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const made = async (...args) => (await cli('page', 'make', '--discussion', ...args)).stdout.match(/@-topics-\d+/)[0];

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  const handbook = await made('Handbook');
  const deploying = await made('Deploying', '--under', handbook);
  await made('To staging', '--under', deploying);
  await made('Payments', '--project', 'shop');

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
  const panelOf = (page) => page.getByRole('navigation', { name: 'Pages', exact: true });

  /** Ada's page, signed in, with the Pages panel showing and every page unfolded; what it asks of the daemon to move a page counted. */
  const signedIn = async () => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    page.asked = 0;
    page.on('request', (request) => {
      if (request.method() === 'POST' && /\/(move|place)$/.test(request.url())) page.asked += 1;
    });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
    await rail.waitFor();
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    await panelOf(page).locator('.topic-line').first().waitFor();
    await panelOf(page).getByRole('button', { name: 'Expand all', exact: true }).click();
    return page;
  };
  const rowOf = (page, title) => panelOf(page).locator('.topic-line').filter({ has: page.locator(':scope > :is(.nav-row, .nav-line) > .nav-item .truncate', { hasText: new RegExp(`^${title}$`) }) });
  const itemOf = (page, title) => rowOf(page, title).locator(':scope > :is(.nav-row, .nav-line) > .nav-item').first();
  const menuOf = async (page, title, line) => {
    const row = rowOf(page, title);
    await row.locator(':scope > :is(.nav-row, .nav-line) .nav-item').first().hover();
    await row.locator(':scope > :is(.nav-row, .nav-line) > .nav-acts > .row-more').first().click();
    const menu = page.getByRole('menu');
    await menu.waitFor();
    await menu.getByRole('menuitem', { name: line, exact: true }).click();
  };
  /** What the panel draws, each page said with the pages it is under (`Handbook/Deploying`); read in the page. */
  const LINES = () => {
    const root = document.querySelector('nav[aria-label="Pages"] .wikis');
    if (!root) return [];
    const said = [];
    const walk = (box, within) => {
      for (const one of box.children) {
        if (!one.matches('.topic-line')) continue;
        const name = one.querySelector(':scope > :is(.nav-row, .nav-line) > .nav-item .truncate').textContent.trim();
        said.push([...within, name].join('/'));
        const under = one.querySelector(':scope > .tree');
        if (under) walk(under, [...within, name]);
      }
    };
    walk(root, []);
    return said;
  };
  const drawn = async (page, meant, what) => {
    const wanted = JSON.stringify(meant);
    const reached = await page
      .waitForFunction(`JSON.stringify((${LINES.toString()})()) === ${JSON.stringify(wanted)}`, undefined, { timeout: 15_000 })
      .then(() => true, () => false);
    if (!reached) expect(`${what}: ${wanted}, got ${JSON.stringify(await page.evaluate(LINES))}`, false);
  };
  const dropOf = (page) =>
    page.evaluate(() => {
      const drop = document.querySelector('.outline-drop');
      return drop && drop.style.display !== 'none' ? (drop.classList.contains('into') ? 'into' : 'between') : null;
    });
  const middleOf = async (locator) => {
    const box = await locator.boundingBox();
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };

  // Shop's parts' rows, made by the keeper once the first page made the pages' table: Home among them.
  let rows = '';
  for (let tries = 0; tries < 200 && !/\bHome\b/.test(rows); tries += 1) rows = (await cli('record', 'list', '@', 'topics')).stdout;
  expect(`Shop's parts given rows of the pages' table, got ${rows}`, /\bHome\b/.test(rows) && /\bGit\b/.test(rows));

  const page = await signedIn();
  const second = await signedIn();
  const before = ['Handbook', 'Handbook/Deploying', 'Handbook/Deploying/To staging', 'Payments'];
  // Drawn exactly so: no part's row is a line of the panel.
  await drawn(page, before, 'the two wikis, one of the workspace and one of Shop');
  await drawn(second, before, 'the same on the second page');

  // Handbook open, listing the page under it.
  await itemOf(page, 'Handbook').click();
  // Its sub-page a block of its body (card 905, B1), drawn by its title.
  const blockIn = page.locator('.topic-article .page-block', { hasText: 'Deploying' });
  await blockIn.waitFor();

  // ── A drag over another project's page lands nowhere ──────────────────────
  const from = await middleOf(itemOf(page, 'Deploying'));
  const onto = await middleOf(itemOf(page, 'Payments'));
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x + 2, from.y + 9, { steps: 3 });
  await page.locator('.outline-carried').waitFor();
  await page.mouse.move(onto.x, onto.y, { steps: 6 });
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  expect(`nothing drawn as landing in another project's page, got ${await dropOf(page)}`, (await dropOf(page)) !== 'into');
  await page.screenshot({ path: `${out}/pagemoved-01-refused-drop.png` });
  await page.mouse.up();
  await drawn(page, before, 'nothing moved by a drop over another project\'s page');
  expect(`nothing asked of the daemon for it, got ${page.asked}`, page.asked === 0);

  // ── Move to…: Shop offered apart, never its pages ────────────────────────
  await menuOf(page, 'Deploying', 'Move to…');
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('heading', { name: 'Move Deploying to…' }).waitFor();
  const offered = (await dialog.locator('.wiki-move:not(.wiki-owner) .truncate').allInnerTexts()).join(' | ');
  expect(`Handbook's pages and the top offered, never Payments, got ${offered}`, offered === 'A wiki of its own | Handbook');
  await dialog.locator('.wiki-moves-head', { hasText: 'Another project or workspace, with the page under it' }).waitFor();
  const wrong = await pageCrowded(page, '[role="dialog"]');
  expect(`nothing of Move to… over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  await page.screenshot({ path: `${out}/pagemoved-02-move-to.png` });
  await dialog.locator('.wiki-owner', { hasText: 'Shop' }).click();
  await dialog.getByRole('heading', { name: 'Move Deploying to Shop?' }).waitFor();
  const asked = await dialog.innerText();
  expect(`the question saying what goes with it and that it leaves Handbook, got ${asked}`, asked.includes('Deploying and its page are listed in Shop from now on, for everybody.') && asked.includes('Deploying leaves Handbook and is a wiki of Shop, at the end of it.'));
  await page.screenshot({ path: `${out}/pagemoved-03-question.png` });
  await dialog.getByRole('button', { name: 'Move it', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });

  // ── Given to Shop: out from under Handbook, at the end, its page with it ──
  const after = ['Handbook', 'Payments', 'Deploying', 'Deploying/To staging'];
  await drawn(page, after, 'Deploying a wiki of Shop at the end, with To staging under it');
  await drawn(second, after, 'the second page following, read again by nobody');
  // Its block taken out of Handbook's body by the keeper, and nothing listed under it.
  await blockIn.waitFor({ state: 'detached' });
  expect('Handbook listing nothing under it now', (await page.locator('.topic-pages-title', { hasText: 'Deploying' }).count()) === 0);
  const shown = (await cli('page', 'show', 'Deploying')).stdout;
  expect(`the daemon saying it is Shop's, got ${shown}`, /project shop/.test(shown));
  const staging = (await cli('page', 'show', 'To staging')).stdout;
  expect(`and its page with it, got ${staging}`, /project shop/.test(staging));
  await page.screenshot({ path: `${out}/pagemoved-04-given.png` });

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
console.log(`pictures are in ${out}`);
