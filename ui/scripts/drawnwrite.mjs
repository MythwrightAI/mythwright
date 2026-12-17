// A page written in place with a sequence diagram, tables whose cells hold
// code, and footnotes draws each block as the page read draws it, in
// writing mode and in reading mode; a block that cannot be drawn says so
// in its own place and takes no other drawing down (`write/drawn.ts`,
// `views/heldapart.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/drawnwrite.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal a page (Name lookup) with
// a `mermaid` sequence diagram (participants with aliases, `->>` and
// `-->>`, words with question marks, commas and dots), a `### Records`
// heading, a pipe table whose cells hold inline code with spaces and dots,
// a second table, and footnotes. With the caret put in the article
// (writing mode: the head's tools shown), the diagram is drawn as an SVG
// and each table as a table, their text out of sight, and nothing is said
// in the page's console or thrown; read by somebody who may only read, each
// is drawn the same. A second page puts a diagram that cannot be read
// before them: it is its text with one quiet line under it saying it was
// not drawn and why, while the good diagram and the tables are drawn,
// written and read. On a third, with a flowchart before the sequence
// diagram, the browser is made to refuse to watch the second table's size
// as it is drawn (a throw in the middle of drawing one block): that table
// is its text with its line, and both diagrams and the first table are
// drawn, written and read. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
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
const data = join(out, 'drawnwrite-data');
const home = join(out, 'drawnwrite-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const SEQUENCE = [
  '```mermaid',
  'sequenceDiagram',
  '  participant C as Laptop',
  '  participant R as Recursive resolver',
  '  participant Root as Root',
  '  participant T as com TLD',
  '  participant A as Authoritative',
  '  C->>R: shop.example.com?',
  '  R->>Root: shop.example.com?',
  '  Root-->>R: ask the com servers, a.gtld.example.',
  '  R->>T: shop.example.com?',
  '  T-->>R: ask ns1.example.com.',
  '  R->>A: shop.example.com?',
  '  A-->>R: 203.0.113.10, TTL 300',
  '  R-->>C: 203.0.113.10, TTL 300',
  '```',
].join('\n');
const RECORDS = [
  '| Record | Written | What it says |',
  '|---|---|---|',
  '| A | `shop A 203.0.113.10` | an address, for 300 seconds[^ttl] |',
  '| MX | `example.com MX 10 mail.example.com.` | where mail goes |',
  '| CNAME | `www CNAME shop.example.com.` | another name for it |',
].join('\n');
const CACHES = [
  '| Cache | Holds it for |',
  '|---|---|',
  '| The laptop | the TTL, or less |',
  '| The resolver | the TTL[^ttl] |',
].join('\n');
const BROKEN = ['```mermaid', 'sequenceDiagram', '  C->>: nobody is asked', '  this line is not a message', '```'].join('\n');
const FLOW = ['```mermaid', 'flowchart LR', '  Ask --> Cache --> Answer', '```'].join('\n');
/** The page, with something put before its diagram: a diagram that cannot be read, or a flowchart. */
const page = (before = null) =>
  [
    'A name is looked up from the roots down[^roots].',
    '',
    ...(before ? [before, ''] : []),
    SEQUENCE,
    '',
    '### Records',
    '',
    RECORDS,
    '',
    'Each cache keeps an answer as long as it was told.',
    '',
    CACHES,
    '',
    'The end.',
    '',
    '[^roots]: Thirteen named root servers, each many machines.',
    '[^ttl]: The time to live, in seconds.',
    '',
  ].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Name lookup', '--body', page(), '--json');
  await cli('page', 'make', '--discussion', 'Name lookup broken', '--body', page(BROKEN), '--json');
  await cli('page', 'make', '--discussion', 'Name lookup refused', '--body', page(FLOW), '--json');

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
  /** A page signed in at a topic; one that `reads` is told whoever is signed in holds no `records:write`, and has the article read. */
  const signedIn = async (title, reads = false, before = null) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const on = await context.newPage();
    if (before) await on.addInitScript(before);
    shownLast = on;
    on.on('pageerror', (err) => problems.push(`${title}${reads ? ' (read)' : ''}: ${err.message}`));
    on.on('console', (message) => {
      if (message.type() === 'error' || message.type() === 'warning') problems.push(`${title}${reads ? ' (read)' : ''} said: ${message.text()}`);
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
    await on.goto(`${url}/topic/${encodeURIComponent(title)}`);
    await on.getByLabel('Email').fill('ada@example.com');
    await on.getByLabel('Password').fill('correct horse');
    await on.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return on;
  };
  /** What each drawing of a block is in `root`: its kind, whether it holds what it is drawn as, and what it says where it could not be. */
  const drawingsIn = (on, root) =>
    on.evaluate((root) => {
      const all = [...document.querySelectorAll(root)];
      return all.map((one) => ({
        kind: one.dataset.drawn ?? one.dataset.lang ?? '',
        svg: !!one.querySelector('.diagram-box svg'),
        table: !!one.querySelector('table.prose-table'),
        failed: one.querySelector('.code-undrawn-said')?.textContent ?? null,
      }));
    }, root);

  // ── Writing mode: the caret in the article ──────────────────────────────
  const writes = await signedIn('Name lookup');
  const writer = writes.locator('.topic-post .ProseMirror');
  await shown(writer.locator('p', { hasText: 'Each cache keeps' }), 'the page, written in place');
  await writer.locator('p', { hasText: 'Each cache keeps' }).click();
  await writes.waitForFunction(() => document.activeElement?.closest('.topic-post .ProseMirror') !== null, null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the caret in the article');
  });
  await shown(writer.locator('.writer-drawn[data-drawn="mermaid"] .diagram-box svg'), 'the sequence diagram drawn as it is written');
  await shown(writer.locator('.writer-drawn[data-drawn="table"] table.prose-table').nth(1), 'both tables drawn as they are written');
  const written = await drawingsIn(writes, '.topic-post .ProseMirror .writer-drawn');
  expect(`three drawings, each drawn, got ${JSON.stringify(written)}`, written.length === 3 && written.every((one) => one.svg || one.table));
  expect('no text of a table in sight', (await writer.locator('pre.writer-table').filter({ visible: true }).count()) === 0);
  await shown(writer.locator('td code', { hasText: 'example.com MX 10 mail.example.com.' }), "a cell's code drawn as code");
  expect('nothing said to be undrawn', (await writer.locator('.code-undrawn-said').count()) === 0);
  await writes.screenshot({ path: `${out}/drawnwrite-01-written${looked}.png` });
  await writes.context().close();

  // ── Reading mode: somebody who may only read ────────────────────────────
  const reads = await signedIn('Name lookup', true);
  const read = reads.locator('.topic-post .topic-doc-read');
  await shown(read.locator('.diagram-box svg'), 'the sequence diagram drawn as it is read');
  await shown(read.locator('table.prose-table').nth(1), 'both tables drawn as they are read');
  await shown(read.locator('td code', { hasText: 'example.com MX 10 mail.example.com.' }), "a cell's code drawn as code, read");
  expect('nothing said to be undrawn, read', (await read.locator('.code-undrawn-said').count()) === 0);
  await reads.screenshot({ path: `${out}/drawnwrite-02-read${looked}.png` });
  await reads.context().close();

  /** Opens a page written (the caret put in the article) or read, and says where its article is. */
  const opened = async (title, reading, before = null) => {
    const on = await signedIn(title, reading, before);
    const article = on.locator(reading ? '.topic-post .topic-doc-read' : '.topic-post .ProseMirror');
    await shown(article.getByText('Each cache keeps').first(), `${title} ${reading ? 'read' : 'written'}`);
    if (!reading) {
      await article.locator('p', { hasText: 'Each cache keeps' }).click();
      await on.waitForFunction(() => document.activeElement?.closest('.topic-post .ProseMirror') !== null, null, { timeout: 10000 }).catch(() => {
        throw new Error(`expected the caret in the article of ${title}`);
      });
    }
    return { on, article };
  };
  /** The one block not drawn in `article` says so on one line in the page's quiet colour, under its text, which holds `words`. */
  const saysUndrawn = async (article, words, what) => {
    await shown(article.locator('.code-undrawn-said'), `the line under ${what}`);
    expect(`one block not drawn ${what}`, (await article.locator('.code-undrawn-said').count()) === 1);
    const line = article.locator('.code-undrawn-said');
    const said = await line.textContent();
    expect(`one line saying it was not drawn and why ${what}, got ${JSON.stringify(said)}`, /^Not drawn: \S/.test(said) && !said.includes('\n'));
    expect(`the line in the page's quiet colour ${what}`, await line.evaluate((one) => one.classList.contains('faint')));
    await line.scrollIntoViewIfNeeded();
    const box = await line.boundingBox();
    expect(`the line on one line ${what}`, box && box.height < 40);
    await shown(article.locator('.code-undrawn .code-block-text', { hasText: words }).filter({ visible: true }), `its text shown ${what}`);
  };

  // ── A diagram that cannot be read says so, and takes nothing else down ──
  for (const reading of [false, true]) {
    const mode = reading ? 'read' : 'written';
    const { on, article } = await opened('Name lookup broken', reading);
    await saysUndrawn(article, 'nobody is asked', `the broken diagram ${mode}`);
    await shown(article.locator('.diagram-box svg'), `the good diagram drawn beside the broken one ${mode}`);
    await shown(article.locator('table.prose-table').nth(1), `both tables drawn beside the broken diagram ${mode}`);
    await on.screenshot({ path: `${out}/drawnwrite-03-broken-${mode}${looked}.png` });
    await on.context().close();
  }

  // ── A drawing that throws as it is drawn is held to its own place ───────
  // The browser made to refuse to watch the size of the second table (`ResizeObserver`), which it is drawn with: a
  // throw in the middle of drawing one block, as any fault in what draws a block would be.
  const refused = () => {
    const watch = ResizeObserver.prototype.observe;
    ResizeObserver.prototype.observe = function (target, ...rest) {
      if (target?.textContent?.includes('Holds it for')) throw new Error('This table could not be watched.');
      return watch.call(this, target, ...rest);
    };
  };
  for (const reading of [false, true]) {
    const mode = reading ? 'read' : 'written';
    const { on, article } = await opened('Name lookup refused', reading, refused);
    await saysUndrawn(article, 'Holds it for', `the table that threw ${mode}`);
    expect(`why it was not drawn said ${mode}`, (await article.locator('.code-undrawn-said').textContent()).includes('This table could not be watched.'));
    await shown(article.locator('.diagram-box svg').nth(1), `both diagrams drawn beside the table that threw ${mode}`);
    expect(`the flowchart's words drawn ${mode}`, (await article.locator('.diagram-box svg').first().textContent()).includes('Cache'));
    await shown(article.locator('table.prose-table', { hasText: 'shop A 203.0.113.10' }), `the other table drawn beside the one that threw ${mode}`);
    expect(`one table drawn ${mode}`, (await article.locator('table.prose-table').count()) === 1);
    await on.screenshot({ path: `${out}/drawnwrite-04-thrown-${mode}${looked}.png` });
    await on.context().close();
  }

  await browser.close();
  // What the drawing made to throw above says of itself is no error of the page's.
  const real = problems.filter((one) => !(one.startsWith('Name lookup refused') && one.includes('This table could not be watched.')));
  if (real.length) throw new Error(`errors in the page:\n${real.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/drawnwrite-failed${looked}.png` }).catch(() => undefined);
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
