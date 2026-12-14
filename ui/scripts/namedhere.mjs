// What names a row, shown on it (card 851: `namedhere.ts`, `views/namedhere.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/namedhere.mjs [out-dir]
//
// Shop's library has Week 49, a document; its table Days has a Week (a document of the library) and a Month (a row of
// Months), and Monday and Tuesday name Week 49 and December. Nothing names anything on either until it is turned on.
// From the Week column's menu, Show on Docs is switched on, and Show on Months from Month's: Week 49's Details then has
// Days among its properties, after Public and Tags and before the page's settings, a chip each for Monday and Tuesday; a day
// moved to Week 49 from the terminal comes in as it is, and a chip pressed opens its row. December's form has Days, its
// chips the same. In Week 49's text, `/linked` offers Linked entries: Days by Week, which put in is a small table of
// its days, a row added from the terminal coming in; Columns there shows Mood, written into the block's text and kept
// in the file. At a phone's width nothing lies over anything else or scrolls sideways. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, propsOf } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `namedhere-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const WEEK = '# Week 49\n\nA quiet week.\n';
const TABLES = blueprint({
  name: 'days',
  description: 'Months, and days that name a week (a document of the library) and a month.',
  holds: ['projects', 'records'],
  steps: [
    { key: 'months', do: 'collection.ensure', with: { name: 'months', fields: { title: { type: 'text', required: true } } } },
    { key: 'days', do: 'collection.ensure', with: { name: 'days', fields: { title: { type: 'text', required: true }, mood: { type: 'text' }, week: { type: 'record', of: 'docs' }, month: { type: 'record', of: 'months' } } } },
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
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'week-49.md'), WEEK);
  await writeFile(join(docs, 'week-48.md'), '# Week 48\n\nBusy.\n');
  await cli('apply', 'std/docs', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'days', '--project', 'shop');
  const added = async (...fields) => JSON.parse((await cli('record', 'add', 'shop', ...fields, '--json')).stdout).id;
  const december = await added('months', 'title=December');
  const week = 'shop-docs:week-49';
  await added('days', 'title=Monday', 'mood=calm', `week=${week}`, `month=${december}`);
  const tuesday = await added('days', 'title=Tuesday', 'mood=busy', `week=${week}`, `month=${december}`);
  const sunday = await added('days', 'title=Sunday', 'mood=slow', 'week=shop-docs:week-48');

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
  const until = async (page, test, arg, what) => {
    await page.waitForFunction(test, arg, { timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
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
  /** Switches Show on … on from the menu of `column` of Days. */
  const showOn = async (page, column, there) => {
    await page.locator('table.grid thead th[data-column]', { has: page.locator('.grid-head .truncate', { hasText: new RegExp(`^${column}$`) }) }).locator('.grid-head').click();
    const line = page.locator('.headmenu').getByRole('menuitemcheckbox', { name: `Show on ${there}` });
    expect(`Show on ${there} offered, not yet on`, (await line.getAttribute('aria-checked')) === 'false');
    await line.click();
    await page.keyboard.press('Escape');
    await page.locator('.headmenu').waitFor({ state: 'detached' });
  };

  // ── Turned on from the columns' menus ──────────────────────────────────
  const desk = await signedIn(`${url}/shop/days`, { viewport: { width: 1280, height: 860 } });
  await desk.locator('table.grid tbody tr').nth(2).waitFor();
  await showOn(desk, 'Week', 'Docs');
  await showOn(desk, 'Month', 'Months');
  await desk.locator('table.grid thead th[data-column="week"] .grid-head').click();
  await until(desk, () => document.querySelector('.headmenu .headmenu-shown-on')?.getAttribute('aria-checked') === 'true', null, 'Show on Docs on once switched');
  await desk.screenshot({ path: `${out}/namedhere-1-menu-${scheme}.png` });
  await desk.keyboard.press('Escape');

  // ── A week's Details: its days among its properties ────────────────────
  await desk.goto(`${url}/shop/repo/docs/week-49.md`);
  await desk.locator('.topic-post p', { hasText: 'A quiet week.' }).waitFor();
  const list = await propsOf(desk);
  const days = list.locator('> [data-named="days:week"]');
  await until(desk, () => [...document.querySelectorAll('.drawer [data-named="days:week"] .relation-link')].map((one) => one.textContent.trim()).join(',') === 'Monday,Tuesday', null, 'Monday and Tuesday on Week 49');
  const labels = await list.locator('dt').allInnerTexts();
  // In the order the library declares its fields, and a column added after them after them (card 1057).
  // The page's own group begins with its Web page switch, then its Template (card 1221).
  expect(`Days among the properties, after Public and before the page's Web page and Template, got ${labels}`, labels.indexOf('Days') === labels.indexOf('Public') + 1 && labels.indexOf('Web page') === labels.indexOf('Days') + 1 && labels.indexOf('Template') === labels.indexOf('Web page') + 1);
  const columns = await list.locator('dt').evaluateAll((all) => all.map((dt) => [dt.getBoundingClientRect().left, dt.nextElementSibling.getBoundingClientRect().left]));
  expect(`Days at the list's columns, ${JSON.stringify(columns)}`, columns.every(([left, value]) => Math.abs(left - columns[0][0]) <= 0.5 && Math.abs(value - columns[0][1]) <= 0.5));
  // A day moved to the week from the terminal comes in as it is.
  await cli('record', 'set', sunday, `week=${week}`);
  await until(desk, () => [...document.querySelectorAll('.drawer [data-named="days:week"] .relation-link')].map((one) => one.textContent.trim()).join(',') === 'Monday,Tuesday,Sunday', null, 'Sunday coming in as it is moved');
  await desk.screenshot({ path: `${out}/namedhere-2-details-${scheme}.png` });
  // A chip opens its row.
  await days.getByRole('button', { name: 'Open Tuesday' }).click();
  // Its form, which says its id under its fields.
  await drawerAtRest(desk).locator('.form p.faint', { hasText: tuesday }).waitFor().catch(async () => {
    throw new Error(`expected Tuesday's row opened, got ${await drawerAtRest(desk).innerText().catch(() => 'no drawer')}`);
  });

  // ── A month's form: its days ───────────────────────────────────────────
  await desk.goto(`${url}/shop/months`);
  await desk.locator('table.grid tbody tr').first().waitFor();
  const decemberRow = desk.locator('table.grid tbody tr', { hasText: 'December' }).first();
  await decemberRow.hover();
  await decemberRow.locator('.grid-open').click();
  // Among its properties (card 1131).
  const named = drawerAtRest(desk).locator('.row-props [data-named="days:month"]');
  await until(desk, () => [...document.querySelectorAll('.drawer .row-props [data-named="days:month"] .relation-link')].map((one) => one.textContent.trim()).join(',') === 'Monday,Tuesday', null, "December's form saying its days");
  expect('the line called Days', (await named.locator('dt').innerText()).trim() === 'Days');
  await desk.screenshot({ path: `${out}/namedhere-3-form-${scheme}.png` });

  // ── Linked entries in the week's text ──────────────────────────────────
  await desk.goto(`${url}/shop/repo/docs/week-49.md`);
  const words = desk.locator('.topic-post .ProseMirror p', { hasText: 'A quiet week.' });
  await words.click();
  await desk.keyboard.press('End');
  await desk.keyboard.press('Enter');
  await desk.keyboard.type('/linked');
  const offer = desk.locator('.block-menu button', { hasText: 'Linked entries: Days by Week' });
  await offer.waitFor();
  await desk.keyboard.press('Enter');
  const block = desk.locator('.topic-post .linked[data-table="days"]');
  await until(desk, () => [...document.querySelectorAll('.topic-post .linked .linked-open')].map((one) => one.textContent.trim()).join(',') === 'Monday,Tuesday,Sunday', null, 'the block listing the week\'s days');
  // A day added from the terminal comes in.
  await added('days', 'title=Wednesday', 'mood=fine', `week=${week}`);
  await until(desk, () => [...document.querySelectorAll('.topic-post .linked .linked-open')].map((one) => one.textContent.trim()).join(',') === 'Monday,Tuesday,Sunday,Wednesday', null, 'Wednesday coming in');
  // Columns: Mood shown, written into the block's text and kept in the file.
  await block.locator('.linked-columns').click();
  // Chosen, the block's text is written, and it is drawn anew with Columns still open.
  await block.locator('.linked-choice', { hasText: 'Mood' }).locator('input').click();
  await until(desk, () => document.querySelectorAll('.topic-post .linked th[data-column="mood"]').length === 1, null, 'Mood shown');
  expect('the moods in their column', (await block.locator('td[data-column="mood"]').allInnerTexts()).join(',') === 'calm,busy,slow,fine');
  expect('Columns still open, Mood ticked', await block.locator('.linked-choice', { hasText: 'Mood' }).locator('input').isChecked());
  const file = join(docs, 'week-49.md');
  // Saved, as the head's mark stands for it (`data-said`: the words are gone, card 844).
  await desk.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved' && document.querySelector('.topic-post .linked th[data-column="mood"]') !== null, null, { timeout: 30000 }).catch(async () => {
    throw new Error(`expected the head's mark to stand for Saved, got ${await desk.locator('.topic-top .topic-saved').getAttribute('data-said').catch(() => null)}`);
  });
  const kept = await readFile(file, 'utf8');
  expect(`the block kept in the file, got ${JSON.stringify(kept)}`, kept.includes('```linked\ntable: days\nby: week\nshow: mood\n```'));
  await laid(desk, '.topic-page', 'on the week');
  await block.scrollIntoViewIfNeeded();
  await desk.screenshot({ path: `${out}/namedhere-4-linked-${scheme}.png` });

  // ── At a phone's width ─────────────────────────────────────────────────
  const phone = await signedIn(`${url}/shop/repo/docs/week-49.md`, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await phone.locator('.topic-post .linked .linked-open').nth(3).waitFor();
  await laid(phone, '.topic-page', 'with the block on a phone');
  await phone.locator('.topic-top .topic-drawer-open').tap();
  await phone.locator('.drawer [data-named="days:week"] .relation-link').nth(3).waitFor();
  await laid(phone, '.drawer', "in the week's Details on a phone");
  await phone.screenshot({ path: `${out}/namedhere-5-phone-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/namedhere-failed-${nth}.png` }).catch(() => undefined);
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
