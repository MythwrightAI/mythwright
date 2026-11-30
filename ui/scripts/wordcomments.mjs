// Comments on chosen words of a topic's article, as Google Docs has them.
//
//   DAEMON=../target/debug/factory node scripts/wordcomments.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Rollout).
// Words chosen have Comment on the bar over them; pressed, a card opens
// beside them (or in the drawer's Comments, where the page has no room),
// and what is said there marks the words softly. Ctrl and Alt and M begins
// one on other words the same way. Each is also in the drawer's Comments,
// quoting its words: pressed, the page is brought to them, chosen. A mark
// pressed opens its card again, and an answer there is drawn in Comments
// under what it answers. Resolve puts the card away and the words are
// marked no more, and the comment stays in Comments, resolved; Reopen
// there marks them again. Words taken out of the article (by another door)
// leave their comment in Comments, saying they are no longer there. The
// article's text holds nothing of any of it. The environment variables are
// those of walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const data = join(out, 'wordcomments-data');
const home = join(out, 'wordcomments-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const ROLLOUT = [
  'We move to a staged rollout this spring.',
  '',
  'Then the old servers are turned off, one region at a time.',
  '',
  'Nobody is asked to do anything before then.',
  '',
].join('\n');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const rollout = JSON.parse((await cli('topic', 'make', 'Rollout', '--body', ROLLOUT, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('topic', 'show', rollout, '--json')).stdout).topic?.data?.body ?? '';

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
    await locator.waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const gone = async (locator, what) => {
    await locator.waitFor({ state: 'detached', timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.topic-page');
    expect(`nothing of the page over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => [document.documentElement, document.querySelector('.topic-page')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };
  /** Chooses `words` in the article's editor, as the browser's selection, with the keyboard in it. */
  const choose = (on, words) =>
    on.evaluate((words) => {
      const root = document.querySelector('.topic-post .ProseMirror');
      const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
      for (let text = walk.nextNode(); text; text = walk.nextNode()) {
        const at = text.textContent.indexOf(words);
        if (at < 0) continue;
        root.focus();
        const range = document.createRange();
        range.setStart(text, at);
        range.setEnd(text, at + words.length);
        const selection = document.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
        return true;
      }
      return false;
    }, words);

  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/topic/Rollout`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const article = page.locator(`.topic-page[data-topic="${rollout}"]`);
  const writer = article.locator('.topic-post .ProseMirror');
  await shown(writer.locator('p', { hasText: 'staged rollout' }), 'the article, written in place');
  const bar = page.locator('.select-bar:not([hidden])');
  // A card opened: beside the words where the page has room, in the drawer's Comments where it has not.
  const card = page.locator('.writer-card .words-thread, .topic-words-aside .words-thread');
  const marked = (words) => writer.locator('.commented', { hasText: words });
  const talk = page.locator('.topic-talk');
  const said = (words) => talk.locator('.topic-reply.on-words', { has: page.locator('.topic-reply-on q', { hasText: words }) });
  // The drawer's Comments, opened where it is not (Escape puts a drawer away).
  const inComments = async () => {
    if (await talk.isVisible()) return;
    if (!(await page.locator('.topic-drawer').isVisible())) await article.getByRole('button', { name: 'Details, comments and history' }).click();
    await page.getByRole('tab', { name: /Comments/ }).click();
    await shown(talk, "the drawer's Comments");
  };
  const comment = async (words) => {
    const box = card.getByRole('textbox', { name: 'Add a comment' });
    await shown(box, `the card's box for a comment on “${words}”`);
    await box.fill(words);
    await box.press('Enter');
  };

  // ── Comment on the bar over words chosen ────────────────────────────────
  expect('the words chosen', await choose(page, 'staged rollout'));
  await shown(bar, 'the bar over the words chosen');
  await bar.getByRole('button', { name: 'Comment', exact: true }).click();
  await shown(card, 'a card for a comment on the words chosen');
  expect('the card quoting the words', (await card.locator('.words-thread-on').textContent()).includes('staged rollout'));
  await comment('Which stages, and how long is each?');
  await shown(card.locator('.comment', { hasText: 'Which stages' }), 'the comment said, in its card');
  await shown(marked('staged rollout'), 'the words marked once a comment is said on them');
  await laid(page, 'with a card open');
  await page.screenshot({ path: `${out}/wordcomments-01-card${looked}.png` });

  // ── Ctrl and Alt and M, on other words ──────────────────────────────────
  await page.keyboard.press('Escape');
  expect('other words chosen', await choose(page, 'the old servers'));
  await page.keyboard.press('Control+Alt+KeyM');
  await shown(card.locator('.words-thread-on', { hasText: 'the old servers' }), 'a card begun on the words chosen by Ctrl, Alt and M');
  await comment('Which servers are those?');
  await shown(marked('the old servers'), 'the second words marked');

  // ── In the drawer's Comments, quoting the words ─────────────────────────
  await page.keyboard.press('Escape');
  await inComments();
  await shown(said('staged rollout'), 'the comment in Comments, quoting its words');
  await shown(said('the old servers'), 'the second in Comments, quoting its words');
  await said('staged rollout').locator('button.topic-reply-on').click();
  await page.waitForFunction(() => document.getSelection()?.toString() === 'staged rollout', null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the page brought to the words, chosen, as their quote in Comments is pressed');
  });
  await page.screenshot({ path: `${out}/wordcomments-02-comments${looked}.png` });

  // ── A mark opens its card; an answer there is under it in Comments ──────
  await page.keyboard.press('Escape');
  await marked('staged rollout').first().click();
  await shown(card.locator('.comment', { hasText: 'Which stages' }), "the mark's card, opened by pressing it");
  await comment('Two: a tenth, then the rest.');
  await shown(card.locator('.comment', { hasText: 'Two: a tenth' }), 'the answer in the card');
  const resolveIt = card.getByRole('button', { name: 'Resolve', exact: true });
  await inComments();
  await shown(said('staged rollout').locator('.topic-replies-under .topic-reply', { hasText: 'Two: a tenth' }), 'the answer drawn under what it answers in Comments');

  // ── Resolved: the card goes, the words are marked no more, it stays in Comments ──
  if (!(await resolveIt.isVisible())) await marked('staged rollout').first().click();
  await resolveIt.click();
  await gone(card.locator('.words-thread-on', { hasText: 'staged rollout' }), 'the card put away once resolved');
  await gone(marked('staged rollout'), 'the words marked no more once resolved');
  await shown(marked('the old servers'), 'the other words still marked');
  await inComments();
  await shown(said('staged rollout').locator('.topic-resolved-mark'), 'the comment still in Comments, said to be resolved');
  await page.screenshot({ path: `${out}/wordcomments-03-resolved${looked}.png` });
  await said('staged rollout').getByRole('button', { name: 'Reopen', exact: true }).first().click();
  await shown(marked('staged rollout'), 'the words marked again once it is opened again');
  await gone(said('staged rollout').locator('.topic-resolved-mark'), 'no longer said to be resolved');

  // ── Words taken out elsewhere: the comment stays, saying so ─────────────
  await inComments();
  await cli('record', 'set', rollout, `body=${ROLLOUT.replace('Then the old servers are turned off, one region at a time.', 'Then each region is moved over.')}`);
  await shown(said('the old servers').locator('.topic-reply-on.gone', { hasText: 'about words no longer there' }), 'the comment on words taken out saying they are no longer there');
  await gone(marked('the old servers'), 'no mark where the words are gone');
  await laid(page, 'with Comments open');

  // ── Nothing of it in the article's text ─────────────────────────────────
  const body = await bodyNow();
  expect(`the article's text holding nothing of the comments, got ${JSON.stringify(body)}`, !/commented|Which stages|data-|<mark|<span/.test(body) && body.includes('We move to a staged rollout this spring.'));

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
