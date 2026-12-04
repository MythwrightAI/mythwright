// Every box a comment or a reply is written in offers who can be named as
// an `@` is typed, as the composer does (`TagBox`), and a comment's words are
// drawn as a channel's message is.
//
//   DAEMON=../target/debug/factory node scripts/commentnames.mjs [out-dir]
//
// Ada owns the factory, with a project (Learn), an external agent (scout,
// joined from a terminal, whose inbox is read through the API as it) and a
// card. On an article's words, the margin card's box for a new comment
// offers scout as `@sc` is typed; chosen by the keyboard, it is written as
// a name, and the comment, with a link to another page in it, is said. The
// comment's link is drawn as a link, and its name as a mention; its words
// marked, the card is still the box it was written in, with the keyboard;
// scout is told in its inbox. The card's box for an answer offers scout
// too; so do the drawer's Comments, and a card's comments on the board. At
// a phone's width the card is in the drawer, and its box offers the same.
// The environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const data = join(out, 'commentnames-data');
const home = join(out, 'commentnames-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Learn');
  await cli('apply', 'std/board', '--project', 'learn');
  await cli('board', 'add', 'learn', 'Write the index');
  const invited = (await cli('agent', 'invite', 'scout', '--project', 'learn', '--template', 'helper')).stdout;
  const invitation = invited.match(/\S{24,}/)?.[0];
  if (!invitation) throw new Error(`expected an invitation, got ${invited}`);
  await cli('agent', 'join', invitation);
  const inboxOfScout = async () => (await cli('--as', 'scout', 'inbox', '--json')).stdout;
  const storage = JSON.parse((await cli('page', 'make', '--discussion', 'Storage', '--body', 'Pages are written to disk.', '--project', 'learn', '--json')).stdout).id;
  await cli('page', 'make', '--discussion', 'Indexes', '--body', 'A B-tree keeps its keys in order.', '--project', 'learn');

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
  const until = async (what, ok) => {
    for (let tries = 0; tries < 150; tries++) {
      if (await ok()) return;
      await new Promise((then) => setTimeout(then, 100));
    }
    throw new Error(`expected ${what}`);
  };
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/Indexes`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'keeps its keys' }), 'the article, written in place');
    return page;
  };
  /** Chooses `words` in the article, until they are chosen with the bar over them. */
  const choose = async (page, words) => {
    for (let tries = 0; tries < 3; tries++) {
      await page.evaluate((words) => {
        const root = document.querySelector('.topic-post .ProseMirror');
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let text = walk.nextNode(); text; text = walk.nextNode()) {
          const at = text.textContent.indexOf(words);
          if (at < 0) continue;
          root.focus();
          const range = document.createRange();
          range.setStart(text, at);
          range.setEnd(text, at + words.length);
          document.getSelection().removeAllRanges();
          document.getSelection().addRange(range);
          return;
        }
      }, words);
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
  /** Types `@sc` in `box` and waits for scout among those offered, then puts the list away. */
  const offersScout = async (page, box, what) => {
    await box.click();
    await box.pressSequentially('@sc');
    await shown(page.getByRole('listbox').getByRole('option', { name: /@scout/ }), `scout offered as @ is typed in ${what}`);
    await page.keyboard.press('Escape');
    await box.fill('');
  };

  // ── A new comment on words: scout offered, chosen by the keyboard, told ──
  const page = await signedIn({ viewport: { width: 1440, height: 900 } });
  await choose(page, 'keys in order');
  await page.locator('.select-bar:not([hidden])').getByRole('button', { name: 'Comment', exact: true }).click();
  const card = page.locator('.topic-margin-card.active .words-thread, .topic-words-aside .words-thread');
  const box = card.getByRole('textbox', { name: 'Add a comment' });
  await shown(box, "the new comment's box");
  await box.pressSequentially('Ask @sc');
  const offered = page.getByRole('listbox').getByRole('option', { name: /@scout/ });
  await shown(offered, 'scout offered as @sc is typed in the box of a new comment');
  expect('the first offered marked for the keyboard', (await offered.getAttribute('aria-selected')) === 'true');
  await page.screenshot({ path: `${out}/commentnames-01-offered${looked}.png` });
  await page.keyboard.press('Tab');
  await until('the name written in, chosen by Tab', async () => (await box.inputValue()) === 'Ask @scout ');
  await box.pressSequentially(`to read [Storage](topic:${storage}) first.`);
  const writtenIn = await box.elementHandle();
  await page.keyboard.press('Enter');
  const said = card.locator('.comment', { hasText: 'Ask' });
  await shown(said.locator('.comment-words a', { hasText: 'Storage' }), "the comment's link drawn as a link");
  expect('no Markdown of the link left in the words', !(await said.locator('.comment-words').textContent()).includes('](topic:'));
  await shown(said.locator('.comment-words .mention', { hasText: 'scout' }), "the name drawn as a mention");
  // Its words marked once what was said is read, the card stands for that: still the box it was written in, with the
  // keyboard. Drawn anew as they were marked, an answer begun in it lost the keyboard and the names offered.
  await page.waitForFunction(() => document.querySelector('.topic-margin-card.active')?.getAttribute('data-key')?.match(/^[0-9 ]+$/), null, { timeout: 10000 }).catch(() => {
    throw new Error("expected the card's words marked as what was said on them");
  });
  expect('the box the comment was written in still there with the keyboard, its words marked', await writtenIn.evaluate((area) => area.isConnected && document.activeElement === area));
  await until('scout told in its inbox', async () => (await inboxOfScout()).includes('Indexes'));
  // The article is made as tall as its lowest card in the frame after the card grows: asked of the layout once it is.
  const cutNow = () =>
    page.evaluate(() => {
      const card = document.querySelector('.topic-margin-card.active')?.getBoundingClientRect();
      const article = document.querySelector('.topic-article')?.getBoundingClientRect();
      return card && article ? card.bottom - article.bottom : null;
    });
  await page
    .waitForFunction(
      () => {
        const card = document.querySelector('.topic-margin-card.active')?.getBoundingClientRect();
        const article = document.querySelector('.topic-article')?.getBoundingClientRect();
        return card !== undefined && article !== undefined && card.bottom <= article.bottom;
      },
      null,
      { timeout: 10000 },
    )
    .catch(async () => {
      throw new Error(`expected the card beside a short article not cut off at its foot, it is ${await cutNow()}px past it`);
    });
  await page.screenshot({ path: `${out}/commentnames-02-said${looked}.png` });

  // ── The answer's box on the card, the drawer's Comments, a card's comments ──
  await shown(box, "the card's box for an answer, once the comment is said");
  await offersScout(page, box, "the card's box for an answer");
  await page.keyboard.press('Escape');
  await page.locator('.topic-top').getByRole('button', { name: 'Details, comments and history' }).click();
  await page.getByRole('tab', { name: /Comments/ }).click();
  await offersScout(page, page.getByRole('textbox', { name: 'Reply to the page' }), "the drawer's Comments");
  await page.evaluate(() => (location.hash = '#/board/learn'));
  await page.locator('.board .card', { hasText: 'Write the index' }).click();
  const drawer = drawerAtRest(page);
  await drawer.getByRole('tab', { name: /^Comments/ }).click();
  await offersScout(page, drawer.getByLabel('Say something on this card'), "a card's comments");

  // ── At a phone's width: the card in the drawer, its box offering the same ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await choose(phone, 'B-tree');
  await phone.locator('.select-bar:not([hidden])').getByRole('button', { name: 'Comment', exact: true }).tap();
  const small = phone.locator('.topic-words-aside .words-thread').getByRole('textbox', { name: 'Add a comment' });
  await shown(small, "on a phone, the new comment's box in the drawer");
  await offersScout(phone, small, "a new comment's box on a phone");
  await phone.screenshot({ path: `${out}/commentnames-03-phone${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/commentnames-failed${looked}.png` }).catch(() => undefined);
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
