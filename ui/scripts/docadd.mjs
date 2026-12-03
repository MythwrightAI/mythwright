// Add a document in a channel's Docs is a menu (card 835: `views/docadd.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/docadd.mjs [out-dir]
//
// Ada opens a document of Lantern, a project of another workspace, then
// eight documents of Shop's library, one after another, and the last is
// removed. In the channel pantry, Add a document opens a menu under it,
// whole in the window and nothing else opened: the search box first with
// the keyboard in it, then the six documents she opened last that are there
// still and are of the channel's workspace, the latest first; the search
// finds nothing of Lantern's. One pressed is
// kept, the menu closing; opened again, it is offered no more and the one
// before the six takes its place. One line is lit, by the keys and the
// pointer alike. Escape closes it with nothing added. Words that name no
// document offer New document "<words>", which makes it in the channel's
// project's library, keeps it here and opens it. The environment variables
// are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `docadd-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const NAMES = ['apples', 'bread', 'cheese', 'dates', 'eggs', 'figs', 'grapes', 'honey'];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'fleet');
  const docs = join(data, 'projects', 'shop', 'docs');
  await mkdir(docs, { recursive: true });
  for (const name of NAMES) await writeFile(join(docs, `${name}.md`), `# ${name}\n\nAbout ${name}.\n`);
  await cli('channel', 'create', 'pantry', '--project', 'shop');
  // A project of another workspace, with a document of its own.
  await cli('workspace', 'create', 'Annex');
  await cli('project', 'create', 'Lantern', '--without', 'fleet');
  await mkdir(join(data, 'projects', 'lantern', 'docs'), { recursive: true });
  await writeFile(join(data, 'projects', 'lantern', 'docs', 'lamp.md'), '# lamp\n\nAbout the lamp oil.\n');
  await cli('workspace', 'put', 'annex', 'lantern');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ── Lantern's lamp, then eight documents of Shop, opened one after another; the last then removed ──
  await page.goto(`${url}/lantern/repo/docs/lamp.md`);
  await page.locator('.topic-post p', { hasText: 'About the lamp oil.' }).waitFor();
  for (const name of NAMES) {
    await page.goto(`${url}/shop/repo/docs/${name}.md`);
    await page.locator('.topic-post p', { hasText: `About ${name}.` }).waitFor();
  }

  await cli('file', 'remove', 'shop', 'docs/honey.md');

  // ── The menu: the search box, then the six opened last that are there, of the channel's workspace ──
  const channels = page.getByRole('button', { name: 'Channels', exact: true });
  if ((await channels.getAttribute('aria-pressed')) !== 'true') await channels.click();
  await unfoldChannels(page);
  await page.getByRole('navigation', { name: 'Channels' }).getByText('pantry', { exact: true }).click();
  await page.getByRole('heading', { name: '# pantry' }).waitFor();
  const panel = page.getByRole('complementary', { name: 'Tools' });
  if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await toolsAtRest(page).waitFor();
  await panel.getByRole('tab', { name: 'Docs' }).click();
  const add = panel.getByRole('button', { name: 'Add a document', exact: true });
  const menu = page.locator('.popover.doc-add');
  const find = menu.getByLabel('Find a document to add');
  const offers = () => menu.locator('[data-offer]').evaluateAll((all) => all.map((one) => one.dataset.offer));
  await add.click();
  await find.waitFor();
  expect('the search box to have the keyboard', await find.evaluate((one) => one === document.activeElement));
  expect('nothing else opened: the panel as it was', (await panel.locator('.channel-docs').count()) === 1 && (await page.locator('.popover').count()) === 1);
  const inWindow = await menu.evaluate((one) => {
    const box = one.getBoundingClientRect();
    return box.left >= 0 && box.top >= 0 && box.right <= window.innerWidth && box.bottom <= window.innerHeight;
  });
  expect('the menu whole in the window', inWindow);
  const recent = (names) => names.map((name) => `shop-docs:${name}`);
  await menu.getByText('Opened lately', { exact: true }).waitFor();
  let shown = await offers();
  expect(`the six opened last, the latest first, not the one removed nor Lantern's, got ${shown}`, shown.join() === recent(['grapes', 'figs', 'eggs', 'dates', 'cheese', 'bread']).join());
  await page.screenshot({ path: `${out}/docadd-1-recent-${scheme}.png`, clip: await menu.evaluate((one) => {
    const { left, top, width, height } = one.getBoundingClientRect();
    return { x: Math.max(0, left - 20), y: Math.max(0, top - 50), width: width + 40, height: height + 70 };
  }) });

  // ── One lit, by the keys and the pointer alike ─────────────────────────
  const lit = () => menu.locator('.doc-add-line[data-lit]').evaluateAll((all) => all.map((one) => one.dataset.offer));
  expect('the first line lit', (await lit()).join() === 'shop-docs:grapes');
  await find.press('ArrowDown');
  await find.press('ArrowDown');
  expect(`the third lit by the keys, alone, got ${await lit()}`, (await lit()).join() === 'shop-docs:eggs');
  const fifth = await menu.locator('.doc-add-line').nth(4).boundingBox();
  await page.mouse.move(fifth.x + fifth.width / 2, fifth.y + fifth.height / 2, { steps: 3 });
  expect(`the fifth lit by the pointer, alone, got ${await lit()}`, (await lit()).join() === 'shop-docs:cheese');

  // ── One pressed is kept; offered no more ───────────────────────────────
  await menu.locator('[data-offer="shop-docs:dates"]').click();
  await menu.waitFor({ state: 'detached' });
  await panel.locator('.channel-doc[data-doc="shop-docs:dates"]').waitFor();
  // The factory's search finds Lantern's lamp, which Ada may read.
  let everywhere = '';
  for (let asked = 0; asked < 50 && !everywhere.includes('lamp'); asked += 1) {
    everywhere = (await cli('search', 'oil')).stdout;
    if (!everywhere.includes('lamp')) await new Promise((then) => setTimeout(then, 200));
  }
  expect(`the search to find Lantern's lamp, got ${everywhere}`, everywhere.includes('lamp'));
  await add.click();
  await find.waitFor();
  // Found by the search: of the channel's workspace alone, never Lantern's, whose lamp says oil.
  for (let asked = 0; asked < 30; asked += 1) {
    await find.fill(asked % 2 ? 'oil ' : 'oil');
    await menu.getByText(/^(No document says that\.)$/).or(menu.locator('[data-offer]').first()).waitFor();
    if ((await menu.getByText('Finding', { exact: true }).count()) === 0) break;
  }
  expect(`nothing of another workspace found, got ${await offers()}`, !(await offers()).some((one) => one.startsWith('lantern')));
  await find.fill('');
  await menu.getByText('Opened lately', { exact: true }).waitFor();
  shown = await offers();
  expect(`what is kept offered no more, the one before taking its place, got ${shown}`, shown.join() === recent(['grapes', 'figs', 'eggs', 'cheese', 'bread', 'apples']).join());

  // ── Escape: nothing added ──────────────────────────────────────────────
  await find.press('ArrowDown');
  await find.press('Escape');
  await menu.waitFor({ state: 'detached' });
  expect('nothing more kept', (await panel.locator('.channel-doc').count()) === 1);
  expect('the keyboard back on Add a document', await add.evaluate((one) => one === document.activeElement));

  // ── A new document ─────────────────────────────────────────────────────
  await add.click();
  await find.fill('Market day');
  const make = menu.locator('.doc-add-make');
  await make.filter({ hasText: 'New document “Market day”' }).waitFor();
  await menu.getByText('No document says that.').waitFor();
  await make.click();
  await menu.waitFor({ state: 'detached' });
  await page.locator('.tab[aria-selected="true"]').filter({ hasText: /market-day/ }).first().waitFor();
  const made = JSON.parse((await cli('record', 'show', 'shop-docs:market-day', '--json')).stdout);
  expect(`the document made in the channel's project's library, got ${JSON.stringify(made.data?.title)}`, made.data?.title === 'Market day');
  await page.locator('.tab', { hasText: 'pantry' }).first().click();
  await panel.locator('.channel-doc[data-doc="shop-docs:market-day"]').waitFor();

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/docadd-failed-${scheme}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
