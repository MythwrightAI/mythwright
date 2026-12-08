// Resource types in the client (card 865, G4: `src/views/typeused.tsx`, `src/views/typepage.tsx`, over
// `src/typesof.ts`).
//
//   DAEMON=../target/debug/factory node scripts/types.mjs [out-dir]
//
// Research has a table of trials, declared with a choice and a board of it beside the table view. On Ada's page: its
// Details offer Save as type…, whose dialog has the caret in the name, saved as the type `trials` and its page opened,
// saying its version and its properties. Lab's New… offers Table of a type…, whose dialog says what using it comes to
// before anything is made; used, Lab's table of it opens, and its Details say "Of the type trials", opening the type.
// The type saved again at version 2 from a terminal, with a property more, Lab's table says it is behind, Update shows
// what it comes to, and once updated says nothing. Nothing asks the daemon for an instance of an owner that is a type
// (`/api/processes/type:…`, `/api/instances/type:…`). The dialogs by their boxes at two widths. The environment
// variables are those of walkthrough.mjs; `LOOK` is worn as every check wears it.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { detailLines, detailsPart, openDetails } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'types-data');
const home = join(out, 'types-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const TABLES = blueprint({
  name: 'research-tables',
  holds: ['projects'],
  steps: [
    {
      key: 'trials',
      do: 'collection.ensure',
      with: {
        name: 'trials',
        fields: { title: { type: 'text', required: true }, stage: { type: 'choice', of: ['planned', 'running', 'done'] } },
        views: { all: { kind: 'table' }, stages: { kind: 'board', by: 'stage' } },
      },
    },
  ],
});
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Research');
  await cli('project', 'create', '--bare', 'Lab');
  await loaded(cli, home, TABLES);
  await cli('apply', 'research-tables', '--project', 'research');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  // Every request for an instance by an owner that is a type: none is ever made.
  const asked = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const crowded = async (page, what, within) => {
    const wrong = (await Promise.all(within.map((one) => pageCrowded(page, one)))).flat();
    expect(`${what}: nothing over anything else or past its sides, got ${wrong.join('; ')}`, wrong.length === 0);
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  page.on('request', (request) => {
    const path = decodeURIComponent(new URL(request.url()).pathname);
    if (/^\/api\/(processes|instances)\/type:/.test(path)) asked.push(path);
  });
  await page.goto(`${url}/research/trials`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.sametab-trail', { hasText: /Research\s*›\s*Trials/ }).waitFor();
  const dialog = page.locator('.modal');

  // ── Save as type, from the table's Details ───────────────────────────────
  const list = await openDetails(page);
  const lines = await detailLines(page);
  expect(`the Details to offer Save as type…, got ${lines.join(' | ')}`, lines.includes('Save as type…'));
  expect('a table of no type to say no type', !lines.some((one) => one.startsWith('Of the type')));
  await list.locator('.table-detail', { has: page.locator('.truncate', { hasText: /^Save as type…$/ }) }).click();
  await dialog.waitFor();
  await page.waitForFunction(() => document.activeElement?.matches('.modal input'));
  expect('the name to be the table’s', (await dialog.getByLabel('Type name').inputValue()) === 'trials');
  await dialog.getByLabel('What it is').fill('A thing tried, and what came of it');
  await crowded(page, 'the dialog that saves a type', ['.modal']);
  await page.screenshot({ path: `${out}/types-a-save.png` });
  await dialog.getByRole('button', { name: 'Save', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  const typePage = page.locator('.type-page');
  await typePage.locator('h1', { hasText: 'trials' }).waitFor();
  const said = await typePage.textContent();
  expect(`the type's page to say its version and properties, got ${said}`, said.includes('version 1') && said.includes('title') && said.includes('stage') && said.includes('A thing tried'));
  expect(`its address to be the resource's, got ${page.url()}`, new URL(page.url()).pathname === '/resource/type:trials');
  await page.screenshot({ path: `${out}/types-b-page.png` });

  // ── New… in Lab: a table of the type ────────────────────────────────────
  await unfoldAll(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await resourcesOf(page).waitFor();
  const more = resourcesOf(page).getByRole('button', { name: 'More for Lab', exact: true });
  await more.click();
  const menu = page.locator('.row-menu:not(.row-beside)');
  await menu.waitFor();
  await menu.getByRole('menuitem', { name: 'New…', exact: true }).click();
  const beside = page.locator('.row-menu.row-beside');
  await beside.waitFor();
  await beside.getByRole('menuitem', { name: 'Table of a type…', exact: true }).click();
  await dialog.waitFor();
  expect('the dialog to say where', (await dialog.locator('h2').textContent()).includes('Use a type in Lab'));
  await dialog.getByLabel('Type').selectOption('trials');
  const plan = dialog.locator('.type-plan');
  await plan.waitFor();
  const planned = await plan.textContent();
  expect(`what using it comes to, said before anything is made, got ${planned}`, planned.includes('Lab is given the table trials, of the type trials version 1.') && planned.includes('Nothing keeps it.'));
  await crowded(page, 'the dialog that uses a type', ['.modal']);
  await page.screenshot({ path: `${out}/types-c-use.png` });
  await dialog.getByRole('button', { name: 'Use it', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  await page.locator('.sametab-trail', { hasText: /Lab\s*›\s*Trials/ }).waitFor();

  // ── Its Details say the type, and open it ───────────────────────────────
  await openDetails(page);
  const typed = await detailLines(page);
  expect(`the Details to say Of the type trials, got ${typed.join(' | ')}`, typed.includes('Of the type trials'));
  const writes = typed.find((one) => one.startsWith('Rows written by'));
  expect(`it to be written by people, got ${writes}`, writes === 'Rows written by People');
  await detailsPart(page).locator('.table-detail', { has: page.locator('.truncate', { hasText: /^Of the type trials$/ }) }).click();
  await typePage.locator('h1', { hasText: 'trials' }).waitFor();
  expect('the type page to list Lab’s table', (await typePage.locator('.type-tables').textContent()).includes('Lab'));

  // ── Behind its type: Update ──────────────────────────────────────────────
  const file = join(home, 'trials.toml');
  await writeFile(
    file,
    (await cli('type', 'show', 'trials')).stdout.replace('version = 1', 'version = 2') + '\n[fields.notes]\ntype = "text"\n',
  );
  await cli('type', 'save', file);
  await typePage.getByText('version 2').first().waitFor();
  await typePage.locator('.type-tables button', { hasText: 'Lab' }).click();
  await page.locator('.sametab-trail', { hasText: /Lab\s*›\s*Trials/ }).waitFor();
  const late = page.locator('.view-head .type-behind');
  await late.waitFor();
  expect(`the head to say it is behind, got ${await late.textContent()}`, (await late.textContent()).includes('at version 1: the type is at 2.'));
  await page.screenshot({ path: `${out}/types-d-behind.png` });
  await late.getByRole('button', { name: 'Update', exact: true }).click();
  await dialog.waitFor();
  const update = await dialog.locator('.type-plan').textContent();
  expect(`Update to say what changes, got ${update}`, update.includes("Lab's table trials goes from version 1 of its type to 2.") && update.includes('Fields added: notes.'));
  await dialog.getByRole('button', { name: 'Update', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  await late.waitFor({ state: 'detached' });

  // ── By the boxes: a narrower page ───────────────────────────────────────
  await page.setViewportSize({ width: 800, height: 860 });
  await openDetails(page);
  await detailsPart(page).locator('.table-detail', { has: page.locator('.truncate', { hasText: /^Save as type…$/ }) }).click();
  await dialog.waitFor();
  await crowded(page, 'the dialog that saves a type, 800 wide', ['.modal']);
  expect('Save as type from a table of the type to save its next version', (await dialog.textContent()).includes('saved as version 3'));
  await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();

  expect(`no request for an instance of an owner that is a type, got ${asked.join(', ')}`, asked.length === 0);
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
