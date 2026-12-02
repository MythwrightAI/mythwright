// A table studied as flashcards (`src/views/study.tsx`, over `src/study.ts`;
// `std/spaced` gives a row graded its next day).
//
//   DAEMON=../target/debug/factory node scripts/study.mjs [out-dir]
//
// Maths has a table of cards made as a person makes one (`std/table`, then
// its columns: an answer, a page, a day it is due, an interval, an ease
// and a grade of again, hard, good or easy), three cards of one page and
// one of another. Held here, by what the page shows and by the boxes:
//
//   - a view laid out as Study, added from the views' `+`, its Layout in
//     the Tools panel, held to one page by its Filter's dropdown (Page is
//     tests), says no schedule is applied to the table and
//     offers to apply it; applied, it says so no more;
//   - it counts `3 due · 0 done`, and asks each card by its title; Space
//     shows its answer, drawn as Markdown; 3, 4 and 2 grade the three good,
//     easy and hard, each leaving the cards due as the count says;
//   - with none left it says nothing is due, and the day the next is;
//   - the table's own view shows each card with the day it is next due
//     and no grade, as the schedule wrote them;
//   - nothing of it lies over anything else or past the window, at 1280
//     wide and at a phone's, where a card is shown and graded by touch.
//
// The environment variables are those of walkthrough.mjs, with `LOOK`
// (`looked.ts`) to hold it at a look of a theme's.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { closeTools, openLayout } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
// A check run several at once is given a folder of its own, and keeps its factory there.
const data = join(out, 'study-data');
const home = join(out, 'study-home');
const looked = process.env.LOOK ? '-looked' : '';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** The cards of the page studied, each with its question and answer. */
const CARDS = [
  ['What is a p-value?', 'The chance of data **at least as extreme**, if the null is true.'],
  ['What is a type I error?', 'A false alarm:\n\n- the null is true\n- and it is rejected'],
  ['What is power?', 'One minus *beta*.'],
];

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Maths');
  await cli('apply', 'std/table', '--project', 'maths', '--key', 'table-flashcards', '--param', 'name=flashcards');
  for (const [label, kind] of [['Answer', 'text'], ['Page', 'text'], ['Due', 'date'], ['Interval', 'number'], ['Ease', 'number']]) {
    await cli('api', 'POST', '/api/collections/maths/flashcards/fields', '--body', JSON.stringify({ label, kind }));
  }
  await cli('api', 'POST', '/api/collections/maths/flashcards/fields', '--body', JSON.stringify({ label: 'Grade', kind: 'choice', of: ['again', 'hard', 'good', 'easy'] }));
  const ids = [];
  for (const [question, answer] of CARDS) {
    const said = (await cli('record', 'add', 'maths', 'flashcards', `title=${question}`, `answer=${answer}`, 'page=tests')).stdout;
    ids.push(said.split(/\s+/).find((word) => word.startsWith('maths-flashcards-')));
  }
  await cli('record', 'add', 'maths', 'flashcards', 'title=What is a warp?', 'answer=32 threads', 'page=gpus');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const crowdedAt = async (page, where, within = 'body') => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing ${where} over anything else or past the window: ${wrong.join('; ')}`, wrong.length === 0);
  };

  /** A page that is signed in. */
  const opened = async (context, touch = false) => {
    const page = await context.newPage();
    lastPage = page;
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      const signIn = page.getByRole('button', { name: 'Sign in', exact: true }).last();
      await (touch ? signIn.tap() : signIn.click());
    }
    await page.locator('.panes').waitFor();
    return page;
  };
  /** Shows the cards' table, from the side panel. */
  const show = async (page, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    if (touch) await press(page.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(resources);
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Maths', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Maths', exact: true });
    if (await twist.count()) await press(twist);
    await press(nav.locator('[data-project="maths"]').getByRole('button', { name: 'Flashcards', exact: true }).first());
    await page.getByRole('heading', { name: 'Maths flashcards', level: 1 }).waitFor();
  };
  const count = (page) => page.locator('.study-count');
  const counts = async (page, said) => {
    await page.locator('.study-count', { hasText: new RegExp(`^${said}$`) }).waitFor().catch(async () => {
      throw new Error(`expected the study to count ${said}, it says ${await count(page).innerText()}`);
    });
  };
  const notice = (page) => page.locator('.study-note', { hasText: 'No schedule is applied' });

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await opened(context);
  await show(page);
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();

  // A view laid out as Study, beside the table's own.
  await page.getByRole('button', { name: 'Add a view', exact: true }).click();
  await page.getByRole('menuitem', { name: /^Study/ }).click();
  await page.locator('.study').waitFor();
  expect('the new view looked at, called Study', (await page.getByRole('tab', { name: 'Study', exact: true }).getAttribute('aria-selected')) === 'true');
  // Its Layout, in the Tools panel, says what answers a card.
  const panel = await openLayout(page);
  expect('the panel to say what answers a card: its answer', (await panel.getByLabel('Answer', { exact: true }).inputValue()) === 'answer');
  await closeTools(page);
  // Held to one page, from its Filter (`viewtune.tsx`): a text column's condition, Page is tests. What the view is
  // filtered to is what it asks.
  const dropdown = page.locator('.dropdown[role="dialog"]');
  await page.locator('.view .view-filter-open').first().click();
  await dropdown.locator('.tune-pick-box').fill('Page');
  await page.keyboard.press('Enter');
  await dropdown.locator('select.tune-is').selectOption('is');
  await dropdown.locator('input.tune-value').fill('tests');
  await page.keyboard.press('Enter');
  await page.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });
  await page.locator('.view-chip[data-chip="page"]').waitFor();
  await counts(page, '3 due · 0 done');
  await notice(page).waitFor();
  await page.screenshot({ path: `${out}/study-1-unscheduled${looked}.png` });

  // Applied from the study, it says so no more.
  await notice(page).getByRole('button', { name: 'Apply the schedule' }).click();
  await notice(page).waitFor({ state: 'detached' });
  await crowdedAt(page, 'of the study');

  // Each card asked by its title, answered by Space, graded by a key.
  const asked = [];
  for (const [nth, key] of [['3', '3'], ['2', '4'], ['1', '2']]) {
    const question = (await page.locator('.study-question').innerText()).trim();
    asked.push(question);
    expect(`no answer before it is asked for, of ${question}`, (await page.locator('.study-answer').count()) === 0);
    await page.keyboard.press('Space');
    await page.locator('.study-answer').waitFor();
    const answer = CARDS.find(([one]) => one === question)?.[1] ?? '';
    if (answer.includes('**')) expect('the answer drawn as Markdown', (await page.locator('.study-answer strong').count()) === 1);
    if (answer.includes('- ')) expect('the answer drawn as Markdown, a list', (await page.locator('.study-answer [role="listitem"]').count()) === 2);
    if (nth === '3') {
      await crowdedAt(page, 'of a card answered');
      await page.screenshot({ path: `${out}/study-2-answered${looked}.png` });
    }
    await page.keyboard.press(key);
    await counts(page, `${Number(nth) - 1} due · ${4 - Number(nth)} done`);
  }
  expect(`each card asked once: ${asked.join(' / ')}`, new Set(asked).size === 3 && asked.every((one) => CARDS.some(([question]) => question === one)));
  // The warp is of another page, and is not asked.
  expect('the warp not asked', !asked.includes('What is a warp?'));

  // Nothing is due, and it says when the next is, once the schedule has written their days.
  const empty = page.locator('.study-empty', { hasText: /^Nothing due\. Next on \d{1,2} [A-Z][a-z]{2}( \d{4})?\.$/ });
  await empty.waitFor();
  await crowdedAt(page, 'of the study with nothing due');
  await page.screenshot({ path: `${out}/study-3-nothing-due${looked}.png` });

  // The table's own view: each card with its next day, and no grade.
  await page.getByRole('tab', { name: 'All', exact: true }).click();
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  for (const id of ids) {
    const row = JSON.parse((await cli('record', 'show', id, '--json')).stdout);
    expect(`${id} given a day and no grade: ${JSON.stringify(row.data)}`, typeof row.data.due === 'string' && !row.data.grade);
    const written = await page.evaluate((day) => {
      const [year, month, date] = day.split('-').map(Number);
      return new Date(year, month - 1, date).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' });
    }, row.data.due);
    await page.locator(`table.grid tbody tr[data-row="${id}"]`, { hasText: written }).waitFor();
  }
  await page.screenshot({ path: `${out}/study-4-table${looked}.png` });
  await context.close();

  // On a phone, a card shown and graded by touch: the warp, of the other page, studied in a view held to it.
  await cli('record', 'add', 'maths', 'flashcards', 'title=What is a kernel launch?', 'answer=A grid of blocks of threads, started from the host.', 'page=gpus');
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const touched = await opened(phone, true);
  await show(touched, true);
  await touched.getByRole('tab', { name: 'Study', exact: true }).tap();
  // Held to the other page by its chip, which opens the filter's editor: Page is gpus.
  await touched.locator('.view-chip[data-chip="page"] .view-chip-said').tap();
  const editor = touched.locator('.dropdown[role="dialog"]');
  await editor.locator('input.tune-value').fill('gpus');
  await editor.locator('input.tune-value').press('Enter');
  await touched.keyboard.press('Escape');
  await editor.waitFor({ state: 'detached' });
  await counts(touched, '2 due · 0 done');
  await touched.getByRole('button', { name: /^Show answer/ }).tap();
  await touched.locator('.study-answer').waitFor();
  await crowdedAt(touched, 'of a card answered on a phone');
  await touched.screenshot({ path: `${out}/study-5-phone${looked}.png` });
  await touched.getByRole('button', { name: /^Good/ }).tap();
  await counts(touched, '1 due · 1 done');
  await phone.close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/study-failed${looked}.png` }).catch(() => {});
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
