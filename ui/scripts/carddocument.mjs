// A card's changed documents read rendered in its review (card 983; the owner, 2026-12-05, of a new note of 885 lines:
// "we need a way for me to view it in the card"): `views/cardwork.tsx`.
//
//   DAEMON=../target/debug/factory node scripts/carddocument.mjs [out-dir]
//
// Shop is a git repository; card shop-1 is worked on its own branch (`lane/shop-1`, made here by hand): a long new
// research note, `notes/research.md`, with headings, a table and a list, and a changed README. Opened in review, the
// note's file is open and Rendered: its first heading and its table drawn as a page draws them, an outline of its
// headings beside, one of which brings its heading into view; Changes shows its diff. The changed README is folded,
// and opened shows its Changes, with Rendered beside. Pictures are `carddocument-*.png`. The environment variables are
// those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `carddocument-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });


/** A long note: sections of words, a table, a list, a fence of code. */
function note() {
  const lines = ['# Pricing mugs in a small shop', '', 'What the shop learned of pricing its mugs over a season, and what it would try next.', ''];
  for (let part = 1; part <= 12; part += 1) {
    lines.push(`## Part ${part}: what was tried`, '');
    for (let words = 0; words < 12; words += 1) lines.push(`A line of what was seen in part ${part}, kept as it was written down, with nothing taken out of it (${words + 1}).`);
    lines.push('', `### What part ${part} came to`, '', '| Mug | Price | Sold |', '|---|---|---|', `| Blue | ${10 + part} | ${part * 3} |`, `| White | ${9 + part} | ${part * 2} |`, '', '- one thing to keep', '- one thing to change', '');
  }
  return lines.join('\n');
}

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const made = JSON.parse((await cli('project', 'create', '--bare', 'Shop', '--json')).stdout);
  const dir = made.path ?? made.project?.path;
  if (!dir) throw new Error(`expected the project's folder, got ${JSON.stringify(made)}`);
  const git = (...args) => run('git', args, { cwd: dir, env });
  await git('init', '--quiet', '-b', 'main', '.');
  await git('config', 'user.name', 'Ada');
  await git('config', 'user.email', 'ada@example.com');
  await writeFile(join(dir, 'README.md'), '# Shop\n\nIt sells mugs.\n');
  await git('add', '-A');
  await git('commit', '--quiet', '-m', 'first');
  await git('checkout', '--quiet', '-b', 'lane/shop-1');
  await mkdir(join(dir, 'notes'), { recursive: true });
  await writeFile(join(dir, 'notes', 'research.md'), note());
  await writeFile(join(dir, 'README.md'), '# Shop\n\nIt sells mugs, priced as `notes/research.md` says.\n');
  await git('add', '-A');
  await git('commit', '--quiet', '-m', 'shop-1: what pricing mugs taught');
  await git('checkout', '--quiet', 'main');

  await cli('apply', 'std/board', '--project', 'shop');
  const stages = [
    { title: 'work', column: 'ready', does: 'work', role: 'worker', pass: 'review' },
    { title: 'review', column: 'review', does: 'review', role: 'reviewer', pass: 'done', fail: 'doing', merge: true },
  ];
  await cli('apply', 'std/fleet', '--project', 'shop', '--param', 'project=shop', '--param', 'agents=[]', '--param', `stages=${JSON.stringify(stages)}`);
  await cli('board', 'add', 'shop', 'Learn how to price mugs', '--body', 'Write down what was learned.');
  await cli('board', 'move', 'shop-1', 'review');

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
  const scheme = process.env.SCHEME ?? 'dark';
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: scheme });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/shop/board#shop-1`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const drawer = drawerAtRest(page);
  const changes = drawer.locator('.card-changes');

  // ---- the new note: open, and Rendered, as a page draws it
  const fileOf = (path) => changes.locator('.card-file').filter({ has: page.locator('summary .card-file-path', { hasText: new RegExp(`^${path.replace(/\./g, '\\.')}$`) }) });
  const research = fileOf('notes/research.md');
  const words = research.locator('.card-document-words');
  await words.locator('.prose-heading', { hasText: 'Pricing mugs in a small shop' }).first().waitFor();
  expect('the new note open', await research.evaluate((one) => one.open));
  expect('Rendered chosen', (await research.getByRole('button', { name: 'Rendered' }).getAttribute('aria-pressed')) === 'true');
  expect(`its tables drawn as tables, got ${await words.locator('table').count()}`, (await words.locator('table').count()) === 12);
  expect('its words as words, not raw Markdown', !(await words.innerText()).includes('|---|'));
  const outline = research.locator('.card-document-outline button');
  expect(`its outline, its headings in order, got ${await outline.count()}`, (await outline.count()) === 25 && (await outline.first().innerText()) === 'Pricing mugs in a small shop');
  await page.screenshot({ path: `${out}/carddocument-1-rendered-${scheme}.png` });
  // A heading of the outline brings its heading into view.
  await research.locator('.card-document-outline button', { hasText: 'Part 9: what was tried' }).click();
  const ninth = words.locator('.prose-heading', { hasText: 'Part 9: what was tried' }).first();
  // Brought by a smooth scroll: waited on by where it stands, not by a time.
  await page.waitForFunction((one) => {
    const box = one.getBoundingClientRect();
    return box.top >= 0 && box.top < innerHeight / 2;
  }, await ninth.elementHandle());
  await page.screenshot({ path: `${out}/carddocument-2-outline-${scheme}.png` });

  // ---- Changes: its diff, the note's lines added
  await research.getByRole('button', { name: 'Changes' }).click();
  await research.locator('.card-diff tr.diff-add').first().waitFor();
  expect('the raw lines in the diff', (await research.locator('.card-diff').innerText()).includes('# Pricing mugs in a small shop'));

  // ---- the changed README: folded, and opened at its Changes, Rendered beside
  const readme = fileOf('README.md');
  expect('the changed file folded', !(await readme.evaluate((one) => one.open)));
  await readme.locator('summary').click();
  await readme.locator('.card-diff tr.diff-del').waitFor();
  await readme.getByRole('button', { name: 'Rendered' }).click();
  await readme.locator('.card-document-words .prose-heading', { hasText: 'Shop' }).first().waitFor();
  expect('the README as the branch has it', (await readme.locator('.card-document-words').innerText()).includes('priced as'));
  await page.screenshot({ path: `${out}/carddocument-3-readme-${scheme}.png` });
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
  for (const open of browser?.contexts().flatMap((one) => one.pages()) ?? []) await open.screenshot({ path: `${out}/carddocument-failed.png` }).catch(() => undefined);
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a card's documents read rendered in its review, and its changes beside; pictures are in ${out}`);
