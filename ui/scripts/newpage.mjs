// New…'s Page… in a project's tree (card 1110; the owner, of a folder's New…: "here we should be able to create a new
// page"), by what the page shows and element boxes.
//
//   DAEMON=../target/debug/factory node scripts/newpage.mjs [out-dir]
//
// Ada's shop has a library, Docs, and a folder of its tree, Plans; her atlas has no library and no wiki, and a folder,
// Notes. Plans' New… offers Page… first; it asks the page's title with the caret in it, saying it is a document of the
// shop's Docs library and shown in Plans; made, the document is opened to be written and is a line of Plans, unfolded,
// which opens it. In the atlas the same says the page begins its wiki, and makes it a page of the atlas's wiki, a line
// of Notes; asked again, it says the page is of the atlas's wiki since it has no library. At a phone's 390 Page… is
// offered by touch, its dialog inside the screen, and the page made and opened. Pictures at 1280 and 390. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `newpage-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  await cli('project', 'outline', 'shop', '--folder', 'Plans');
  await cli('project', 'create', '--bare', 'atlas');
  await cli('project', 'outline', 'atlas', '--folder', 'Notes');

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
  const touching = (page) => !!page.context()._options?.hasTouch;
  const press = (page, locator) => (touching(page) ? locator.tap() : locator.click());
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    if (how.isMobile) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    await page.locator('.rail').waitFor();
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(page, resources);
    await resourcesOf(page).waitFor();
    await unfoldAll(page);
    return page;
  };
  const projectOf = (page, id) => resourcesOf(page).locator(`[data-project="${id}"]`);
  const folderOf = (page, id, name) => projectOf(page, id).locator('[data-outline]').filter({ has: page.locator(':scope > div > .nav-line .nav-item .truncate', { hasText: new RegExp(`^${name}$`) }) }).first();
  const rowMenu = (page) => page.locator('.row-menu:not(.row-beside)');
  const beside = (page) => page.locator('.row-menu.row-beside');
  const dialog = (page) => page.locator('.modal');
  /** New… of the folder `name` of project `id`: what it offers beside it, left open. */
  const newIn = async (page, id, name) => {
    const folder = folderOf(page, id, name);
    await folder.waitFor();
    if (!touching(page)) await folder.locator(':scope > div > .nav-line').first().hover();
    await press(page, folder.getByRole('button', { name: `${name}: more`, exact: true }).first());
    await rowMenu(page).waitFor();
    await press(page, rowMenu(page).getByRole('menuitem', { name: 'New…', exact: true }));
    await beside(page).waitFor();
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.row-beside')).visibility !== 'hidden');
    return (await beside(page).locator(':scope > button .truncate').allTextContents()).map((one) => one.trim());
  };
  /** Page… pressed from the folder's New…: its dialog, with the caret in its title. */
  const pageIn = async (page, id, name) => {
    const offered = await newIn(page, id, name);
    expect(`New… to offer Page… first, then a folder, got ${offered.join(', ')}`, offered[0] === 'Page…' && offered[1] === 'Folder…');
    await press(page, beside(page).getByRole('menuitem', { name: 'Page…', exact: true }));
    await dialog(page).waitFor();
    await page.waitForFunction(() => document.activeElement?.matches('.modal input'));
    return dialog(page);
  };
  /** The lines drawn in a folder, by what they say. */
  const linesIn = (page, id, name) => folderOf(page, id, name).locator(':scope > div > .tree .nav-item .truncate').allTextContents();

  // ── 1280 across: a document of the shop's library, in Plans ──
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  const asked = await pageIn(page, 'shop', 'Plans');
  expect(`the dialog to say where it is made, got ${await asked.locator('h2').textContent()}`, (await asked.locator('h2').textContent()) === 'New page in Plans');
  const says = await asked.locator('#named-says').textContent();
  expect(`it to say what it makes, why and where, got ${says}`, says === "A document of shop's Docs library, where its pages are kept as files, named by its title; shown in Plans.");
  await page.screenshot({ path: `${out}/newpage-1-asked-${scheme}.png` });
  await page.keyboard.type('Launch plan');
  await page.keyboard.press('Enter');
  await asked.waitFor({ state: 'detached' });
  // Opened to be written: its file, in a tab of its own.
  await page.locator('.topic-page[data-file="docs/launch-plan.md"] .ProseMirror').first().waitFor();
  expect('the page called what it was called', (await page.locator('.topic-page[data-file="docs/launch-plan.md"] .topic-path-name').first().textContent()) === 'Launch plan');
  await page.locator('.tab', { hasText: /Launch plan|launch-plan/i }).first().waitFor();
  // A line of Plans, unfolded for it, which opens it.
  await page.waitForFunction(() => [...document.querySelectorAll('nav[aria-label="Resources"] [data-project="shop"] [data-outline] .tree .nav-item .truncate')].some((one) => one.textContent === 'Launch plan'));
  expect(`the document a line of Plans, got ${await linesIn(page, 'shop', 'Plans')}`, (await linesIn(page, 'shop', 'Plans')).includes('Launch plan'));
  await page.screenshot({ path: `${out}/newpage-2-made-${scheme}.png` });
  await page.locator('.tab', { hasText: /Launch plan|launch-plan/i }).first().locator('.close, [aria-label^="Close"]').first().click();
  await folderOf(page, 'shop', 'Plans').locator('.tree .nav-item', { hasText: 'Launch plan' }).first().click();
  await page.locator('.topic-page[data-file="docs/launch-plan.md"] .ProseMirror').first().waitFor();

  // ── The atlas has no library and no wiki: the page begins its wiki ──
  const begun = await pageIn(page, 'atlas', 'Notes');
  const beginning = await begun.locator('#named-says').textContent();
  expect(`it to say the page begins the atlas's wiki, got ${beginning}`, beginning === 'atlas has no library and no wiki yet: this page begins its wiki, shown in Notes.');
  await page.keyboard.type('First notes');
  await page.keyboard.press('Enter');
  await begun.waitFor({ state: 'detached' });
  await page.locator('.tab', { hasText: 'First notes' }).first().waitFor();
  await page.waitForFunction(() => [...document.querySelectorAll('nav[aria-label="Resources"] [data-project="atlas"] [data-outline] .tree .nav-item .truncate')].some((one) => one.textContent === 'First notes'));
  const again = await pageIn(page, 'atlas', 'Notes');
  const wiki = await again.locator('#named-says').textContent();
  expect(`asked again, a page of its wiki, which it has now, got ${wiki}`, wiki === "A page of atlas's wiki, since it has no library; shown in Notes.");
  await again.getByRole('button', { name: 'Cancel', exact: true }).click();
  await again.waitFor({ state: 'detached' });

  // ── 390 across: by touch, the dialog inside the screen ──
  const small = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const phoneAsked = await pageIn(small, 'shop', 'Plans');
  const fits = await small.evaluate(() => {
    const box = document.querySelector('.modal').getBoundingClientRect();
    return { left: box.left, right: box.right, top: box.top, bottom: box.bottom, width: window.innerWidth, height: window.innerHeight, wide: document.documentElement.scrollWidth };
  });
  expect(`the dialog inside the screen, got ${JSON.stringify(fits)}`, fits.left >= 0 && fits.right <= fits.width + 0.5 && fits.top >= 0 && fits.bottom <= fits.height + 0.5 && fits.wide <= fits.width);
  await small.screenshot({ path: `${out}/newpage-3-phone-${scheme}.png` });
  await phoneAsked.locator('input').fill('Phone page');
  await phoneAsked.getByRole('button', { name: 'Save', exact: true }).tap();
  await phoneAsked.waitFor({ state: 'detached' });
  await small.locator('.topic-page[data-file="docs/phone-page.md"] .ProseMirror').first().waitFor();
  expect(`no error on the pages, got ${problems.join(' | ')}`, problems.length === 0);
  console.log(`newpage: ok (${out}/newpage-*.png)`);
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill();
  await new Promise((done) => (daemon.exitCode !== null ? done() : daemon.once('exit', done)));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true }).catch(() => {});
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
