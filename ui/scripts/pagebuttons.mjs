// A page's buttons stay on the page while a drawer is open beside it (card 1241; the owner, 2026-12-09: "i think id
// like to see these right hand action buttons (Settings, pin, etc) just get resized with the page its on rather than
// duplicated onto the sideview like that"). Ada has a page, Handbook; a library, Days, with Opening hours and Price
// list; and a day's note in it that bookmarks a page of a site on the machine's own loopback. At 1280, 900 and 390
// across, each kind of drawer is opened beside its page:
//
// - Handbook's Details, Comments and History, by its gear and its tabs;
// - Price list peeked at beside the library (not at 390, where its line opens the page itself);
// - the bookmark opened beside the note (a link's side view).
//
// Each time, by element boxes: the page's own row (its Aa and its gear among it) is in the page, inside the page's
// column, its gear at the page's right edge; where the drawer is beside the page (1280, 900), none of the row is
// under the drawer and each button is pressed where it is drawn; nothing of the page's row is in the drawer's head,
// which holds the », what the drawer shows offers (a peeked page's own row, a link's Open in browser) and nothing
// else; and the page's gear is drawn once. On a phone the drawer has the screen and the page's row stays in the page
// under it. Pictures are `pagebuttons-<width>-<kind>.png`.
//
//   DAEMON=../target/debug/factory node scripts/pagebuttons.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { DRAWER_AT_REST } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `pagebuttons-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

/** The note, written as a day's note is: by a blueprint through the runner's file action, its bookmarks fetched as it is. */
const DAILY = `
var meta = { name: "daily", takes: [{ name: "note", kind: "text" }], does: ["fs.write"], ends: ["written"] };
function next(view) {
  if ((view.done || []).length) return { end: "written" };
  return { do: [{ key: "note", do: "fs.write", with: { path: "docs/days/sunday.md", content: view.about.note } }] };
}
`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site the note bookmarks: its page lets itself be framed.
const site = createServer((request, answer) => {
  if (request.url !== '/queues') return answer.writeHead(404).end();
  answer
    .writeHead(200, { 'content-type': 'text/html; charset=utf-8' })
    .end('<!doctype html><html><head><title>Queues</title><meta property="og:title" content="Queues"></head><body><article><h1>Queues</h1><p>The first paragraph of queues, long enough to be read as words of an article.</p></article></body></html>');
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const key = JSON.parse((await cli('key', 'pages', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const sent = async (path, body, method = 'POST') => {
    const answer = await asking(path, { method, body: JSON.stringify(body) });
    const said = await answer.json();
    if (!answer.ok) throw new Error(`${method} ${path}: ${JSON.stringify(said)}`);
    return said;
  };
  await sent('/icons/fetching', { on: true }, 'PUT');
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  const listed = JSON.parse((await cli('api', 'GET', '/api/pages')).stdout);
  const handbook = (listed.pages ?? listed).find((one) => (one.title ?? one.data?.title) === 'Handbook')?.id;
  if (!handbook) throw new Error(`expected the page Handbook, got ${JSON.stringify(listed)}`);
  await cli('project', 'create', '--bare', 'Days');
  const docs = join(data, 'projects', 'days', 'docs');
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'hours.md'), '# Opening hours\n\nNine to five, most days.\n');
  await writeFile(join(docs, 'prices.md'), '# Price list\n\nMugs are ten each.\n');
  await cli('apply', 'std/docs', '--project', 'days');
  const daily = await sent('/blueprints', { source: DAILY, file: 'daily.js' });
  const note = ['# Sunday', '', '## Reading', '', `[Queues](${where}/queues)`, '', 'Read: 1 picked.', ''].join('\n');
  const applied = await sent('/apply', { blueprint: `daily@${daily.version}`, project: 'days', params: { note }, wait: true });
  if (applied.finished?.status !== 'ok') throw new Error(`the note was not written: ${JSON.stringify(applied)}`);
  // The bookmark fetched once as the note is written, and kept as one that may be framed: what is waited for.
  for (let tries = 0; ; tries += 1) {
    const kept = await (await asking(`/bookmarks?url=${encodeURIComponent(`${where}/queues`)}`)).json();
    if (kept.kept && kept.framed) break;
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
  // What the boxes miss is gathered, so that every width and drawer is pictured before the check fails.
  const missed = [];
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));

  /** The page at the workbench's right edge, its own row wherever it is drawn, the drawer and its head, as boxes. */
  const laid = (page) =>
    page.evaluate(() => {
      const box = (one) => {
        if (!one) return null;
        const { left, top, right, bottom, width, height } = one.getBoundingClientRect();
        return { left, top, right, bottom, width, height };
      };
      const named = (one) => one.getAttribute('aria-label') || one.textContent.trim();
      const pressed = (one) => {
        const at = one.getBoundingClientRect();
        const under = document.elementFromPoint(at.left + at.width / 2, at.top + at.height / 2);
        return Boolean(under && one.contains(under));
      };
      const drawn = document.querySelector('.main > .drawer');
      const view = [...document.querySelectorAll('.panes .view:not([data-away])')].sort((a, b) => b.getBoundingClientRect().right - a.getBoundingClientRect().right)[0];
      // The page's own row: its top row's buttons (a page's or a document's), or its head's (a library's).
      const row = [...view.querySelectorAll('.page-top:not(.is-headless) .topic-head-acts button, .view-head .head-acts button')].filter((one) => one.getClientRects().length > 0);
      const head = drawn?.querySelector('.drawer-head');
      // The gear that opens a page's own drawer (Details, ...), wherever it is drawn: a peeked page's own says it opens it in a tab.
      const gears = [...document.querySelectorAll('.topic-drawer-open')].filter((one) => !/^Open it in a tab/.test(one.getAttribute('aria-label') ?? ''));
      // The row's last button, its gear: a page's own (Details, ...) or a library's (More for this page).
      const end = row.toSorted((a, b) => b.getBoundingClientRect().right - a.getBoundingClientRect().right)[0];
      return {
        view: box(view),
        drawer: box(drawn),
        head: box(head),
        row: row.map((one) => ({ name: named(one), ...box(one), pressed: pressed(one) })),
        gear: box(end),
        gears: gears.length,
        gearsInDrawer: gears.filter((one) => one.closest('.drawer')).length,
        inHead: head ? [...head.querySelectorAll('button')].filter((one) => one.getClientRects().length > 0).map(named) : [],
        pageRowInHead: head ? [...head.querySelectorAll('.topic-head-acts, .head-acts')].filter((one) => !one.closest('.drawer')?.querySelector('.doc-peek')).length : 0,
        peekGear: head ? named(head.querySelector('.topic-drawer-open') ?? head) : null,
      };
    });

  /** That the page's own row is in the page, at its right edge, clear of the drawer, and nothing of it is in the drawer's head. */
  const holds = async (page, width, kind) => {
    await settled(page);
    await page.mouse.move(2, 2);
    const at = await laid(page);
    await page.screenshot({ path: `${out}/pagebuttons-${width}-${kind}.png` });
    const said = `${kind} at ${width}: ${JSON.stringify(at)}`;
    const beside = width >= 500;
    const miss = (what, ok) => {
      if (!ok) missed.push(`${what}, ${said}`);
    };
    // The page's right edge, or where the drawer begins where it lies over the page (a workbench under 800 px).
    const edge = beside ? Math.min(at.view.right, at.drawer.left) : at.view.right;
    miss("the page's row in the page", at.row.length > 0 && at.gear !== null);
    for (const one of at.row) miss(`${one.name} inside the page's column`, one.left >= at.view.left - 0.5 && one.right <= edge + 0.5);
    miss("the page's gear at the page's right edge", at.gear && edge - at.gear.right <= 48);
    if (beside) for (const one of at.row) miss(`${one.name} clear of the drawer and pressed where it is drawn`, one.right <= at.drawer.left + 0.5 && one.pressed);
    miss("nothing of the page's row in the drawer's head", at.pageRowInHead === 0);
    // Never twice: a page's gear (Details, ...) once at most, and never in the drawer.
    miss("the page's gear drawn once, and not in the drawer", at.gears <= 1 && at.gearsInDrawer === 0);
    miss('the » in the drawer\'s head', at.inHead.includes('Close'));
    return at;
  };

  for (const width of [1280, 900, 390]) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    last = page;
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(`${width}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.setViewportSize({ width, height: 860 });
    const close = async () => {
      await page.locator(`${DRAWER_AT_REST} .drawer-head .drawer-fold`).click();
      await page.locator('.main > .drawer').waitFor({ state: 'detached' });
    };

    // ---- a page's own drawer, at each of its tabs ----------------------------------------------------------------
    await page.goto(`${url}/page/${handbook}`);
    await page.locator('.topic-post .ProseMirror').first().waitFor();
    for (const pane of ['details', 'comments', 'history']) {
      await openPane(page, pane);
      await holds(page, width, pane);
    }
    await close();

    // ---- a document peeked at beside its library: its own row in the drawer's head, the library's in the library ------
    if (width >= 500) {
      await page.goto(`${url}/days/docs`);
      await page.locator('.library-line', { hasText: 'Price list' }).locator('.rows-line').click();
      await page.locator(`${DRAWER_AT_REST} .doc-peek .ProseMirror p`, { hasText: 'Mugs are ten each.' }).waitFor();
      const at = await holds(page, width, 'peek');
      if (!/^Open it in a tab/.test(at.peekGear ?? '')) missed.push(`the peeked page's own gear in the drawer's head, peek at ${width}: ${at.peekGear}`);
      await close();
    }

    // ---- a link's side view beside the note ------------------------------------------------------------------------
    await page.goto(`${url}/days/docs/days/sunday.md`);
    await page.locator('.topic-page .ProseMirror p', { hasText: 'Read: 1 picked.' }).waitFor();
    const card = page.locator('.ProseMirror .writer-drawn[data-drawn="bookmark"] .bookmark').first();
    await card.waitFor();
    const title = await card.locator('.bookmark-title').boundingBox();
    await page.mouse.click(title.x + 10, title.y + title.height / 2);
    await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).click();
    await page.locator(`${DRAWER_AT_REST} iframe.beside-frame`).waitFor();
    const at = await holds(page, width, 'link');
    if (!at.inHead.includes('Open in browser')) missed.push(`Open in browser in the drawer's head, link at ${width}: ${JSON.stringify(at.inHead)}`);
    await close();
    await context.close();
  }
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  if (missed.length) throw new Error(`expected ${missed.join(';\nand ')}`);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/pagebuttons-failed.png` }).catch(() => {});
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
console.log(`pagebuttons: a page's own row stays in the page, at its right edge and clear of the drawer, with nothing of it in the drawer's head, for its Details, Comments and History, a document peeked at and a link's side view, at 1280, 900 and 390; pictures in ${out}`);
