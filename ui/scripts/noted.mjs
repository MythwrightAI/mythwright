// What an instance's row says beside its status on Activity, in a column
// of its own (`noteOf` in `ui/src/noted.ts`, drawn by `views/activity.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/noted.mjs [out-dir]
//
// A watcher stands, hearing what is said in a channel, and keeps nothing
// across a restart: the daemon started again, it is over, and its row says
// so, a warning on an instance that was stopped and did not fail. Beside it
// a blueprint whose one step fails, which says why, a failure. With
// neither, no column is drawn. Each note
// is one line cut where its column ends, red only for the failure and the
// other in the colour a warning is drawn in, and the status stands alone
// in its cell; a row with nothing to say has its cell empty. Pressed, a
// note opens the instance's details in the drawer with the whole sentence
// wrapped, and opens no tab. Nothing lies over anything else or scrolls
// sideways at three widths, and at a phone's width the note is under the
// row's name and there is no column. The environment variables are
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
  let instances = page.locator('table.instances');
  // A row is called by what it runs, which may say its version.
  const row = (name) => instances.locator('tbody tr', { has: page.locator('strong', { hasText: new RegExp(`^${name}$`) }) }).first();

  // ---- with nothing to say, there is no column for it
  await row('watcher').locator('.badge.active').waitFor();
  expect('no column for notes while no row has one', (await instances.locator('th', { hasText: /^Note$/i }).count()) === 0);

  // ---- a blueprint that fails; and the daemon started again, where the watcher, which keeps nothing across a restart, is over and says so
  await cli('apply', 'broken', '--project', 'shop').catch(() => {});
  await page.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  ({ one: daemon, url } = await started());
  page = await opened();
  instances = page.locator('table.instances');
  await page.locator('.view-head .pills').getByRole('tab', { name: 'All', exact: true }).click();
  const warning = row('watcher').locator('td.activity-note .activity-said');
  const failure = row('broken').locator('td.activity-note .activity-said');
  await warning.waitFor({ timeout: 20_000 });
  await failure.waitFor({ timeout: 20_000 });
  expect('the column to be headed Note', (await instances.locator('thead th.activity-note').innerText()).trim().toLowerCase() === 'note');
  const said = (await warning.getAttribute('title')) ?? '';
  expect(`the watcher's note to say it keeps nothing across a restart, got "${said}"`, said.includes('keeps nothing across a restart'));
  expect(`the failure to say why, got "${await failure.getAttribute('title')}"`, ((await failure.getAttribute('title')) ?? '').length > 0);
  expect('the watcher to be stopped, not failed', (await row('watcher').locator('.badge.stopped').count()) === 1);
  // Each in its colour: red for the failure alone, and what it was stopped with in the colour a warning is drawn in.
  const colours = await page.evaluate(() => {
    const probe = (look) => {
      const one = document.createElement('span');
      one.style.color = look;
      document.body.append(one);
      const got = getComputedStyle(one).color;
      one.remove();
      return got;
    };
    const of = (selector) => getComputedStyle(document.querySelector(selector)).color;
    return {
      warning: of('table.instances td.activity-note .activity-said.warning'),
      failure: of('table.instances td.activity-note .activity-said.failure'),
      bad: probe('var(--bad)'),
      warned: probe('var(--warn)'),
      text: probe('var(--text)'),
      accent: probe('var(--accent)'),
    };
  });
  expect(`the failure red and the warning in the colour of a warning, got ${JSON.stringify(colours)}`, colours.failure === colours.bad && colours.warning === colours.warned && colours.warning !== colours.bad && colours.warning !== colours.text && colours.warning !== colours.accent);
  // The status stands alone in its cell, and a row with nothing to say has its cell empty.
  const statusCell = row('watcher').locator('td').nth(1);
  expect(`the status cell to hold the badge alone, got "${(await statusCell.innerText()).trim()}"`, (await statusCell.innerText()).trim() === 'stopped' && (await statusCell.locator('.error-text, .activity-said').count()) === 0);
  expect('a row with nothing to say to have its note cell empty', (await row('worker').locator('td.activity-note').innerText()).trim() === '');

  // ---- by the boxes: one line, cut where its column ends, nothing over anything else
  const boxes = async (where) => {
    const got = await warning.evaluate((one) => {
      const text = one.querySelector('.truncate');
      const cell = one.closest('td').getBoundingClientRect();
      const [at, line] = [one.getBoundingClientRect(), parseFloat(getComputedStyle(text).lineHeight) || 20];
      return {
        cut: text.scrollWidth > text.clientWidth + 0.5,
        lines: Math.round(text.getBoundingClientRect().height / line),
        inside: at.left >= cell.left - 0.5 && at.right <= cell.right + 0.5,
        sideways: document.documentElement.scrollWidth - window.innerWidth,
      };
    });
    expect(`the note on one line, cut short, inside its cell and nothing scrolling sideways ${where}: ${JSON.stringify(got)}`, got.cut && got.lines === 1 && got.inside && got.sideways <= 0);
    const crowded = await pageCrowded(page, '.view:not([hidden])');
    expect(`nothing of Activity over anything else ${where}: ${crowded.join('; ')}`, crowded.length === 0);
  };
  for (const width of [1280, 1000, 820]) {
    await page.setViewportSize({ width, height: 860 });
    await boxes(`at ${width} wide`);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.screenshot({ path: `${out}/noted-0-column.png` });

  // ---- pressed, the details in the drawer with the whole of it, and no tab opened
  const tabs = await page.locator('.tabs .tab').count();
  await warning.click();
  const drawer = drawerAtRest(page);
  await drawer.waitFor();
  const whole = drawer.locator('pre.said-whole');
  await whole.waitFor();
  const wrapped = await whole.evaluate((one) => ({ text: one.textContent, lines: Math.round(one.getBoundingClientRect().height / (parseFloat(getComputedStyle(one).lineHeight) || 18)), sideways: one.scrollWidth - one.clientWidth }));
  expect(`the drawer to say the whole of it, wrapped, got ${JSON.stringify(wrapped)}`, wrapped.text.includes('keeps nothing across a restart') && wrapped.lines > 1 && wrapped.sideways <= 0);
  const wholeColour = await whole.evaluate((one) => getComputedStyle(one).color);
  expect(`the whole of a warning in the drawer in the colour of a warning, got ${wholeColour}`, wholeColour === colours.warned);
  expect('pressing the note to open no tab', (await page.locator('.tabs .tab').count()) === tabs);
  await page.screenshot({ path: `${out}/noted-1-drawer.png` });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await page.locator('.drawer-leaving').waitFor({ state: 'detached' });

  // ---- at a phone's width: under the row's name, and no column
  await page.setViewportSize({ width: 390, height: 800 });
  const under = row('watcher').locator('td').first().locator('.activity-said.under');
  await under.waitFor();
  expect('no column for notes at a phone\'s width', !(await instances.locator('thead th.activity-note').isVisible()));
  const phone = await under.evaluate((one) => {
    const at = one.getBoundingClientRect();
    const text = one.querySelector('.truncate');
    return { left: at.left, right: at.right, screen: window.innerWidth, oneLine: text.getBoundingClientRect().height < 2 * (parseFloat(getComputedStyle(text).lineHeight) || 20) };
  });
  expect(`the note under the name inside the window, on one line, got ${JSON.stringify(phone)}`, phone.left >= 0 && phone.oneLine);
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
