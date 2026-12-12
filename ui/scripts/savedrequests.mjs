// A request of the factory's own API saved from Try, sent under an
// environment, each answer kept, and two answers compared: the Saved
// section of the API page (`views/savedlist.tsx`) and what Try has of a
// saved request (`views/savedtry.tsx`, over `src/saved.ts`).
//
//   DAEMON=../target/debug/factory node scripts/savedrequests.mjs [out-dir]
//
// Shop has a card and the environment `dev`, whose `card` is that card.
// Ada tries `GET /api/records/{id}` with `{{card}}` for its `{id}`:
// not saved and under no environment, it is refused saying to choose
// one. She saves it in Shop, in the folder Cards, called The card, under
// dev; the Saved section lists it there. Sent, the daemon fills `{{card}}`
// and the answer is the card; it is kept, the first of its kept answers.
// The card is moved to Ready from the terminal, and it is sent again: two
// answers kept, the newest first. Both chosen and compared, what changed in
// the body is drawn line by line as a code review draws a change, the
// status line taken out; Side by side draws the two beside each other, and
// among what differs is the card's status. Opened again
// from the Saved section, Try is as it was saved, with both answers.
// Pictures are taken of each. The environment variables are those of
// walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// Try on `GET /api/records/{id}` with `{{card}}` refused under no environment,
// saved in a project into the folder Cards under `dev` and listed in the API
// page's Saved section, sent by the daemon with `{{card}}` filled from `dev`
// and its answer kept, sent again after the card moved, the two kept answers
// compared: what changed in the body line by line as a code review draws a
// change (the status line taken out, the body not also beside it, card 1281),
// then Side by side each with its body (the status among what differs), opened
// again from Saved as it was saved; `mw api answers` lists both.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'savedrequests-data');
const home = join(out, 'savedrequests-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  await cli('board', 'add', 'shop', 'Write a README for the shop');
  await cli('project', 'environment', 'shop', 'dev', 'add');
  await cli('project', 'environment', 'shop', 'dev', 'set', 'card=shop-1');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  lastPage = page;
  page.on('pageerror', (err) => problems.push(err.message));
  const elsewhere = [];
  page.on('request', (request) => {
    if (!request.url().startsWith(url) && !request.url().startsWith('data:') && !request.url().startsWith('about:')) elsewhere.push(request.url());
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });

  // The API page, its Saved section empty for Shop.
  const button = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('API', { exact: true }).click();
  await page.getByRole('heading', { name: 'API', level: 1 }).waitFor();
  const savedList = page.locator('.api-saved');
  await savedList.locator('.api-saved-none').waitFor();
  // The page's gear opens its drawer at Settings, where which project's saved requests it shows is chosen, and Details.
  expect(`the Saved section says whose, got ${await savedList.locator('.api-saved-in').textContent()}`, (await savedList.locator('.api-saved-in').textContent()) === 'in shop');
  // The gear: in the page's top row, or over the drawer while the drawer is open beside it (card 1013).
  const apiGear = page.locator('.api-top').getByRole('button', { name: 'Settings and details', exact: true });
  await apiGear.click();
  const apiDrawer = page.locator('.drawer .api-drawer');
  await apiDrawer.getByText('Saved requests from', { exact: true }).waitFor();
  expect('only Shop offered while it is the one project', (await apiDrawer.locator('select option').count()) === 1);
  await apiDrawer.getByRole('tab', { name: 'Details', exact: true }).click();
  await apiDrawer.getByText('From a terminal', { exact: true }).waitFor();
  await page.screenshot({ path: `${out}/savedrequests-0-api-drawer.png` });
  await apiGear.click();
  await apiDrawer.waitFor({ state: 'detached' });

  // Tried with `{{card}}` for its `{id}`: not saved and under no environment, it says to choose one.
  await page.getByRole('searchbox', { name: 'Find a route' }).fill('GET /api/records/{id}');
  await page.getByRole('button', { name: 'Try GET /api/records/{id}', exact: true }).click();
  const drawer = drawerAtRest(page);
  await drawer.waitFor();
  await drawer.locator('.try-field', { hasText: '{id}' }).locator('input').fill('{{card}}');
  expect('the path keeps the name as it is written', (await drawer.locator('.try-path').innerText()) === '/api/records/{{card}}');
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  await drawer.locator('.try-wrong', { hasText: 'choose one' }).waitFor();

  // Saved in Shop, in Cards, called The card, under dev.
  expect('Shop chosen to save in', (await drawer.getByRole('combobox', { name: 'Project' }).inputValue()) === 'shop');
  await drawer.getByRole('combobox', { name: 'Environment' }).selectOption('dev');
  await drawer.getByLabel('Folder').fill('Cards');
  await drawer.getByLabel('Title').fill('The card');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.getByRole('button', { name: 'Save changes', exact: true }).waitFor();
  await drawer.locator('.try-kept', { hasText: 'Not sent yet' }).waitFor();
  const folder = savedList.locator('.api-folder[data-folder="Cards"]');
  await folder.getByRole('button', { name: 'Open The card', exact: true }).waitFor();
  await page.screenshot({ path: `${out}/savedrequests-1-saved.png` });

  // Sent by the daemon, `{{card}}` filled from dev: the card, and its answer kept.
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  const status = drawer.locator('.try-answer .try-status');
  await status.waitFor();
  expect(`200 OK, got ${await status.innerText()}`, (await status.innerText()) === '200 OK');
  await drawer.getByRole('tab', { name: 'Text', exact: true }).click();
  const text = await drawer.locator('.try-answer .try-text').innerText();
  expect(`the card, filled from dev, got ${text.slice(0, 200)}`, text.includes('"id": "shop-1"') && text.includes('Write a README for the shop'));
  const kept = drawer.locator('.try-kept-line');
  await page.waitForFunction(() => document.querySelectorAll('.drawer[data-rest] .try-kept-line').length === 1);
  expect('kept under dev', (await kept.first().innerText()).includes('under dev'));
  await page.screenshot({ path: `${out}/savedrequests-2-sent.png` });

  // The card moved, and sent again: two kept, the newest first.
  await cli('board', 'move', 'shop-1', 'ready');
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  await page.waitForFunction(() => document.querySelectorAll('.drawer[data-rest] .try-kept-line').length === 2);
  // Both chosen, and compared side by side: among what differs is its status.
  await kept.nth(0).getByRole('checkbox').check();
  await kept.nth(1).getByRole('checkbox').check();
  await drawer.getByRole('button', { name: 'Compare the two chosen', exact: true }).click();
  const comparedOne = drawer.locator('.try-compared');
  await comparedOne.waitFor();
  // What changed in the body first, line by line as a code review draws a change (card 1281): the status taken out.
  const bodyDiff = comparedOne.locator('.line-diff');
  await bodyDiff.waitFor();
  const changedLines = await bodyDiff.locator('.line-diff-line').evaluateAll((all) => all.map((one) => [one.dataset.kind, one.querySelector('.line-diff-text').textContent]));
  expect(`the status line taken out, got ${JSON.stringify(changedLines.filter(([kind]) => kind !== 'same'))}`, changedLines.some(([kind, text]) => kind === 'removed' && text.includes('"status": "backlog"')) && changedLines.some(([kind]) => kind === 'added'));
  expect('the body not twice beside it', (await comparedOne.locator('.try-side-one .json-fold, .try-side-one .try-text').count()) === 0);
  await comparedOne.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/savedrequests-3-changes.png` });
  await comparedOne.locator('.diff-view').getByRole('tab', { name: 'Side by side', exact: true }).click();
  expect('two answers side by side', (await comparedOne.locator('.try-side-one').count()) === 2);
  expect('each with its body', (await comparedOne.locator('.try-side-one .json-fold, .try-side-one .try-text').count()) === 2);
  const boxes = await comparedOne.locator('.try-side-one').evaluateAll((all) => all.map((one) => one.getBoundingClientRect()));
  expect('the two beside each other', Math.abs(boxes[0].top - boxes[1].top) < 2 && boxes[0].right <= boxes[1].left + 1);
  const statusRow = comparedOne.locator('.try-diff tr', { hasText: '$.data.status' });
  await statusRow.waitFor();
  const said = await statusRow.innerText();
  // Moved to Ready, it may be taken at once by the project's worker: its status is no longer backlog.
  expect(`the status changed from backlog, got ${said}`, said.toLowerCase().includes('changed') && said.includes('"backlog"'));
  await comparedOne.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/savedrequests-3-compared.png` });

  // Opened again from the Saved section: as it was saved, with both its answers.
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await folder.getByRole('button', { name: 'Open The card', exact: true }).click();
  await page.waitForFunction(() => document.querySelector('.drawer[data-rest]')?.textContent?.includes('Try The card'));
  expect('its path as saved', (await drawer.locator('.try-path').innerText()) === '/api/records/{{card}}');
  expect('under dev', (await drawer.getByRole('combobox', { name: 'Environment' }).inputValue()) === 'dev');
  await page.waitForFunction(() => document.querySelectorAll('.drawer[data-rest] .try-kept-line').length === 2);
  await page.screenshot({ path: `${out}/savedrequests-4-opened.png` });

  // The terminal sees the same: its answers, kept by the daemon.
  const answers = (await cli('api', 'answers', 'shop', 'The card')).stdout;
  expect(`two answers listed by the command line, got ${answers}`, answers.trim().split('\n').length === 2 && answers.includes('200 OK'));

  expect(`nothing asked of anywhere but the factory, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/savedrequests-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`savedrequests: saved from Try, sent under an environment, kept and compared, pictures in ${out}`);
