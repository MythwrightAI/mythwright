// A project's library as pages (card 734): the library a wiki in the one tree
// of pages, its folders and documents the pages under it.
//
//   DAEMON=../target/debug/factory node scripts/librarypages.mjs [out-dir]
//
// Ada owns the factory, with a page of a wiki and a project, Shop, whose
// library holds an overview, a guide in a folder of its own, and a how-to
// with a page under it in the folder called what it is. The Pages panel has
// the wiki first and beside it the library, a line of the panel's own called
// Shop (card 1167; `projectdocs.mjs` checks the lines); unfolded, its folders and documents
// by name, the how-to holding its page. A document opens as its file, drawn as every page is (card 735). A folder's menu makes a page under
// it, asking its title first, which is a document of the library named by
// that title in that folder, opened as its file; a document's menu renames it,
// which writes its heading. A folder is not carried in the tree; a library is, only to be placed among the pages. The
// project's Docs line under Resources unfolds into the same pages. A
// document's Details say its discussion is off, and its Comments take nothing
// on it as a whole until it is switched on there. No file was written but
// those that were asked for. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { side } from './sidefolds.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'librarypages-data');
const home = join(out, 'librarypages-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const shown = async (locator, what, state = 'visible') => {
  await locator.waitFor({ state, timeout: 10000 }).catch(() => {
    throw new Error(`expected ${what}`);
  });
};
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'guides'), { recursive: true });
  await mkdir(join(docs, 'howto'), { recursive: true });
  const written = {
    'overview.md': '# Overview\n\nRead [installing it](guides/install.md).\n',
    'guides/install.md': '# Installing it\n\nRun it.\n',
    'howto.md': '# How to\n\nThe ways.\n',
    'howto/first.md': '# The first way\n\nBy hand.\n',
  };
  for (const [path, text] of Object.entries(written)) await writeFile(join(docs, path), text);
  await cli('apply', 'std/docs', '--project', 'shop');
  const kept = async (path) => readFile(join(docs, path), 'utf8');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ── The library is its project's line, beside the wiki ──
  await side(page, 'Pages');
  const panel = page.getByRole('navigation', { name: 'Pages', exact: true });
  const line = (id, within = panel) => within.locator(`.topic-line[data-topic="${id}"]`);
  const named = (id, within = panel) => line(id, within).locator(':scope > .nav-row .nav-item').first();
  await shown(panel.locator('.wikis > .topic-line[data-topic="shop-docs"]'), 'the library a line of the panel\'s own');
  const wikis = await panel.locator('.wikis > .topic-line').evaluateAll((all) => all.map((one) => one.dataset.topic));
  expect(`the wiki of pages first and the library after it, got ${wikis.join(', ')}`, wikis.length === 2 && wikis[0].startsWith('@-topics-') && wikis[1] === 'shop-docs');
  expect('the library called by its project', (await named('shop-docs').innerText()).trim() === 'Shop');
  expect('the library named where it is pointed at', (await named('shop-docs').getAttribute('title')) === 'Shop Docs');
  // A library is carried only to be placed among the pages (card 1474, libraryplaced.mjs); a folder is not carried.
  expect('the library carried as itself in the tree', (await line('shop-docs').getAttribute('data-place')) === 'shop-docs');
  await panel.getByRole('button', { name: 'Unfold Shop', exact: true }).click();
  const under = (id) => line(id).locator(':scope > .tree > .topic-line').evaluateAll((all) => all.map((one) => one.dataset.topic));
  await shown(line('shop-docs:overview'), 'the overview under Shop');
  const top = await under('shop-docs');
  expect(`its folders and documents by name, got ${top.join(', ')}`, top.join() === 'shop-docs:guides,shop-docs:howto,shop-docs:overview');
  expect('a folder called by its name', (await named('shop-docs:guides').innerText()).trim() === 'guides');
  await panel.getByRole('button', { name: 'Unfold How to', exact: true }).click();
  await shown(line('shop-docs:howto:first'), 'the how-to holding the page in the folder called what it is');
  await panel.getByRole('button', { name: 'Unfold guides', exact: true }).click();
  await shown(line('shop-docs:guides:install'), 'the guide under its folder');
  const crowded = await pageCrowded(page, '.sidebar');
  expect(`nothing of the panel over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/librarypages-01-tree${looked}.png` });

  // ── A document opens as its file ────────────────────────────────────────
  await named('shop-docs:guides:install').click();
  await shown(page.locator('.topic-page[data-file="docs/guides/install.md"] .topic-post', { hasText: 'Run it.' }), 'the guide opened as its file, as a page');
  expect('its line the one open', (await named('shop-docs:guides:install').getAttribute('aria-current')) === 'true');

  // ── A page made under a folder is a document named by its title there ──
  await line('shop-docs:guides').locator(':scope > .nav-row').hover();
  await panel.getByRole('button', { name: 'guides: more', exact: true }).click();
  const menu = page.getByRole('menu');
  const offered = await menu.getByRole('menuitem').evaluateAll((all) => all.map((one) => one.textContent.trim()));
  expect(`a folder's menu to offer pages under it and nothing that moves it, got ${offered.join(', ')}`, offered.includes('New page') && !offered.includes('Move to…') && !offered.includes('Move to Trash'));
  await menu.getByRole('menuitem', { name: 'New page', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await shown(dialog.getByRole('heading', { name: 'New page in guides' }), 'its title asked for first');
  expect('nothing saved while no title is written', await dialog.getByRole('button', { name: 'Save', exact: true }).isDisabled());
  await dialog.getByLabel('Title').fill('First steps');
  await page.screenshot({ path: `${out}/librarypages-02-new${looked}.png` });
  await dialog.getByRole('button', { name: 'Save', exact: true }).click();
  await shown(dialog, 'the dialog put away once it is made', 'detached');
  await shown(line('shop-docs:guides:first-steps'), 'the new page under the folder');
  await page.waitForFunction(() => location.pathname.includes('first-steps'));
  expect('its file named by its title in that folder, its title its heading', (await kept('guides/first-steps.md')) === '# First steps\n');

  // ── A document renamed writes its heading ───────────────────────────────
  await line('shop-docs:overview').locator(':scope > .nav-row').hover();
  await panel.getByRole('button', { name: 'Overview: more', exact: true }).click();
  await page.getByRole('menu').getByRole('menuitem', { name: 'Rename…', exact: true }).click();
  await page.getByRole('dialog').getByLabel('Title').fill('The overview');
  await page.getByRole('dialog').getByRole('button', { name: 'Save', exact: true }).click();
  await page.waitForFunction(() => [...document.querySelectorAll('.topic-line[data-topic="shop-docs:overview"] .nav-item')].some((one) => one.innerText.trim() === 'The overview'));
  expect('the heading of its file written, and the rest as it was', (await kept('overview.md')) === '# The overview\n\nRead [installing it](guides/install.md).\n');

  // ── The project's Docs line unfolds into the same pages ─────────────────
  await side(page, 'Resources');
  const nav = page.getByRole('navigation', { name: 'Resources', exact: true });
  const project = nav.locator('[data-project]', { has: page.locator(':scope > .nav-row', { hasText: 'Shop' }) }).first();
  const shop = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if ((await shop.count()) > 0) await shop.click();
  await shown(project.getByRole('button', { name: 'Docs', exact: true }), "Shop's Docs line");
  await project.getByRole('button', { name: 'Unfold Docs', exact: true }).click();
  const pages = project.locator('.library-pages');
  await shown(line('shop-docs:overview', pages), 'the library unfolded into its pages under the project');
  const listed = await pages.locator(':scope > .topic-line').evaluateAll((all) => all.map((one) => one.dataset.topic));
  expect(`the same pages as the Pages panel draws, got ${listed.join(', ')}`, listed.join() === 'shop-docs:guides,shop-docs:howto,shop-docs:overview');
  await page.screenshot({ path: `${out}/librarypages-03-project${looked}.png` });

  // ── The library's own page reads the same pages: an icon given one is there too ──
  await cli('page', 'icon', 'shop-docs:overview', '📘');
  await shown(line('shop-docs:overview', pages).locator('[data-page-icon], .page-icon, .glyph').first(), "the overview's icon in its line");
  await project.getByRole('button', { name: 'Docs', exact: true }).click();
  const listedLine = page.locator('.library-line', { hasText: 'The overview' });
  await shown(listedLine.locator('.library-icon'), "the overview's icon in the library's own list");
  expect('its icon kept beside its file, not in it', (await kept('overview.md')) === '# The overview\n\nRead [installing it](guides/install.md).\n');

  // ── A document's discussion is off until it is switched on ──────────────
  await named('shop-docs:howto', pages).click();
  await shown(page.locator('.topic-page[data-file="docs/howto.md"] .topic-post', { hasText: 'The ways.' }), 'the how-to opened as its file, as a page');
  const gear = page.locator('.topic-page[data-file="docs/howto.md"] .topic-drawer-open');
  await gear.click();
  const tools = page.locator('.drawer');
  await tools.getByRole('tab', { name: 'Details', exact: true }).click();
  const toggle = tools.getByRole('switch', { name: 'Discussion', exact: true });
  await shown(toggle, 'Discussion in its Details');
  expect('its discussion off', !(await toggle.isChecked()));
  await tools.getByRole('tab', { name: /^Comments/ }).click();
  await shown(tools.locator('.topic-discussion-off'), 'its Comments saying its discussion is off');
  expect('no line to say something on it as a whole', (await tools.getByLabel('Reply to the page').count()) === 0);
  await page.screenshot({ path: `${out}/librarypages-04-off${looked}.png` });
  await tools.getByRole('tab', { name: 'Details', exact: true }).click();
  await toggle.click();
  await page.waitForFunction(() => document.querySelector('.drawer [role="switch"][aria-label="Discussion"]')?.checked === true);
  const read = JSON.parse((await cli('page', 'show', 'shop-docs:howto', '--json')).stdout);
  expect('the terminal to read its discussion on', read.page?.data?.discussion === true);
  await tools.getByRole('tab', { name: /^Comments/ }).click();
  await shown(tools.getByLabel('Reply to the page'), 'the line to say something on it once it is on');
  expect('its file untouched by its discussion', (await kept('howto.md')) === written['howto.md']);
  const drawer = await pageCrowded(page, '.drawer');
  expect(`nothing of the drawer over anything else: ${drawer.join('; ')}`, drawer.length === 0);

  for (const path of ['guides/install.md', 'howto/first.md']) expect(`${path} as it was written`, (await kept(path)) === written[path]);
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/librarypages-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`librarypages: all good; pictures in ${out}`);
