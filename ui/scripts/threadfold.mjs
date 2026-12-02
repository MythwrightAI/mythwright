// Threads of comments fold (`views/threadfolded.tsx`, `threadfold.ts`).
//
//   DAEMON=../target/debug/factory node scripts/threadfold.mjs [out-dir]
//
// Ada's article has two stretches of words commented on. On the first, a
// thread of four: drawn folded in its card in the margin, its first
// comment, "1 more", the one that names her and its newest; the one
// folded away is not drawn. On the second, one long comment: its first
// lines, cut, and Show more. "1 more" unfolds the thread and Fold folds
// it again; Show more shows the long comment whole and Show less cuts it
// again; each time the cards in the margin stand clear of each other, the
// second moving down as the first grows. Unfolded and shown whole, both
// stay so as the page is read again. By the keyboard, the command "Fold
// or unfold the comments here" from the palette folds the thread that
// has it. The drawer's Comments fold the same thread the same way. At a
// phone's width, where the cards are in the drawer, the same. The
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
const data = join(out, 'threadfold-data');
const home = join(out, 'threadfold-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const LONG = Array.from({ length: 14 }, (_, at) => `Line ${at + 1} of a long comment on how the crates are counted.`).join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const body = [
    'A ledger of quinces is kept by the season, each crate weighed as it comes in.',
    'Whoever keeps it writes the weight and nothing else.',
    ...Array.from({ length: 6 }, (_, at) => `Filler paragraph ${at + 1}, so that the cards have room to stand apart.`),
    'At the end of the season the crates are counted again and the ledger closed.',
  ].join('\n\n');
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'The ledger', '--body', body, '--json')).stdout).id;
  // Something said, and the number it was said at, which a reply is said to: the newest line of the topic's history.
  const say = async (...args) => {
    await cli('record', 'comment', topic, ...args);
    const read = JSON.parse((await cli('board', 'history', topic, '--json')).stdout);
    const lines = read.history ?? read;
    const seq = Math.max(...lines.map((line) => line.seq));
    if (!Number.isFinite(seq)) throw new Error(`expected the number it was said at, got ${JSON.stringify(read).slice(0, 300)}`);
    return seq;
  };
  const first = await say('--on', 'each crate weighed', 'Weighed on which scale?');
  await say('--reply-to', String(first), 'The one in the north shed.');
  await say('--reply-to', String(first), '@ada can you check the scale was set right?');
  await say('--reply-to', String(first), 'It was set on Monday.');
  const second = await say('--on', 'writes the weight', LONG);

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
  const shown = async (locator, what, state = 'visible') => {
    await locator.waitFor({ state, timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/The ledger`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post :is(.ProseMirror, .topic-doc-read) p', { hasText: 'Whoever keeps it' }).first(), 'the article');
    return page;
  };
  const cardOn = (page, words) => page.locator('.topic-margin-card', { has: page.locator('.words-thread-on', { hasText: words }) });
  const said = (within) => within.locator('.comment .comment-words').allInnerTexts();
  /** The cards in the margin, each where it stands: none over another. */
  const clear = async (page, what) => {
    const boxes = await page.locator('.topic-margin-card').evaluateAll((all) => all.filter((one) => getComputedStyle(one).visibility === 'visible').map((one) => one.getBoundingClientRect()).map((one) => ({ top: one.top, bottom: one.bottom })));
    expect(`two cards in the margin ${what}, got ${boxes.length}`, boxes.length === 2);
    const [a, b] = boxes.sort((x, y) => x.top - y.top);
    expect(`the cards clear of each other ${what}: ${JSON.stringify(boxes)}`, a.bottom <= b.top + 0.5);
  };
  // A card is placed in the frame after it changes size: what is asked of the margin is asked once that is done.
  const placed = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));

  // ── In the margin, as it starts ─────────────────────────────────────────
  const page = await signedIn({ viewport: { width: 1440, height: 900 } });
  const thread = cardOn(page, 'each crate weighed');
  const lone = cardOn(page, 'writes the weight');
  await shown(thread.locator('.thread-more', { hasText: '1 more' }), 'the thread of four folded: “1 more”');
  const startsWith = await said(thread);
  expect(`folded, its first, the one naming her and its newest, got ${JSON.stringify(startsWith)}`, startsWith.length === 3 && startsWith[0].includes('Weighed on which') && startsWith[1].includes('@ada') && startsWith[2].includes('set on Monday'));
  await shown(lone.locator('.comment-words.clamped.cut'), 'the long comment cut to its first lines');
  await shown(lone.getByRole('button', { name: 'Show more', exact: true }), 'Show more under it');
  const cutTall = (await lone.locator('.comment-words').boundingBox()).height;
  await placed(page);
  await clear(page, 'as they start');
  await page.screenshot({ path: `${out}/threadfold-01-folded${looked}.png` });

  // ── Unfolded and folded again; shown whole and cut again ────────────────
  const loneWas = (await lone.boundingBox()).y;
  await thread.locator('.thread-more').click();
  await shown(thread.locator('.comment-words', { hasText: 'north shed' }), 'the comment folded away, drawn once the thread unfolds');
  await shown(thread.getByRole('button', { name: 'Fold', exact: true }), 'Fold under the unfolded thread');
  await placed(page);
  await clear(page, 'with the thread unfolded');
  expect('the card under it moved down as the thread grew', (await lone.boundingBox()).y > loneWas);
  await lone.getByRole('button', { name: 'Show more', exact: true }).click();
  await shown(lone.getByRole('button', { name: 'Show less', exact: true }), 'Show less once it is whole');
  expect('the long comment drawn whole', (await lone.locator('.comment-words.clamped').count()) === 0 && (await lone.locator('.comment-words').boundingBox()).height > cutTall + 40);
  await placed(page);
  await clear(page, 'with the long comment whole');
  await page.screenshot({ path: `${out}/threadfold-02-unfolded${looked}.png` });

  // ── Kept as the page is read again ──────────────────────────────────────
  await page.reload();
  await shown(page.locator('.topic-post :is(.ProseMirror, .topic-doc-read) p', { hasText: 'Whoever keeps it' }).first(), 'the article read again');
  await shown(thread.locator('.comment-words', { hasText: 'north shed' }), 'the thread still unfolded once the page is read again');
  await shown(lone.getByRole('button', { name: 'Show less', exact: true }), 'the long comment still whole once the page is read again');
  await placed(page);
  await clear(page, 'read again');

  // ── By the keyboard: the command, from the palette ──────────────────────
  await thread.getByRole('button', { name: 'Fold', exact: true }).focus();
  await page.keyboard.press('Control+Shift+P');
  const palette = page.locator('.commands-dialog');
  await shown(palette, 'the palette of commands');
  await page.keyboard.type('Fold or unfold the comments');
  await shown(palette.getByText('Fold or unfold the comments here', { exact: true }), 'the command in the palette');
  await page.keyboard.press('Enter');
  await shown(thread.locator('.thread-more', { hasText: '1 more' }), 'the thread folded by the command');
  await shown(thread.locator('.comment-words', { hasText: 'north shed' }), 'the comment folded away gone', 'detached');
  // And Show less, by the keyboard as a button is pressed.
  await lone.getByRole('button', { name: 'Show less', exact: true }).focus();
  await page.keyboard.press('Enter');
  await shown(lone.locator('.comment-words.clamped.cut'), 'the long comment cut again by Enter on Show less');
  await placed(page);
  await clear(page, 'folded again');

  // ── The drawer's Comments fold the same thread ──────────────────────────
  await page.locator('.topic-top .topic-drawer-open').click();
  await page.getByRole('tab', { name: /Comments/ }).click();
  const chain = page.locator('.topic-talk .topic-reply.on-words', { has: page.locator('.topic-reply-on q', { hasText: 'each crate weighed' }) });
  await shown(chain.locator('.thread-more', { hasText: '1 more' }), "the thread folded in the drawer's Comments too");
  expect("in the drawer, the one folded away not drawn", (await chain.locator('.topic-reply-words', { hasText: 'north shed' }).count()) === 0);
  await chain.locator('.thread-more').click();
  await shown(chain.locator('.topic-reply-words', { hasText: 'north shed' }), 'unfolded in the drawer');
  await page.screenshot({ path: `${out}/threadfold-03-drawer${looked}.png` });
  await chain.getByRole('button', { name: 'Fold', exact: true }).click();
  await shown(chain.locator('.thread-more', { hasText: '1 more' }), 'folded again in the drawer');

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await phone.locator('.topic-top .topic-drawer-open').tap();
  await phone.getByRole('tab', { name: /Comments/ }).tap();
  const onPhone = phone.locator('.topic-talk .topic-reply.on-words', { has: phone.locator('.topic-reply-on q', { hasText: 'each crate weighed' }) });
  await shown(onPhone.locator('.thread-more', { hasText: '1 more' }), "on a phone, the thread folded in the drawer's Comments");
  await onPhone.locator('.thread-more').tap();
  await shown(onPhone.locator('.topic-reply-words', { hasText: 'north shed' }), 'on a phone, unfolded');
  const sideways = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing to scroll sideways on a phone, got ${sideways}`, sideways <= 0);
  await phone.screenshot({ path: `${out}/threadfold-04-phone${looked}.png` });

  // ── A thread being read open is not folded by what is said in it next ──
  const reader = await signedIn({ viewport: { width: 1440, height: 900 } });
  const grown = cardOn(reader, 'writes the weight');
  await shown(grown, 'the second thread in the margin');
  await say('--reply-to', String(second), 'An answer to the long one.');
  await shown(grown.locator('.comment-words', { hasText: 'An answer to the long one.' }), 'the answer, the thread of two drawn whole');
  await say('--reply-to', String(second), 'And what came of it.');
  await shown(grown.locator('.comment-words', { hasText: 'And what came of it.' }), 'the third comment');
  expect(`all three still drawn, got ${JSON.stringify(await said(grown))}`, (await grown.locator('.comment').count()) === 3 && (await grown.locator('.thread-more').count()) === 0);
  await grown.getByRole('button', { name: 'Fold', exact: true }).click();
  await shown(grown.locator('.thread-more', { hasText: '1 more' }), 'folded where it is asked to be');
  await grown.locator('.thread-more').click();
  await shown(grown.locator('.comment-words', { hasText: 'An answer to the long one.' }), 'and opened again');
  // Read for the first time, it starts folded as a thread of three does.
  const later = await signedIn({ viewport: { width: 1440, height: 900 } });
  await shown(cardOn(later, 'writes the weight').locator('.thread-more', { hasText: '1 more' }), 'a thread of three folded where it is read for the first time');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/threadfold-failed${looked}.png` }).catch(() => undefined);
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
