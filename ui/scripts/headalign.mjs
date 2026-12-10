// A drawer's head on the line of the page's top row beside it (card 1257; the owner, 2026-12-09, of a link's side view
// beside a page: "can we make sure things like this align?", and then "the settings and pin and other buttons are fine,
// the article title on the right with the collapse button should be up just a bit").
//
//   DAEMON=../target/debug/factory node scripts/headalign.mjs [out-dir]
//
// Ada has a page, Handbook, and a library's document, Opening hours. In a browser (no row of tabs, card 1255) and in a
// page told it is the desktop window (with its row of tabs), at 1280 and at 900 wide: the page's gear is measured with
// its drawer closed; its drawer opened by the gear, and each of its tabs chosen (Details, Comments, History), the gear
// stays on the line it had (within 0.5 px) and the drawer's » and everything else in the drawer's head (its title,
// where a peeked page is, its buttons) is centred on the gear's line, within 1 px. The same with the document peeked at
// in the drawer beside its library, against the library's own head. Pictures are `headalign-<where>-<width>-<what>.png`.
// The environment variables are those of walkthrough.mjs; several may run at once.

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
const own = `headalign-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** What the desktop window says to the page as it loads it, as `windowed.ts` says it for the checks run as the window. */
function asTheWindow() {
  if (globalThis.top !== globalThis) return;
  globalThis.ipc = { postMessage: () => undefined };
  globalThis.desktop = { frame: 'system', awake: 0 };
}

/**
 * The middle line of the page's gear (or, where the page has none, of its head's title), and of each thing
 * drawn in the drawer's head: the », the title, where a peeked page is, and each button.
 */
const lines = (page) =>
  page.evaluate(() => {
    const view = document.querySelector('.panes > .view:not([data-away])');
    const middle = (el) => {
      const r = el.getBoundingClientRect();
      return r.top + r.height / 2;
    };
    // A page's gear; a table's or a library's head has none, and its title is its line.
    const gear = view.querySelector('.page-top .topic-drawer-open') ?? view.querySelector('.view-head h1') ?? null;
    const head = document.querySelector('.main > .drawer .drawer-head');
    const parts = head
      ? [...head.querySelectorAll('.drawer-fold, .panel-top-title, .drawer-where .topic-path, .drawer-out, .panel-top > button, .drawer-band button, .about-mark')]
          .filter((one) => one.getBoundingClientRect().height > 0)
          .map((one) => ({ what: one.getAttribute('aria-label') || one.className.split(' ').slice(-1)[0] || one.tagName, middle: middle(one) }))
      : [];
    // Where a drawer lies over the page and leaves its top row too little room, the page's title takes a line of its own
    // and its buttons go under it (card 1263): the row's top line is then the title's.
    const title = view.querySelector('.page-top .topic-top > .topic-path');
    const over = document.querySelector('.panes[data-over]') !== null;
    return { gear: gear ? middle(gear) : null, top: over && title ? middle(title) : null, fold: head?.querySelector('.drawer-fold') ? middle(head.querySelector('.drawer-fold')) : null, parts };
  });

/** The lines once they have come to rest: the same two frames running, the drawer's slide done. */
const settled = async (page) => {
  let was = null;
  let now = await lines(page);
  for (let tries = 0; tries < 120 && JSON.stringify(was) !== JSON.stringify(now); tries += 1) {
    was = now;
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    now = await lines(page);
  }
  return now;
};

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  const listed = JSON.parse((await cli('api', 'GET', '/api/pages')).stdout);
  const handbook = (listed.pages ?? listed).find((one) => (one.title ?? one.data?.title) === 'Handbook')?.id;
  // A library of its documents, as `docpeek.mjs` makes one.
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'hours.md'), '# Opening hours\n\nNine to five, most days.\n');
  await cli('apply', 'std/docs', '--project', 'shop', '--param', 'fields_kept=beside');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  expect('the page Handbook', handbook);
  // What the lines miss is gathered, so that every width and drawer is pictured before the check fails.
  const missed = [];
  const held = (said, closed, open) => {
    // The title on a line of its own over the buttons, where a drawer lying over the page leaves the row too little room
    // (card 1263): the gear goes under it, and the drawer's head keeps to the row's top line, the title's (card 1257).
    const wrapped = open.top !== null && open.gear - open.top > 8;
    const line = wrapped ? open.top : open.gear;
    if (closed !== null && !wrapped && Math.abs(open.gear - closed) > 0.5) missed.push(`${said}: the page's gear on the line it had, ${closed}, got ${open.gear}`);
    if (closed !== null && wrapped && Math.abs(open.top - closed) > 0.5) missed.push(`${said}: the page's title on the row's line it had, ${closed}, got ${open.top}`);
    if (open.fold === null) return missed.push(`${said}: the drawer's » drawn, got ${JSON.stringify(open)}`);
    for (const part of open.parts) if (Math.abs(part.middle - line) > 1) missed.push(`${said}: ${part.what} in the drawer's head on the ${wrapped ? "title's" : "gear's"} line ${line}, within 1 px, got ${part.middle}`);
  };
  for (const where of ['browser', 'window']) {
    for (const width of [1280, 900]) {
      const context = await browser.newContext({ viewport: { width, height: 860 }, colorScheme: scheme });
      if (where === 'window') await context.addInitScript(asTheWindow);
      const page = await context.newPage();
      last = page;
      const problems = [];
      page.on('pageerror', (err) => problems.push(err.message));
      await page.goto(url);
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
      await page.locator('.rail').waitFor({ state: 'attached' });
      expect(`the page to be ${where === 'window' ? 'the window' : "a browser's"}`, (await page.evaluate(() => window.desktop !== undefined)) === (where === 'window'));

      // ---- a page and its drawer, at each of its tabs
      await page.goto(`${url}/page/${handbook}`);
      const gear = page.locator('.view:not([data-away]) .page-top .topic-drawer-open');
      await gear.waitFor();
      await page.locator('.topic-post .ProseMirror').first().waitFor();
      const closed = (await settled(page)).gear;
      await gear.click();
      await page.locator('aside.drawer').waitFor();
      for (const tab of ['Details', 'Comments', 'History']) {
        const chosen = page.locator('aside.drawer').getByRole('tab', { name: new RegExp(`^${tab}`) });
        if ((await chosen.count()) > 0) await chosen.first().click();
        const open = await settled(page);
        await page.screenshot({ path: `${out}/headalign-${where}-${width}-${tab.toLowerCase()}.png` });
        held(`${tab} of a page's drawer in the ${where} at ${width}`, closed, open);
      }
      await page.keyboard.press('Escape');
      await page.locator('aside.drawer').waitFor({ state: 'detached' });

      // ---- a document peeked at beside its library
      await page.goto(`${url}/shop/docs`);
      const line = page.locator('.library-line', { hasText: 'Opening hours' });
      await line.waitFor();
      const before = (await settled(page)).gear;
      await line.locator('.rows-line').click();
      await page.locator('aside.drawer .doc-peek').waitFor();
      await page.locator('aside.drawer .drawer-head .topic-path-title', { hasText: 'Opening hours' }).waitFor();
      const peeked = await settled(page);
      await page.screenshot({ path: `${out}/headalign-${where}-${width}-peek.png` });
      held(`a document peeked at in the ${where} at ${width}`, before, peeked);
      await page.keyboard.press('Escape');
      expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
      await context.close();
    }
  }
  expect(missed.join('; and '), missed.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/headalign-failed.png` }).catch(() => undefined);
} finally {
  await browser?.close().catch(() => undefined);
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
