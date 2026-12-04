// Views are private or shared, and what somebody changes of a shared one is
// theirs until they save it for everybody (`src/drafts.ts`,
// `views/drafted.tsx`, the lock in `ViewTabs` of `views/layouts.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/privateviews.mjs [out-dir]
//
// A shop's board (no fleet) with three cards, two labelled ui, and two
// people of the factory, Ada and Grace, each in a browser of their own.
// A change Grace takes back (a filter on and off, the board laid out as a
// table and as a board again) is no change, and no bar says otherwise.
// Grace holds the board to the label ui: the bar says only she sees it, and
// Ada's board still shows every card. Grace, signed in again in another
// browser, has her change there too. She saves it for everyone: the bar
// goes, and Ada's board holds to ui. Grace adds a view: it is private, with
// a lock in its tab, and Ada has no such tab. Its menu says who sees it, and
// Share with everyone shares it: the lock goes, and Ada has the tab. The
// environment variables are those of walkthrough.mjs.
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
const own = `privateviews-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'fleet', '--without', 'docs');
  await cli('board', 'add', 'shop', 'Add a cart', '--status', 'backlog', '--label', 'ui');
  await cli('board', 'add', 'shop', 'Fix the till', '--status', 'backlog', '--label', 'ops');
  await cli('board', 'add', 'shop', 'Paint the door', '--status', 'ready', '--label', 'ui');
  await cli('tier', 'premium');
  const code = JSON.parse((await cli('invite', '--json')).stdout).code;
  const joined = await fetch(`${url}/api/auth/register`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email: 'grace@example.com', name: 'Grace', password: 'correct horse', invite: code }) });
  if (!joined.ok) throw new Error(`expected a second person to have joined, got ${joined.status}`);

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
  /** Somebody signed in, in a browser of their own, at the shop's board. */
  const signedIn = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1360, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').first().waitFor({ state: 'attached' });
    await page.evaluate(() => (location.hash = '#/board/shop'));
    await page.locator('.board .card[data-card="shop-3"]').waitFor();
    return page;
  };
  const cards = (page) => page.locator('.board .card').evaluateAll((all) => all.map((one) => one.getAttribute('data-card')).sort().join(' '));
  const shown = async (page, want, what) => {
    await page.waitForFunction((ids) => [...document.querySelectorAll('.board .card')].map((one) => one.getAttribute('data-card')).sort().join(' ') === ids, want, { timeout: 10_000 }).catch(() => undefined);
    const now = await cards(page);
    expect(`${what}: the cards ${want}, got ${now}`, now === want);
  };
  const bar = (page) => page.locator('.view-drafted');
  const tabs = (page) => page.locator('.view-tabs-list');
  const tab = (page, name) => tabs(page).getByRole('tab', { name, exact: true });

  const ada = await signedIn('ada@example.com');
  const grace = await signedIn('grace@example.com');
  await shown(ada, 'shop-1 shop-2 shop-3', 'Ada’s board as it is');

  const dropdown = grace.locator('.dropdown[role="dialog"]');
  /** Holds the board to the label ui from its Filter (`viewtune.tsx`), or, where it is, takes that filter away by its chip's ×. */
  const holdToUi = async () => {
    const chip = grace.locator('.view-chip[data-chip="labels"]');
    if (await chip.count()) {
      await chip.locator('.view-chip-out').click();
      await chip.waitFor({ state: 'detached' });
      return;
    }
    await grace.locator('.view-tools').getByRole('button', { name: 'Filter', exact: true }).click();
    await dropdown.locator('.tune-pick-box').fill('Labels');
    await grace.keyboard.press('Enter');
    await dropdown.locator('.tune-thing', { hasText: /^ui$/ }).locator('input').check();
    await grace.keyboard.press('Escape');
    await dropdown.waitFor({ state: 'detached' });
  };

  // ── A change taken back is no change: the bar goes with it ───────────
  await holdToUi();
  await bar(grace).waitFor();
  await holdToUi();
  await bar(grace).waitFor({ state: 'detached' });
  await shown(grace, 'shop-1 shop-2 shop-3', 'Grace’s board with the filter taken back');
  // And laid out as a table and as a board again, in the Tools panel, it is the board everybody sees.
  await grace.locator('.view .split > .view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true }).click();
  const laying = grace.locator('.table-with > .table-tools');
  await laying.locator('.table-detail[data-line="layout"]').click();
  await laying.getByRole('radio', { name: 'Table', exact: true }).click();
  await grace.locator('table.grid tbody tr[data-row]').first().waitFor();
  await bar(grace).waitFor();
  await laying.getByRole('radio', { name: 'Board', exact: true }).click();
  await grace.locator('.board .card[data-card="shop-3"]').waitFor();
  await bar(grace).waitFor({ state: 'detached' });
  expect('the board on the columns it went by, after a table', (await grace.locator('.board .column[data-column="backlog"]').count()) === 1);
  await laying.getByRole('button', { name: 'Close the tools panel' }).click();
  await laying.waitFor({ state: 'detached' });

  // ── Grace holds the board to ui: hers alone, said so ───────────────────
  await holdToUi();
  await shown(grace, 'shop-1 shop-3', 'Grace’s board held to ui');
  await bar(grace).waitFor();
  expect(`the bar to say only she sees it, got ${await bar(grace).innerText()}`, (await bar(grace).innerText()).includes('Only you see these changes'));
  expect('Reset and Save for everyone in the bar', (await bar(grace).getByRole('button', { name: 'Reset', exact: true }).count()) === 1 && (await bar(grace).getByRole('button', { name: 'Save for everyone', exact: true }).count()) === 1);
  await grace.screenshot({ path: `${out}/privateviews-1-hers.png` });
  // Ada's board shows every card, with no bar, read again too.
  await ada.reload();
  await ada.locator('.board .card[data-card="shop-2"]').waitFor();
  await shown(ada, 'shop-1 shop-2 shop-3', 'Ada’s board while Grace’s change is hers');
  expect('no bar on Ada’s board', (await bar(ada).count()) === 0);
  // Grace in another browser has it there too: it is kept with her account.
  const elsewhere = await signedIn('grace@example.com');
  await shown(elsewhere, 'shop-1 shop-3', 'Grace’s board in another browser');
  await bar(elsewhere).waitFor();
  await elsewhere.context().close();

  // ── Saved for everyone, Ada's board holds to ui too ─────────────────────
  await bar(grace).getByRole('button', { name: 'Save for everyone', exact: true }).click();
  await bar(grace).waitFor({ state: 'detached' });
  await shown(ada, 'shop-1 shop-3', 'Ada’s board once Grace saved for everyone');
  expect('no bar on Ada’s board after the save', (await bar(ada).count()) === 0);
  await ada.screenshot({ path: `${out}/privateviews-2-saved.png` });

  // ── A view Grace makes is hers alone, with a lock, until she shares it ──
  await grace.getByRole('button', { name: 'Add a view' }).click();
  await grace.getByRole('menuitem', { name: /^Table/ }).click();
  await grace.locator('table.grid tbody tr[data-row]').first().waitFor();
  const theirs = tabs(grace).locator('.view-tab[aria-selected="true"]');
  const name = (await theirs.innerText()).trim();
  expect(`a lock in the tab of the view she made (${name})`, (await theirs.locator('.view-tab-lock').count()) === 1);
  await ada.reload();
  await ada.locator('.board .card[data-card="shop-3"]').waitFor();
  expect(`no tab of Grace’s view for Ada, got ${(await tabs(ada).locator('.view-tab').allInnerTexts()).join()}`, (await tab(ada, name).count()) === 0);
  await theirs.click({ button: 'right' });
  const lines = grace.getByRole('menu');
  await lines.waitFor();
  const said = await lines.innerText();
  expect(`the menu to say who sees it, once, got ${said}`, said.includes('only you see this view') && said.toLowerCase().includes('whoever runs this machine'));
  await grace.screenshot({ path: `${out}/privateviews-3-menu.png` });
  await lines.getByRole('menuitem', { name: 'Share with everyone', exact: true }).click();
  await theirs.locator('.view-tab-lock').waitFor({ state: 'detached' });
  await tab(ada, name).waitFor();
  expect('no lock in the tab Ada now has', (await tab(ada, name).locator('.view-tab-lock').count()) === 0);
  await ada.screenshot({ path: `${out}/privateviews-4-shared.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
