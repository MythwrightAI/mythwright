// A link opened beside its page, the row it is over it (card 1137): the drawer scrolls as one, the row's properties
// first and then the page, and the page as tall as the drawer, so that scrolled to it, it reads as it would in a tab. A
// day's note in Lifeos bookmarks an article of the machine's own loopback that is a row of its Articles, a table of a
// dozen properties, as the owner's is. Ada opens it beside the note: Open in browser at its head, the row's properties
// once Properties there is pressed (closed at first, cards 1212 and 1214), and the page framed under them; the drawer
// is taller than it shows; scrolled to its end, the frame is as tall as the drawer and fills it to within a few pixels
// of its head and its foot. Properties pressed again closes them, the frame then under the head at the drawer's height,
// and they stay closed for the next link opened until Properties opens them. At 1280 and at a phone's 390 across.
//
//   DAEMON=../target/debug/factory node scripts/linkpanel.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1137) a link opened beside its note, the row it is over it, scrolling as one: a row of Lifeos's Articles of a
// dozen properties, Open in browser at the drawer's head, the properties once Properties there is pressed (closed at
// first, cards 1212 and 1214) and then the framed page; the drawer taller than it shows; the frame as tall as the
// drawer shows, and scrolled to the end filling it to within a few pixels of its head and its foot; Properties
// pressed again closing them, the frame then up under the head at the same height, and still closed for the next link
// opened, until Properties opens them; the note keeping its own row beside the link at each picture (`pageRowKept`,
// card 1241); at 1280 and 390 across (`linkpanel-*-<width>-<scheme>.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageRowKept } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'linkpanel-data');
const home = join(out, 'linkpanel-home');
const scheme = process.env.SCHEME ?? 'dark';

/** The note, written as LifeOS writes one: by a blueprint through the runner's file action. */
const DAILY = `
var meta = { name: "daily", takes: [{ name: "note", kind: "text" }], does: ["fs.write"], ends: ["written"] };
function next(view) {
  if ((view.done || []).length) return { end: "written" };
  return { do: [{ key: "note", do: "fs.write", with: { path: "docs/days/sunday.md", content: view.about.note } }] };
}
`;
/** The articles read, each with many properties: what the owner's Articles table has, and more. */
const TABLES = blueprint({
  name: 'reading',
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
          rating: { type: 'choice', of: ['1', '2', '3', '4', '5'] },
          notes: { type: 'text' },
          author: { type: 'text' },
          site: { type: 'text' },
          topic: { type: 'choice', of: ['systems', 'graphics', 'markets'] },
          tags: { type: 'list' },
          read: { type: 'flag' },
          published: { type: 'date' },
          minutes: { type: 'number' },
          summary: { type: 'text' },
        },
      },
    },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site: a long article, which lets itself be framed.
const story = (title) =>
  `<!doctype html><html><head><title>${title}</title><meta property="og:title" content="${title}"><meta property="og:site_name" content="Example Journal"></head>` +
  `<body><article><h1>${title}</h1>${Array.from({ length: 40 }, (_, n) => `<p>Paragraph ${n + 1} of ${title.toLowerCase()}, long enough to be read as words of an article, and more of them.</p>`).join('')}</article></body></html>`;
const site = createServer((request, answer) => {
  const title = { '/queues': 'Queues', '/pools': 'Pools' }[request.url];
  if (!title) return answer.writeHead(404).end();
  answer.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end(story(title));
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
const pages = [];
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
  await sent('/icons/fetching', { on: true }, 'PUT');
  await cli('project', 'create', '--bare', 'Lifeos');
  await cli('apply', 'std/docs', '--project', 'lifeos');
  await loaded(cli, home, TABLES);
  await cli('apply', 'reading', '--project', 'lifeos');
  for (const [title, path] of [['Queues and their tails', '/queues'], ['Pools that drain', '/pools']]) {
    await sent('/collections/lifeos/articles/records', { fields: { title, url: `${where}${path}`, author: 'A. Writer', site: 'Example Journal', topic: 'systems', minutes: 12 } });
  }
  const daily = await sent('/blueprints', { source: DAILY, file: 'daily.js' });
  const note = ['# Sunday', '', '## Reading', '', `[Queues](${where}/queues)`, '', `[Pools](${where}/pools)`, '', 'Read: 2 picked.', ''].join('\n');
  const applied = await sent('/apply', { blueprint: `daily@${daily.version}`, project: 'lifeos', params: { note }, wait: true });
  if (applied.finished?.status !== 'ok') throw new Error(`the note was not written: ${JSON.stringify(applied)}`);
  // Each bookmark fetched once as the note is written, and kept as one that may be framed: what is waited for.
  for (let tries = 0; ; tries += 1) {
    const kept = await Promise.all(['/queues', '/pools'].map(async (path) => (await asking(`/bookmarks?url=${encodeURIComponent(where + path)}`)).json()));
    if (kept.every((one) => one.kept && one.framed)) break;
    if (tries > 100) throw new Error(`expected the factory to fetch the note's bookmarks: ${JSON.stringify(kept)}`);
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
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (width) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await page.setViewportSize({ width, height: 860 });
    await page.goto(`${url}/lifeos/docs/days/sunday.md`);
    await page.locator('.topic-page .ProseMirror p', { hasText: 'Read: 2 picked.' }).waitFor();
    await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 2);
    return page;
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
  /** The bookmark `nth` opened beside the note, its page framed in the drawer under the row it is. */
  const beside = async (page, nth) => {
    const card = page.locator('.ProseMirror .writer-drawn[data-drawn="bookmark"] .bookmark').nth(nth);
    const title = await card.locator('.bookmark-title').boundingBox();
    await page.mouse.click(title.x + 10, title.y + title.height / 2);
    await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).click();
    await page.locator('.drawer[data-rest] iframe.beside-frame').waitFor();
    await page.locator('.drawer .drawer-head').getByRole('button', { name: /^Properties · \d+$/ }).waitFor();
    await settled(page);
  };
  /** The drawer's body and the frame, as boxes, and how far the body scrolls. */
  const boxes = (page) =>
    page.evaluate(() => {
      const body = document.querySelector('.drawer .drawer-body');
      const frame = document.querySelector('.drawer iframe.beside-frame');
      const top = parseFloat(getComputedStyle(body).paddingTop);
      return { body: body.getBoundingClientRect().toJSON(), frame: frame.getBoundingClientRect().toJSON(), client: body.clientHeight, scroll: body.scrollHeight, top, at: body.scrollTop };
    });
  const toEnd = (page) => page.evaluate(() => {
    const body = document.querySelector('.drawer .drawer-body');
    body.scrollTop = body.scrollHeight;
  });
  /** That the frame is as tall as the drawer shows, and scrolled to its end fills it, head to foot. */
  const tall = async (page, width, what) => {
    const at = await boxes(page);
    expect(`the frame as tall as the drawer shows, ${what} at ${width} (${JSON.stringify(at)})`, at.frame.height >= at.client - at.top - 2);
    await toEnd(page);
    await page.waitForFunction(() => {
      const body = document.querySelector('.drawer .drawer-body');
      return Math.abs(body.scrollTop + body.clientHeight - body.scrollHeight) <= 1;
    });
    const end = await boxes(page);
    const [head, foot] = [end.frame.top - end.body.top, end.body.bottom - end.frame.bottom];
    expect(`scrolled to its end, the frame filling the drawer to within a few pixels of its head (${Math.round(head)}) and its foot (${Math.round(foot)}), ${what} at ${width}`, head >= -1 && head <= end.top + 2 && foot >= -1 && foot <= 4);
  };
  const shot = async (page, name, width) => {
    // The note keeps its own row beside the link, none of it in the drawer's head (card 1241).
    await pageRowKept(page, `with a link opened beside it (${name}) at ${width}`);
    const box = await page.locator('.drawer').boundingBox();
    await page.screenshot({ path: `${out}/linkpanel-${name}-${width}-${scheme}.png`, clip: { x: Math.max(0, box.x), y: Math.max(0, box.y), width: Math.min(box.width, width - Math.max(0, box.x)), height: box.height } });
  };

  for (const width of [1280, 390]) {
    const ada = await signedIn(width);
    // ---- the row's properties first, then the page, the drawer scrolling as one ------------------------------------
    await beside(ada, 0);
    const drawer = ada.locator('.drawer');
    expect('Open in browser at its head', (await drawer.getByRole('button', { name: 'Open in browser' }).count()) === 1);
    // Closed at first in a browser that has said nothing (card 1212), opened by Properties in the head (card 1214).
    const properties = drawer.locator('.drawer-head').getByRole('button', { name: /^Properties · \d+$/ });
    await properties.click();
    await drawer.locator('.linked-row [data-prop="summary"]').waitFor();
    await shot(ada, '1-row', width);
    const first = await boxes(ada);
    expect(`the drawer taller than it shows, so it scrolls as one (${JSON.stringify(first)})`, first.scroll > first.client + 40 && first.at === 0);
    expect('the row over the page', (await drawer.locator('.linked-row').boundingBox()).y < first.frame.top);
    await tall(ada, width, 'under the row');
    await shot(ada, '2-scrolled', width);
    // ---- folded away: the page under the head, at the drawer's height; folded for the next link too ------------------
    await properties.click();
    await drawer.locator('.linked-row').waitFor({ state: 'detached' });
    await ada.evaluate(() => (document.querySelector('.drawer .drawer-body').scrollTop = 0));
    const fold = await boxes(ada);
    expect(`the frame up under the head once they are folded (${JSON.stringify(fold)})`, fold.frame.top < first.frame.top - 100);
    await tall(ada, width, 'with them folded');
    await shot(ada, '3-folded', width);
    await drawer.locator('.drawer-fold').click();
    await ada.locator('.drawer').waitFor({ state: 'detached' });
    await beside(ada, 1);
    expect('still closed for the next link opened', (await ada.locator('.drawer .linked-row').count()) === 0 && (await properties.getAttribute('aria-expanded')) === 'false');
    await properties.click();
    await ada.locator('.drawer .linked-row [data-prop="summary"]').waitFor();
    await ada.locator('.drawer .drawer-fold').click();
    await ada.context().close();
  }
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('linkpanel: a link beside its note scrolling as one, the row first and then the page as tall as the drawer, Properties in its head opening its properties and closing them, kept closed for the next link, at 1280 and 390');
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/linkpanel-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  site.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
