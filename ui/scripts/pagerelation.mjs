// A relation of pages (`of: '@pages'`, `pagerelation.ts`, `views/pagenamed.tsx`): a record field that names pages.
//
//   DAEMON=../target/debug/factory node scripts/pagerelation.mjs [out-dir]
//
// A blueprint declares a table of questions whose `page` names a page. A question's cell shows the page it names by
// its title with its icon, a link that opens the page; one naming a page since taken away (one whoever looks may not
// read is the same to them) is a hidden page, in the faint tone, its title nowhere. The picker of another question's
// cell offers the pages last changed before anything is typed, finds a page by part of its title, and adds it by
// Enter, as the terminal reads it. Somebody from whom a page is kept (the daemon lists them none of it) sees it as
// a hidden page, its title nowhere on the table. A column somebody added is changed to name pages in its Change
// type, Pages offered first. Then at a phone's width the cells and the picker lie inside the window. The
// environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a relation of pages (card 751), declared by a blueprint: a question's cell naming a page by its title with its
// icon, its words opening the page; one naming a page since taken away a hidden page in the faint tone, its title
// nowhere and no way to open it; another question's picker offering the pages last changed, finding one by part of
// its title, added by Enter as the terminal reads it; a column somebody added changed to name pages in its Change
// type, Pages offered first; somebody from whom a page is kept (the daemon made to list none of it) seeing it as a
// hidden page, its title nowhere on the table; at a phone's width the picker inside the window.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
// A check run several at once is given folders of its own.
const own = `pagerelation-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'quiz-tables',
  description: 'Questions, each from a page.',
  holds: ['projects'],
  steps: [{ key: 'quiz', do: 'collection.ensure', with: { name: 'quiz', fields: { title: { type: 'text', required: true }, page: { type: 'record', of: '@pages' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Learn');
  await loaded(cli, home, TABLES);
  await cli('apply', 'quiz-tables', '--project', 'learn');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const send = (method, path, body) =>
    fetch(`${url}/api${path}`, { method, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body) }).then(async (answer) => {
      if (!answer.ok) throw new Error(`${method} ${path} answered ${answer.status}: ${await answer.text()}`);
      return answer.json();
    });
  const made = async (title) => (await send('POST', '/pages', { title, body: `About ${title}.` })).id;
  const caching = await made('Caching');
  const eviction = await made('Cache eviction');
  const old = await made('Old notes');
  await cli('page', 'icon', caching, '📘');
  const add = async (fields) => (await send('POST', '/collections/learn/quiz/records', { fields })).id;
  await add({ title: 'What is a hit?', page: caching });
  const second = await add({ title: 'When does it go?' });
  await add({ title: 'Stale', page: old });
  await add({ title: 'Nothing yet' });
  await send('DELETE', `/records/${old}`);
  await send('POST', '/collections/learn/quiz/fields', { label: 'Notes', kind: 'text' });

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
  /** A page signed in; `kept` names a page the daemon is made to list none of, as for somebody it is kept from. */
  const opened = async (context, kept = null, touch = false) => {
    const page = await context.newPage();
    lastPage = page;
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (kept) {
      await page.route('**/api/pages', async (route) => {
        const answer = await route.fetch();
        const read = await answer.json();
        await route.fulfill({ response: answer, json: { ...read, pages: read.pages.filter((one) => one.id !== kept) } });
      });
    }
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
  const show = async (page) => {
    await page.goto(`${url}/learn/quiz`);
    await page.getByRole('heading', { name: 'Quiz', level: 1 }).waitFor();
    await page.locator('table.grid tbody tr[data-row]').first().waitFor();
  };
  const line = (page, title) => page.locator('table.grid tbody tr[data-row]', { hasText: title });
  const named = (page, title) => line(page, title).locator('.cell-names');
  const picker = (page, title = 'When does it go?') => line(page, title).locator('.link-pick');
  const box = (page) => picker(page).getByRole('combobox', { name: 'Page', exact: true });
  const options = (page, title) => picker(page, title).getByRole('listbox', { name: 'Page options', exact: true }).getByRole('option');
  const offered = async (page) => (await options(page).locator('.page-named-words').allInnerTexts()).map((one) => one.trim());
  const kept = async () => JSON.parse((await cli('record', 'show', second, '--json')).stdout).data.page;

  // ---- a page named, by its title and its icon, a link to it; one taken away, hidden ----------------------------
  const desk = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  let page = await opened(desk);
  await show(page);
  await named(page, 'What is a hit?').locator('.page-named', { hasText: 'Caching' }).waitFor();
  const icon = await named(page, 'What is a hit?').locator('.page-icon').getAttribute('data-icon');
  expect(`the page's icon before its title, got ${icon}`, icon === '📘');
  await named(page, 'Stale').locator('.page-named.hidden', { hasText: 'Hidden page' }).waitFor();
  expect('the title of a page taken away nowhere on the table', !(await page.locator('table.grid').innerText()).includes('Old notes'));
  expect('no way to open a hidden page', (await line(page, 'Stale').locator('.grid-open-named').count()) === 0);
  await page.screenshot({ path: `${out}/pagerelation-1-named.png`, animations: 'disabled' });
  // Its words open the page.
  await line(page, 'What is a hit?').locator('.cell-linked').click();
  await page.locator('.topic-post', { hasText: 'About Caching.' }).first().waitFor();

  // ---- picked by part of its title -------------------------------------------------------------------------------
  await show(page);
  await line(page, 'When does it go?').getByRole('button', { name: /^Page of/ }).click();
  await box(page).waitFor();
  await picker(page).locator('.link-pick-hint', { hasText: 'Recently edited' }).waitFor();
  await options(page).first().waitFor();
  const recent = await offered(page);
  expect(`the pages last changed offered, none taken away, got ${recent}`, recent.length === 2 && recent.includes('Caching') && recent.includes('Cache eviction'));
  await box(page).fill('evic');
  await picker(page).locator('.link-pick-hint', { hasText: 'Found' }).waitFor();
  await options(page).filter({ hasText: 'Cache eviction' }).first().waitFor();
  expect(`only the page whose title holds it, got ${await offered(page)}`, (await offered(page)).join() === 'Cache eviction');
  await page.screenshot({ path: `${out}/pagerelation-2-found.png`, animations: 'disabled' });
  await page.keyboard.press('Enter');
  await named(page, 'When does it go?').locator('.page-named', { hasText: 'Cache eviction' }).waitFor();
  expect(`the question to name the page, got ${await kept()}`, (await kept()) === eviction);

  // ---- a column changed to name pages ----------------------------------------------------------------------------
  const head = page.locator('table.grid thead th[data-column]', { has: page.locator('.grid-head .truncate', { hasText: /^Notes$/ }) }).locator('.grid-head');
  await head.click();
  const menu = page.locator('.headmenu:not(.colform)');
  await menu.waitFor();
  await menu.getByRole('menuitem', { name: /^Change type/ }).click();
  await menu.getByRole('menuitemradio', { name: 'Relation', exact: true }).click();
  const of = menu.getByRole('combobox', { name: 'The table whose rows it names' });
  const choices = (await of.locator('option').allInnerTexts()).map((one) => one.trim());
  expect(`Pages offered first among what a relation names, got ${choices}`, choices[1] === 'Pages' && choices.includes('quiz'));
  await of.selectOption('@pages');
  await menu.getByRole('button', { name: 'Change type', exact: true }).click();
  await menu.waitFor({ state: 'detached' });
  const notes = (await send('GET', '/collections?project=learn')).collections.find((one) => one.name === 'quiz').fields.find((one) => one.name === 'notes');
  expect(`the column to name pages, got ${JSON.stringify(notes)}`, notes.kind === 'record' && notes.of[0] === '@pages');
  await page.close();

  // ---- somebody from whom a page is kept ----------------------------------------------------------------------------
  page = await opened(desk, caching);
  await show(page);
  await named(page, 'What is a hit?').locator('.page-named.hidden', { hasText: 'Hidden page' }).waitFor();
  await named(page, 'When does it go?').locator('.page-named', { hasText: 'Cache eviction' }).waitFor();
  expect('the title of a page kept from them nowhere on the table', !(await page.locator('table.grid').innerText()).includes('Caching'));
  await page.screenshot({ path: `${out}/pagerelation-3-kept.png`, animations: 'disabled' });
  await page.close();

  // ---- at a phone's width ------------------------------------------------------------------------------------------
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: scheme });
  page = await opened(phone, null, true);
  await show(page);
  await named(page, 'What is a hit?').locator('.page-named', { hasText: 'Caching' }).waitFor();
  // A question that names no page yet: the words of one that does are a link, and a tap on them opens the page.
  await line(page, 'Nothing yet').getByRole('button', { name: /^Page of/ }).scrollIntoViewIfNeeded();
  await line(page, 'Nothing yet').getByRole('button', { name: /^Page of/ }).tap();
  await options(page, 'Nothing yet').first().waitFor();
  const at = await picker(page, 'Nothing yet')
    .locator('.link-pick-menu')
    .evaluate((panel) => {
      const box = panel.getBoundingClientRect();
      return { left: box.left, right: box.right, width: box.width, window: window.innerWidth };
    });
  expect(`the picker inside a phone's window, got ${JSON.stringify(at)}`, at.left >= -0.5 && at.right <= at.window + 0.5 && at.width >= 200);
  await page.screenshot({ path: `${out}/pagerelation-4-phone.png`, animations: 'disabled' });
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failure = err;
  await lastPage?.screenshot({ path: `${out}/pagerelation-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log('pagerelation: a page named by its title and icon, opened from its cell; one taken away or kept from whoever looks a hidden page; picked by part of its title; a column changed to name pages; on a phone');
