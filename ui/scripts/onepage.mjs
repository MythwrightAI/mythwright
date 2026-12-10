// One page view for every page (card 735): a page of a wiki and a document
// of a project's library are drawn and written by the same view.
//
//   DAEMON=../target/debug/factory node scripts/onepage.mjs [out-dir]
//
// Ada owns the factory, with a page of a wiki (The quince ledger) and a
// project, Shop, whose library holds a guide with the same three sections,
// in a folder of its own. Each opens as a page: the same top row with the
// gear at its end, the same head with its title written in place, the same
// editor written in at once, the same Contents of its three headings at its
// left, and words chosen in either take a comment in a card in the same
// margin beside them. The guide, a document, has besides its Source and its
// properties, and says where it is (Shop Docs, then guides) over its title.
// Written in, the guide saves itself a second after typing stops, which the
// head says, and its file on the disk says what was typed and is otherwise
// as it was; its title written in place is its file's heading. Its drawer's
// History is its file's: what it says now, not committed yet. Its Details
// say its discussion and its file. Its Source marks the words a comment is
// on, a mark pressed opening it in the drawer; and a block's Comment begins
// a reply to the page naming the block. Opened and left, for another tab or
// another address, before its file was read, its file is written nothing. At a phone's width the path of
// each stands whole, its buttons under it where they leave it no room. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'onepage-data');
const home = join(out, 'onepage-home');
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

const SECTIONS = ['## Before', 'Weigh each crate as it comes in.', '## During', 'Write the grower and the shed.', '## After', 'Weigh it again as it goes out.'].join('\n\n');
const GUIDE = `# Installing it\n\n${SECTIONS}\n`;

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'The quince ledger', '--body', SECTIONS);
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'guides'), { recursive: true });
  await writeFile(join(docs, 'guides', 'install.md'), GUIDE);
  await cli('apply', 'std/docs', '--project', 'shop');
  const kept = () => readFile(join(docs, 'guides', 'install.md'), 'utf8');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  // Wide enough for the Contents at the text's left and the margin's cards at its right.
  const context = await browser.newContext({ viewport: { width: 1920, height: 1000 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  /** Chooses `words` in the page's editor, as the browser's selection, until the bar over them is there. */
  const chosen = async (words) => {
    for (let tries = 0; tries < 3; tries++) {
      const found = await page.evaluate((words) => {
        const root = document.querySelector('.topic-page:not([hidden]) .topic-post .ProseMirror');
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let text = walk.nextNode(); text; text = walk.nextNode()) {
          const at = text.textContent.indexOf(words);
          if (at < 0) continue;
          text.parentElement.scrollIntoView({ block: 'center' });
          root.focus();
          const range = document.createRange();
          range.setStart(text, at);
          range.setEnd(text, at + words.length);
          document.getSelection().removeAllRanges();
          document.getSelection().addRange(range);
          return true;
        }
        return false;
      }, words);
      expect(`“${words}” in the page`, found);
      const now = await page
        .waitForFunction((words) => document.getSelection()?.toString() === words && document.querySelector('.select-bar:not([hidden])') !== null, words, { timeout: 3000 })
        .then(
          () => true,
          () => false,
        );
      if (now) return;
    }
    throw new Error(`expected “${words}” chosen, with the bar over them`);
  };

  /** What a page shows of each part every page has, as the page drawn in front draws it. */
  const parts = async (what) => {
    const article = page.locator('.topic-page:visible');
    await shown(article.locator('.topic-post .ProseMirror[contenteditable="true"]'), `${what} written in place, in the page's editor`);
    await shown(article.locator('nav.contents'), `${what}'s Contents`);
    const said = await article.evaluate((one) => ({
      top: one.querySelector(':scope > .topic-top') !== null,
      gear: one.querySelector('.topic-top .topic-drawer-open') !== null,
      title: one.querySelector('.topic-top .topic-page-title')?.textContent.trim() ?? null,
      contents: [...one.querySelectorAll('nav.contents .contents-words')].map((entry) => entry.textContent.trim()),
      headings: [...one.querySelectorAll('.topic-post .ProseMirror h2')].map((heading) => heading.textContent.trim()),
    }));
    expect(`${what} to have the top row with its gear, got ${JSON.stringify(said)}`, said.top && said.gear);
    expect(`${what}'s Contents to be its three sections, got ${said.contents.join(', ')}`, said.contents.join() === 'Before,During,After');
    expect(`${what}'s sections in its editor, got ${said.headings.join(', ')}`, said.headings.join() === 'Before,During,After');
    return said;
  };
  /** A comment begun on words chosen: its card beside them, in the page's margin. */
  const commented = async (words, what) => {
    await chosen(words);
    await page.locator('.select-bar:not([hidden])').getByRole('button', { name: 'Comment', exact: true }).click();
    const card = page.locator('.topic-margin-card.active .words-thread');
    await shown(card, `a card for a comment on words of ${what}, in the margin beside them`);
    const box = card.getByRole('textbox', { name: 'Add a comment' });
    await box.fill(`Which ${words}?`);
    await box.press('Enter');
    await shown(card.locator('.comment', { hasText: `Which ${words}?` }), `the comment said on ${what}, in its card`);
    // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
    await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });
    const [margin, text] = await page.evaluate(() => [document.querySelector('.topic-margin-card.active')?.getBoundingClientRect().left ?? 0, document.querySelector('.topic-page:not([hidden]) .topic-post .ProseMirror')?.getBoundingClientRect().right ?? 0]);
    expect(`the card of ${what} at the right of its text, at ${margin} past ${text}`, margin >= text);
    await page.keyboard.press('Escape');
  };

  // ── A page of a wiki ────────────────────────────────────────────────────
  await page.goto(`${url}/page/The%20quince%20ledger`);
  await page.locator('.rail').waitFor();
  const wiki = await parts('the page of a wiki');
  expect(`its title in its head, got ${wiki.title}`, wiki.title === 'The quince ledger');
  await commented('the grower', 'the page of a wiki');
  await page.screenshot({ path: `${out}/onepage-01-wiki${looked}.png` });

  // ── A document of the library: the same view ───────────────────────────
  await page.goto(`${url}/shop/docs/guides/install.md`);
  await page.locator('.rail').waitFor();
  const guide = page.locator('.topic-page[data-file="docs/guides/install.md"]');
  await shown(guide, 'the guide drawn as a page');
  const doc = await parts('the guide');
  expect(`its heading its title, got ${doc.title}`, doc.title === 'Installing it');
  const crumbs = await guide.locator('.topic-path .topic-path-page').allTextContents();
  expect(`where it is over its title, got ${crumbs.join(' › ')}`, crumbs.map((one) => one.trim()).join() === 'Shop Docs,guides');
  await shown(guide.locator('.topic-top').getByRole('button', { name: 'Source', exact: true }), 'its Source at its head, a file being one');
  await commented('the shed', 'the guide');
  const crowded = await pageCrowded(page, '.topic-page[data-file="docs/guides/install.md"]');
  expect(`nothing of the guide over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/onepage-02-document${looked}.png` });

  // ── Written in, it saves itself into its file ───────────────────────────
  expect('nothing said on the guide written into its file', (await kept()) === GUIDE);
  await page.evaluate(() => {
    const root = document.querySelector('.topic-page[data-file] .topic-post .ProseMirror');
    const last = [...root.querySelectorAll('p')].at(-1);
    const range = document.createRange();
    range.selectNodeContents(last);
    range.collapse(false);
    root.focus();
    document.getSelection().removeAllRanges();
    document.getSelection().addRange(range);
  });
  await page.keyboard.type(' Twice.');
  await page.waitForFunction(() => document.querySelector('.topic-page[data-file] .topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 15000 });
  const written = await kept();
  expect(`its file to say what was typed and nothing else new, got ${JSON.stringify(written)}`, written === GUIDE.replace('goes out.', 'goes out. Twice.'));
  // Its title written in place is its file's heading.
  // Its title the end of its path, renamed in place there (card 848).
  await guide.locator('.topic-top button.topic-path-name').click();
  const title = guide.locator('.topic-top input.topic-path-field');
  await title.fill('Installing the shop');
  await title.press('Enter');
  // Said once its save is answered, which writes the file first.
  await page.waitForFunction(() => {
    const title = document.querySelector('.topic-page[data-file] .topic-top .topic-page-title');
    return title?.textContent.trim() === 'Installing the shop' && !title.querySelector('input');
  });
  expect(`its heading written, got ${JSON.stringify(await kept())}`, (await kept()).startsWith('# Installing the shop\n\n## Before'));

  // ── Its source marks the words said on, and a mark pressed opens them in its drawer ──
  const source = guide.locator('.topic-top').getByRole('button', { name: 'Source', exact: true });
  await source.click();
  const mark = page.locator('.cm-commented', { hasText: 'the shed' });
  await shown(mark, 'the words commented on marked in its source');
  expect('its source the file as it is', (await page.locator('.cm-content').innerText()).includes('# Installing the shop'));
  await mark.click();
  const aside = page.locator('.drawer[data-rest] .topic-words-aside .words-thread');
  await shown(aside.locator('.comment-words', { hasText: 'Which the shed?' }), 'the comment on the words marked in its source, in its drawer');
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Close', exact: true }).click();
  await shown(page.locator('.drawer'), 'the drawer put away', 'detached');
  await source.click();
  await shown(guide.locator('.topic-post .ProseMirror'), 'written in as its page again');

  // ── A block's Comment begins a reply to the page naming the block ──────
  await page.locator('.drawer, .drawer-leaving').waitFor({ state: 'detached' });
  await cli('page', 'discussion', 'shop-docs:guides:install', 'on');
  // The block's menu, by the keys, for the block the caret is in.
  await guide.locator('.topic-post .ProseMirror > p', { hasText: 'Weigh each crate' }).click();
  await page.keyboard.press('Control+/');
  await page.getByRole('menu', { name: 'Block' }).getByRole('menuitem', { name: 'Comment' }).click();
  const box = page.locator('.drawer[data-rest] .topic-talk').getByLabel('Reply to the page');
  await shown(box, "the page's box for a reply, in its drawer");
  await page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'Reply to the page');
  const begun = await box.inputValue();
  expect(`the reply begun naming the block, got ${JSON.stringify(begun)}`, begun.startsWith('On “Weigh each crate'));
  await box.fill('');
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.drawer, .drawer-leaving').waitFor({ state: 'detached' });

  // ── Its drawer: History is its file's, Details its file ─────────────────
  await guide.locator('.topic-top .topic-drawer-open').click();
  const drawer = page.locator('.drawer[data-rest] .topic-drawer');
  await shown(drawer, "the guide's drawer");
  await drawer.getByRole('tab', { name: /^History/ }).click();
  await shown(drawer.locator('.topic-history-who', { hasText: 'Not committed yet' }), 'its history, what its file says now not committed yet');
  await drawer.getByRole('tab', { name: 'Details', exact: true }).click();
  await shown(drawer.getByRole('switch', { name: 'Discussion', exact: true }), 'its discussion in its Details');
  await shown(drawer.locator('.doc-detail', { hasText: 'docs/guides/install.md' }), 'its file in its Details');
  await page.screenshot({ path: `${out}/onepage-03-details${looked}.png` });

  // ── Left before its file was read, its file is as it was ───────────────
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.drawer, .drawer-leaving').waitFor({ state: 'detached' });
  const before = await kept();
  const wrote = [];
  const heard = (request) => request.method() === 'PUT' && request.url().includes('/projects/shop/file') && wrote.push(request.postData());
  page.on('request', heard);
  let asked = 0;
  await page.route(/\/api\/projects\/shop\/file\?/, () => void (asked += 1));
  await page.goto(`${url}/shop/docs/guides/install.md`);
  await shown(guide, 'the guide, its file not read yet');
  await page.waitForFunction(() => document.querySelector('.topic-page[data-file] .ProseMirror'));
  expect('its file asked for and not answered', asked > 0);
  await page.locator('.tab', { hasText: 'The quince ledger' }).click();
  await shown(page.locator('.topic-page:not([data-file]) .topic-post .ProseMirror'), 'the page of a wiki in its place');
  await page.locator('.tab', { hasText: 'install.md' }).click();
  await shown(guide, 'the guide again');
  await page.goto(`${url}/page/The%20quince%20ledger`);
  await shown(page.locator('.topic-page:not([data-file]) .topic-post .ProseMirror'), 'the page of a wiki');
  await page.unroute(/\/api\/projects\/shop\/file\?/);
  page.off('request', heard);
  expect(`nothing written to a file that was never read, got ${JSON.stringify(wrote)}`, wrote.length === 0 && (await kept()) === before);

  // ── At a phone's width, the path of each stands whole beside or over its buttons ──
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await page.setViewportSize({ width: 390, height: 844 });
  for (const [address, what] of [[`${url}/shop/docs/guides/install.md`, 'the guide'], [`${url}/page/The%20quince%20ledger`, 'the page of a wiki']]) {
    await page.goto(address);
    await shown(page.locator('.topic-page:visible .topic-post .ProseMirror').first(), `${what} at a phone's width`);
    const ROW = '.view[data-focused="true"] .topic-page > .topic-top';
    const path = await page.locator(ROW).first().evaluate((row) => ({
      broken: [...row.querySelectorAll('.topic-path-page')].filter((one) => one.getClientRects().length > 1 || one.getBoundingClientRect().height > 2.2 * parseFloat(getComputedStyle(one).lineHeight || '20')).map((one) => one.textContent),
      wide: row.scrollWidth - row.clientWidth,
    }));
    expect(`${what}'s path whole at a phone's width, got ${JSON.stringify(path)}`, path.broken.length === 0 && path.wide <= 0);
    const crowded = await pageCrowded(page, ROW);
    expect(`nothing of ${what}'s top row over anything else at a phone's width: ${crowded.join('; ')}`, crowded.length === 0);
  }
  await page.screenshot({ path: `${out}/onepage-04-phone${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/onepage-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`onepage: all good; pictures in ${out}`);
