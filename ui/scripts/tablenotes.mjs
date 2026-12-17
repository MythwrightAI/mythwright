// A footnote's marker in a table is numbered as the page numbers it, in
// writing mode as in reading mode: the editor keeps a table as its text and
// draws it apart from the page round it (`write/drawn.ts`), and is given
// the page's sources to draw it with (`write/noted.ts`, `pageNotesOf`).
//
//   DAEMON=../target/debug/factory node scripts/tablenotes.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal a page with footnotes
// before a table, inside it (one used twice, one used before it too) and
// after it, each with its source. Read by somebody who may only read, the
// markers are numbered 1, 2, 2, 1 and 3. With the caret in the article
// (writing mode), the table's markers read the same numbers, their sources
// shown on pointing at one are the page's, pressed one goes to its source
// in the References, the marker after the table is numbered 3, and no list
// of sources (and no "No source is written for it yet.") is drawn under
// the table. A marker typed earlier in the page renumbers the table's and
// the one after it, with nothing said in the page's console. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'tablenotes-data');
const home = join(out, 'tablenotes-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const TITLE = 'Caches';
const PAGE = [
  'Before the table.[^first]',
  '',
  '| Cache | Holds it for |',
  '|---|---|',
  '| The laptop | the TTL[^ttl] |',
  '| The resolver | the TTL again[^ttl], from the roots[^first] |',
  '',
  'After the table.[^after]',
  '',
  '[^first]: The first source, before the table.',
  '[^ttl]: The time to live, in seconds.',
  '[^after]: The source after the table.',
  '',
].join('\n');
/** The numbers of the markers in the order they stand in the page. */
const READ = [['first', '1'], ['ttl', '2'], ['ttl', '2'], ['first', '1'], ['after', '3']];
/** The same after a marker (`early`) is typed at the end of the first line, before the table. */
const RENUMBERED = [['first', '1'], ['early', '2'], ['ttl', '3'], ['ttl', '3'], ['first', '1'], ['after', '4']];

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', TITLE, '--body', PAGE, '--json');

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
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  /** A page signed in at the topic; one that `reads` is told whoever is signed in holds no `records:write`, and has the article read. */
  const signedIn = async (reads) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const on = await context.newPage();
    shownLast = on;
    const mode = reads ? 'read' : 'written';
    on.on('pageerror', (err) => problems.push(`${mode}: ${err.message}`));
    on.on('console', (message) => {
      if (message.type() === 'error' || message.type() === 'warning') problems.push(`${mode} said: ${message.text()}`);
    });
    if (reads) {
      await on.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await on.goto(`${url}/topic/${encodeURIComponent(TITLE)}`);
    await on.getByLabel('Email').fill('ada@example.com');
    await on.getByLabel('Password').fill('correct horse');
    await on.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return on;
  };
  /**
   * Each marker in the article, in the order it stands, with its number: one the page draws (a raised button, as the
   * page read and a table in the editor draw one) or the editor's own (`[n]`, its number in `data-n`).
   */
  const markersIn = (on, root) =>
    on.evaluate((root) => {
      const article = document.querySelector(root);
      return [...(article?.querySelectorAll('sup.cite[data-cite], sup.writer-cite[data-cite]') ?? [])].map((one) => [
        one.dataset.cite,
        one.classList.contains('writer-cite') ? (one.dataset.n ?? '') : (one.querySelector('.cite-mark')?.textContent ?? ''),
      ]);
    }, root);
  /** Waits until the markers in `root` read `wanted`, saying what they read where they never do. */
  const numberedAs = async (on, root, wanted, what) => {
    const want = JSON.stringify(wanted);
    try {
      await on.waitForFunction(
        ({ root, want }) => {
          const article = document.querySelector(root);
          const now = [...(article?.querySelectorAll('sup.cite[data-cite], sup.writer-cite[data-cite]') ?? [])].map((one) => [
            one.dataset.cite,
            one.classList.contains('writer-cite') ? (one.dataset.n ?? '') : (one.querySelector('.cite-mark')?.textContent ?? ''),
          ]);
          return JSON.stringify(now) === want;
        },
        { root, want },
        { timeout: 15000 },
      );
    } catch {
      const got = await markersIn(on, root);
      throw new Error(`expected ${what} to read ${want}, got ${JSON.stringify(got)}`);
    }
  };
  /** Pressing the table's first marker of `ttl` goes to its source in the References, the keyboard with it. */
  const goesToSource = async (on, article, what) => {
    await article.locator('table.prose-table sup.cite[data-cite="ttl"] .cite-mark').first().click();
    await on
      .waitForFunction(() => document.activeElement?.matches?.('.topic-references li[data-note="ttl"]'), null, { timeout: 15000 })
      .catch(() => {
        throw new Error(`expected the table's marker, pressed, to go to its source in the References ${what}`);
      });
  };

  // ── Reading mode: somebody who may only read ────────────────────────────
  const reader = await signedIn(true);
  const read = reader.locator('.topic-post .topic-doc-read');
  await shown(read.locator('table.prose-table'), 'the table drawn as it is read');
  await numberedAs(reader, '.topic-post .topic-doc-read', READ, "the page's markers read");
  await goesToSource(reader, read, 'read');
  await reader.screenshot({ path: `${out}/tablenotes-01-read${looked}.png` });
  await reader.context().close();

  // ── Writing mode: the caret in the article ──────────────────────────────
  const writes = await signedIn(false);
  const writer = writes.locator('.topic-post .ProseMirror');
  await shown(writer.locator('p', { hasText: 'After the table.' }), 'the page, written in place');
  await writer.locator('p', { hasText: 'After the table.' }).click();
  await writes.waitForFunction(() => document.activeElement?.closest('.topic-post .ProseMirror') !== null, null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the caret in the article');
  });
  await shown(writer.locator('.writer-drawn[data-drawn="table"] table.prose-table'), 'the table drawn as it is written');
  await numberedAs(writes, '.topic-post .ProseMirror', READ, "the page's markers written");
  expect('no list of sources drawn in the editor', (await writer.locator('.prose-notes').count()) === 0);
  expect('nothing said to be without a source in the editor', (await writer.getByText('No source is written for it yet.').count()) === 0);
  // Pointed at, the table's marker shows the page's source for it.
  await writer.locator('table.prose-table sup.cite[data-cite="ttl"] .cite-mark').first().hover();
  await shown(writes.locator('.source-card', { hasText: 'The time to live, in seconds.' }), "the page's source of the table's marker, pointed at");
  expect('the source card numbered as the page is', (await writes.locator('.source-card .source-card-n').textContent()) === '2');
  await writes.screenshot({ path: `${out}/tablenotes-02-written${looked}.png` });
  await writes.mouse.move(5, 5);
  await goesToSource(writes, writer, 'written');

  // A marker typed earlier in the page: the table's are numbered after it.
  await writer.locator('p', { hasText: 'Before the table.' }).click();
  await writes.keyboard.press('End');
  await writes.keyboard.type(' Early[^early]');
  await numberedAs(writes, '.topic-post .ProseMirror', RENUMBERED, 'the markers written, one typed before the table');
  expect('no list of sources drawn in the editor, one typed', (await writer.locator('.prose-notes').count()) === 0);
  await writes.screenshot({ path: `${out}/tablenotes-03-renumbered${looked}.png` });
  // Taken away again (its marker and the word before it), the table's are as they were.
  for (let at = 0; at < ' Early'.length + 1; at++) await writes.keyboard.press('Backspace');
  await numberedAs(writes, '.topic-post .ProseMirror', READ, 'the markers written, the one typed taken away');
  await writes.context().close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/tablenotes-failed${looked}.png` }).catch(() => undefined);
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
