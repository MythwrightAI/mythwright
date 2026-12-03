// A calendar day's entries under its number (card 838): the first stands
// a few pixels further from the day's number than the entries stand from
// each other, the same in every density, and the rest keep their spacing.
//
//   DAEMON=../target/debug/factory node scripts/calendarday.mjs [out-dir]
//
// Shop has a table, Days, with a day of each row; two rows are on the 15th
// of this month and one on today. Laid out as a calendar, each day's number
// stands at its cell's top right, the circle of today's among them, and by
// the boxes the first entry of each of those days is 7 pixels under its
// number (the cell's gap of 3 and 4 more), the second 3 under the first, in
// Compact, Balanced and Roomy alike.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `calendarday-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'shop-days',
  holds: ['projects'],
  steps: [{ key: 'days', do: 'collection.ensure', with: { name: 'days', fields: { title: { type: 'text', required: true }, day: { type: 'date' } } } }],
});

const now = new Date();
const dayOf = (date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
const today = dayOf(now);
// The 15th, or the 16th where today is the 15th, so that the two days are two.
const other = dayOf(new Date(now.getFullYear(), now.getMonth(), now.getDate() === 15 ? 16 : 15));

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await loaded(cli, home, TABLES);
  await cli('apply', 'shop-days', '--project', 'shop');
  await cli('record', 'add', 'shop', 'days', 'title=Thursday', `day=${today}`);
  await cli('record', 'add', 'shop', 'days', 'title=Market', `day=${other}`);
  await cli('record', 'add', 'shop', 'days', 'title=Stocktake', `day=${other}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: scheme });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const rail = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  await rail.waitFor();
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfold(page, 'Shop');
  await resourcesOf(page).getByRole('button', { name: 'Days', exact: true }).click();
  await page.locator('.view-head h1', { hasText: 'Shop days' }).waitFor();

  // ── Laid out as a calendar ─────────────────────────────────────────────
  await page.getByRole('button', { name: 'Add a view', exact: true }).click();
  await page.getByRole('menuitem').filter({ hasText: 'Calendar' }).click();
  const cell = (day) => page.locator(`.cal-day[data-day="${day}"]`);
  await cell(today).locator('.cal-card', { hasText: 'Thursday' }).waitFor();
  await cell(other).locator('.cal-card', { hasText: 'Stocktake' }).waitFor();
  expect("today's number in its circle", await cell(today).evaluate((one) => one.classList.contains('today')));

  /** The gaps in a day's cell by the boxes: the number's foot to the first entry's top, and the first's foot to the second's top. */
  const gaps = (day) =>
    cell(day).evaluate((one) => {
      const number = one.querySelector('.cal-date').getBoundingClientRect();
      const [first, second] = [...one.querySelectorAll('.cal-card')].map((card) => card.getBoundingClientRect());
      return { under: first.top - number.bottom, between: second ? second.top - first.bottom : null, number: number.height, entry: first.height };
    });
  const near = (a, b) => Math.abs(a - b) <= 0.5;
  for (const [density, value] of [
    ['compact', '0.8'],
    ['balanced', '1'],
    ['roomy', '1.25'],
  ]) {
    // The look's one measure, worn as a theme wears it (`looks.ts`).
    await page.evaluate((to) => document.documentElement.style.setProperty('--density', to), value);
    await page.waitForFunction((to) => getComputedStyle(document.documentElement).getPropertyValue('--density').trim() === to, value);
    const [one, two] = [await gaps(today), await gaps(other)];
    const said = `${density}: ${JSON.stringify({ today: one, other: two })}`;
    expect(`the first entry 7 pixels under the day's number, ${said}`, near(one.under, 7) && near(two.under, 7));
    expect(`the second entry 3 pixels under the first, as before, ${said}`, near(two.between, 3));
    if (density === 'balanced') {
      const box = await cell(today).boundingBox();
      await page.screenshot({ path: `${out}/calendarday-${scheme}.png`, clip: { x: box.x - 8, y: box.y - 8, width: box.width + 16, height: box.height + 16 } });
    }
  }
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
