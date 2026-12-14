// Make one, where a project has no design library yet (card 1221, the page
// builder's P6; `docs/pages.md`, *Design*): at 1280, Ada opens the Design panel
// of a page of a project with no library: This page says so, with Make one, and
// offers no scheme of its own; Make one makes the library (`design.init`, its
// tokens a file of the project), the sentence goes, and This page offers its
// schemes (Dark among them) at once. At 390, Ada makes another project's library
// from the sheet the same way. (Who may not is told why in one sentence,
// `designmade.ts` with its cases: every person holds `blueprints`, so no person
// of a factory meets it today.)
//
//   DAEMON=../target/debug/factory node scripts/designmake.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designmake-data');
const home = join(out, 'designmake-home');
const shot = (name) => join(out, `designmake-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home), maxBuffer: 1 << 26 });

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('project', 'create', '--bare', 'Studio');
  await cli('page', 'make', 'Shop notes', '--body', 'Words of the shop.', '--project', 'shop');
  await cli('page', 'make', 'Studio notes', '--body', 'Words of the studio.', '--project', 'studio');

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
  const signedIn = async (who, width, height, title) => {
    const context = await browser.newContext({ viewport: { width, height }, isMobile: width < 500, hasTouch: width < 500 });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${who} ${width}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(`${who}@example.com`);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/topic/${encodeURIComponent(title)}`);
    await page.locator('.topic-post .ProseMirror p').first().waitFor();
    lastPage = page;
    await page.locator('.view .topic-page:not([data-peek]) .page-top').first().getByRole('button', { name: 'Design', exact: true }).click();
    const own = page.getByRole('region', { name: 'Design', exact: true }).locator('.design-part[data-part="This page"]');
    await own.waitFor();
    return { context, page, own };
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'), null, { timeout: 10000 }).catch(() => {});
  const picture = async (page, name) => {
    await settled(page);
    await page.screenshot({ path: shot(name) });
  };
  const hasTokens = async (project) => cli('file', 'read', project, 'design/tokens.json').then(() => true, () => false);
  /** Makes the library from This page and waits until its schemes are offered. */
  const makeFrom = async (page, own, project, width) => {
    const none = own.getByRole('group', { name: 'No design library' });
    await none.waitFor();
    expect(`no scheme offered before the library is made at ${width}`, (await own.getByLabel('Scheme', { exact: true }).locator('option').allTextContents()).join(',') === "The site's");
    await none.scrollIntoViewIfNeeded();
    await picture(page, `none-${width}`);
    await none.getByRole('button', { name: 'Make one', exact: true }).click();
    await none.waitFor({ state: 'detached', timeout: 30000 });
    await page.waitForFunction(() => [...document.querySelectorAll('.design-part[data-part="This page"] select')].some((one) => [...one.options].some((option) => option.value === 'scheme.dark')), null, { timeout: 15000 }).catch(() => {
      throw new Error(`expected the library's schemes offered once it is made at ${width}`);
    });
    expect(`the library's tokens a file of ${project}`, await hasTokens(project));
    await picture(page, `made-${width}`);
  };

  // ---- At 1280: Make one, then the library's schemes offered.
  expect('no library before', !(await hasTokens('shop')));
  {
    const { context, page, own } = await signedIn('ada', 1280, 900, 'Shop notes');
    await makeFrom(page, own, 'shop', 1280);
    await context.close();
  }

  // ---- At 390: Ada makes Studio's from the sheet.
  {
    const { context, page, own } = await signedIn('ada', 390, 844, 'Studio notes');
    await makeFrom(page, own, 'studio', 390);
    await context.close();
  }

  expect(`no errors on the page (${problems.join('; ')})`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  await lastPage?.screenshot({ path: shot('failed') }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`designmake: all good; pictures in ${out}`);
