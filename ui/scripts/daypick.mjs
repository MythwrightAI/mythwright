// The client's own date picker, in place of the system's date field
// (card 849: `views/daypick.tsx`, `days.ts`).
//
//   DAEMON=../target/debug/factory node scripts/daypick.mjs [out-dir]
//
// Shop's library Days has Thursday, and declares a Day (a date) and a Note
// (text) of each document; its table Markets has a day of each row. In the document's properties (its drawer's Details) the day reads as the note does, at
// its size, weight and colour, with a calendar's mark before it. Pressed, the
// calendar opens under it, whole in the window: six weeks of the month, the
// day chosen lit grey (never the accent) with the keyboard on it. The arrows
// go a day and a week, Page Down a month, Home and End to the week's ends,
// and Enter chooses, kept by the daemon; Escape closes it with nothing
// changed; a day typed in its box and Enter is chosen; Clear leaves it
// empty. In a table, a date cell pressed opens the same calendar, and a day
// pressed is kept; a filter's exact date is chosen from it too, the rows
// held to that day; and an automation's day, what it sets a date to, said
// in its sentence and saved. On a phone the calendar is whole on the screen and a day
// tapped is kept. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { propsOf } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { openPart } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `daypick-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const TABLES = blueprint({
  name: 'shop-days',
  holds: ['projects'],
  steps: [
    { key: 'markets', do: 'collection.ensure', with: { name: 'markets', fields: { title: { type: 'text', required: true }, day: { type: 'date' } } } },
    {
      key: 'days',
      do: 'collection.ensure',
      with: { name: 'days', store: 'documents', at: 'days', fields_kept: 'beside', fields: { title: { type: 'text', required: true }, body: { type: 'text' }, path: { type: 'text' }, day: { type: 'date' }, note: { type: 'text' } } },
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
  const days = join(data, 'projects', 'shop', 'days');
  await mkdir(days, { recursive: true });
  await writeFile(join(days, 'thursday.md'), '# Thursday\n\nWhat happened.\n');
  await loaded(cli, home, TABLES);
  await cli('apply', 'shop-days', '--project', 'shop');
  await cli('record', 'add', 'shop', 'markets', 'title=Market day', 'day=2026-12-10');
  await cli('record', 'set', 'shop-days:thursday', 'day=2026-12-03', 'note=Week 49');
  const dayNow = async () => JSON.parse((await cli('record', 'show', 'shop-days:thursday', '--json')).stdout).data?.day ?? null;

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
  const opened = async (how, to) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme, locale: 'en-US' });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const pop = (page) => page.locator('.popover.day-pop');
  const cell = (page, day) => pop(page).locator(`.day-cell[data-day="${day}"]`);
  const focusedDay = (page) => page.evaluate(() => document.activeElement?.dataset.day ?? null);
  const inWindow = (page) =>
    pop(page).evaluate((one) => {
      const box = one.getBoundingClientRect();
      return box.left >= 0 && box.top >= 0 && box.right <= window.innerWidth && box.bottom <= window.innerHeight;
    });
  const until = async (read, wanted, what) => {
    let got = null;
    for (let asked = 0; asked < 75; asked += 1) {
      got = await read();
      if (got === wanted) return;
      await new Promise((then) => setTimeout(then, 200));
    }
    throw new Error(`expected ${what}, got ${JSON.stringify(got)}`);
  };

  // ── A document's properties: the day reads as the note does ────────────
  const desk = await opened({ viewport: { width: 1280, height: 860 } }, `${url}/shop/repo/days/thursday.md`);
  await desk.locator('.topic-post p', { hasText: 'What happened.' }).waitFor();
  // At the top of Details in its drawer (card 840).
  await propsOf(desk);
  const day = desk.locator('.topic-details-list > [data-prop="day"] .day-pick');
  await day.filter({ hasText: 'Dec 3, 2026' }).waitFor();
  const looks = await desk.evaluate(() => {
    const style = (el) => {
      const said = getComputedStyle(el);
      return { size: said.fontSize, weight: said.fontWeight, colour: said.color };
    };
    const dayWords = document.querySelector('.topic-details-list > [data-prop="day"] .day-pick-said');
    const noteWords = document.querySelector('.topic-details-list > [data-prop="note"] .doc-prop-value');
    return { day: style(dayWords), note: style(noteWords), mark: document.querySelector('.topic-details-list > [data-prop="day"] .day-pick > svg') !== null };
  });
  expect(`the day at the note's size, weight and colour, with a calendar's mark, ${JSON.stringify(looks)}`, looks.mark && JSON.stringify(looks.day) === JSON.stringify(looks.note));

  // ── The calendar: keys as a menu's ─────────────────────────────────────
  await day.click();
  await pop(desk).waitFor();
  expect('the calendar whole in the window', await inWindow(desk));
  expect('six weeks of the month', (await pop(desk).locator('.day-cell').count()) === 42 && (await pop(desk).locator('.day-month-said').innerText()) === 'December 2026');
  expect('the keyboard on the day chosen', (await focusedDay(desk)) === '2026-12-03');
  const lit = await cell(desk, '2026-12-03').evaluate((one) => {
    const probe = document.createElement('span');
    document.body.append(probe);
    probe.style.color = 'var(--accent)';
    const accent = getComputedStyle(probe).color;
    probe.remove();
    return { chosen: one.getAttribute('aria-selected'), ground: getComputedStyle(one).backgroundColor, accent };
  });
  expect(`the day chosen lit grey, never the accent, ${JSON.stringify(lit)}`, lit.chosen === 'true' && lit.ground !== 'rgba(0, 0, 0, 0)' && lit.ground !== lit.accent);
  await desk.screenshot({ path: `${out}/daypick-1-open-${scheme}.png`, clip: await pop(desk).evaluate((one) => {
    const { left, top, width, height } = one.getBoundingClientRect();
    return { x: Math.max(0, left - 220), y: Math.max(0, top - 80), width: width + 240, height: height + 100 };
  }) });
  for (const [key, wanted] of [['ArrowRight', '2026-12-04'], ['ArrowDown', '2026-12-11'], ['ArrowLeft', '2026-12-10'], ['ArrowUp', '2026-12-03'], ['PageDown', '2027-01-03'], ['End', '2027-01-03'], ['Home', '2026-12-28']]) {
    await desk.keyboard.press(key);
    await desk.waitForFunction((wanted) => document.activeElement?.dataset.day === wanted, wanted, { timeout: 5000 }).catch(async () => {
      throw new Error(`expected ${key} to take the keyboard to ${wanted}, got ${await focusedDay(desk)} on ${await desk.evaluate(() => document.activeElement?.outerHTML.slice(0, 120))}; shown ${await pop(desk).locator('.day-month-said').innerText()}, cell there ${await cell(desk, wanted).count()}`);
    });
  }
  expect(`the month shown the one the keyboard is in, got ${await pop(desk).locator('.day-month-said').innerText()}`, (await pop(desk).locator('.day-month-said').innerText()) === 'December 2026');
  await desk.keyboard.press('PageDown');
  await desk.waitForFunction(() => document.activeElement?.dataset.day === '2027-01-28');
  await desk.keyboard.press('Enter');
  await pop(desk).waitFor({ state: 'detached' });
  await day.filter({ hasText: 'Jan 28, 2027' }).waitFor();
  await until(dayNow, '2027-01-28', 'the day chosen by Enter kept');
  expect('the keyboard back on the day', await day.evaluate((one) => one === document.activeElement));

  // Escape: nothing changed.
  await day.click();
  await pop(desk).waitFor();
  await desk.keyboard.press('ArrowRight');
  await desk.keyboard.press('Escape');
  await pop(desk).waitFor({ state: 'detached' });
  expect('Escape changing nothing', (await day.innerText()).includes('Jan 28, 2027') && (await dayNow()) === '2027-01-28');

  // A day typed.
  await day.click();
  await pop(desk).getByLabel('Type a date').fill('Dec 19 2026');
  await pop(desk).getByLabel('Type a date').press('Enter');
  await day.filter({ hasText: 'Dec 19, 2026' }).waitFor();
  await until(dayNow, '2026-12-19', 'the day typed kept');

  // Clear.
  await day.click();
  await pop(desk).getByRole('button', { name: 'Clear', exact: true }).click();
  await day.filter({ hasText: 'Empty' }).waitFor();
  await until(dayNow, null, 'the day cleared');

  // ── A table's date cell ─────────────────────────────────────────────────
  const rail = desk.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfold(desk, 'Shop');
  await resourcesOf(desk).getByRole('button', { name: 'Markets', exact: true }).click();
  const dayCell = desk.locator('.grid tbody tr', { hasText: 'Market day' }).getByRole('button', { name: /^Day of/ });
  await dayCell.filter({ hasText: 'Dec 10, 2026' }).waitFor();
  await dayCell.click();
  await pop(desk).waitFor();
  expect('the calendar of the cell whole in the window', await inWindow(desk));
  await cell(desk, '2026-12-24').click();
  await pop(desk).waitFor({ state: 'detached' });
  await dayCell.filter({ hasText: 'Dec 24, 2026' }).waitFor();
  await desk.screenshot({ path: `${out}/daypick-2-table-${scheme}.png`, clip: { x: 296, y: 60, width: 900, height: 300 } });
  // A filter's exact date, chosen from the same calendar: the rows held to that day.
  await cli('record', 'add', 'shop', 'markets', 'title=Fair day', 'day=2026-12-12');
  await desk.locator('.grid tbody tr', { hasText: 'Fair day' }).waitFor();
  const dropdown = desk.locator('.dropdown[role="dialog"]');
  await desk.locator('.view .view-filter-open').first().click();
  await dropdown.locator('.tune-pick-box').fill('Day');
  await desk.keyboard.press('Enter');
  await dropdown.getByLabel('The day Day is compared to').selectOption('exact');
  await dropdown.getByRole('button', { name: /^The date Day is compared to/ }).click();
  await pop(desk).locator('.day-month-said').filter({ hasText: /\d{4}/ }).waitFor();
  await pop(desk).getByLabel('Type a date').fill('2026-12-12');
  await pop(desk).getByLabel('Type a date').press('Enter');
  // Read once the view drawn is the one held: the day's row there and the other's gone.
  await desk
    .waitForFunction(() => {
      const rows = [...document.querySelectorAll('.grid tbody tr')].map((one) => one.textContent);
      return rows.some((one) => one.includes('Fair day')) && !rows.some((one) => one.includes('Market day'));
    }, null, { timeout: 15000 })
    .catch(async () => {
      throw new Error(`expected the rows held to the day chosen, got ${JSON.stringify(await desk.locator('.grid tbody tr').allInnerTexts())}`);
    });

  // ── An automation's day: what a property is set to, chosen from the same calendar ──
  await desk.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });
  const part = await openPart(desk, 'Automations');
  await part.getByRole('button', { name: 'New automation' }).click();
  const editor = desk.locator('.automation-editor');
  await editor.waitFor();
  await editor.getByLabel('What to do').first().selectOption('set');
  await editor.getByLabel('Property').selectOption('day');
  const setTo = editor.getByRole('button', { name: /^What Day is set to/ });
  await setTo.click();
  await pop(desk).getByLabel('Type a date').fill('2026-12-31');
  await pop(desk).getByLabel('Type a date').press('Enter');
  await setTo.filter({ hasText: 'Dec 31, 2026' }).waitFor();
  const sentence = (await editor.locator('.automation-sentence').innerText()).trim();
  expect(`the automation to say the day it sets, got "${sentence}"`, /set Day to (2026-12-31|Dec 31, 2026)/.test(sentence));
  await editor.getByRole('button', { name: 'Save', exact: true }).click();
  await editor.waitFor({ state: 'detached' });
  await part.locator('[data-automations="1"]').waitFor();

  // ── On a phone ──────────────────────────────────────────────────────────
  const phone = await opened({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, `${url}/shop/repo/days/thursday.md`);
  await phone.locator('.topic-post p', { hasText: 'What happened.' }).waitFor();
  await phone.locator('.topic-top .topic-drawer-open').tap();
  const phoneDay = phone.locator('.topic-details-list > [data-prop="day"] .day-pick');
  await phoneDay.tap();
  await pop(phone).waitFor();
  expect('the calendar whole on the screen', await inWindow(phone));
  // Nothing chosen, the month shown is today's: its 5th is tapped.
  await pop(phone).locator('.day-cell:not(.other)').nth(4).tap();
  await pop(phone).waitFor({ state: 'detached' });
  await until(async () => ((await dayNow()) ?? '').slice(8), '05', 'a day tapped on a phone kept');
  await phone.screenshot({ path: `${out}/daypick-3-phone-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/daypick-failed-${nth}.png` }).catch(() => undefined);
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
