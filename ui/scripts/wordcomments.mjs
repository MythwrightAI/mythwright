// Comments on chosen words of a topic's article, as Google Docs has them.
//
//   DAEMON=../target/debug/factory node scripts/wordcomments.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Rollout), with
// an info box at its right. Words chosen have Comment on the bar over them;
// pressed, a card opens beside them in the page's right margin, by its
// boxes: to the right of the text, at the words' height, clear of the info
// box, inside the window. What is said there marks the words softly, and
// the card stays beside them. Ctrl and Alt and M begins one on other words
// the same way. A third on the same line as the first stands under it, and
// the cards follow their words as the page scrolls and as lines are put in
// above them. With the drawer open the page has no room beside the text,
// and a card opens in the drawer's Comments instead; at a phone's width
// too. Each is also in the drawer's Comments,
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
  '```infobox',
  'title: Rollout',
  'Begins: spring',
  'Regions: four',
  'Owner: platform',
  'Status: planned',
  '```',
  '',
  'We move to a staged rollout this spring.',
  '',
  'Each stage is watched for a week before the next begins.',
  '',
  'Customers see nothing change while it happens.',
  '',
  'Every service keeps its address, and every key still opens what it opened.',
  '',
  'The dashboards stay where they are.',
  '',
  'Support hears of each stage a day before it begins.',
  '',
  'Billing is not touched by any of it.',
  '',
  'Then the old servers are turned off, one region at a time.',
  '',
  'Nobody is asked to do anything before then.',
  '',
  // Enough after it for the page to scroll.
  ...Array.from({ length: 16 }, (_, at) => [`A note on stage ${at + 1}: nothing to do yet.`, '']).flat(),
].join('\n');

let failed = null;
// The page as it was when something was not as expected, kept as a picture beside the others.
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const rollout = JSON.parse((await cli('page', 'make', '--discussion', 'Rollout', '--body', ROLLOUT, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', rollout, '--json')).stdout).page?.data?.body ?? '';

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
        // In sight, as words somebody chooses are: the bar over them is drawn where they are.
        text.parentElement.scrollIntoView({ block: 'center' });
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

  /**
   * Chooses `words` and waits until they are what is chosen, with the bar over them: the editor given the keyboard
   * puts back the selection it had a moment later, so they are chosen again where it did.
   */
  const chosenNow = async (on, words) => {
    for (let tries = 0; tries < 3; tries++) {
      expect(`“${words}” in the article`, await choose(on, words));
      const now = await on
        .waitForFunction((words) => document.getSelection()?.toString() === words && document.querySelector('.select-bar:not([hidden])') !== null, words, { timeout: 3000 })
        .then(
          () => true,
          () => false,
        );
      if (now) return;
    }
    throw new Error(`expected “${words}” chosen, with the bar over them`);
  };

  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  shownLast = page;
  await page.goto(`${url}/topic/Rollout`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const article = page.locator(`.topic-page[data-topic="${rollout}"]`);
  const writer = article.locator('.topic-post .ProseMirror');
  await shown(writer.locator('p', { hasText: 'staged rollout' }), 'the article, written in place');
  const bar = page.locator('.select-bar:not([hidden])');
  // The card being written in: beside the words in the margin where the page has room, in the drawer's Comments where it has not.
  const card = page.locator('.topic-margin-card.active .words-thread, .topic-words-aside .words-thread');
  const inMargin = (words) => page.locator('.topic-margin-card', { has: page.locator('.words-thread-on', { hasText: words }) });
  /**
   * Waits for the margin's card on `words` to stand beside them, by the boxes: to the right of the article's text, at
   * the words' height or right under a box or another card, over no box and no other card, inside the window.
   */
  const beside = async (words, what) => {
    const fits = await page
      .waitForFunction(
        (words) => {
          const editor = document.querySelector('.topic-post .ProseMirror');
          const walk = document.createTreeWalker(editor, NodeFilter.SHOW_TEXT);
          let at = null;
          for (let text = walk.nextNode(); text && !at; text = walk.nextNode()) {
            const from = text.textContent.indexOf(words);
            if (from < 0) continue;
            const range = document.createRange();
            range.setStart(text, from);
            range.setEnd(text, from + words.length);
            at = range.getBoundingClientRect();
          }
          const cards = [...document.querySelectorAll('.topic-margin-card')].filter((one) => getComputedStyle(one).visibility === 'visible');
          const mine = cards.find((one) => one.querySelector('.words-thread-on')?.textContent.includes(words));
          if (!at || !mine) return false;
          const card = mine.getBoundingClientRect();
          const text = document.querySelector('.topic-article-main').getBoundingClientRect();
          const others = [...document.querySelectorAll('.topic-article-boxes > *'), ...cards.filter((one) => one !== mine)].map((one) => one.getBoundingClientRect());
          const over = others.some((one) => one.left < card.right && card.left < one.right && one.top < card.bottom && card.top < one.bottom);
          const under = others.some((one) => one.left < card.right && card.left < one.right && Math.abs(card.top - one.bottom - 8) <= 2);
          const was = window.besideWas;
          const now = `${card.top},${card.left},${at.top}`;
          window.besideWas = now;
          const ok = now === was && card.left >= text.right + 8 - 0.5 && card.right <= window.innerWidth && !over && (Math.abs(card.top - at.top) <= 2 || (card.top > at.top && under));
          return ok ? { card: card.toJSON(), words: at.toJSON() } : false;
        },
        words,
        { timeout: 10000, polling: 'raf' },
      )
      .catch(async () => {
        const seen = await page.evaluate(() => ({
          cards: [...document.querySelectorAll('.topic-margin-card')].map((one) => [one.textContent.slice(0, 30), one.getBoundingClientRect().toJSON()]),
          boxes: [...document.querySelectorAll('.topic-article-boxes > *')].map((one) => one.getBoundingClientRect().toJSON()),
          text: document.querySelector('.topic-article-main')?.getBoundingClientRect().toJSON(),
          width: window.innerWidth,
        }));
        throw new Error(`expected the card on “${words}” beside its words, clear of the boxes and inside the window: ${what}; saw ${JSON.stringify(seen)}`);
      });
    return fits.jsonValue();
  };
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

  // ── Comment on the bar over words chosen: a card beside them, in the margin ──
  await chosenNow(page, 'staged rollout');
  await bar.getByRole('button', { name: 'Comment', exact: true }).click();
  await shown(page.locator('.topic-margin-card.active .words-thread'), 'a card for a comment on the words chosen, in the margin beside them');
  await beside('staged rollout', 'a comment begun');
  expect('the card quoting the words', (await card.locator('.words-thread-on').textContent()).includes('staged rollout'));
  await comment('Which stages, and how long is each?');
  await shown(card.locator('.comment', { hasText: 'Which stages' }), 'the comment said, in its card');
  await shown(marked('staged rollout'), 'the words marked once a comment is said on them');
  await beside('staged rollout', 'a comment said');
  await laid(page, 'with a card open');
  await page.screenshot({ path: `${out}/wordcomments-01-card${looked}.png` });

  // ── Ctrl and Alt and M, on other words: each card beside its words ──────
  await page.keyboard.press('Escape');
  await shown(inMargin('staged rollout').locator('.comment', { hasText: 'Which stages' }), 'the first card still beside its words, put back among the others');
  expect('no box to answer in on a card not being written in', (await inMargin('staged rollout').getByRole('textbox').count()) === 0);
  await chosenNow(page, 'the old servers');
  await page.keyboard.press('Control+Alt+KeyM');
  await shown(card.locator('.words-thread-on', { hasText: 'the old servers' }), 'a card begun on the words chosen by Ctrl, Alt and M');
  await comment('Which servers are those?');
  await shown(marked('the old servers'), 'the second words marked');
  await beside('the old servers', 'the second card');
  await beside('staged rollout', 'the first card, beside the second');

  // ── Two on one line: the later stands under the earlier ─────────────────
  await page.keyboard.press('Escape');
  await chosenNow(page, 'this spring');
  await page.keyboard.press('Control+Alt+KeyM');
  await comment('Which spring?');
  await shown(marked('this spring'), 'the third words marked');
  await page.keyboard.press('Escape');
  await shown(inMargin('this spring').locator('.comment', { hasText: 'Which spring?' }), 'the third card saying what was said on its words');
  await shown(inMargin('staged rollout').locator('.comment', { hasText: 'Which stages' }), 'the first card still saying what was said on its words');
  const first = await beside('staged rollout', 'with another on its line');
  const third = await beside('this spring', 'on the same line as another');
  expect(`the later card under the earlier, got ${JSON.stringify([first.card, third.card])}`, third.card.top >= first.card.bottom + 7.5);
  await laid(page, 'with three cards in the margin');
  await page.screenshot({ path: `${out}/wordcomments-02-margin${looked}.png` });

  // ── The cards follow their words: as the page scrolls, and as lines are put in above them ──
  const before = await beside('the old servers', 'before the page scrolls');
  // What scrolls the article, scrolled by as much as a wheel would.
  const scroll = (by) =>
    page.evaluate((by) => {
      let at = document.querySelector('.topic-post');
      while (at && !(['auto', 'scroll'].includes(getComputedStyle(at).overflowY) && at.scrollHeight > at.clientHeight)) at = at.parentElement;
      at?.scrollBy(0, by);
      return at !== null;
    }, by);
  expect('the page scrolling', await scroll(160));
  const scrolled = await beside('the old servers', 'once the page scrolled');
  expect(`the card scrolled with its words, got ${JSON.stringify([before, scrolled])}`, Math.abs(scrolled.card.top - scrolled.words.top - (before.card.top - before.words.top)) <= 2 && scrolled.words.top < before.words.top);
  await scroll(-160);
  // Lines put in above the words by another door (an agent's whole text), which the page takes in.
  await cli('record', 'set', rollout, `body=${ROLLOUT.replace('Customers see nothing', 'A line put in.\n\nAnother line put in.\n\nCustomers see nothing')}`);
  await shown(writer.locator('p', { hasText: 'Another line put in.' }), 'the lines put in elsewhere, in the page');
  const moved = await beside('the old servers', 'once lines were put in above its words');
  expect('the words before the lines put in kept', (await writer.locator('p', { hasText: 'Customers see nothing change' }).count()) === 1);
  expect(`the card moved down with its words, got ${JSON.stringify([before, moved])}`, moved.words.top > before.words.top + 10);

  // ── In the drawer's Comments, quoting the words ─────────────────────────
  await page.keyboard.press('Escape');
  await inComments();
  await shown(said('staged rollout'), 'the comment in Comments, quoting its words');
  await shown(said('the old servers'), 'the second in Comments, quoting its words');
  await said('staged rollout').locator('button.topic-reply-on').click();
  await page.waitForFunction(() => document.getSelection()?.toString() === 'staged rollout', null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the page brought to the words, chosen, as their quote in Comments is pressed');
  });
  await page.screenshot({ path: `${out}/wordcomments-03-comments${looked}.png` });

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
  await page.screenshot({ path: `${out}/wordcomments-04-resolved${looked}.png` });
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

  // ── At a phone's width: no room beside the text, and the card in the drawer's Comments ──
  const small = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const phone = await small.newPage();
  phone.on('pageerror', (err) => problems.push(`phone: ${err.message}`));
  await phone.goto(`${url}/topic/Rollout`);
  await phone.getByLabel('Email').fill('ada@example.com');
  await phone.getByLabel('Password').fill('correct horse');
  await phone.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await shown(phone.locator('.topic-post .ProseMirror p', { hasText: 'Billing is not touched' }), 'the article on a phone');
  await chosenNow(phone, 'Billing');
  const onPhone = phone.locator('.select-bar:not([hidden])');
  await shown(onPhone, 'the bar over words chosen on a phone');
  await onPhone.getByRole('button', { name: 'Comment', exact: true }).tap();
  await shown(phone.locator('.topic-words-aside .words-thread'), "on a phone, the card in the drawer's Comments");
  expect('no card beside the text on a phone', (await phone.locator('.topic-margin-card').count()) === 0);
  await phone.screenshot({ path: `${out}/wordcomments-05-phone${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/wordcomments-failed${looked}.png` }).catch(() => undefined);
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
