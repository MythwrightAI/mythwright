// A link to a library's document (card 1352): a page's `[words](topic:<id>)`
// naming a document by its id (`shop-docs:guides:install`, its place parted
// by colons), drawn as a link and opening the document in its own tab, as its file.
//
//   DAEMON=../target/debug/factory node scripts/doclinks.mjs [out-dir]
//
// Ada owns the factory, with a project, Shop, whose library holds a guide in a
// folder of its own and a file named by hand, `My notes (draft).md`, whose id
// holds a space and brackets and is linked escaped (`%20`, `%28`, `%29`). A page,
// Handbook, links both in its words, and a reply on it links both again. A link
// in its words, pressed, opens the document as its file, drawn as every page is,
// and the guide's page says it is linked from the Handbook. A link in the reply
// is drawn as a page's, named by the document's title where it is pointed at,
// its address the file's, and pressed opens the document as its file too. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { side } from './sidefolds.mjs';
import { openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'doclinks-data');
const home = join(out, 'doclinks-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const shown = async (locator, what, state = 'visible') => {
  await locator.waitFor({ state, timeout: 10000 }).catch(() => {
    throw new Error(`expected ${what}`);
  });
};
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'guides'), { recursive: true });
  await writeFile(join(docs, 'guides/install.md'), '# Installing it\n\nRun it.\n');
  await writeFile(join(docs, 'My notes (draft).md'), '# My notes\n\nSoon.\n');
  await cli('apply', 'std/docs', '--project', 'shop');
  const body = 'Start by [installing it](topic:shop-docs:guides:install), then read [the notes](topic:shop-docs:My%20notes%20%28draft%29).';
  const book = JSON.parse((await cli('page', 'make', 'Handbook', '--discussion', '--body', body, '--json')).stdout).id;
  await cli('page', 'reply', book, 'Read [the guide](topic:shop-docs:guides:install) and [the notes](topic:shop-docs:My%20notes%20%28draft%29).');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ── The Handbook's links to documents, in its words as written ──────────
  await side(page, 'Pages');
  const panel = page.getByRole('navigation', { name: 'Pages', exact: true });
  const handbook = panel.locator('.wikis > .topic-line', { hasText: 'Handbook' }).locator(':scope > .nav-row .nav-item').first();
  await shown(handbook, 'the Handbook in the Pages panel');
  await handbook.click();
  const post = page.locator(`.topic-page[data-topic="${book}"] .topic-post`);
  await shown(post.getByText('Start by'), 'the Handbook opened');
  const guide = post.locator('a[href="topic:shop-docs:guides:install"]');
  const notes = post.locator('a[href="topic:shop-docs:My%20notes%20%28draft%29"]');
  await shown(guide, 'the link to the guide among its words');
  await page.screenshot({ path: `${out}/doclinks-01-links${looked}.png` });

  // ── Pressed, a link opens the document in its own tab, as its file ──────
  await guide.click();
  const opened = page.locator('.topic-page[data-file="docs/guides/install.md"]');
  await shown(opened.locator('.topic-post', { hasText: 'Run it.' }), 'the guide opened as its file, as a page');
  await shown(opened.locator('.topic-linked .topic-pages-line', { hasText: 'Handbook' }), 'the guide linked from the Handbook');
  await page.screenshot({ path: `${out}/doclinks-02-opened${looked}.png` });
  await handbook.click();
  await shown(notes, 'the link to the notes, its id escaped, among its words');
  await notes.click();
  await shown(page.locator('.topic-page[data-file="docs/My notes (draft).md"] .topic-post', { hasText: 'Soon.' }), 'the notes opened as their file, as a page');

  // ── A reply's link to a document is drawn as a page's, and opens it as its file ──
  await handbook.click();
  await shown(post.getByText('Start by'), 'the Handbook again');
  await openPane(page, 'comments');
  const reply = page.locator('.topic-reply-words', { hasText: 'Read' }).last();
  const toGuide = reply.locator('a.page-link[data-topic="shop-docs:guides:install"]');
  const toNotes = reply.locator('a.page-link[data-topic="shop-docs:My notes (draft)"]');
  await shown(toGuide, "the reply's link to the guide drawn as a link to a page");
  await shown(toNotes, "the reply's link to the notes, its id escaped, drawn as a link to a page");
  expect('no link drawn as one to a page that cannot be opened', (await reply.locator('[data-topic-none]').count()) === 0);
  expect(`no link left as it was written, got ${await reply.innerText()}`, !(await reply.innerText()).includes('topic:'));
  expect('the guide named by its title where it is pointed at', (await toGuide.getAttribute('title')) === 'Installing it');
  const href = await toGuide.getAttribute('href');
  expect(`the guide's address its file's, got ${href}`, href !== null && href.includes('install') && !href.includes('/topic/'));
  await page.screenshot({ path: `${out}/doclinks-03-reply${looked}.png` });
  await toGuide.click();
  await shown(opened.locator('.topic-post', { hasText: 'Run it.' }), "the guide opened as its file from the reply's link");

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/doclinks-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`doclinks: all good; pictures in ${out}`);
