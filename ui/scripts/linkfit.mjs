// A link's side view fills the drawer, and its row's properties each stand on a line of their own (card 1187; the
// owner, 2026-12-08, of a news link of a LifeOS day's note opened beside it: "some of the words get jumbled up which is
// really bad", the row's Why drawn over Picked on under it, and the properties, the headline and the picture stopping
// at half the drawer).
//
//   DAEMON=../target/debug/factory node scripts/linkfit.mjs [out-dir]
//
// A day's note in Lifeos bookmarks an article of a site on the machine's own loopback that refuses to be framed, which
// is the address of a row of the table of articles: its subjects a chip, why it was picked three lines of words, and
// the day it was picked. Ada opens it beside the note with the drawer 420, 700 and 940 wide, and on a phone 390 across,
// and opens its row's properties by Properties in the drawer's head, closed at first (cards 1212, 1214). Each time:
// every property's text lies inside its own row's box, no two rows' boxes overlap, and each row is as tall as its
// value; the properties box, the headline and the picture are as wide as the drawer less its padding; and no word of
// the row or the headline is broken over lines (`linkfit-<width>-<scheme>.png`). The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `linkfit-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

/** A small blue PNG, the article's picture. */
const PICTURE = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAgAAAAGCAIAAABxZ0isAAAAEUlEQVR4nGNwy1uAFTEMpAQAngQ/wf7e24kAAAAASUVORK5CYII=', 'base64');
/** The note, written as LifeOS writes one: by a blueprint through the runner's file action. */
const DAILY = `
var meta = { name: "daily", takes: [{ name: "note", kind: "text" }], does: ["fs.write"], ends: ["written"] };
function next(view) {
  if ((view.done || []).length) return { end: "written" };
  return { do: [{ key: "note", do: "fs.write", with: { path: "docs/days/monday.md", content: view.about.note } }] };
}
`;
/** The articles picked for the day's news: what each is about, why it was picked and when. */
const TABLES = blueprint({
  name: 'news',
  holds: ['projects', 'records'],
  steps: [
    {
      key: 'articles',
      do: 'collection.ensure',
      with: {
        project: 'lifeos',
        name: 'articles',
        fields: {
          title: { type: 'text', required: true },
          url: { type: 'text' },
          subjects: { type: 'list' },
          why: { type: 'text' },
          picked: { type: 'date' },
        },
      },
    },
  ],
});
const WHY =
  'Rates held for a third month while the markets rallied on the news, and the article says why the central bank waited: wages, rents and the price of energy all moved the other way at once, which nobody had expected.';
const TITLE = 'Markets rally as the central bank holds its rates for a third month';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site: an article that refuses to be framed elsewhere, as most news sites do, its picture said in its head.
const story =
  `<!doctype html><html><head><title>${TITLE} | Example</title><meta property="og:title" content="${TITLE}"><meta property="og:site_name" content="Example Journal">` +
  `<meta property="og:image" content="/markets.png"></head><body><nav>Home · World · Markets</nav><article><h1>${TITLE}</h1>` +
  `<p>The first paragraph of the article, long enough to be counted as words of an article and read as one by the factory.</p>` +
  `<p>A second paragraph, which says more of it in words enough that the factory reads it as the article and not as a menu round it.</p></article></body></html>`;
const site = createServer((request, answer) => {
  if (request.url === '/markets.png') return answer.writeHead(200, { 'content-type': 'image/png' }).end(PICTURE);
  if (request.url !== '/markets') return answer.writeHead(404).end();
  answer.writeHead(200, { 'content-type': 'text/html; charset=utf-8', 'x-frame-options': 'DENY', 'content-security-policy': "frame-ancestors 'none'" }).end(story);
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
const opened = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const key = JSON.parse((await cli('key', 'rows', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const sent = async (path, body, method = 'POST') => {
    const answer = await asking(path, { method, body: JSON.stringify(body) });
    const said = await answer.json();
    if (!answer.ok) throw new Error(`${method} ${path}: ${JSON.stringify(said)}`);
    return said;
  };
  // The factory fetches what a note bookmarks only where it was told it may.
  await sent('/icons/fetching', { on: true }, 'PUT');
  await cli('project', 'create', '--bare', 'Lifeos');
  await cli('apply', 'std/docs', '--project', 'lifeos');
  await loaded(cli, home, TABLES);
  await cli('apply', 'news', '--project', 'lifeos');
  await sent('/collections/lifeos/articles/records', { fields: { title: TITLE, url: `${where}/markets`, subjects: ['markets'], why: WHY, picked: '2026-12-08' } });
  const daily = await sent('/blueprints', { source: DAILY, file: 'daily.js' });
  const note = ['# Monday', '', '## News', '', `[Markets](${where}/markets)`, '', 'Read: 1 picked.', ''].join('\n');
  const applied = await sent('/apply', { blueprint: `daily@${daily.version}`, project: 'lifeos', params: { note }, wait: true });
  if (applied.finished?.status !== 'ok') throw new Error(`the note was not written: ${JSON.stringify(applied)}`);
  // The bookmark fetched once as the note is written, kept as one that refuses frames, with its picture.
  for (let tries = 0; ; tries += 1) {
    const kept = await (await asking(`/bookmarks?url=${encodeURIComponent(`${where}/markets`)}`)).json();
    if (kept.kept && kept.picture) {
      if (kept.framed !== false) throw new Error(`expected the article kept as one that refuses frames: ${JSON.stringify(kept)}`);
      break;
    }
    if (tries > 100) throw new Error(`expected the factory to fetch the note's bookmark: ${JSON.stringify(kept)}`);
    await new Promise((then) => setTimeout(then, 100));
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  // What is not as it should be at each width, said together once every width is seen and its picture taken.
  const missed = [];
  const miss = (what, ok) => ok || missed.push(what);
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));

  /** What the side view comes to as laid out: each property's row and its text, the boxes and the drawer's room, and each word broken over lines. */
  const laidOut = (page) =>
    page.evaluate(() => {
      const box = (one) => one.getBoundingClientRect();
      const linesOf = (range) => new Set([...range.getClientRects()].filter((one) => one.width > 0 && one.height > 0).map((one) => Math.round(one.top))).size;
      const rows = [...document.querySelectorAll('.drawer .linked-row .doc-prop')].map((prop) => {
        const [dt, dd] = [prop.querySelector(':scope > dt'), prop.querySelector(':scope > dd')];
        const [name, value] = [box(dt), box(dd)];
        const row = { name: prop.dataset.prop, top: Math.min(name.top, value.top), bottom: Math.max(name.bottom, value.bottom), left: name.left, right: value.right };
        // The value's words, every rectangle of them as shown, held to the row's box: where they are cut short (words
        // over four lines end in an ellipsis, as a row's do in its drawer), only what is not cut away is shown.
        const range = document.createRange();
        range.selectNodeContents(dd);
        const rects = [];
        const walker = document.createTreeWalker(dd, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          let clip = null;
          for (let at = node.parentElement; at && at !== dd; at = at.parentElement) if (getComputedStyle(at).overflow !== 'visible') clip ??= box(at);
          const words = document.createRange();
          words.selectNodeContents(node);
          for (const one of words.getClientRects()) {
            const [top, bottom] = clip ? [Math.max(one.top, clip.top), Math.min(one.bottom, clip.bottom)] : [one.top, one.bottom];
            if (one.width > 0 && bottom - top > 1) rects.push({ top, bottom, left: one.left, right: one.right });
          }
        }
        const text = rects.length ? { top: Math.min(...rects.map((one) => one.top)), bottom: Math.max(...rects.map((one) => one.bottom)), left: Math.min(...rects.map((one) => one.left)), right: Math.max(...rects.map((one) => one.right)) } : null;
        return { ...row, text, lines: linesOf(range) };
      });
      const broken = [];
      for (const part of document.querySelectorAll('.drawer :is(.linked-row, .article-title)')) {
        const walker = document.createTreeWalker(part, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          for (const word of node.data.matchAll(/\S+/g)) {
            const range = document.createRange();
            range.setStart(node, word.index);
            range.setEnd(node, word.index + word[0].length);
            if (linesOf(range) > 1) broken.push(word[0]);
          }
        }
      }
      const body = document.querySelector('.drawer .drawer-body');
      const article = document.querySelector('.drawer .article-read');
      const [bodyStyle, articleStyle] = [getComputedStyle(body), getComputedStyle(article)];
      // The room the drawer gives what is in it: its body's width less its own padding and the article's.
      const room = body.clientWidth - parseFloat(bodyStyle.paddingLeft) - parseFloat(bodyStyle.paddingRight) - parseFloat(articleStyle.paddingLeft) - parseFloat(articleStyle.paddingRight);
      const width = (selector) => document.querySelector(`.drawer ${selector}`)?.getBoundingClientRect().width ?? null;
      return { rows, broken, room, drawer: box(document.querySelector('.drawer')).width, linked: width('.linked-row'), title: width('.article-title'), picture: width('.article-picture') };
    });

  for (const [width, viewport] of [[420, 1440], [700, 1440], [940, 1440], [390, 390]]) {
    const context = await browser.newContext({ viewport: { width: Math.max(viewport, 1280), height: 900 }, colorScheme: scheme });
    // The drawer as wide as it was last dragged to, in this browser.
    await context.addInitScript((wide) => localStorage.setItem('client.drawer.width', String(wide)), width);
    const page = await context.newPage();
    opened.push(page);
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(`${width}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    // Signed in where the rail shows, then at the width asked, as a phone opens the note.
    await page.locator('.rail').waitFor();
    await page.setViewportSize({ width: viewport, height: 900 });
    await page.goto(`${url}/lifeos/docs/days/monday.md`);
    await page.locator('.topic-page .ProseMirror p', { hasText: 'Read: 1 picked.' }).waitFor();
    await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 1);
    const card = page.locator('.ProseMirror .writer-drawn[data-drawn="bookmark"] .bookmark').first();
    const title = await card.locator('.bookmark-title').boundingBox();
    await page.mouse.click(title.x + 10, title.y + title.height / 2);
    await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).click();
    const drawer = page.locator('.drawer');
    await drawer.locator('.article-title', { hasText: 'Markets rally' }).waitFor();
    // Closed at first in a browser that has said nothing (card 1212): opened by Properties in the head (card 1214), to be measured.
    await drawer.locator('.drawer-head').getByRole('button', { name: /^Properties · \d+$/ }).click();
    await drawer.locator('.linked-row [data-prop="why"]').waitFor();
    await drawer.locator('.linked-row [data-prop="subjects"] .tag', { hasText: 'markets' }).waitFor();
    await page.waitForFunction(() => document.querySelector('.drawer .article-picture')?.naturalWidth > 0);
    await settled(page);
    const box = await drawer.boundingBox();
    await page.screenshot({ path: `${out}/linkfit-${width}-${scheme}.png`, clip: { x: Math.max(0, box.x), y: Math.max(0, box.y), width: Math.min(box.width, viewport - Math.max(0, box.x)), height: Math.min(box.height, 900) } });

    const laid = await laidOut(page);
    const said = JSON.stringify(laid);
    if (width !== 390) miss(`the drawer ${width} wide, got ${Math.round(laid.drawer)}`, Math.abs(laid.drawer - width) <= 1);
    miss(`the row's three properties at ${width}, got ${said}`, laid.rows.length === 3);
    for (const row of laid.rows) {
      miss(`${row.name}'s text inside its own row's box at ${width}, got ${said}`, row.text !== null && row.text.top >= row.top - 0.5 && row.text.bottom <= row.bottom + 0.5 && row.text.right <= row.right + 0.5);
    }
    const why = laid.rows.find((row) => row.name === 'why');
    miss(`why on more than one line, its row as tall as its words, at ${width}, got ${said}`, why !== undefined && why.lines > 1 && why.bottom - why.top >= why.text.bottom - why.text.top - 0.5);
    for (const [above, under] of laid.rows.slice(0, -1).map((row, at) => [row, laid.rows[at + 1]])) {
      miss(`${above.name}'s row over ${under.name}'s, not over it, at ${width}, got ${said}`, above.bottom <= under.top + 0.5);
    }
    for (const [name, wide] of [['properties box', laid.linked], ['headline', laid.title], ['picture', laid.picture]]) {
      miss(`the ${name} as wide as the drawer less its padding (${Math.round(laid.room)}) at ${width}, got ${wide}`, wide !== null && Math.abs(wide - laid.room) <= 1);
    }
    miss(`no word of the row or the headline broken over lines at ${width}, got ${laid.broken.join(', ')}`, laid.broken.length === 0);
    await context.close();
  }
  if (missed.length) throw new Error(`expected ${missed.join('\n  and ')}`);
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log("linkfit: a link's side view as wide as the drawer at 420, 700 and 940 and on a phone at 390, each property of its row on a line of its own as tall as its value, and no word broken");
} catch (err) {
  failed = err;
  for (const [nth, page] of opened.entries()) await page.screenshot({ path: `${out}/linkfit-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  site.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
