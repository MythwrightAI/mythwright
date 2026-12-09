// A project's Environments, Pipelines and Git lines in the
// Resources panel unfold into what they hold (`views/inside.tsx`, `src/inside.ts`),
// and any line of a project's tree can be hidden from it by whoever reads
// it, and shown again (`hidden` of the account's arrangement).
//
//   DAEMON=../target/debug/factory node scripts/inside.mjs [out-dir]
//
// Shop is a folder of its own that is a git repository with two branches,
// main a commit ahead of the remote it follows, with the board running in
// it, its triggers kept with one row naming its own pipeline (shop-check,
// never run), and two environments, production and staging, nothing run
// under either. Unfolded, Environments holds both, each saying it has not
// run; Pipelines holds shop-check, saying it never ran; there is no
// Blueprints line (the owner, 2026-12-01); Git holds main
// first, saying it is here and a commit ahead, then topic. Something
// applied under staging from a terminal has staging say it ran, and
// shop-check run from a terminal has it say it succeeded, without the
// page being read again. Pressing shop-check opens the Pipelines page
// with it marked, pressing production opens it on the
// Environments page, and topic opens the Git page listing
// topic's commits. Pipelines hidden by its line's menu is gone from the
// tree, stays gone when the page is opened again, is left alone by Expand
// all, and Show the hidden line on Shop's menu brings it back as it was
// left. A project with an environment and nothing else in it says so of
// nothing: Nothing inside is only said under a line that holds nothing.
// A project made with no board and one pipeline that fills a table (card
// 1190) has its Pipelines line and the table it fills, and no line of its
// own for the table that keeps its pipelines (`fills`, Pipelines that
// fill); its Pipelines line pressed opens the Pipelines page, which lists
// the pipeline. A project with a board and the same pipeline is as before:
// its Board and Pipelines lines, and no such line either.
//
// The environment variables are those of walkthrough.mjs; SHOTS names a
// folder the pictures are put in too.
import { execFile, spawn } from 'node:child_process';
import { copyFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `inside-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const folder = join(out, `${own}-shop`);
const remote = join(out, `${own}-remote.git`);

// What is applied under staging: one step that ends well, so that staging has a run to say.
// The project's own pipeline, which its triggers name.
const CHECKED = blueprint({
  name: 'shop-check',
  holds: ['projects'],
  steps: [{ key: 'checked', do: 'collection.ensure', with: { name: 'checks', fields: { title: { type: 'text', required: true } } } }],
});

// A pipeline that fills a table, set from a terminal: what makes a project's `fills`, which its keeper declares.
const BUILDS = `name = "Builds"
fills = "builds"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"

[[fields]]
from = "name"
to = "name"
kind = "text"
`;

const NOTED = blueprint({
  name: 'staging-note',
  holds: ['projects'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'staging-notes', fields: { title: { type: 'text', required: true } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home, folder, remote]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(folder, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const git = (...args) => run('git', ['-c', 'user.name=Ada', '-c', 'user.email=ada@example.com', '-C', folder, ...args], { env: as(home) });
await run('git', ['init', '-q', '-b', 'main', folder], { env: as(home) });
await writeFile(join(folder, 'README.md'), '# Shop\n');
await git('add', '.');
await git('commit', '-q', '-m', 'The shop begins');
await git('branch', 'topic');
await run('git', ['init', '-q', '--bare', remote], { env: as(home) });
await git('remote', 'add', 'origin', remote);
await git('push', '-q', '-u', 'origin', 'main');
await writeFile(join(folder, 'NOTES.md'), '# Notes\n');
await git('add', '.');
await git('commit', '-q', '-m', 'Notes, not pushed yet');

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', 'Shop', '--bare', '--path', folder);
  await cli('apply', 'std/board', '--project', 'shop');
  await loaded(cli, home, CHECKED, '--project', 'shop');
  await cli('apply', 'std/pipeline', '--project', 'shop', '--param', 'project=shop');
  await cli('record', 'add', 'shop', 'triggers', 'pipeline=shop-check', 'on=hand');
  await cli('project', 'environment', 'shop', 'production', 'add');
  await cli('project', 'environment', 'shop', 'staging', 'add');
  await loaded(cli, home, NOTED);
  // A project with one environment and nothing else: its Environments line holds that one.
  await cli('project', 'create', 'Cafe', '--bare');
  await cli('project', 'environment', 'cafe', 'dev', 'add');
  // A project made with no board, and one with a board, each with a pipeline that fills a table (card 1190).
  const builds = join(home, 'builds.toml');
  await writeFile(builds, BUILDS);
  await cli('project', 'create', 'Ingest', '--bare');
  await cli('pipeline', 'set', 'ingest', builds);
  await cli('project', 'create', 'Yard', '--bare');
  await cli('apply', 'std/board', '--project', 'yard');
  await cli('pipeline', 'set', 'yard', builds);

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
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  await resources.waitFor();
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await resourcesOf(page).waitFor();

  const projectOf = (id) => resourcesOf(page).locator(`[data-project="${id}"]`);
  /** The line under a project called `name`, by its name's words. */
  const line = (name, of = 'shop') => projectOf(of).locator('.nav-row', { has: page.locator(`:scope > .nav-item > .truncate:text-is("${name}")`) }).first();
  /** What is drawn in the tree under the line called `name`. */
  const under = (name, of = 'shop') => line(name, of).locator('xpath=following-sibling::div[contains(concat(" ", normalize-space(@class), " "), " tree ")]');
  /** The lines under `name`: each one's name and the words at its end. */
  const held = async (name, of = 'shop') =>
    under(name, of)
      .locator(':scope > div > .nav-row > .nav-item')
      .evaluateAll((items) => items.map((item) => [item.querySelector('.truncate')?.textContent.trim(), item.querySelector('.nav-hint')?.textContent.trim() ?? '']));
  const until = async (what, read, want) => {
    const by = Date.now() + 30_000;
    for (;;) {
      const got = JSON.stringify(await read());
      if (got === JSON.stringify(want)) return;
      // Waited on what the page shows, each look after the page has drawn once more.
      if (Date.now() > by) throw new Error(`expected ${what}: ${JSON.stringify(want)}, got ${got}`);
      await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => drawn())));
    }
  };
  const shoot = async (name) => {
    await page.screenshot({ path: `${out}/${name}.png` });
    if (process.env.SHOTS) {
      await mkdir(process.env.SHOTS, { recursive: true });
      await copyFile(`${out}/${name}.png`, join(process.env.SHOTS, `${name}.png`));
    }
  };

  // ── Each line unfolded into what it holds, with how each stands ───────
  await unfold(page, 'Shop');
  for (const name of ['Environments', 'Pipelines', 'Git']) await unfold(page, name);
  await until('Environments holding production and staging, neither run', () => held('Environments'), [
    ['production', 'not run'],
    ['staging', 'not run'],
  ]);
  await until('Pipelines holding shop-check, never run', () => held('Pipelines'), [['shop-check', 'never run']]);
  // What the project runs has no line here (the owner, 2026-12-01): its Blueprints page is opened by the palette (`blueprints.mjs`).
  expect('no Blueprints line under the project', (await line('Blueprints').count()) === 0);
  await until('Git holding main first, here and a commit ahead of origin/main, then topic', () => held('Git'), [
    ['main', 'here ↑1'],
    ['topic', ''],
  ]);
  for (const name of ['Environments', 'Pipelines', 'Git']) expect(`no Nothing inside under ${name}`, (await under(name).locator(':scope > .nav-note').count()) === 0);
  await shoot('inside-1-unfolded');

  // ── A state that changes shows without the page being read again ──────
  await cli('apply', 'staging-note', '--project', 'shop', '--environment', 'staging');
  await until('staging saying it ran, once what was applied under it ran', () => held('Environments'), [
    ['production', 'not run'],
    ['staging', 'ran'],
  ]);
  expect('what staging ran in its title', /staging-note/.test((await under('Environments').locator('[data-held="staging"]').getAttribute('title')) ?? ''));
  await cli('apply', 'shop-check', '--project', 'shop', '--environment', 'staging');
  await until('shop-check saying its last run succeeded, once it ran', () => held('Pipelines'), [['shop-check', 'succeeded']]);

  // ── Pressing each opens the right place ───────────────────────────────
  await under('Pipelines').locator('[data-held="shop-check"]').click();
  await page.locator('.pipelines-page tr[data-row="runs:shop-check"][aria-current="true"]').waitFor();
  await under('Environments').locator('[data-held="production"]').click();
  await page.locator('.envs-page tr[data-environment="production"][aria-selected="true"]').waitFor();
  await drawerAtRest(page).locator('.drawer-head h2', { hasText: 'production' }).waitFor();
  await shoot('inside-2-environment');
  await under('Git').locator('[data-held="refs/heads/topic"]').click();
  await page.locator('.git-tab[data-git-tab="commits"][aria-selected="true"]').waitFor();
  await until('the Git page listing topic’s commits', () => page.locator('.git-page select[aria-label="Whose commits"]').inputValue(), 'refs/heads/topic');
  // The list is of topic once topic's commits are read; until then it says it is reading them, and lists none of main's.
  await page.locator('.git-page .git-list[data-of="refs/heads/topic"] .git-commit .git-subject', { hasText: 'The shop begins' }).waitFor();
  // The environment's drawer is its Environments page's, and stays with it.
  await page.locator('.drawer, .drawer-leaving').first().waitFor({ state: 'detached' });
  expect('no commit of main’s after topic was made among topic’s', (await page.locator('.git-commit .git-subject', { hasText: 'Notes, not pushed yet' }).count()) === 0);
  await shoot('inside-3-branch');

  // ── A project with an environment and nothing else ────────────────────
  await unfold(page, 'Cafe');
  await unfold(page, line('Environments', 'cafe').locator(':scope > button.nav-twist'));
  await until('Cafe’s Environments holding dev', () => held('Environments', 'cafe'), [['dev', 'not run']]);

  // ── Pipelines hidden by its menu, and shown again ────────────────────
  const rowMenu = page.locator('.row-menu:not(.row-beside)');
  const menuOf = async (label) => {
    await resourcesOf(page).getByRole('button', { name: label, exact: true }).click();
    await rowMenu.waitFor();
  };
  await menuOf('Pipelines: more');
  await rowMenu.getByRole('menuitem', { name: "Hide from this project's tree", exact: true }).click();
  await line('Pipelines').waitFor({ state: 'detached' });
  for (const name of ['Environments', 'Git']) await line(name).waitFor();
  await page.reload();
  await resourcesOf(page).waitFor();
  await line('Git').waitFor();
  expect('Pipelines still hidden once the page is opened again', (await line('Pipelines').count()) === 0);
  await resourcesOf(page).getByRole('button', { name: 'Collapse all', exact: true }).click();
  await projectOf('shop').locator(':scope > .tree').waitFor({ state: 'detached' });
  await resourcesOf(page).getByRole('button', { name: 'Expand all', exact: true }).click();
  await line('Git').waitFor();
  expect('Pipelines left hidden by Expand all', (await line('Pipelines').count()) === 0);
  await shoot('inside-4-hidden');
  await menuOf('More for Shop');
  await rowMenu.getByRole('menuitem', { name: 'Show the hidden line', exact: true }).click();
  await line('Pipelines').waitFor();
  // Expand all left it alone while it was hidden: it is folded, as Collapse all left it.
  expect('Pipelines folded, as it was left', (await line('Pipelines').locator(':scope > button.nav-twist').getAttribute('aria-expanded')) === 'false');
  await menuOf('More for Shop');
  expect('nothing to show again once nothing is hidden', (await rowMenu.getByRole('menuitem', { name: /hidden line/ }).count()) === 0);
  await page.keyboard.press('Escape');

  // ── The pipelines that fill are no line of their own, board or no board (card 1190) ──
  // Last, so that while Shop's Pipelines is hidden and shown its line is the only one called so that is drawn.
  /** The names of the lines a project's tree holds, as drawn. */
  const linesOf = (of) => projectOf(of).locator('.nav-row > .nav-item > .truncate').allTextContents();
  for (const [of, called] of [['ingest', 'Ingest'], ['yard', 'Yard']]) {
    await unfold(page, called);
    // The table the pipeline fills is a line once the project's tables are read: what is not drawn by then is not drawn.
    await line('builds', of).or(line('Builds', of)).first().waitFor();
    await line('Pipelines', of).waitFor();
    if (of === 'yard') await line('Board', of).waitFor();
  }
  await shoot('inside-5-pipelines-that-fill');
  for (const of of ['ingest', 'yard']) {
    const names = (await linesOf(of)).map((name) => name.trim());
    expect(`no line of its own for the pipelines that fill under ${of}, got ${JSON.stringify(names)}`, !names.includes('Pipelines that fill') && !names.includes('fills'));
  }
  await line('Pipelines', 'ingest').locator(':scope > .nav-item').click();
  await page.locator('.pipelines-page tr[data-row="fill:Builds"]').waitFor();
  await shoot('inside-6-ingest-pipelines');

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, folder, remote]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
