// A page's title is the end of its breadcrumb once it has left the view, and
// pressed there it takes the page to its top (`views/pagewhere.tsx`, card 789).
//
//   DAEMON=../target/debug/factory node scripts/pagecrumb.mjs [out-dir]
//
// Ada's wiki has Systems design, Foundations under it, and under that a long
// page, "Latency and throughput"; one with a title three lines long; and one
// with no Contents; and her project's library has a long document. At the top
// each page's head is as it was. Scrolled, the title goes under the top row,
// and from there on is the path's last part, never in both places, with the
// row as tall as it was and nothing of the text moved but by the scroll.
// Pressed, by the pointer and by Enter, the page is at its top again, its
// head whole; smoothly, and at once where less motion is asked for; whoever
// was writing has the keyboard still, with the caret or the words chosen
// where they were. A long title is cut, its whole name its tip. Renamed, it
// is the new name. While she writes the tools stay where they are, on the
// line under the row, and the title is not held with them. All the same in a
// narrow pane and on a phone; and for somebody who
// may only read. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const data = join(out, 'pagecrumb-data');
const home = join(out, 'pagecrumb-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const PARAGRAPH = 'How long one request takes and how many are answered in a second are two figures, and a system made better by the one is often made worse by the other.';
const LONG = Array.from({ length: 8 }, (_, at) => `## Part ${at + 1}\n\n${PARAGRAPH}\n\n${PARAGRAPH}\n\n${PARAGRAPH}`).join('\n\n');
const PLAIN = Array.from({ length: 40 }, (_, at) => `Line ${at + 1}. ${PARAGRAPH}`).join('\n\n');
const TITLE = 'Latency and throughput';
const LONG_TITLE = 'What is known of how long a request takes from the moment it is asked until the moment it is answered, and of everything that stands in its way between the two on a machine in use';
const at = (...titles) => `${url}/topic/${titles.map(encodeURIComponent).join('/')}`;

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Systems design', '--body', PLAIN);
  await cli('page', 'make', 'Foundations', '--under', 'Systems design', '--body', 'What everything else stands on.');
  const made = async (...args) => JSON.parse((await cli('page', 'make', ...args, '--json')).stdout).id;
  const latency = await made(TITLE, '--under', 'Foundations', '--body', LONG);
  await made('Written on a phone', '--under', 'Foundations', '--body', PLAIN);
  await made(LONG_TITLE, '--under', 'Foundations', '--body', LONG);
  await made('Nothing to list', '--under', 'Foundations', '--body', PLAIN);
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'guides'), { recursive: true });
  await writeFile(join(docs, 'guides', 'install.md'), `# Installing\n\n${PLAIN}`);
  await cli('apply', 'std/docs', '--project', 'shop');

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
  const signedIn = async (to, how, { reads = false } = {}) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    if (reads) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await ready(page);
    return page;
  };
  /** The article drawn, and written in place where it may be. */
  const ready = async (on) => {
    await shown(on.locator('.topic-post :is(p, .prose-heading)').first(), 'the article');
    await on.waitForFunction(() => document.querySelector('.topic-page h1.topic-page-title') || document.querySelector('.topic-post .ProseMirror[contenteditable="true"]'));
    await drawn(on);
  };
  const drawn = (on) => on.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
  /** Everything of the page's head and its path as they are drawn now, by their boxes. */
  const now = (on) =>
    on.evaluate(() => {
      const page = document.querySelector('.topic-page');
      const view = page.closest('.view');
      const box = (one) => {
        if (!one) return null;
        const { left, right, top, bottom, width, height } = one.getBoundingClientRect();
        return { left, right, top, bottom, width, height };
      };
      const row = page.querySelector('.topic-top');
      const title = page.querySelector('.topic-page-head .topic-page-title');
      const crumb = page.querySelector('.topic-path-title');
      const tools = page.querySelector('.topic-editing-tools');
      const at = box(title);
      // Whether any of the big title can be seen: drawn, and not under the row.
      const unseen = (one) => [one, one.closest('.topic-title-form')].some((of) => of && getComputedStyle(of).opacity === '0');
      return {
        scrolled: view.scrollTop,
        own: page.scrollTop,
        view: box(view),
        row: box(row),
        acts: box(row.querySelector('.topic-head-acts')),
        head: box(page.querySelector('.topic-page-head')),
        writing: page.querySelector('.topic-page-head.is-writing') !== null,
        big: Boolean(at && !unseen(title) && at.bottom > row.getBoundingClientRect().bottom + 0.5 && at.top < view.getBoundingClientRect().bottom),
        bigBox: at,
        crumb: crumb ? { ...box(crumb), says: crumb.innerText.trim(), tip: crumb.title, cut: crumb.scrollWidth > crumb.clientWidth + 1, last: [...page.querySelectorAll('.topic-path-line .topic-path-part')].at(-1)?.contains(crumb) } : null,
        path: [...page.querySelectorAll('.topic-path-line .topic-path-page')].filter((one) => one.getClientRects().length > 0).map((one) => ({ says: one.innerText.trim(), cut: one.scrollWidth > one.clientWidth, ...box(one) })),
        tools: tools && getComputedStyle(tools).visibility !== 'hidden' ? box(tools) : null,
        first: page.querySelector('.topic-post').getBoundingClientRect().top + view.scrollTop,
        saved: [...page.querySelectorAll('.topic-saved')].filter((one) => one.innerText.trim() && getComputedStyle(one).visibility !== 'hidden').map((one) => ({ says: one.innerText.trim(), ...box(one) })),
        contents: box(page.querySelector('nav.contents')),
        sideways: view.scrollWidth - view.clientWidth,
      };
    });
  /** The page scrolled to `top`, and drawn there. */
  const to = async (on, top) => {
    await on.evaluate((top) => document.querySelector('.topic-page').closest('.view').scrollTo({ top, behavior: 'instant' }), top);
    await drawn(on);
    return now(on);
  };
  /** At the top: the head whole, its title in it, the path as it is, and no title at its end. */
  const whole = (what, at) => expect(`the page at its top with its head whole ${what}, got ${JSON.stringify(at)}`, at.scrolled === 0 && at.crumb === null && at.big && at.head.top >= at.row.bottom - 0.5);
  /** Past the title: it is the end of the path, whole in the row, the row where it stays in sight and as tall as at the top, and the big title nowhere. */
  const past = (what, at, top, title) => {
    const where = JSON.stringify(at);
    expect(`the title the end of the path ${what}, got ${where}`, at.crumb !== null && at.crumb.last && (title === undefined || at.crumb.says === title));
    expect(`the big title nowhere with it ${what}, got ${where}`, !at.big);
    expect(`the row at the top of what is seen, as tall as it was ${what}: ${top.row.height}, got ${where}`, Math.abs(at.row.top - at.view.top) < 1.5 && Math.abs(at.row.height - top.row.height) < 0.5);
    expect(`what the row holds where it was ${what}: ${JSON.stringify(top.acts)}, got ${JSON.stringify(at.acts)}`, Math.abs(at.acts.left - top.acts.left) < 0.5 && Math.abs(at.acts.width - top.acts.width) < 0.5);
    expect(`the title inside the row, before what it holds ${what}, got ${where}`, at.crumb.top >= at.row.top - 0.5 && at.crumb.bottom <= at.row.bottom + 0.5 && at.crumb.width > 30 && (at.crumb.right <= at.acts.left + 0.5 || at.crumb.bottom <= at.acts.top + 0.5));
    expect(`the text where it was on the page ${what}: ${top.first}, got ${at.first}`, Math.abs(at.first - top.first) < 1);
    expect(`nothing to scroll sideways ${what}, got ${at.sideways}`, at.sideways <= Math.max(0, top.sideways));
  };
  /** The page come to its top, by whatever took it there. */
  const atTop = async (on, what) => {
    await on.waitForFunction(() => document.querySelector('.topic-page').closest('.view').scrollTop === 0 && !document.querySelector('.topic-path-title'), null, { timeout: 10000 }).catch(() => {
      throw new Error(`expected the page at its top ${what}`);
    });
    await drawn(on);
    whole(what, await now(on));
  };
  const crumbOf = (on) => on.locator('.topic-path-title');
  /** Every place from the top to well past the title: one of the two at each, never both; the text moved by the scroll alone. */
  const through = async (on, what) => {
    const top = await to(on, 0);
    whole(what, top);
    const until = Math.ceil(top.head.bottom - top.row.bottom) + 30;
    let turned = null;
    for (let at = 0; at <= until; at += 4) {
      const here = await to(on, at);
      const said = JSON.stringify([at, here.big, here.crumb?.says, here.bigBox, here.row]);
      expect(`the title in one place and never in two ${what}, got ${said}`, here.big !== (here.crumb !== null));
      expect(`the text moved by the scroll alone ${what}: ${top.first}, got ${here.first} at ${at}`, Math.abs(here.first - top.first) < 1);
      if (here.crumb && turned === null) turned = at;
      if (turned !== null) expect(`the title at the end of the path from there on ${what}, got ${said}`, here.crumb !== null);
    }
    expect(`the title taken to the path as it left the view ${what}, got ${turned}`, turned !== null);
    const back = await to(on, 0);
    whole(`${what}, scrolled back`, back);
    expect(`the head as it was ${what}: ${JSON.stringify([top.head, top.row, top.path])}, got ${JSON.stringify([back.head, back.row, back.path])}`, JSON.stringify([top.head, top.row, top.path]) === JSON.stringify([back.head, back.row, back.path]));
    return top;
  };
  const DESK = { viewport: { width: 1440, height: 900 } };

  // ── Read: at the top, past it, and pressed ──────────────────────────────
  const page = await signedIn(at('Systems design', TITLE), DESK);
  const top = await through(page, 'as it is read');
  await page.screenshot({ path: `${out}/pagecrumb-01-top${looked}.png` });
  let here = await to(page, 700);
  past('as it is read', here, top, TITLE);
  expect(`its path before it where it was: ${JSON.stringify(top.path)}, got ${JSON.stringify(here.path)}`, here.path.length === 2 && here.path.every((one, nth) => one.says === top.path[nth].says && Math.abs(one.left - top.path[nth].left) < 1));
  expect(`the same line as its path: ${JSON.stringify([here.path, here.crumb])}`, Math.abs((here.path[1].top + here.path[1].bottom) / 2 - (here.crumb.top + here.crumb.bottom) / 2) < 2);
  expect(`its whole name its tip, got ${here.crumb.tip}`, here.crumb.tip === TITLE);
  expect(`the Contents under the row, got ${JSON.stringify([here.contents, here.row])}`, here.contents !== null && here.contents.top >= here.row.bottom - 1 && here.contents.top < here.row.bottom + 24);
  await page.screenshot({ path: `${out}/pagecrumb-02-past${looked}.png` });
  // Smoothly: somewhere between, a frame or more after the press.
  await page.evaluate(() => {
    const view = document.querySelector('.topic-page').closest('.view');
    window.tops = [];
    view.addEventListener('scroll', () => window.tops.push(view.scrollTop));
  });
  await crumbOf(page).click();
  await atTop(page, 'once the title is pressed');
  const tops = await page.evaluate(() => window.tops);
  expect(`taken there smoothly, got ${tops}`, tops.some((one) => one > 0 && one < 700));

  // ── By the keyboard: Tab reaches it after its path, and Enter presses it ─
  await to(page, 700);
  await page.locator('.topic-path-line .topic-path-page').last().focus();
  await page.keyboard.press('Tab');
  expect('Tab reaching the title after its path', await crumbOf(page).evaluate((one) => document.activeElement === one));
  await page.keyboard.press('Enter');
  await atTop(page, 'once Enter is pressed on it');
  expect('the keyboard on the title at the top', await page.evaluate(() => document.activeElement?.matches('.topic-page-head .topic-page-title')));

  // ── Less motion: straight there ─────────────────────────────────────────
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await to(page, 900);
  await page.evaluate(() => (window.tops = []));
  await crumbOf(page).click();
  await atTop(page, 'with less motion asked for');
  const straight = await page.evaluate(() => window.tops);
  expect(`straight there, got ${straight}`, straight.every((one) => one === 0));
  await page.emulateMedia({ reducedMotion: 'no-preference' });

  // ── Written: the tools where they are, the title not held with them ─────
  const line = page.locator('.topic-post .ProseMirror p');
  const choose = (nth, words) =>
    line.nth(nth).evaluate((one, words) => {
      const range = document.createRange();
      range.setStart(one.firstChild, 4);
      range.setEnd(one.firstChild, 4 + words);
      document.getSelection().removeAllRanges();
      document.getSelection().addRange(range);
    }, words);
  const chosenNow = () =>
    page.evaluate(() => {
      const said = document.getSelection();
      const editor = document.activeElement?.closest('.ProseMirror');
      return { editing: Boolean(editor), words: said.toString(), at: said.anchorOffset, in: [...(editor?.querySelectorAll('p') ?? [])].findIndex((one) => one.contains(said.anchorNode)) };
    });
  await line.first().click();
  await shown(page.locator('.topic-page-head.is-writing'), 'the head held with its tools while she writes');
  const wrote = await through(page, 'while she writes');
  here = await to(page, 900);
  past('while she writes', here, wrote, TITLE);
  expect(`the tools on the line under the row, where they stood beside the title: ${JSON.stringify([wrote.tools, wrote.head])}, got ${JSON.stringify([here.tools, here.head, here.row])}`, here.writing && Math.abs(here.head.top - here.row.bottom) < 1.5 && Math.abs(here.tools.left - wrote.tools.left) < 0.5 && Math.abs(here.tools.top - here.head.top - (wrote.tools.top - wrote.head.top)) < 0.5);
  expect(`the Contents under them, got ${JSON.stringify([here.contents, here.head])}`, here.contents.top >= here.head.bottom - 1);
  await page.screenshot({ path: `${out}/pagecrumb-03-writing${looked}.png` });
  await line.nth(9).click();
  await choose(9, 12);
  const words = await chosenNow();
  expect(`words chosen as she writes, got ${JSON.stringify(words)}`, words.editing && words.words.length === 12 && words.in === 9);
  await crumbOf(page).click();
  await atTop(page, 'with words chosen');
  expect(`the same words chosen and the keyboard in the article: ${JSON.stringify(words)}, got ${JSON.stringify(await chosenNow())}`, JSON.stringify(await chosenNow()) === JSON.stringify(words));
  // By the keyboard, from where she writes: given back to the article, its caret where it was.
  await line.nth(9).click();
  await page.keyboard.press('Home');
  const caret = await chosenNow();
  // Far enough that the caret is out of sight, as she may have read on.
  await to(page, 1700);
  await crumbOf(page).focus();
  await page.keyboard.press('Enter');
  await atTop(page, 'by Enter, from where she writes');
  await page.waitForFunction(() => document.activeElement?.matches('.topic-post .ProseMirror'));
  expect(`the caret where it was: ${JSON.stringify(caret)}, got ${JSON.stringify(await chosenNow())}`, JSON.stringify(await chosenNow()) === JSON.stringify(caret));
  await page.keyboard.type('Still here. ');
  await page.waitForFunction(() => document.querySelectorAll('.topic-post .ProseMirror p')[9].textContent.includes('Still here. '));

  // ── Renamed elsewhere: the new one at once ──────────────────────────────
  await to(page, 900);
  await cli('record', 'set', latency, 'title=Latency, then throughput');
  await page.waitForFunction(() => document.querySelector('.topic-path-title')?.innerText.trim() === 'Latency, then throughput', null, { timeout: 10000 });
  expect('its tip the new name', (await now(page)).crumb.tip === 'Latency, then throughput');
  await cli('record', 'set', latency, `title=${TITLE}`);
  await page.waitForFunction((title) => document.querySelector('.topic-path-title')?.innerText.trim() === title, TITLE);

  // ── A title of several lines: cut in the path, its lines not held ───────
  await page.goto(at('Systems design', LONG_TITLE));
  await ready(page);
  const longTop = await through(page, 'with a long title');
  here = await to(page, 900);
  past('with a long title', here, longTop);
  expect(`cut, its whole name its tip, got ${JSON.stringify(here.crumb)}`, here.crumb.cut && here.crumb.tip === LONG_TITLE);
  expect(`its path whole before it, got ${JSON.stringify(here.path)}`, here.path.length === 2 && here.path.every((one, nth) => !one.cut && Math.abs(one.width - longTop.path[nth].width) < 1));
  await page.screenshot({ path: `${out}/pagecrumb-04-long${looked}.png` });
  await line.nth(9).click();
  await shown(page.locator('.topic-page-head.is-writing'), 'the head of a long title held');
  await through(page, 'with a long title, while she writes');
  here = await to(page, 900);
  expect(`the tools alone held under the row, the lines of the title gone: ${JSON.stringify([here.tools, here.head, here.row])}`, here.tools.top >= here.row.bottom - 0.5 && here.tools.top < here.row.bottom + 14 && here.head.bottom - here.row.bottom < 60);
  expect(`the Contents right under them, got ${JSON.stringify([here.contents, here.head])}`, here.contents.top >= here.head.bottom - 1 && here.contents.top < here.head.bottom + 24);
  await page.screenshot({ path: `${out}/pagecrumb-05-long-writing${looked}.png` });

  // ── No Contents; a wiki itself, under nothing; and a library's document ─
  for (const [what, where, says] of [
    ['with no Contents', at('Systems design', 'Nothing to list'), 'Nothing to list'],
    ['of a wiki itself', at('Systems design'), 'Systems design'],
    ['of a library’s document', `${url}/shop/docs/guides/install.md`, 'Installing'],
  ]) {
    await page.goto(where);
    await ready(page);
    const begun = await through(page, what);
    past(what, await to(page, 800), begun, says);
    await line.nth(6).click();
    await shown(page.locator('.topic-page-head.is-writing'), `the head held ${what}`);
    here = await to(page, 900);
    past(`${what}, while she writes`, here, begun, says);
    expect(`the tools in sight ${what}, got ${JSON.stringify([here.tools, here.row])}`, here.tools !== null && Math.abs(here.head.top - here.row.bottom) < 1.5);
    await crumbOf(page).click();
    await atTop(page, what);
  }

  // ── A narrow pane ───────────────────────────────────────────────────────
  await page.setViewportSize({ width: 860, height: 800 });
  await page.goto(at('Systems design', TITLE));
  await ready(page);
  const narrow = await through(page, 'in a narrow pane');
  past('in a narrow pane', await to(page, 800), narrow, TITLE);
  await page.screenshot({ path: `${out}/pagecrumb-06-narrow${looked}.png` });
  await page.context().close();

  // ── For whoever may only read ───────────────────────────────────────────
  const reader = await signedIn(at('Systems design', TITLE), DESK, { reads: true });
  const readTop = await through(reader, 'for whoever may only read');
  past('for whoever may only read', await to(reader, 800), readTop, TITLE);
  await crumbOf(reader).focus();
  await reader.keyboard.press('Enter');
  await atTop(reader, 'for whoever may only read');
  expect('the keyboard on the title it was taken to', await reader.evaluate(() => document.activeElement?.matches('h1.topic-page-title')));
  await reader.context().close();

  // ── A phone ─────────────────────────────────────────────────────────────
  const phone = await signedIn(at('Systems design', TITLE), { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const phoneTop = await through(phone, 'on a phone');
  past('on a phone', await to(phone, 900), phoneTop, TITLE);
  await phone.screenshot({ path: `${out}/pagecrumb-07-phone${looked}.png` });
  await phone.goto(at('Systems design', 'Written on a phone'));
  await ready(phone);
  const ownTop = await now(phone);
  await phone.locator('.topic-post .ProseMirror p').nth(6).tap();
  await shown(phone.locator('.topic-page-head.is-writing'), 'on a phone, the head held with its tools');
  await phone.keyboard.type('x');
  await phone.waitForFunction(() => [...document.querySelectorAll('.topic-page-head .topic-saved')].some((one) => one.dataset.said === 'Saved'));
  here = await to(phone, 1200);
  past('on a phone, while she writes', here, ownTop, 'Written on a phone');
  expect(`on a phone, the tools alone held under the row: ${JSON.stringify([here.tools, here.row, here.head])}`, here.tools.top >= here.row.bottom - 0.5 && here.tools.top < here.row.bottom + 14);
  expect(`on a phone, how saving stands said in the row, once, got ${JSON.stringify(here.saved)}`, here.saved.length === 1 && here.saved[0].says === 'Saved' && here.saved[0].bottom <= here.row.bottom && here.saved[0].right <= here.row.right);
  await phone.screenshot({ path: `${out}/pagecrumb-08-phone-writing${looked}.png` });
  await crumbOf(phone).tap();
  await atTop(phone, 'on a phone');
  expect('on a phone, the keyboard in the article still', await phone.evaluate(() => Boolean(document.activeElement?.closest('.topic-post .ProseMirror'))));
  await phone.goto(`${url}/shop/docs/guides/install.md`);
  await ready(phone);
  const docTop = await through(phone, 'of a document on a phone');
  past('of a document on a phone', await to(phone, 900), docTop, 'Installing');
  await phone.screenshot({ path: `${out}/pagecrumb-09-phone-document${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/pagecrumb-failed${looked}.png` }).catch(() => undefined);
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
