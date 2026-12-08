// A linked series as a small chart in a row's drawer (card 886:
// `shownchart.ts`, `views/shownchart.tsx`, `views/namedhere.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/namedchart.mjs [out-dir]
//
// Shop keeps Builds and Samples, each sample naming its build (`build`) and
// saying how many seconds into it it was taken (At), CPU % and Memory MB.
// Build 1 has twelve samples. From the Build column's menu of Samples, Show
// on Builds is switched on, and under Shown as, A chart: first guessed as
// lines along At up CPU and Memory. Held here, by what the page shows and by
// the boxes:
//
//   - Build 1's form in the drawer has Samples drawn as a chart under its
//     label, the form's whole width: a panel for CPU and one for Memory,
//     each its own y axis, every sample a point, the earliest leftmost;
//   - a point pointed at says its sample, and pressed opens the sample's row
//     in the drawer; a sample added from the terminal comes in as a point;
//   - from the menu, Points, and Memory left out: one panel of points, said
//     to the daemon and kept on the column for everybody; A list puts the
//     chips back;
//   - at a phone's width the chart inside the drawer, nothing over anything
//     or sideways.
//
// The environment variables are those of walkthrough.mjs. Run it with
// `SCHEME=light` too.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `namedchart-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const TABLES = blueprint({
  name: 'builds',
  description: 'Builds, and samples of what each used as it ran.',
  holds: ['projects', 'records'],
  steps: [
    { key: 'builds', do: 'collection.ensure', with: { name: 'builds', fields: { title: { type: 'text', required: true }, seconds: { type: 'number' } } } },
    {
      key: 'samples',
      do: 'collection.ensure',
      with: { name: 'samples', fields: { title: { type: 'text', required: true }, build: { type: 'record', of: 'builds' }, at: { type: 'number' }, cpu: { type: 'number' }, memory: { type: 'number' } } },
    },
  ],
});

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
  await loaded(cli, home, TABLES);
  await cli('apply', 'builds', '--project', 'shop');
  const added = async (...fields) => JSON.parse((await cli('record', 'add', 'shop', ...fields, '--json')).stdout).id;
  const build = await added('builds', 'title=Build 1', 'seconds=60');
  await added('builds', 'title=Build 2', 'seconds=45');
  // Twelve samples, five seconds apart, made out of order so that the chart orders them by At.
  const SAMPLES = Array.from({ length: 12 }, (_, nth) => ({ at: ((nth * 7) % 12) * 5, cpu: 20 + ((nth * 37) % 70), memory: 300 + nth * 40 }));
  for (const [nth, one] of SAMPLES.entries()) await added('samples', `title=Sample ${nth + 1}`, `build=${build}`, `at=${one.at}`, `cpu=${one.cpu}`, `memory=${one.memory}`);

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
  const until = (page, test, arg, what) => page.waitForFunction(test, arg, { timeout: 15000 }).catch(() => expect(what, false));
  const signedIn = async (to, how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const laid = async (page, within, what) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const menu = async (page) => {
    await page.locator('table.grid thead th[data-column="build"] .grid-head').click();
    await page.locator('.headmenu').waitFor();
    return page.locator('.headmenu');
  };
  const columnOf = async () => {
    const table = JSON.parse((await cli('table', 'column', 'shop', 'samples', 'build', '--json')).stdout);
    return table.shown_chart ?? null;
  };
  const opened = async (page, title) => {
    await page.goto(`${url}/shop/builds`);
    const row = page.locator('table.grid tbody tr', { hasText: title }).first();
    await row.waitFor();
    await row.hover();
    await row.locator('.grid-open').click();
    return drawerAtRest(page);
  };

  // ── Shown as a chart, from the Build column's menu of Samples ──────────
  const desk = await signedIn(`${url}/shop/samples`, { viewport: { width: 1280, height: 900 } });
  await desk.locator('table.grid tbody tr').nth(11).waitFor();
  let head = await menu(desk);
  expect('no Shown as before the relation is shown on Builds', (await head.getByRole('menuitem', { name: /^Shown as/ }).count()) === 0);
  await head.getByRole('menuitemcheckbox', { name: 'Show on Builds' }).click();
  await head.getByRole('menuitem', { name: /^Shown as/ }).waitFor();
  expect(`Shown as saying List at first, got ${await head.getByRole('menuitem', { name: /^Shown as/ }).innerText()}`, (await head.getByRole('menuitem', { name: /^Shown as/ }).innerText()).includes('List'));
  await head.getByRole('menuitem', { name: /^Shown as/ }).click();
  await head.getByRole('menuitemradio', { name: 'A chart' }).click();
  await until(desk, () => document.querySelector('.headmenu [role="menuitemradio"][aria-checked="true"]')?.textContent?.trim() === 'A chart' && document.querySelectorAll('.headmenu [role="menuitemcheckbox"][aria-checked="true"]').length === 2, null, 'A chart chosen, two columns up');
  const ticked = await head.locator('[aria-checked="true"]').allInnerTexts();
  expect(`first guessed as lines along At up CPU and Memory, got ${ticked.join(', ')}`, ticked.map((one) => one.trim()).join(',') === 'A chart,Lines,At,Cpu,Memory');
  expect(`kept on the column, got ${JSON.stringify(await columnOf())}`, JSON.stringify(await columnOf()) === JSON.stringify({ kind: 'lines', x: 'at', y: ['cpu', 'memory'] }));
  await desk.screenshot({ path: `${out}/namedchart-1-menu-${scheme}.png` });
  await desk.keyboard.press('Escape');
  await desk.locator('.headmenu').waitFor({ state: 'detached' });

  // ── Build 1's form: its samples as a chart, a panel for each number ────
  let drawer = await opened(desk, 'Build 1');
  // Among its properties (card 1131), the chart the properties' whole width under its name.
  const shown = drawer.locator('.row-props [data-named="samples:build"]');
  await shown.locator('.named-chart').waitFor();
  expect('the line called Samples', (await shown.locator('dt').innerText()).trim() === 'Samples');
  expect('no title over the chart, whose marks alone say anything', (await shown.evaluate((one) => [...one.querySelectorAll('.named-chart, .named-chart *')].concat(one).filter((each) => each.hasAttribute('title')).length)) === 0);
  const titles = await shown.locator('.chart-panel-title').allInnerTexts();
  expect(`a panel for CPU and one for Memory, got ${titles.join(' | ')}`, titles.join(' | ') === 'Cpu | Memory');
  await until(desk, () => [...document.querySelectorAll('.drawer [data-named="samples:build"] .chart-panel')].every((panel) => panel.querySelectorAll('.chart-mark').length === 12), null, 'a point for each of the twelve samples in each panel');
  const room = await shown.evaluate((one) => {
    const form = one.closest('.topic-details-list').getBoundingClientRect();
    const chart = one.querySelector('.named-chart').getBoundingClientRect();
    const name = one.querySelector('dt').getBoundingClientRect();
    return { form: [form.left, form.right], chart: [chart.left, chart.right, chart.top], name: name.bottom };
  });
  expect(`the chart under its label, the form's whole width, got ${JSON.stringify(room)}`, room.chart[2] >= room.name - 1 && Math.abs(room.chart[0] - room.form[0]) <= 2 && room.chart[1] <= room.form[1] + 1 && room.chart[1] - room.chart[0] >= (room.form[1] - room.form[0]) * 0.9);
  // The earliest leftmost: Sample 1, at 0 seconds.
  const points = await shown.locator('.chart-panel').first().locator('.chart-mark').evaluateAll((all) => all.map((one) => { const box = one.getBoundingClientRect(); return { x: box.left + box.width / 2, y: box.top + box.height / 2 }; }));
  const leftmost = points.reduce((a, b) => (b.x < a.x ? b : a));
  await desk.mouse.move(leftmost.x + 2, leftmost.y);
  const tip = shown.locator('.chart-tip');
  await tip.waitFor();
  const said = (await tip.innerText()).replace(/\s+/g, ' ');
  expect(`the leftmost point Sample 1, at 0, got ${said}`, said.startsWith('Sample 1') && /At 0\b/.test(said));
  await desk.screenshot({ path: `${out}/namedchart-2-drawer-${scheme}.png` });
  // A sample added from the terminal comes in as a point.
  await added('samples', 'title=Sample 13', `build=${build}`, 'at=60', 'cpu=95', 'memory=820');
  await until(desk, () => [...document.querySelectorAll('.drawer [data-named="samples:build"] .chart-panel')].every((panel) => panel.querySelectorAll('.chart-mark').length === 13), null, 'Sample 13 coming in as a point');
  // A point pressed opens its sample: the leftmost again, where the axes drawn anew put it.
  const again = (await shown.locator('.chart-panel').first().locator('.chart-mark').evaluateAll((all) => all.map((one) => { const box = one.getBoundingClientRect(); return { x: box.left + box.width / 2, y: box.top + box.height / 2 }; }))).reduce((a, b) => (b.x < a.x ? b : a));
  await desk.mouse.click(again.x, again.y);
  await drawerAtRest(desk).locator('.drawer-head h2').filter({ hasText: /^Sample 1$/ }).waitFor();

  // ── Points, Memory left out; then a list again ─────────────────────────
  await desk.goto(`${url}/shop/samples`);
  await desk.locator('table.grid tbody tr').nth(12).waitFor();
  head = await menu(desk);
  await head.getByRole('menuitem', { name: /^Shown as/ }).click();
  await head.getByRole('menuitemradio', { name: 'Points' }).click();
  await until(desk, () => document.querySelector('.headmenu [role="menuitemradio"][aria-checked="true"]:not(:first-of-type)') !== null && [...document.querySelectorAll('.headmenu [aria-checked="true"]')].some((one) => one.textContent.trim() === 'Points'), null, 'Points chosen');
  await head.getByRole('menuitemcheckbox', { name: 'Memory' }).click();
  await until(desk, () => document.querySelector('.headmenu [role="menuitemcheckbox"][aria-checked="true"]')?.textContent.trim() === 'Cpu' && document.querySelectorAll('.headmenu [role="menuitemcheckbox"][aria-checked="true"]').length === 1, null, 'Memory left out');
  expect(`kept on the column, got ${JSON.stringify(await columnOf())}`, JSON.stringify(await columnOf()) === JSON.stringify({ kind: 'scatter', x: 'at', y: ['cpu'] }));
  await desk.keyboard.press('Escape');
  drawer = await opened(desk, 'Build 1');
  await drawer.locator('[data-named="samples:build"] .named-chart[data-kind="scatter"]').waitFor();
  expect('one panel, Cpu', (await drawer.locator('[data-named="samples:build"] .chart-panel-title').allInnerTexts()).join() === 'Cpu');
  await desk.screenshot({ path: `${out}/namedchart-3-points-${scheme}.png` });

  // ── At a phone's width ─────────────────────────────────────────────────
  const phone = await signedIn(`${url}/shop/builds`, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const row = phone.locator('table.grid tbody tr', { hasText: 'Build 1' }).first();
  await row.waitFor();
  await row.locator('.grid-open').tap();
  const small = drawerAtRest(phone).locator('[data-named="samples:build"] .named-chart .chart-plot svg');
  await small.waitFor();
  const fits = await small.evaluate((one) => ({ right: one.getBoundingClientRect().right, width: window.innerWidth }));
  expect(`the chart inside the screen on a phone, got ${JSON.stringify(fits)}`, fits.right <= fits.width + 0.5);
  await laid(phone, '.drawer', "in Build 1's form on a phone");
  await phone.screenshot({ path: `${out}/namedchart-4-phone-${scheme}.png` });

  // A list again: the chips back where the chart was.
  await desk.goto(`${url}/shop/samples`);
  await desk.locator('table.grid tbody tr').nth(12).waitFor();
  head = await menu(desk);
  await head.getByRole('menuitem', { name: /^Shown as/ }).click();
  await head.getByRole('menuitemradio', { name: 'A list' }).click();
  await until(desk, () => document.querySelector('.headmenu [role="menuitemradio"][aria-checked="true"]')?.textContent.trim() === 'A list', null, 'A list chosen');
  expect('nothing kept of the chart', (await columnOf()) === null);
  await desk.keyboard.press('Escape');
  drawer = await opened(desk, 'Build 1');
  await drawer.locator('[data-named="samples:build"] .relation-link').nth(12).waitFor();
  expect('no chart where the list is', (await drawer.locator('.named-chart').count()) === 0);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/namedchart-failed-${nth}.png` }).catch(() => undefined);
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
console.log(`a linked series drawn as a small chart in a row's drawer, chosen from its column's menu; pictures are in ${out}`);
