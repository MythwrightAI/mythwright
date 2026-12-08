// A row's page (card 1114, `views/rowpage.tsx`): as Notion's database rows are pages, a row of a table people write has
// a page of writing under its properties.
//
//   DAEMON=../target/debug/factory node scripts/rowpage.mjs [out-dir]
//
// Shop's `nephilim` table has the row Nephilim Anthology Ideas (the owner's words, 2026-12-07). Its Open pressed, the
// row opens in the drawer beside its table, as a side peek: its properties at the top, its page under them, written in
// in the page editor; the words typed are kept in the row. Open in new tab opens the row as a page of its own, in a
// tab, where more is written; read again (the browser's reload), the tab shows the row's page with both. At 390 wide
// the row's address opens its page, and once in the light scheme. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `rowpage-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const NEPHILIM = blueprint({
  name: 'nephilim',
  description: 'A table of ideas for an anthology.',
  holds: ['projects', 'records'],
  steps: [
    {
      key: 'nephilim',
      do: 'collection.ensure',
      with: {
        name: 'nephilim',
        fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['idea', 'draft'] } },
        views: { rows: { kind: 'table' } },
      },
    },
  ],
});
const FIRST = 'The watchers came down on Hermon.';
const SECOND = 'They taught the making of mirrors.';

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
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, NEPHILIM);
  await cli('apply', 'nephilim', '--project', 'shop');
  await cli('record', 'add', 'shop', 'nephilim', 'title=Nephilim Anthology Ideas', 'status=idea');
  const id = 'shop-nephilim-1';
  const pageOf = async () => JSON.parse((await cli('record', 'show', id, '--json')).stdout).data?.page ?? '';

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
  const opened = async (width, height, colorScheme, at) => {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(at);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  /** Types `words` at the end of the row's page in `within`, and waits for the save that carries them. */
  const write = async (page, within, words) => {
    const text = within.locator('.row-page .ProseMirror');
    await text.waitFor({ timeout: 15000 }).catch(() => {
      throw new Error('expected a page to write in under the row\'s properties');
    });
    await text.click();
    await page.keyboard.press('Control+End');
    const saved = page.waitForResponse((response) => response.url().includes(`/api/pages/${id}`) && response.request().method() === 'PATCH' && (response.request().postData() ?? '').includes(words), { timeout: 20000 });
    await page.keyboard.type(words);
    expect(`the words typed saved as the row's page`, (await saved).ok());
  };

  // ── Its Open pressed: a side peek, its properties over its page ────────
  const page = await opened(1280, 900, scheme, `${url}/shop/nephilim`);
  const line = page.locator('table.grid tr[data-row]', { hasText: 'Nephilim Anthology Ideas' });
  await line.waitFor();
  await line.hover();
  await line.locator('.grid-open').click();
  const drawer = drawerAtRest(page);
  await drawer.locator('.row-page').waitFor({ timeout: 15000 }).catch(() => {
    throw new Error('expected the row opened in the drawer to have a page under its properties');
  });
  const laid = await page.evaluate(() => {
    const box = (one) => one?.getBoundingClientRect().toJSON() ?? null;
    return { form: box(document.querySelector('.drawer .row-props')), page: box(document.querySelector('.drawer .row-page')), table: box(document.querySelector('.table-body')), drawer: box(document.querySelector('.drawer')) };
  });
  expect(`its properties over its page, got ${JSON.stringify(laid)}`, laid.form && laid.page && laid.form.bottom <= laid.page.top + 0.5);
  expect(`the table beside the drawer, never under it, got ${JSON.stringify(laid)}`, laid.table.right <= laid.drawer.left + 0.5);
  await write(page, drawer, FIRST);
  expect(`the words kept in the row, got ${JSON.stringify(await pageOf())}`, (await pageOf()).includes(FIRST));
  await page.screenshot({ path: `${out}/rowpage-1-peek-1280-${scheme}.png` });

  // ── Open in new tab: the row as a page of its own ──────────────────────
  await drawer.locator('.drawer-head').getByRole('button', { name: 'Open in new tab', exact: true }).click();
  await page.locator('.tab[aria-selected="true"]', { hasText: 'Nephilim Anthology Ideas' }).waitFor();
  const tab = page.locator('.row-tab');
  await tab.locator('.row-page .ProseMirror', { hasText: FIRST }).waitFor();
  await write(page, tab, ` ${SECOND}`);
  expect(`the address the row's own, got ${page.url()}`, page.url().endsWith(`/shop/nephilim/${id}`));
  await page.screenshot({ path: `${out}/rowpage-2-tab-1280-${scheme}.png` });

  // ── Read again: the tab, its page as it was written ────────────────────
  await page.reload();
  await page.locator('.row-tab .row-page .ProseMirror', { hasText: SECOND }).waitFor({ timeout: 15000 }).catch(() => {
    throw new Error("expected the row's page with what was written in it after the page was read again");
  });
  expect('both lines kept', (await pageOf()).includes(FIRST) && (await pageOf()).includes(SECOND));

  // ── At 390 wide, and once in the light ─────────────────────────────────
  const narrow = await opened(390, 844, scheme, `${url}/shop/nephilim/${id}`);
  await narrow.locator('.row-tab .row-page .ProseMirror', { hasText: SECOND }).waitFor({ timeout: 15000 });
  const fits = await narrow.evaluate(() => document.querySelector('.row-tab .row-page').getBoundingClientRect().right <= window.innerWidth + 0.5);
  expect('the page within the screen at 390 wide', fits);
  await narrow.screenshot({ path: `${out}/rowpage-3-tab-390-${scheme}.png` });
  const light = await opened(1280, 900, 'light', `${url}/shop/nephilim/${id}`);
  await light.locator('.row-tab .row-page .ProseMirror', { hasText: SECOND }).waitFor({ timeout: 15000 });
  await light.screenshot({ path: `${out}/rowpage-4-tab-1280-light.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/rowpage-failed-${nth}.png` }).catch(() => undefined);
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
