// The row of tabs across the window's top, and the drawer under it, beside the page, which narrows and keeps its own
// top row (card 1218; the owner, 2026-12-09: "I want the drawer to still pop out and cover that top line", in place of
// card 995's drawer under the page's action row, itself in place of card 971's drawer from the window's top beside a
// row that ended at it; and card 1241: "i think id like to see these right hand action buttons (Settings, pin, etc)
// just get resized with the page its on rather than duplicated onto the sideview like that").
//
//   DAEMON=../target/debug/factory node scripts/tabrow.mjs [out-dir]
//
// The desktop window where the client draws its own buttons (`frame: 'page'`), 1400 × 900. Ada has twelve pages open
// as tabs and one's drawer open. Held by element boxes, in the usual density and in compact and roomy:
//
//   - the row of tabs at the right edge reaches the window's buttons over the drawer, Help and the bell above it;
//   - the drawer runs from just under the row of tabs to the window's foot, with a rule at its left all the way;
//   - the page's action row stays in the page, ending at the page's right edge beside the drawer, each thing in it
//     pressed where it is drawn, and nothing of it in the drawer's head;
//   - the chosen tab joins its page: its ground the page's, and nothing between them;
//   - split in two, the left row over its own column and the right one reaching the window's buttons; narrow, where the
//     drawer lies over the right page, that page's action row ending where the drawer begins;
//   - put away, the row reaches the window's buttons as it did.
//
// Pictures are `tabrow-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (cards 1218, 1241, in place of cards 995 and 971) the desktop window where the client draws its own buttons, twelve
// pages as tabs and a page's drawer open, by element boxes in each density: the row of tabs at the right edge
// reaching the window's buttons over the drawer, New tab alone at its end (no mark, no bell: card 1255) and above it;
// the drawer from just under the row of tabs to the foot with a rule at its left, the page's top row in the page,
// ending at its right edge beside the drawer with nothing of it in the drawer's head, every button of it pressed
// where it is drawn; the chosen tab on its page's ground with nothing between; split in two at 1400, where the right
// group would be left a strip, the drawer over the page under the row, a tab of the right row clear of New tab at its
// end (`cramped.ts`) and the right page's top row ending where the drawer begins, each button pressed where it is
// drawn (`--drawer-over`), and at 1960 the left row over its own column and the right page's top row at that page's
// right edge; put away, the row reaching the window's buttons (`tabrow-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { LOOKS } from '../src/looks.ts';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tabrow-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const PAGES = 12;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const pages = [];
  for (let n = 1; n <= PAGES; n += 1) pages.push(JSON.parse((await cli('page', 'make', `Page with a longer name ${n}`, '--body', `The words of page ${n}.`, '--json')).stdout).id);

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
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 }, colorScheme: scheme });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  // The window where the client draws its own bar and buttons (`titlebar.tsx`).
  await page.addInitScript(() => {
    window.ipc = { postMessage: () => undefined };
    window.desktop = { frame: 'page', awake: 0 };
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes > .tabs .tab').first().waitFor();
  for (const id of pages) {
    await page.goto(`${url}/topic/${encodeURIComponent(id)}`);
    await page.locator('.view .topic-page').first().waitFor();
  }
  const opened = await page.locator('.panes > .tabs .tab').count();
  expect(`the pages open as tabs, got ${opened}`, opened >= PAGES);
  const openDrawer = async () => {
    await page.locator('.view[data-focused="true"] .topic-top .topic-drawer-open').click();
    await page.locator('.main > .drawer[data-rest]').waitFor();
  };

  /** Every box the rules are about, read in one frame. */
  const boxes = () =>
    page.evaluate(() => {
      const box = (one) => {
        if (!one) return null;
        const r = one.getBoundingClientRect();
        return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, middle: (r.top + r.bottom) / 2 };
      };
      const drawer = document.querySelector('.main > .drawer');
      const rows = [...document.querySelectorAll('.panes > .tabs')].map((row) => ({
        group: row.dataset.group,
        row: box(row),
        clips: getComputedStyle(row).overflowX !== 'visible',
        tabs: [...row.querySelectorAll('.tab')].map(box).filter((one) => one.right > one.left),
        // What stays at the row's end as its tabs scroll: New tab alone since the mark and the bell went (card 1255).
        tail: box(row.querySelector('.tabs-new')),
        // The drawings at the row's end, which are read as one line (card 1011): New tab, and nothing of a mark or a bell.
        signs: ['.tabs-new', '.tabs-about', '.bell'].map((at) => ({ at, ...box(row.querySelector(`${at} svg`)) })).filter((one) => one.right > one.left),
        chosen: (() => {
          const tab = row.querySelector('.tab[aria-selected="true"]');
          if (!tab) return null;
          const view = document.querySelector(`.view[data-group="${CSS.escape(row.dataset.group)}"]:not([data-away])`);
          return { ground: getComputedStyle(tab).backgroundColor, page: view ? getComputedStyle(view).backgroundColor : null, bottom: box(tab).bottom, viewTop: box(view)?.top ?? null, shadow: getComputedStyle(tab).boxShadow, rule: getComputedStyle(tab).borderBottomWidth };
        })(),
        view: box(document.querySelector(`.view[data-group="${CSS.escape(row.dataset.group)}"]:not([data-away])`)),
      }));
      const head = drawer?.querySelector('.drawer-head');
      // The action row of the page beside the drawer (a page's top row), and whether each thing in it is what is pressed
      // where it is drawn.
      const edge = [...document.querySelectorAll('.view:not([data-away])')].reduce((one, other) => (!one || other.getBoundingClientRect().right > one.getBoundingClientRect().right ? other : one), null);
      // Its action row stays in it while its own drawer is open (card 1241): nothing of it in the drawer's head.
      const banded = document.querySelector('.main > .drawer .drawer-band');
      const acts = edge?.querySelector('.page-top .topic-head-acts');
      const pressed = acts ? [...acts.querySelectorAll('button')].filter((one) => one.getClientRects().length > 0).map((one) => {
        const r = one.getBoundingClientRect();
        return { said: one.getAttribute('aria-label') ?? one.textContent.trim(), there: one.contains(document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2)) };
      }) : [];
      return {
        acts: box(acts),
        banded: Boolean(banded?.childElementCount),
        edge: box(edge),
        actsEnd: (() => {
          const all = acts ? [...acts.querySelectorAll('button')].filter((one) => one.getClientRects().length > 0) : [];
          return all.length ? Math.max(...all.map((one) => one.getBoundingClientRect().right)) : null;
        })(),
        pressed,
        width: window.innerWidth,
        height: window.innerHeight,
        drawer: box(drawer),
        rule: drawer ? getComputedStyle(drawer).borderLeftWidth : null,
        head: box(head),
        title: box(head?.querySelector('.panel-top-title') ?? head?.querySelector('.panel-top-away')),
        away: box(head?.querySelector('.panel-top-away')),
        buttons: box(document.querySelector('.window-controls')),
        rows,
      };
    });

  /** Whether a row reaches the window's buttons (or its edge, where the client draws none), Help and the bell at its end. */
  const reaches = (at, row) => (at.buttons ? Math.abs(row.right - at.buttons.left) <= 42 && row.right <= at.buttons.left + 0.5 : Math.abs(row.right - at.width) <= 0.5);
  const held = (what, at) => {
    const said = JSON.stringify(at);
    const { drawer } = at;
    expect(`${what}: the page's action row beside the drawer, got ${said}`, Boolean(at.acts) && at.pressed.length > 0);
    const tabsEnd = Math.max(...at.rows.map((one) => one.row.bottom));
    expect(`${what}: the drawer from just under the row of tabs to the window's foot, got ${said}`, Math.abs(drawer.top - tabsEnd) <= 1 && Math.abs(drawer.bottom - at.height) <= 0.5);
    expect(`${what}: a rule at the drawer's left, got ${at.rule}`, parseFloat(at.rule) >= 1);
    // The row in the page, ending at the page's right edge as the page narrows beside the drawer (card 1241).
    expect(`${what}: the page's action row in the page, nothing of it in the drawer's head, got ${said}`, !at.banded && at.acts.left >= at.edge.left - 0.5 && at.acts.right <= drawer.left + 0.5);
    expect(`${what}: the page's action row ending at the page's right edge, got ${said}`, at.actsEnd !== null && at.edge.right - at.actsEnd <= 24 && at.actsEnd <= drawer.left + 0.5);
    const hidden = at.pressed.filter((one) => !one.there).map((one) => one.said);
    expect(`${what}: every thing of the action row pressed where it is drawn, nothing of the drawer over it, got ${hidden.join(', ')} under something`, hidden.length === 0);
    const right = at.rows.reduce((one, other) => (other.row.right > one.row.right ? other : one));
    for (const one of at.rows) {
      if (one === right) {
        expect(`${what}: the row of ${one.group} reaching the window's buttons, over the drawer, got ${JSON.stringify(one.row)} and ${JSON.stringify(at.buttons)}`, reaches(at, one.row) && one.row.bottom <= drawer.top + 0.5);
        if (one.tail) expect(`${what}: New tab above the drawer, got ${JSON.stringify(one.tail)}`, one.tail.bottom <= drawer.top + 0.5);
        expect(`${what}: New tab alone at the row's end, no mark and no bell, got ${JSON.stringify(one.signs)}`, one.signs.every((sign) => sign.at === '.tabs-new'));
      } else expect(`${what}: the row of ${one.group} over its own column, got ${JSON.stringify(one.row)} and the page ${JSON.stringify(one.view)}`, one.view && one.row.right <= one.view.right + 0.5 && one.row.left >= one.view.left - 0.5);
      const chosen = one.chosen;
      if (chosen) {
        expect(`${what}: the chosen tab of ${one.group} on its page's ground, got ${JSON.stringify(chosen)}`, chosen.ground === chosen.page);
        expect(`${what}: nothing between the chosen tab of ${one.group} and its page, got ${JSON.stringify(chosen)}`, Math.abs(chosen.bottom - chosen.viewTop) <= 1 && parseFloat(chosen.rule) === 0);
      }
    }
  };

  // ── One group, the drawer open, in each density the client offers ──
  await openDrawer();
  const densities = LOOKS.find((one) => one.setting === 'density').words;
  for (const density of densities) {
    await page.evaluate((value) => (value === null ? document.documentElement.style.removeProperty('--density') : document.documentElement.style.setProperty('--density', value)), density.value);
    await page.waitForTimeout(100);
    held(`${density.word} density`, await boxes());
  }
  await page.evaluate(() => document.documentElement.style.removeProperty('--density'));
  await page.screenshot({ path: `${out}/tabrow-1-drawer-${scheme}.png` });

  // ── Split in two: narrow, the drawer over the page under the row; wide, the left row over its own column, the right page's action row in the drawer's head ──
  // The tab showing put beside the others by its keys (Alt, Shift and S), the drawer put away for it.
  await page.locator('.main > .drawer .drawer-fold').click();
  await page.locator('.main > .drawer').waitFor({ state: 'detached' });
  await page.keyboard.press('Alt+Shift+S');
  await page.waitForFunction(() => document.querySelectorAll('.panes > .tabs').length === 2);
  if ((await page.locator('.main > .drawer').count()) === 0) await openDrawer();
  await page.locator('.main > .drawer[data-rest]').waitFor();
  // At this width the right group would be left a strip beside the drawer: the drawer lies over the page under the
  // row instead (`cramped.ts`), as where the whole workbench is too narrow for both, and the row reaches the window's
  // buttons with a tab of it clear of New tab at its end.
  const cramped = await boxes();
  const said = JSON.stringify(cramped);
  const rightmost = cramped.rows.reduce((one, other) => (other.row.right > one.row.right ? other : one));
  expect(`a narrow split: the drawer under the row, got ${said}`, Math.abs(cramped.drawer.top - rightmost.row.bottom) <= 1);
  expect(`a narrow split: the right row reaching the window's buttons, got ${said}`, cramped.buttons ? Math.abs(rightmost.row.right - cramped.buttons.left) <= 42 && rightmost.row.right <= cramped.buttons.left + 0.5 : Math.abs(rightmost.row.right - cramped.width) <= 0.5);
  const tabs = rightmost.tabs.filter((tab) => tab.left < rightmost.row.right - 0.5);
  expect(`a narrow split: a tab of the right row clear of New tab at its end, got ${said}`, tabs.some((tab) => tab.right <= rightmost.tail.left + 0.5 && tab.left >= rightmost.row.left - 0.5));
  // The drawer over the right page: that page's action row ends where the drawer begins, in sight (card 1241).
  const hiddenNarrow = cramped.pressed.filter((one) => !one.there).map((one) => one.said);
  expect(`a narrow split: the right page's action row ending where the drawer begins, each thing in it pressed where it is drawn, got ${said}`, !cramped.banded && cramped.actsEnd !== null && cramped.actsEnd <= cramped.drawer.left + 0.5 && cramped.drawer.left - cramped.actsEnd <= 40 && cramped.pressed.length > 0 && hiddenNarrow.length === 0);
  await page.screenshot({ path: `${out}/tabrow-2-split-narrow-${scheme}.png` });
  // Wide enough for both: the left row over its own column, the right one reaching the window's buttons, and the right
  // page's action row in that page, at its right edge.
  await page.setViewportSize({ width: 1960, height: 900 });
  await page.waitForFunction(() => !document.querySelector('.panes[data-cramped]') && !document.querySelector('.panes[data-over]'));
  const split = await boxes();
  held('split in two', split);
  await page.screenshot({ path: `${out}/tabrow-2-split-${scheme}.png` });
  await page.setViewportSize({ width: 1400, height: 900 });

  // ── Put away: the row reaches the window's buttons again ──
  await page.locator('.main > .drawer .drawer-fold').click();
  await page.locator('.main > .drawer').waitFor({ state: 'detached' });
  const away = await boxes();
  const right = away.rows.reduce((one, other) => (other.row.right > one.row.right ? other : one));
  expect(`the drawer put away, the right row reaching the window's buttons, got ${JSON.stringify(right.row)} and ${JSON.stringify(away.buttons)}`, reaches(away, right.row));
  await page.screenshot({ path: `${out}/tabrow-3-away-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`the row of tabs across the top, the drawer under it beside the page, the page's action row in the page at its right edge, the chosen tab on its page's ground, split and in each density; pictures are in ${out}`);
