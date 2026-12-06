// A page's blocks (card 905): its sub-pages as blocks of its body, and a table on it.
//
//   DAEMON=../target/debug/factory node scripts/pageblocks.mjs [out-dir]
//
// A wiki of Ada's workspace, Handbook ("Intro."), with Deploying and Testing made under it; and a project, Shop,
// with a table of customers, Shop's page Customers holding it. Handbook open: the keeper gave each page a block at
// the end of its body, drawn by its title in the article as it is written, and Pages in it lists none of them.
// Deploying renamed from the command line is drawn by its new name, with nothing read again by hand. Testing's block
// chosen by the caret and taken out by Backspace: the bar says Testing is still a page and is listed after the body now; Put it back
// writes it back, and the bar goes; deleted again and the bar closed, Pages in it lists Testing with the note that
// it was taken out of the body by Ada, and its × clears it. Customers draws its table block as the table of Shop's
// customers, with their rows; a key that may not read records reads the page with "A table kept from you" and no name
// of the table. Each drawn with nothing over anything, in the scheme `SCHEME` says (dark unless it says light).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pageblocks-data');
const home = join(out, 'pageblocks-home');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const made = async (...args) => (await cli('page', 'make', ...args)).stdout.match(/@-topics-\d+/)[0];

const CUSTOMERS = blueprint({
  name: 'customers',
  steps: [{ key: 'table', do: 'collection.ensure', with: { project: 'shop', name: 'customers', fields: { title: { type: 'text', required: true }, city: { type: 'text' } } } }],
});

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await loaded(cli, home, CUSTOMERS);
  await cli('apply', 'customers', '--project', 'shop');
  await cli('record', 'add', 'shop', 'customers', 'title=Grace Hopper', 'city=Arlington');
  await cli('record', 'add', 'shop', 'customers', 'title=Ada Lovelace', 'city=London');
  const handbook = await made('Handbook', '--body', 'Intro.');
  const deploying = await made('Deploying', '--under', handbook);
  const testing = await made('Testing', '--under', handbook);
  // The table's row, made by the keeper once the pages' table is there: the block names it, and no table's name.
  const owner = JSON.parse((await cli('key', 'checker', '--json')).stdout).token;
  const asked = (path, token = owner) => fetch(`${url}/api${path}`, { headers: { authorization: `Bearer ${token}` } });
  let row = null;
  for (let tries = 0; tries < 200 && !row; tries += 1) {
    const read = await asked('/collections/shop/customers/page').then((answer) => (answer.ok ? answer.json() : null));
    row = read?.page ?? null;
  }
  if (!row) throw new Error('expected the table of customers to be given a row');
  const customers = await made('Customers', '--body', `\`\`\`table\npage: ${row}\nlayout: table\n\`\`\``);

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
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const crowded = async (what) => {
    const wrong = await pageCrowded(page, '.topic-article');
    expect(`nothing of ${what} over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  };

  // ── Handbook: each sub-page a block of its body, drawn by its title ────────
  await page.goto(`${url}/topic/${encodeURIComponent(handbook)}`);
  const doc = page.locator('.topic-post .writer .ProseMirror');
  const blockOf = (id) => doc.locator(`[data-page-block="${id}"] .page-block`);
  await blockOf(deploying).waitFor();
  await blockOf(testing).waitFor();
  expect('the blocks in the order the pages were made', (await doc.locator('.page-block-title').allInnerTexts()).join(' | ') === 'Deploying | Testing');
  const pagesIn = page.locator('section[aria-label="Pages in it"]');
  expect('Pages in it listing none of the pages with a block', (await pagesIn.locator('.topic-pages-title').count()) === 0);
  await crowded('the article with its blocks');
  await page.screenshot({ path: `${out}/pageblocks-01-blocks-${scheme}.png` });

  // ── Renamed: drawn by its title now ───────────────────────────────────────
  await cli('record', 'set', deploying, 'title=Shipping');
  await blockOf(deploying).locator('.page-block-title', { hasText: 'Shipping' }).waitFor();
  const body = (await cli('page', 'show', handbook)).stdout;
  expect(`the body still as it was written, got ${body}`, body.includes(`[Deploying](topic:${deploying})`));

  // ── Testing's block deleted by hand: the bar ───────────────────────────────
  // The caret taken onto a block from the line above draws it chosen, and Backspace takes it out whole.
  const deleteBlock = async (id) => {
    const blocks = await doc.locator(':scope > *').evaluateAll((all) => all.map((one) => one.dataset.pageBlock ?? null));
    await doc.locator(':scope > p', { hasText: 'Intro.' }).click();
    await page.keyboard.press('End');
    for (let down = 0; down < blocks.indexOf(id); down += 1) await page.keyboard.press('ArrowDown');
    await doc.locator(`[data-page-block="${id}"].chosen`).waitFor();
    await page.keyboard.press('Backspace');
  };
  await deleteBlock(testing);
  const bar = page.locator('.took-out-bar');
  await bar.locator(`[data-took-out="${testing}"]`).waitFor();
  expect('the bar saying Testing is still a page', (await bar.innerText()).includes('Testing is still a page; it is now listed after the body.'));
  await crowded('the bar');
  await page.screenshot({ path: `${out}/pageblocks-02-bar-${scheme}.png` });
  await bar.getByRole('button', { name: 'Put it back', exact: true }).click();
  await blockOf(testing).waitFor();
  await bar.waitFor({ state: 'detached' });

  // ── Deleted again, the bar closed: listed after the body, and its note ─────
  await deleteBlock(testing);
  await bar.waitFor();
  await bar.getByRole('button', { name: 'Close', exact: true }).click();
  await bar.waitFor({ state: 'detached' });
  const note = pagesIn.locator(`[data-unplaced="${testing}"]`);
  await note.waitFor();
  expect(`the note naming who took it out, got ${await note.innerText()}`, (await note.innerText()).includes('taken out of the body by Ada'));
  expect('Testing listed after the body', (await pagesIn.locator('.topic-pages-title').allInnerTexts()).join(' | ') === 'Testing');
  await crowded('Pages in it with its note');
  await page.screenshot({ path: `${out}/pageblocks-03-unplaced-${scheme}.png` });
  await note.getByRole('button', { name: 'Clear this note' }).click();
  await note.waitFor({ state: 'detached' });
  let marked = 'unread';
  for (let tries = 0; tries < 100 && marked !== null; tries += 1) marked = (await asked(`/pages/${encodeURIComponent(testing)}`).then((answer) => answer.json())).page.data.unplaced ?? null;
  expect(`the mark cleared, got ${marked}`, marked === null);

  // ── A table on a page ──────────────────────────────────────────────────────
  await page.goto(`${url}/topic/${encodeURIComponent(customers)}`);
  const table = page.locator('.table-block[data-table-block="customers"]');
  await table.waitFor();
  await table.getByText('Grace Hopper').waitFor();
  await table.getByText('Ada Lovelace').waitFor();
  await crowded('the table block');
  await page.screenshot({ path: `${out}/pageblocks-04-table-${scheme}.png` });

  // ── Kept from a reader who may not read records ───────────────────────────
  const key = JSON.parse((await cli('key', 'boarder', '--scope', 'board:read', '--json')).stdout).token;
  const kept = await asked(`/pages/${encodeURIComponent(row)}/part`, key);
  expect(`a reader who may not read the table told nothing there, got ${kept.status}`, kept.status === 404);
  const said = await kept.text();
  expect(`and nothing of its name, got ${said}`, !said.includes('customers'));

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

