// A tab comes back where it was scrolled, at once: no frame of it is drawn
// at its top, or anywhere but where it was left (`views/returned.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/tabscroll.mjs [out-dir]
//
// Ada has a long topic and another, a long document, a board of many cards
// and a table of many rows. Each is opened in a tab of its own and scrolled
// to its foot; another tab is shown, and this one again, by a press on its
// tab and then by the keyboard (Ctrl and Page Down or Up, as a browser has
// it: Ctrl and Tab is the desktop window's). From the frame before the press
// until forty frames after it, every frame drawn is looked at once it is
// drawn: each one in which the tab's view is on the page has what scrolls
// in it where it was left, and the words that were at its middle there.
// The environment variables are those of walkthrough.mjs (`SCHEME` among
// them), and `WIDTH` and `HEIGHT` the window's (390 by 844 is a phone's,
// touched, where the tabs are a row of their own).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
import { unpaged } from './unpaged.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'tabscroll-data');
const home = join(out, 'tabscroll-home');
const width = Number(process.env.WIDTH ?? 1350);
const height = Number(process.env.HEIGHT ?? 760);
const phone = width < 600;
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}${phone ? '-phone' : ''}`;

const PLAN = blueprint({
  name: 'notes',
  description: 'A table of notes, for a page that is longer than the window.',
  holds: ['projects'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true }, said: { type: 'text' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

const PARAGRAPH = 'A ledger of quinces is kept by the season, each crate weighed as it comes in and again as it goes out, so that what was lost between the two is known by the week.';

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await unpaged(url, cli);
  await cli('project', 'create', 'Shop', '--without', 'fleet');
  await loaded(cli, home, PLAN, '--project', 'shop');
  await cli('apply', 'notes', '--project', 'shop');
  await Promise.all(Array.from({ length: 6 }, (_, part) => (async () => {
    for (let at = part; at < 48; at += 6) {
      await cli('board', 'add', 'shop', `Card ${at + 1}`, '--status', 'backlog');
      await cli('record', 'add', 'shop', 'notes', `title=Note ${at + 1}`, `said=${'something said '.repeat(4)}`);
    }
  })()));
  const long = ['# A long page', '', ...Array.from({ length: 120 }, (_, at) => `Line ${at + 1} of a page that is longer than the window.\n`)].join('\n');
  await writeFile(join(data, 'projects/shop/docs/long.md'), long);
  await cli('project', 'scan', 'shop');
  const topicMade = async (...args) => JSON.parse((await cli('page', 'make', '--discussion', ...args, '--json')).stdout).id;
  // One long article with its Contents, and one without, each read in a tab of its own.
  const sections = Array.from({ length: 8 }, (_, at) => `## Part ${at + 1}\n\n${PARAGRAPH} Part ${at + 1}, first.\n\n${PARAGRAPH} Part ${at + 1}, second.`).join('\n\n');
  const ledger = await topicMade('The quince ledger', '--body', sections);
  const plain = Array.from({ length: 30 }, (_, at) => `${PARAGRAPH} Line ${at + 1}.`).join('\n\n');
  const sheds = await topicMade('The sheds', '--body', plain);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const how = phone ? { viewport: { width, height }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 } : { viewport: { width, height } };
  page = await browser.newPage({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  const at = (hash) => page.evaluate((to) => (location.hash = to), hash);
  // The words drawn at a point of a view: those of the line of text the point is on, or of the nearest under it, found
  // by where the text is laid out and not by what a press there would meet (a part may be inert while it is made).
  await page.evaluate(() => {
    window.textAt = (view, x, y) => {
      const walk = document.createTreeWalker(view, NodeFilter.SHOW_TEXT);
      let best = null;
      for (let node = walk.nextNode(); node; node = walk.nextNode()) {
        if (!node.textContent.trim()) continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        for (const line of range.getClientRects()) {
          if (line.left > x || line.right < x - 400 || line.bottom < y) continue;
          const away = Math.max(0, line.top - y);
          if (!best || away < best.away) best = { away, said: node.parentElement.textContent.trim().slice(0, 50) };
        }
      }
      return best?.said ?? '';
    };
  });
  const frames = (count) => page.evaluate((many) => new Promise((done) => {
    let left = many;
    const next = () => (--left <= 0 ? done() : requestAnimationFrame(next));
    requestAnimationFrame(next);
  }), count);
  const shownKey = () => page.locator('.view').first().getAttribute('data-tab');
  const tabOf = (key) => page.locator(`.tab[data-key="${key}"]`);
  const press = async (key) => {
    // On a phone the tabs are a row of their own, which may have to be scrolled to the tab first.
    await tabOf(key).scrollIntoViewIfNeeded();
    await (phone ? tabOf(key).tap() : tabOf(key).click());
    await page.locator(`.view[data-tab="${key}"]`).waitFor();
  };

  /** The part of the view of `key` that scrolls the most, scrolled to its foot: which it is, where, and what is at its middle. */
  const toFoot = (key) =>
    page.evaluate(async (key) => {
      const view = document.querySelector(`.view[data-tab="${CSS.escape(key)}"]`);
      const sign = (one) => `${one.tagName}.${[...one.classList].sort().join('.')}`;
      const all = [view, ...view.querySelectorAll('*')];
      const part = all
        .filter((one) => one.scrollHeight > one.clientHeight + 40 && ['auto', 'scroll'].includes(getComputedStyle(one).overflowY))
        .sort((a, b) => b.scrollHeight - b.clientHeight - (a.scrollHeight - a.clientHeight))[0];
      if (!part) return null;
      part.scrollTop = part.scrollHeight;
      part.dispatchEvent(new Event('scroll'));
      await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
      const box = part.getBoundingClientRect();
      const said = window.textAt(view, box.left + box.width / 2, box.top + box.height / 2);
      return { sign: part === view ? '' : sign(part), nth: part === view ? -1 : all.filter((one) => sign(one) === sign(part)).indexOf(part), top: Math.round(part.scrollTop), most: part.scrollHeight - part.clientHeight, said };
    }, key);

  // Every frame from now until it is told to stop, looked at once it is drawn (a message posted from the frame's
  // own callback is taken after the frame is painted): whether the view of `key` is on the page, and if it is, where
  // what scrolls in it is, and where the words that were at its middle are.
  const watch = (key, kept) =>
    page.evaluate(({ key, kept }) => {
      window.drawn = [];
      window.watching = true;
      const channel = new MessageChannel();
      channel.port1.onmessage = () => {
        const view = document.querySelector(`.view[data-tab="${CSS.escape(key)}"]`);
        if (!view) return void window.drawn.push({ on: false });
        const sign = (one) => `${one.tagName}.${[...one.classList].sort().join('.')}`;
        const part = kept.nth < 0 ? view : [...view.querySelectorAll('*')].filter((one) => sign(one) === kept.sign)[kept.nth];
        if (!part) return void window.drawn.push({ on: true, top: null });
        const box = part.getBoundingClientRect();
        window.drawn.push({ on: true, top: Math.round(part.scrollTop), most: part.scrollHeight - part.clientHeight, said: window.textAt(view, box.left + box.width / 2, box.top + box.height / 2) });
      };
      const look = () => {
        if (!window.watching) return;
        channel.port2.postMessage(0);
        requestAnimationFrame(look);
      };
      requestAnimationFrame(look);
    }, { key, kept });
  const watched = async () => {
    await frames(40);
    return page.evaluate(() => {
      window.watching = false;
      return window.drawn;
    });
  };
  // Every kind is looked at, and what each lost said together at the end.
  const lost = [];
  const judged = (drawn, kept, what) => {
    const on = drawn.filter((one) => one.on);
    if (on.length < 10) return void lost.push(`frames of it drawn ${what}, got ${on.length}`);
    // Where it was, or at its foot as it was left there (what is around it may leave a little more or less room for it).
    const there = (one) => Math.abs(one.top - kept.top) <= 4 || (kept.top >= kept.most - 2 && one.top >= one.most - 2);
    const elsewhere = on.filter((one) => one.top === null || !there(one) || one.said !== kept.said);
    if (elsewhere.length > 0)
      lost.push(`every frame ${what} drawn where it was left (${kept.top}, "${kept.said}" at its middle): ${elsewhere.length} of ${on.length} were not, the first ${JSON.stringify(elsewhere.slice(0, 3))}; the first frames ${JSON.stringify(on.slice(0, 3))}`);
  };

  /** By the keyboard, the tab before or after, until `key` shows. */
  const keyedTo = async (key) => {
    const keys = await page.locator('.tab[data-key]').evaluateAll((all) => all.map((one) => one.dataset.key));
    const from = keys.indexOf(await shownKey());
    const to = keys.indexOf(key);
    expect(`the tabs ${JSON.stringify(keys)} to have ${key}`, from >= 0 && to >= 0);
    const step = to > from ? 'Control+PageDown' : 'Control+PageUp';
    for (let left = Math.abs(to - from); left > 0; left -= 1) await page.keyboard.press(step);
    await page.locator(`.view[data-tab="${key}"]`).waitFor();
  };

  const CASES = [
    { kind: 'a topic', open: () => at(`#/topic/${encodeURIComponent(ledger)}`), ready: '.topic-post :is(.ProseMirror, .topic-doc-read)' },
    { kind: 'another topic', open: () => at(`#/topic/${encodeURIComponent(sheds)}`), ready: '.topic-post :is(.ProseMirror, .topic-doc-read)' },
    { kind: 'a document', open: () => at('#/file/shop/docs/long.md'), ready: '.writer .ProseMirror' },
    { kind: 'a board', open: () => at('#/board/shop'), ready: '.card' },
    { kind: 'a table', open: () => at('#/table/shop/notes'), ready: '.grid-scroll' },
  ];
  const opened = [];
  for (const one of CASES) {
    await one.open();
    await page.locator(`.view ${one.ready}`).first().waitFor({ timeout: 15000 });
    await frames(10);
    const key = await shownKey();
    opened.push({ ...one, key });
  }
  // Each in turn: scrolled to its foot, another shown, and it again, by a press and by the keyboard. The tab gone to
  // and come from is the one before it (a topic's, for a topic: two topics switched between).
  for (const [nth, one] of opened.entries()) {
    const other = opened[nth === 0 ? 1 : nth - 1];
    await press(one.key);
    await frames(10);
    const kept = await toFoot(one.key);
    expect(`${one.kind} to have something that scrolls`, kept !== null && kept.top > 100);
    await page.screenshot({ path: `${out}/tabscroll-${nth}-left${looked}.png` });

    await press(other.key);
    await frames(6);
    await watch(one.key, kept);
    await press(one.key);
    judged(await watched(), kept, `of ${one.kind} shown again by a press on its tab`);

    await press(other.key);
    await frames(6);
    await watch(one.key, kept);
    await keyedTo(one.key);
    judged(await watched(), kept, `of ${one.kind} shown again by the keyboard`);
    await page.screenshot({ path: `${out}/tabscroll-${nth}-back${looked}.png` });
  }

  await browser.close();
  expect(`every tab shown again where it was left:\n${lost.join('\n')}`, lost.length === 0);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/tabscroll-failed${looked}.png` }).catch(() => undefined);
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
