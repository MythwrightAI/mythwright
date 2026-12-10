// Words anywhere on a topic's page take comments, as its article's do:
// its References, a table drawn in it, its info box (`views/pagewords.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/pagewords.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Latency) with
// a source, a table and an info box. Words chosen in its References have
// the bar over them with Comment alone; what is said there is marked on
// them, its card beside them in the margin. Words of a table's cell are
// commented on by Ctrl, Alt and M, and words of a row of the info box by
// Comment, each card in the margin clear of the box. After a reload each
// is marked where it was, and after a line is put in above them by another
// door too. At a phone's width a card opens in the drawer's Comments. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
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
const data = join(out, 'pagewords-data');
const home = join(out, 'pagewords-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const ARTICLE = [
  '```infobox',
  'title: Latency',
  'Owner: the platform team',
  '```',
  '',
  'A request crosses regions at a cost.[^1]',
  '',
  '| Region | Round trip |',
  '|:-------|-----------:|',
  '| us-east | 80 |',
  '| eu-west | 140 |',
  '',
  'Nothing is cached across regions yet.',
  '',
  '[^1]: Knuth, The Art of Computer Programming, volume three.',
  '',
].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Latency', '--body', ARTICLE, '--json')).stdout).id;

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/Latency`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'crosses regions' }), 'the article, written in place');
    return page;
  };
  /** Chooses `words` in what `within` finds, and waits for the bar over them that offers Comment alone. */
  const choose = async (page, within, words) => {
    const bar = page.locator('.page-words-bar:not([hidden])');
    for (let tries = 0; tries < 3; tries++) {
      const there = await page.evaluate(
        ([within, words]) => {
          const root = document.querySelector(within);
          if (!root) return false;
          const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
          for (let text = walk.nextNode(); text; text = walk.nextNode()) {
            const at = text.textContent.indexOf(words);
            if (at < 0) continue;
            const range = document.createRange();
            range.setStart(text, at);
            range.setEnd(text, at + words.length);
            document.getSelection().removeAllRanges();
            document.getSelection().addRange(range);
            return true;
          }
          return false;
        },
        [within, words],
      );
      expect(`“${words}” in ${within}`, there);
      if (await bar.waitFor({ timeout: 3000 }).then(() => true, () => false)) return bar;
    }
    throw new Error(`expected the bar over “${words}”`);
  };
  /** How many words outside the editor are marked, as the browser's highlights hold them. */
  const marks = (page) => page.evaluate(() => ['commented-elsewhere', 'commented-elsewhere-open'].reduce((sum, name) => sum + (CSS.highlights.get(name)?.size ?? 0), 0));
  const card = (page) => page.locator('.topic-margin-card.active .words-thread, .topic-words-aside .words-thread');
  const say = async (page, words) => {
    const box = card(page).getByRole('textbox', { name: 'Add a comment' });
    await shown(box, 'the box of a new comment');
    await box.fill(words);
    await box.press('Enter');
    await shown(card(page).locator('.comment', { hasText: words }), `“${words}” said`);
    // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
    await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });
  };
  const until = async (page, what, ok) => {
    await page.waitForFunction(ok, null, { timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };

  // ── References: the bar with Comment alone, the comment marked, its card beside it ──
  const page = await signedIn({ viewport: { width: 1440, height: 900 } });
  const bar = await choose(page, '.topic-references', 'Art of Computer Programming');
  expect('Comment on the bar over words of the References', await bar.getByRole('button', { name: 'Comment', exact: true }).isVisible());
  expect('and no Bold, the words being written nowhere here', !(await bar.getByRole('button', { name: 'Bold', exact: true }).isVisible()));
  await bar.getByRole('button', { name: 'Comment', exact: true }).click();
  await shown(page.locator('.topic-margin-card.active'), "a card for the References' words, in the margin");
  await say(page, 'Which edition?');
  await until(page, 'the words marked', () => ['commented-elsewhere', 'commented-elsewhere-open'].some((name) => (CSS.highlights.get(name)?.size ?? 0) > 0));
  const beside = await page.evaluate(() => {
    const words = [...CSS.highlights.get('commented-elsewhere-open') ?? CSS.highlights.get('commented-elsewhere')][0].getBoundingClientRect();
    const one = document.querySelector('.topic-margin-card.active').getBoundingClientRect();
    const text = document.querySelector('.topic-article-main').getBoundingClientRect();
    return { left: one.left >= text.right, top: Math.abs(one.top - words.top) <= 2, right: one.right <= window.innerWidth };
  });
  expect(`the card beside the References' words, got ${JSON.stringify(beside)}`, beside.left && beside.top && beside.right);
  await page.screenshot({ path: `${out}/pagewords-01-references${looked}.png` });
  await page.keyboard.press('Escape');

  // ── A table's cell, by Ctrl, Alt and M ──────────────────────────────────
  await choose(page, '.topic-post .writer-drawn[data-drawn="table"]', 'us-east');
  await page.keyboard.press('Control+Alt+KeyM');
  await shown(page.locator('.topic-margin-card.active .words-thread-on', { hasText: 'us-east' }), "a card for a table cell's words");
  await say(page, 'Measured when?');
  await page.keyboard.press('Escape');

  // ── A row of the info box ───────────────────────────────────────────────
  const boxed = await choose(page, '.topic-article-boxes', 'the platform team');
  await boxed.getByRole('button', { name: 'Comment', exact: true }).click();
  await say(page, 'Which team, by name?');
  const clear = await page.evaluate(() => {
    const one = document.querySelector('.topic-margin-card.active').getBoundingClientRect();
    return [...document.querySelectorAll('.topic-article-boxes > *')].every((box) => {
      const at = box.getBoundingClientRect();
      return at.right <= one.left || one.right <= at.left || at.bottom <= one.top || one.bottom <= at.top;
    });
  });
  expect("the info box's card clear of the box", clear);
  await page.keyboard.press('Escape');
  await until(page, 'three words marked outside the editor', () => ['commented-elsewhere', 'commented-elsewhere-open'].reduce((sum, name) => sum + (CSS.highlights.get(name)?.size ?? 0), 0) === 3);
  expect('three cards in the margin', (await page.locator('.topic-margin-card').count()) === 3);
  const wrong = await pageCrowded(page, '.topic-page');
  expect(`nothing of the page over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  await page.screenshot({ path: `${out}/pagewords-02-three${looked}.png` });

  // ── After a reload, and after a line put in above them by another door ──
  await page.reload();
  await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'crosses regions' }), 'the article after a reload');
  await until(page, 'the three marked after a reload', () => (CSS.highlights.get('commented-elsewhere')?.size ?? 0) === 3);
  await cli('record', 'set', topic, `body=${ARTICLE.replace('A request crosses', 'A line put in above.\n\nA request crosses')}`);
  await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'A line put in above.' }), 'the line put in elsewhere');
  await until(page, 'the three marked after the line was put in', () => (CSS.highlights.get('commented-elsewhere')?.size ?? 0) === 3);
  expect('three cards in the margin still', (await page.locator('.topic-margin-card').count()) === 3);
  expect('each count read', (await marks(page)) === 3);

  // ── At a phone's width: the card in the drawer ──────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await until(phone, 'the three marked on a phone', () => (CSS.highlights.get('commented-elsewhere')?.size ?? 0) === 3);
  const small = await choose(phone, '.topic-references', 'volume three');
  await small.getByRole('button', { name: 'Comment', exact: true }).tap();
  await shown(phone.locator('.topic-words-aside .words-thread'), "on a phone, the card in the drawer's Comments");
  await phone.screenshot({ path: `${out}/pagewords-03-phone${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/pagewords-failed${looked}.png` }).catch(() => undefined);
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
