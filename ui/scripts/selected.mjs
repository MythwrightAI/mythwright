// Comments on a selection of a document's text: words
// chosen in the block editor by dragging, with nothing drawn under the
// pointer while it is held and a bar with Comment over them once it lets
// go; the comment begun there, opened beside the text in the margin where
// the page has room, written and sent; the words marked, pointed at with
// nothing moved, pressed open again and drawn as the open one; at 1280,
// 1440 and 1600 wide the page having made room beside its column before
// anything is pressed, so that a mark pressed stays under the pointer and
// nothing moves as its card opens or is put away; one said from a terminal marked
// on the page with nothing read again; the text edited round the words and
// saved, the mark still on them; the file's source marking the same words,
// a mark pressed there opening its comments in the page's drawer (a
// library's document is a page, card 735); the words rewritten, the comment listed in the
// drawer's Comments saying what it was about and that it is no longer
// there, never dropped; the page as published drawing no marks, every
// comment listed there saying what it is on; a narrow tab, where a comment
// begun opens in the drawer; nothing of it over anything else or scrolling
// sideways at three widths and a phone's, where a mark tapped opens in the
// drawer, which has the screen; and the other of dark and light.
//
//   DAEMON=../target/debug/factory node scripts/selected.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// comments on selected words of a library's document, a page (Comment on the bar over
// them), marks, the page's margin cards, its Source marking the same words and opening
// them in the drawer, words rewritten said no longer there, none drawn as published, the
// drawer in a narrow window (the page's title on a line of its own over its buttons,
// nothing over anything, card 1263) and on a phone.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { DRAWER_AT_REST } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'selected-data');
const home = join(out, 'selected-home');
const scheme = process.env.SCHEME ?? 'dark';
const other = scheme === 'dark' ? 'light' : 'dark';

const TEXT = `# Installing it

Read this first, all of it.

## On Linux

Then run the second step, which is short.
It takes a **minute**, no more.

## On Windows

Use the installer, and wait for it.
`;
const RECORD = 'shop-docs:install';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
// What the page showed where it failed.
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  const file = join(docs, 'install.md');
  await writeFile(file, TEXT);
  await cli('apply', 'std/docs', '--project', 'shop');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1800, height: 900 }, colorScheme: scheme });
  const page = await context.newPage();
  lastPage = page;
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav').getByRole('button', { name: 'Docs', exact: true }).click();
  // In a tab of its own, as Ctrl opens it: a press alone peeks at it in the drawer (card 872, docpeek.mjs).
  await page.locator('.library-line', { hasText: 'Installing it' }).locator('.rows-line').click({ modifiers: ['Control'] });
  // A library's document is a page (card 735): its words in the page's editor, its title its heading.
  const article = page.locator('.topic-page[data-file="docs/install.md"]');
  const WRITER = '.topic-page[data-file="docs/install.md"] .topic-post .ProseMirror';
  const doc = page.locator(WRITER);
  await doc.locator('p', { hasText: 'Read this first' }).waitFor();
  // Nothing of its properties is on the page (they are in its drawer's Details, card 840), so nothing read after its text moves it.
  // The page's bar over words chosen in its editor (a page has another for words chosen elsewhere on it).
  const bar = page.locator('.select-bar:not(.page-words-bar)');
  const card = page.locator('.topic-margin-card.active');
  const marks = doc.locator('.commented');
  // The gear at the end of the page's top row, which opens and puts away its drawer.
  const gear = article.locator('.topic-top .topic-drawer-open');
  const tools = page.locator(DRAWER_AT_REST);
  const talk = tools.locator('.topic-talk');
  const onWords = (words) => talk.locator('.topic-reply.on-words', { has: page.locator('.topic-reply-on q', { hasText: words }) });
  const openComments = async () => {
    if ((await gear.getAttribute('aria-expanded')) !== 'true') await gear.click();
    await tools.getByRole('tab', { name: /^Comments/ }).click();
  };
  const putAway = async () => {
    await tools.getByRole('button', { name: 'Close', exact: true }).click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
    await page.locator('.drawer-leaving').waitFor({ state: 'detached' });
  };
  // A page saves itself, and at once on Ctrl and S: the mark by its title says when all of it is.
  const saved = () => article.locator('.topic-top .topic-saved[data-said="Saved"]').waitFor({ state: 'attached' });

  /** Where `needle` is in the block of the editor that says `inside`: the first and last boxes of its words. */
  const wordsAt = (needle, inside, root = WRITER) =>
    page.evaluate(
      ([needle, inside, root]) => {
        const block = [...document.querySelector(root).querySelectorAll('p, h1, h2, h3, li')].find((one) => one.textContent.includes(inside));
        const walk = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
        for (let text = walk.nextNode(); text; text = walk.nextNode()) {
          const at = text.textContent.indexOf(needle);
          if (at < 0) continue;
          const range = document.createRange();
          range.setStart(text, at);
          range.setEnd(text, at + needle.length);
          const boxes = [...range.getClientRects()].map(({ x, y, width, height }) => ({ x, y, width, height }));
          return { first: boxes[0], last: boxes.at(-1) };
        }
        return null;
      },
      [needle, inside, root],
    );
  /** Chooses words as a person does, by dragging over them; while the pointer is held nothing is drawn over them. */
  const choose = async (needle, inside) => {
    const at = await wordsAt(needle, inside);
    expect(`"${needle}" in the block that says "${inside}"`, at);
    await page.mouse.move(at.first.x + 1, at.first.y + at.first.height / 2);
    await page.mouse.down();
    await page.mouse.move(at.last.x + at.last.width / 2, at.last.y + at.last.height / 2, { steps: 4 });
    await page.mouse.move(at.last.x + at.last.width - 1, at.last.y + at.last.height / 2, { steps: 2 });
    expect('no bar while the pointer is held', await bar.isHidden());
    await page.mouse.up();
    await bar.waitFor();
    return at;
  };
  const box = (one) => one.boundingBox();
  const crowded = async (where, within = 'body') => {
    const said = await pageCrowded(page, within);
    expect(`nothing over anything else ${where}: ${said.join('; ')}`, said.length === 0);
  };

  // ---- words chosen, and a comment begun on them, in the page's margin ------------------
  const chosenAt = await choose('the second step', 'which is short. It takes');
  const barBox = await box(bar);
  expect(`the bar over the words and not on them, at ${JSON.stringify(barBox)}`, barBox.y + barBox.height <= chosenAt.first.y + 0.5);
  expect('the bar in the window', barBox.x >= 0 && barBox.x + barBox.width <= 1800);
  await page.screenshot({ path: `${out}/selected-1-chosen.png` });
  await bar.getByRole('button', { name: 'Comment' }).click();
  await card.locator('.words-thread').waitFor();
  const column = await box(doc);
  const cardBox = await box(card);
  expect(`the card beside the text and over none of it, at ${JSON.stringify(cardBox)} with the text at ${JSON.stringify(column)}`, cardBox.x >= column.x + column.width);
  expect('the card saying what it is on', (await card.locator('.words-thread-on').textContent()) === 'the second step');
  await page.waitForFunction(() => document.activeElement?.closest('.topic-margin-card') && document.activeElement.getAttribute('aria-label') === 'Add a comment');
  await page.keyboard.type('Which step is the second?');
  await page.keyboard.press('Enter');
  await card.locator('.comment-words', { hasText: 'Which step is the second?' }).waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });
  await marks.first().waitFor();
  expect(`the mark over the words, reading "${await marks.first().textContent()}"`, (await marks.first().textContent()) === 'the second step');
  const marked = await marks.first().evaluate((one) => one.closest('p').textContent);
  expect(`the words marked where they were chosen, in "${marked}"`, marked.includes('It takes'));
  expect('no drawer opened beside the document for it', (await page.locator('.drawer').count()) === 0);
  await crowded('with the card open');
  await page.screenshot({ path: `${out}/selected-2-marked.png` });
  // The file holds nothing of it.
  expect('the file as it was', (await readFile(file, 'utf8')) === TEXT);

  // ---- the mark pressed opens its card again ------------------------------------------------
  await page.keyboard.press('Escape');
  await card.waitFor({ state: 'detached' });
  await marks.first().click();
  await card.locator('.comment-words', { hasText: 'Which step is the second?' }).waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });

  // ---- one said from a terminal, on a page that is not read again ---------------------------
  await cli('record', 'comment', RECORD, '--on', 'no more', '--before', 'minute, ', '--under', 'On Linux', 'Is', 'it', 'really?');
  await page.waitForFunction((root) => [...document.querySelectorAll(`${root} .commented`)].some((one) => one.textContent === 'no more'), WRITER);

  // ---- the text edited round the words, and saved ------------------------------------------
  const start = await wordsAt('Then run', 'It takes');
  await page.mouse.click(start.first.x + 1, start.first.y + start.first.height / 2);
  await page.keyboard.press('Home');
  await page.keyboard.type('Once it is down, ');
  await page.keyboard.press('Control+s');
  await saved();
  await page.waitForFunction(() => {
    const mark = [...document.querySelectorAll('.topic-page[data-file] .topic-post .commented')].find((one) => one.textContent === 'the second step');
    return mark?.closest('p')?.textContent.startsWith('Once it is down');
  });
  expect('the edit in the file', (await readFile(file, 'utf8')).includes('Once it is down, Then run the second step'));

  // Every comment marked in the text, listed in the drawer's Comments, each saying what it is on.
  await openComments();
  await onWords('no more').waitFor();
  await onWords('the second step').waitFor();
  await crowded('with the drawer open');
  await page.screenshot({ path: `${out}/selected-9-listed.png` });
  await putAway();

  // ---- the file's source marks the same words ---------------------------------------------
  const source = article.locator('.topic-top').getByRole('button', { name: 'Source', exact: true });
  await source.click();
  const sourceMarks = page.locator('.cm-commented');
  await sourceMarks.first().waitFor();
  const inSource = await sourceMarks.allTextContents();
  expect(`the source marking the same words, got ${JSON.stringify(inSource)}`, inSource.includes('the second step') && inSource.includes('no more'));
  await page.screenshot({ path: `${out}/selected-3-source.png` });
  await sourceMarks.filter({ hasText: 'the second step' }).click();
  await tools.waitFor();
  await tools.locator('.words-thread .comment-words', { hasText: 'Which step is the second?' }).waitFor();
  expect('Comments to be the tab showing', (await tools.getByRole('tab', { name: /^Comments/ }).getAttribute('aria-selected')) === 'true');
  await crowded('with a mark of the source opened in the drawer');
  // Its card put away, every comment is still there under it.
  await tools.getByRole('button', { name: 'Close the comments', exact: true }).click();
  await tools.locator('.words-thread').waitFor({ state: 'detached' });
  await onWords('no more').waitFor();
  await putAway();

  // ---- the words rewritten: the comment stands over the text, never dropped ----------------
  await source.click();
  await marks.first().waitFor();
  // Written in as its page again with nothing chosen: a press in its text puts away what was chosen before.
  await doc.locator('p', { hasText: 'Use the installer' }).click();
  await bar.waitFor({ state: 'hidden' });
  await choose('second step', 'Once it is down');
  await page.keyboard.type('next one');
  await page.keyboard.press('Control+s');
  await saved();
  await openComments();
  const gone = onWords('the second step');
  await gone.waitFor();
  expect(`the comment saying its words are no longer there, got "${await gone.locator('.topic-reply-on').textContent()}"`, (await gone.locator('.topic-reply-on').textContent()).includes('no longer there'));
  expect('no mark on words that are gone', (await marks.allTextContents()).every((words) => words !== 'the second step'));
  await crowded('with a comment whose words are gone');
  await page.screenshot({ path: `${out}/selected-4-rewritten.png` });

  // ---- the page as it is published draws no marks -------------------------------------------
  await tools.getByRole('tab', { name: 'Details', exact: true }).click();
  await tools.getByRole('button', { name: 'Preview as published', exact: true }).click();
  await page.locator('iframe.page-frame').waitFor();
  expect('no mark on the page as it is published', (await page.locator('.commented, .cm-commented').count()) === 0);
  await tools.getByRole('tab', { name: /^Comments/ }).click();
  await onWords('no more').waitFor();
  // Put away by its arrow, which lies over the page's top row as over every page's; then written in again.
  await putAway();
  await article.locator('.topic-top').getByRole('button', { name: 'Preview', exact: true }).click();
  await marks.first().waitFor();

  // ---- a narrow window, where a comment opens in the drawer -------------------------------
  for (const width of [1800, 1280, 860]) {
    await page.setViewportSize({ width, height: 860 });
    await crowded(`at ${width} wide`);
  }
  await choose('the installer', 'Use the installer');
  await bar.getByRole('button', { name: 'Comment' }).click();
  await tools.waitFor();
  expect('no card in the margin of a narrow window', (await card.count()) === 0);
  await page.waitForFunction(() => document.activeElement?.closest('.drawer .words-thread') && document.activeElement.getAttribute('aria-label') === 'Add a comment');
  await page.keyboard.type('Which installer?');
  await page.keyboard.press('Enter');
  await tools.locator('.words-thread .comment-words', { hasText: 'Which installer?' }).waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });
  await crowded('with a comment begun in the drawer of a narrow window');
  await page.screenshot({ path: `${out}/selected-5-narrow.png` });
  await putAway();

  // ---- a phone -----------------------------------------------------------------------
  const phone = await browser.newContext({ storageState: await context.storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await phone.newPage();
  small.on('pageerror', (err) => problems.push(`at a phone's width: ${err.message}`));
  await small.goto(url);
  // The page as it is drawn: a copy of it in a tab not shown is there too, hidden.
  const smallMark = small.locator(`${WRITER} .commented:visible`, { hasText: /^no m/ }).first();
  await smallMark.waitFor();
  const phoneSaid = await pageCrowded(small);
  expect(`nothing over anything else on a phone: ${phoneSaid.join('; ')}`, phoneSaid.length === 0);
  await smallMark.tap();
  await small.locator(DRAWER_AT_REST).locator('.words-thread .comment-words', { hasText: 'Is it really?' }).waitFor();
  const phoneDrawer = await pageCrowded(small, '.drawer');
  expect(`nothing over anything else in the document's drawer on a phone: ${phoneDrawer.join('; ')}`, phoneDrawer.length === 0);
  await small.screenshot({ path: `${out}/selected-6-phone.png` });

  // ---- the other of dark and light ------------------------------------------------------
  const lit = await browser.newContext({ storageState: await context.storageState(), viewport: { width: 1800, height: 900 }, colorScheme: other });
  const light = await lit.newPage();
  light.on('pageerror', (err) => problems.push(`in ${other}: ${err.message}`));
  await light.goto(`${url}/shop/docs/install.md`);
  // Another page of Ada's has its cursor in these words, which splits their mark round it: their start is pressed.
  const lightMark = light.locator(`${WRITER} .commented:visible`, { hasText: /^no m/ }).first();
  await lightMark.waitFor();
  await lightMark.click();
  await light.locator('.topic-margin-card .comment-words, .drawer .words-thread .comment-words', { hasText: 'Is it really?' }).first().waitFor();
  await light.screenshot({ path: `${out}/selected-7-${other}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/selected-failed.png` }).catch(() => {});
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
