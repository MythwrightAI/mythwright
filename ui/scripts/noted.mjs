// What a process's row says beside its status on Activity's Processes, in
// a column of its own (`noteOf` in `ui/src/noted.ts`, a row of
// `processrows.ts` drawn by the one table view in `views/processes.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/noted.mjs [out-dir]
//
// A watcher stands, hearing what is said in a channel, and keeps nothing
// across a restart: the daemon started again, it is over, and its row says
// so, a warning on a process that was stopped and did not fail. Beside it
// a blueprint whose one step fails, which says why, a failure. With
// neither, no column is drawn. Each note is one line inside its cell, its
// cell red only for the failure and amber for the other (the view's own
// colours), and the status stands alone in its cell; a row with nothing
// to say has its cell empty. Its Details… opens the process's details in
// the drawer with the whole sentence wrapped, and opens no tab. Nothing
// lies over anything else and the page never scrolls sideways at three
// widths and a phone's, where the table scrolls in its own place. The
// environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

/** Turns the side panel to a view on the rail, unless it is showing already: Resources with what it has read unfolded, as everything there starts folded (`folded.mjs`). */
async function side(page, name) {
  // The rail's: the Resources panel has lines called Channels and Settings too.
  const button = page.locator('.rail').getByRole('button', { name, exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  if (name === 'Resources') await unfoldAll(page);
}

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'noted-data');
const home = join(out, 'noted-home');

// A watcher that stands, hearing what is said in a channel, and keeps nothing across a restart.
const WATCHER = blueprint({
  name: 'watcher',
  description: 'Says that something was said, and keeps nothing across a restart.',
  keeps_nothing: true,
  on: { said: { hears: { on: 'channel.message' }, steps: [{ key: 'go', do: 'emit', with: { topic: 'shop.heard' } }] } },
});
const WORKER = blueprint({ name: 'worker', steps: [{ key: 'note', do: 'emit', with: { topic: 'shop.worked' } }] });
const BROKEN = blueprint({ name: 'broken', description: 'Fails at its one step.', holds: ['shell'], steps: [{ key: 'build', do: 'shell', with: { cmd: ['sh', '-c', 'exit 3'] } }] });

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
/** A daemon on the check's data, ended with the check however it ends. */
const started = async () => {
  const one = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
    cwd: repo,
    env,
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  endsWithThis(one);
  return { one, url: await saysWhere(one) };
};
let { one: daemon, url } = await started();
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'general');
  for (const text of [WATCHER, WORKER, BROKEN]) await loaded(cli, home, text);
  await cli('apply', 'watcher', '--project', 'shop');
  await cli('apply', 'worker', '--project', 'shop');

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
  /** A page signed in at the daemon's address as it is now, on Activity. */
  const opened = async () => {
    const one = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    one.on('pageerror', (err) => problems.push(err.message));
    await one.goto(url);
    await one.getByLabel('Email').fill('ada@example.com');
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await one.locator('.rail').waitFor();
    await side(one, 'Resources');
    await one.locator('.nav').getByText('Activity', { exact: true }).click();
    await one.getByRole('heading', { name: 'Activity', level: 1 }).waitFor();
    return one;
  };
  let page = await opened();
  // Activity's Processes, one table (`views/processes.tsx`): a row is called by what it runs, without its version.
  const table = () => page.locator('.processes-body table.grid');
  const row = (name) => table().locator('tbody tr[data-row]', { has: page.locator('td.grid-title .cell-words', { hasText: new RegExp(`^${name}$`) }) }).first();
  /** The cell of `row` under the column of `column`, found by the columns' heads as they stand now. */
  const cellOf = async (line, column) => {
    const heads = await table().locator('thead tr').last().locator('th').evaluateAll((all) => all.map((one) => one.getAttribute('data-column')));
    const at = heads.indexOf(column);
    if (at < 0) throw new Error(`expected a column ${column}, got ${heads.join(', ')}`);
    return line.locator(`td:nth-child(${at + 1})`);
  };
  const noteHead = () => table().locator('thead th[data-column="note"]');

  // ---- with nothing to say, there is no column for it
  await (await cellOf(row('watcher'), 'status')).locator('.tag', { hasText: 'active' }).waitFor();
  expect('no column for notes while no row has one', (await noteHead().count()) === 0);

  // ---- a blueprint that fails; and the daemon started again, where the watcher, which keeps nothing across a restart, is over and says so
  await cli('apply', 'broken', '--project', 'shop').catch(() => {});
  await page.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  ({ one: daemon, url } = await started());
  page = await opened();
  await page.locator('.view-head .pills').getByRole('tab', { name: 'All', exact: true }).click();
  await noteHead().waitFor({ timeout: 20_000 });
  const warning = await cellOf(row('watcher'), 'note');
  const failure = await cellOf(row('broken'), 'note');
  await warning.locator('.cell-words', { hasText: 'keeps nothing across a restart' }).waitFor({ timeout: 20_000 });
  expect(`the failure to say why, got "${(await failure.innerText()).trim()}"`, (await failure.innerText()).trim().length > 0);
  expect('the column to be headed Note', (await noteHead().innerText()).trim().toLowerCase().includes('note'));
  expect('the watcher to be stopped, not failed', (await (await cellOf(row('watcher'), 'status')).innerText()).trim() === 'stopped');
  // Each in its colour, by the view's own colours (`NOTE_COLOURS`): red for the failure alone, amber for what it was stopped with.
  const tints = { warning: await warning.getAttribute('class'), failure: await failure.getAttribute('class') };
  expect(`the failure red and the warning amber, got ${JSON.stringify(tints)}`, /\btint-red\b/.test(tints.failure ?? '') && /\btint-amber\b/.test(tints.warning ?? '') && !/\btint-red\b/.test(tints.warning ?? ''));
  // The status stands alone in its cell, and a row with nothing to say has its cell empty.
  const statusCell = await cellOf(row('watcher'), 'status');
  expect(`the status cell to hold its word alone, got "${(await statusCell.innerText()).trim()}"`, (await statusCell.innerText()).trim() === 'stopped');
  expect('a row with nothing to say to have its note cell empty', (await (await cellOf(row('worker'), 'note')).innerText()).trim() === '');

  // ---- by the boxes: one line, inside its cell, nothing over anything else, and the page never scrolled sideways
  const boxes = async (where) => {
    const got = await warning.evaluate((cell) => {
      const text = cell.querySelector('.cell-words');
      const box = cell.getBoundingClientRect();
      const [at, line] = [text.getBoundingClientRect(), parseFloat(getComputedStyle(text).lineHeight) || 20];
      return {
        lines: Math.round(at.height / line),
        inside: at.left >= box.left - 0.5 && Math.min(at.right, box.right) <= box.right + 0.5,
        sideways: document.documentElement.scrollWidth - window.innerWidth,
      };
    });
    expect(`the note on one line, inside its cell and nothing scrolling sideways ${where}: ${JSON.stringify(got)}`, got.lines === 1 && got.inside && got.sideways <= 0);
    const crowded = await pageCrowded(page, '.view:not([hidden])');
    expect(`nothing of Activity over anything else ${where}: ${crowded.join('; ')}`, crowded.length === 0);
  };
  for (const width of [1280, 1000, 820]) {
    await page.setViewportSize({ width, height: 860 });
    await boxes(`at ${width} wide`);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.screenshot({ path: `${out}/noted-0-column.png` });

  // ---- its Details…: the details in the drawer with the whole of it, and no tab opened
  const tabs = await page.locator('.tabs .tab').count();
  await row('watcher').locator('td.grid-button button', { hasText: 'Details' }).click();
  const drawer = drawerAtRest(page);
  await drawer.waitFor();
  const whole = drawer.locator('pre.said-whole');
  await whole.waitFor();
  const wrapped = await whole.evaluate((one) => ({ text: one.textContent, lines: Math.round(one.getBoundingClientRect().height / (parseFloat(getComputedStyle(one).lineHeight) || 18)), sideways: one.scrollWidth - one.clientWidth }));
  expect(`the drawer to say the whole of it, wrapped, got ${JSON.stringify(wrapped)}`, wrapped.text.includes('keeps nothing across a restart') && wrapped.lines > 1 && wrapped.sideways <= 0);
  const colours = await page.evaluate(() => {
    const one = document.createElement('span');
    one.style.color = 'var(--accent)';
    document.body.append(one);
    const got = getComputedStyle(one).color;
    one.remove();
    return got;
  });
  const wholeColour = await whole.evaluate((one) => getComputedStyle(one).color);
  expect(`the whole of a warning in the drawer in the colour of a warning, got ${wholeColour}`, wholeColour === colours);
  expect('pressing Details to open no tab', (await page.locator('.tabs .tab').count()) === tabs);
  await page.screenshot({ path: `${out}/noted-1-drawer.png` });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await page.locator('.drawer-leaving').waitFor({ state: 'detached' });

  // ---- at a phone's width: the table scrolls in its own place, and nothing lies over anything else
  await page.setViewportSize({ width: 390, height: 800 });
  await row('watcher').waitFor();
  const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`the page not to scroll sideways at a phone's width, got ${sideways}px`, sideways <= 0);
  const crowdedPhone = await pageCrowded(page, '.view:not([hidden])');
  expect(`nothing of Activity over anything else at a phone's width: ${crowdedPhone.join('; ')}`, crowdedPhone.length === 0);
  await page.screenshot({ path: `${out}/noted-2-phone.png` });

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
