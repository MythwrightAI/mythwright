// A project's team, seen and changed in the client (card 1050).
//
//   DAEMON=../target/debug/factory node scripts/teamrow.mjs [out-dir]
//
// Shop is made with its fleet, whose team (`agents`) has an architect and a
// worker, each one agent, on the built-in assistant. On Ada's page:
//
// - The side panel lists Shop's team as Team, beside its other tables,
//   though it sits beside the board; pressed, it opens as any table does,
//   with a row for the architect and one for the worker.
// - On the Members page's Agents tab, Shop's band begins with its team's
//   rows, architect × 1 and worker × 1; the worker's count is changed in
//   place to 2, which the daemon keeps, and a second worker comes up; and a
//   row's name opens its form.
// - Removing shop-worker-1 says it cannot be removed as things stand, in the
//   daemon's sentence as it was, with a button beside it, Open the worker
//   row, which opens that row's form, where its count is set or the row
//   taken away.
// - `mw agent remove` says the row's address too.
//
// Each at 1280 wide and on a phone 390 wide, nothing of the band's team or the
// dialog over anything else or past the window, with a picture of each. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { askRemoval } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'teamrow-data');
const home = join(out, 'teamrow-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], {
  cwd: repo,
  env: as(home),
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
/** Asks `check` until it holds, for as long as a page is given: what the daemon does after a change is not at once. */
const until = async (what, check) => {
  for (let tries = 0; tries < 200; tries++) {
    if (await check()) return;
    await new Promise((done) => setTimeout(done, 100));
  }
  throw new Error(`expected ${what}`);
};
let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop');
  await until('the fleet to bring its worker up', async () => /shop-worker-1/.test((await cli('agent', 'list')).stdout));

  // ---- mw agent remove names the row's address ---------------------------------------
  const refused = await cli('agent', 'remove', 'shop-worker-1').then(
    () => null,
    (err) => String(err.stderr ?? err.message),
  );
  expect(`mw agent remove to be refused naming the row's address, got ${refused}`, refused !== null && /What keeps it up is `record:shop\/agents\/[^`]+`/.test(refused));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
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
    return page;
  };
  /** Shop's line in the side panel called `name`, the side panel shown and unfolded. */
  const sideLine = async (page, name) => {
    const expand = page.getByRole('button', { name: 'Expand the side panel', exact: true });
    // On a phone the side panel is folded away until it is asked for.
    if (touching(page)) {
      await page.locator('.rail').or(expand).filter({ visible: true }).first().waitFor();
      if (!(await page.locator('.rail').isVisible())) await press(page, expand);
    }
    await page.locator('.rail').waitFor();
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(page, resources);
    await resourcesOf(page).waitFor();
    await unfoldAll(page);
    return resourcesOf(page)
      .locator('[data-project="shop"] > .tree .nav-item')
      .filter({ has: page.locator('.truncate', { hasText: new RegExp(`^${name}$`) }) });
  };
  /** On a phone: the side panel, which has the screen while it is open, folded away and at rest. */
  const folded = async (page) => {
    const panel = page.locator('.shell > .sidebar');
    if ((await panel.count()) > 0) await press(page, page.getByRole('button', { name: 'Collapse the side panel', exact: true }).first());
    await panel.waitFor({ state: 'detached' });
    await sideSettled(page);
  };
  /** Shop's band on the Members page's Agents tab. */
  const band = (page) => page.locator('.agents-of[data-of="shop"]');
  const teamRow = (page, title) => band(page).locator('.team-row').filter({ has: page.locator('.team-row-open', { hasText: new RegExp(`^${title}$`) }) });

  for (const [width, how] of [
    [1280, { viewport: { width: 1280, height: 860 } }],
    [390, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }],
  ]) {
    const page = await signedIn(how);
    const tap = how.isMobile ? 'tap' : 'click';

    // ---- the side panel lists the team as Team, and it opens as a table ---------------
    const team = await sideLine(page, 'Team');
    await team.waitFor();
    await page.screenshot({ path: `${out}/teamrow-1-side-${width}.png` });
    await press(page, team);
    if (how.isMobile) await folded(page);
    // Its tab, called Team, showing a row for each of the team's.
    await page.locator('.tabs .tab', { hasText: 'Team' }).first().waitFor();
    for (const title of ['architect', 'worker']) await page.getByRole('row').filter({ hasText: title }).first().waitFor();
    await page.screenshot({ path: `${out}/teamrow-2-table-${width}.png` });

    // ---- Members, Agents: the band begins with its team's rows ------------------------
    await agentsPage(page, out, tap);
    // On a phone the side panel is folded away again once the page is reached.
    if (how.isMobile) await folded(page);
    await teamRow(page, 'architect').waitFor();
    await teamRow(page, 'worker').waitFor();
    const first = await band(page).locator('.team-rows').boundingBox();
    const line = await band(page).locator('.agent-line').first().boundingBox();
    expect(`the team's rows to come before the band's agents at ${width}`, first && line && first.y + first.height <= line.y + 1);
    const crowded = await pageCrowded(page, '.agents-of[data-of="shop"] .team-rows');
    expect(`nothing of the team's rows over anything else or past the window at ${width}: ${crowded.join('; ')}`, crowded.length === 0);
    await page.screenshot({ path: `${out}/teamrow-3-members-${width}.png` });
    if (width === 1280) {
      // The count changed in place: the daemon keeps it, and a second worker comes up.
      const count = teamRow(page, 'worker').getByRole('spinbutton', { name: 'How many worker agents' });
      expect(`the worker's count to say 1, got ${await count.inputValue()}`, (await count.inputValue()) === '1');
      await count.fill('2');
      await count.press('Enter');
      await until('the daemon to keep the worker row at 2', async () => /shop-worker-2/.test((await cli('agent', 'list')).stdout));
      await band(page).locator('.agent-line[data-agent="shop-worker-2"]').waitFor();
      await count.fill('1');
      await count.press('Enter');
      // A row's name opens its form.
      await press(page, teamRow(page, 'architect').locator('.team-row-open'));
      const drawer = drawerAtRest(page);
      await drawer.getByText('architect').first().waitFor();
      await page.keyboard.press('Escape');
    }

    // ---- the dialog: the sentence as it was, and a button to the row -------------------
    const dialog = await askRemoval(page, 'shop-worker-1', tap);
    await dialog.getByText('It cannot be removed as things stand.').waitFor();
    const why = await dialog.locator('.take-away-why').innerText();
    expect(`the daemon's sentence as it was, got "${why}"`, why.includes("in the agents table of the project shop, lower the row's count or take the row away") && !why.includes('What keeps it up'));
    const open = dialog.getByRole('button', { name: 'Open the worker row', exact: true });
    await open.waitFor();
    const askedCrowded = await pageCrowded(page, '[role="dialog"]');
    expect(`nothing of the dialog over anything else or past the window at ${width}: ${askedCrowded.join('; ')}`, askedCrowded.length === 0);
    await page.screenshot({ path: `${out}/teamrow-4-dialog-${width}.png` });
    await press(page, open);
    await dialog.waitFor({ state: 'detached' });
    // Its form, where its count is set or the row taken away.
    const drawer = drawerAtRest(page);
    await drawer.getByText('worker').first().waitFor();
    await drawer.getByText(/count/i).first().waitFor();
    await page.screenshot({ path: `${out}/teamrow-5-row-${width}.png` });
    await page.context().close();
  }
  expect(`no errors on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log('teamrow: the team listed as Team, its rows at the head of its band, and the dialog that opens the row');
} catch (err) {
  failed = err;
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
