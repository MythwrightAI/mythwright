// A page's editing tools on one row whatever its width (`views/toolsfolded.tsx`, `toolsfold.ts`): what does not fit
// is under "…" at the row's end, in the order the tools drop, Comment the last to go.
//
//   DAEMON=../target/debug/factory node scripts/toolsfolded.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Palette), which takes comments. Written in place at
// 1680 wide, every tool is on the row and nothing under "…". At 1280 with the page's drawer open (the page about
// 585px across), and at 1060 with it open, where some tools are under "…" (and at 1280 again, as many as before), the row is one row by its buttons' boxes (their middles on one line), inside the head, nothing over
// anything else and nothing sideways; what is on it is the row's first tools in order, with Comment at its end, and
// every tool not on it is in "…"'s menu, so that each can still be reached. At a phone's width the same, some tools
// under "…", its menu inside the window, and taken by the keys as the side panel's menus are: Enter on "…" gives the
// keyboard its first line, End its last (Block of code, the first to drop), Escape puts it away with the keyboard back
// on "…", and Enter on Block of code makes the paragraph one. At each width the line under the tools is theirs alone
// (by boxes, the row's bottom border): from 4 to 10px before the first tool showing to as far past the last (Comment
// or "…"), at the head's foot, the head drawing none of its own; hidden till writing starts, the head as tall and
// where it was (`toolsfolded-line-*-<scheme>.png`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `toolsfolded-${process.pid}`;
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

const PALETTE = ['The first paragraph is written in place.', '', 'The second paragraph becomes a block of code.', '', 'The third paragraph stays as it is.', ''].join('\n');
/** The kinds of line, under "…" one by one where the kind of line's menu is off the row. */
const KINDS = ['Text', 'Heading 1', 'Heading 2', 'Heading 3'];

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Palette', '--body', PALETTE, '--json');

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.addInitScript(LINE_OF);
    await page.goto(`${url}/topic/Palette`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.topic-post .ProseMirror p', { hasText: 'third paragraph' }).waitFor();
    return page;
  };
  /** The cursor in the article's paragraph that says `words`: the head is written, its tools shown. */
  const writing = async (page, words, touch = false) => {
    const line = page.locator('.topic-post .ProseMirror p', { hasText: words });
    await (touch ? line.tap() : line.click());
    await page.locator('.topic-page-head.is-writing .tools-folded').waitFor();
  };
  /**
   * The row as it stands once it has settled (as many dropped two frames running, and nothing past its end): its box,
   * how far its things go past it, and each of its things by its box, in order.
   */
  const rowOf = async (page) => {
    await page
      .waitForFunction(
        () => {
          const row = document.querySelector('.topic-page-head .tools-folded');
          if (!row) return false;
          const now = `${row.dataset.dropped},${row.clientWidth}`;
          const was = window.rowWas;
          window.rowWas = now;
          return now === was && row.scrollWidth <= row.clientWidth + 0.5;
        },
        null,
        { timeout: 10000, polling: 'raf' },
      )
      .catch(async () => {
        const row = await page.evaluate(() => {
          const one = document.querySelector('.topic-page-head .tools-folded');
          return one && { dropped: one.dataset.dropped, scroll: one.scrollWidth, client: one.clientWidth };
        });
        throw new Error(`expected the tools' row to settle with nothing past its end, got ${JSON.stringify(row)}`);
      });
    return page.evaluate(() => {
      const row = document.querySelector('.topic-page-head .tools-folded');
      const box = row.getBoundingClientRect();
      const things = [...row.querySelectorAll(':scope > .format > button, :scope > .format > .format-lines > button, :scope > button')].map((one) => {
        const at = one.getBoundingClientRect();
        return { name: one.classList.contains('topic-comment-tool') ? 'Comment' : one.getAttribute('aria-label'), top: at.top, bottom: at.bottom, left: at.left, right: at.right, height: at.height };
      });
      return {
        left: box.left,
        right: box.right,
        height: row.closest('.topic-editing-tools').getBoundingClientRect().height,
        over: row.scrollWidth - row.clientWidth,
        dropped: Number(row.dataset.dropped),
        page: row.closest('.topic-page').getBoundingClientRect().width,
        things,
        line: window.lineOf(),
      };
    });
  };
  /**
   * The line under the tools, by boxes, as the page has it (`window.lineOf`): the row's own bottom border
   * (`topicpage.css`), where it ends either side, its bottom, how thick and whether it is drawn; the head's, which is
   * never drawn; and the head's box.
   */
  const LINE_OF = () => {
    window.lineOf = () => {
      const row = document.querySelector('.topic-page-head .tools-folded');
      const head = row.closest('.topic-page-head');
      const box = row.getBoundingClientRect();
      const style = getComputedStyle(row);
      const headStyle = getComputedStyle(head);
      const headBox = head.getBoundingClientRect();
      const clear = (colour) => colour === 'transparent' || /^rgba\(.*,\s*0\)$/.test(colour);
      return {
        left: box.left,
        right: box.right,
        bottom: box.bottom,
        thick: parseFloat(style.borderBottomWidth),
        drawn: !clear(style.borderBottomColor) && style.visibility === 'visible',
        headDrawn: !clear(headStyle.borderBottomColor) && parseFloat(headStyle.borderBottomWidth) > 0,
        headTop: headBox.top,
        headBottom: headBox.bottom,
        headHeight: headBox.height,
      };
    };
  };
  const measured = [];
  /** Holds the line to the tools that show: from a few pixels before the first to a few past the last (Comment or "…"), at the head's foot, and none of the head's own beyond. */
  const lined = (row, what) => {
    const { line, things } = row;
    const said = JSON.stringify({ line, first: things[0], last: things.at(-1) });
    expect(`the line under the tools drawn, one pixel, at the head's foot ${what}, got ${said}`, line.drawn && line.thick === 1 && Math.abs(line.bottom - line.headBottom) <= 0.5);
    expect(`no line of the head's own beyond the tools' ${what}, got ${said}`, !line.headDrawn);
    const before = things[0].left - line.left;
    const after = line.right - things.at(-1).right;
    expect(`the line beginning a few pixels before the first tool ${what}, got ${before}px: ${said}`, before >= 4 && before <= 10);
    expect(`the line ending a few pixels past the last tool (${things.at(-1).name}) ${what}, got ${after}px: ${said}`, after >= 4 && after <= 10);
    const one = { what, before: Math.round(before * 10) / 10, after: Math.round(after * 10) / 10, width: Math.round(line.right - line.left), last: things.at(-1).name, dropped: row.dropped };
    measured.push(one);
    return one;
  };
  /** A picture of the head alone, with a little of what is over and under it. */
  const headShot = async (page, name) => {
    const box = await page.locator('.topic-page-head').evaluate((one) => one.getBoundingClientRect().toJSON());
    const top = Math.max(0, box.top - 40);
    await page.screenshot({ path: `${out}/toolsfolded-line-${name}-${scheme}.png`, clip: { x: 0, y: top, width: page.viewportSize().width, height: box.bottom + 60 - top } });
  };
  /** Holds the row to one row: its things side by side on one line inside it, the row no taller than one of them. */
  const oneRow = (row, what) => {
    const said = JSON.stringify(row);
    expect(`tools on the row ${what}, got ${said}`, row.things.length > 0);
    const [first] = row.things;
    const tallest = Math.max(...row.things.map((one) => one.height));
    const middle = (one) => (one.top + one.bottom) / 2;
    expect(`the row one row ${what}: every tool's middle at the first's, got ${said}`, row.things.every((one) => Math.abs(middle(one) - middle(first)) <= 1));
    expect(`the row one row ${what}: the tools side by side, got ${said}`, row.things.every((one, nth) => nth === 0 || one.left >= row.things[nth - 1].right - 0.5));
    expect(`every tool inside the row ${what}, got ${said}`, row.things.every((one) => one.left >= row.left - 0.5 && one.right <= row.right + 0.5) && row.over <= 0.5);
    expect(`the tools' line no taller than one tool ${what}, got ${row.height} for ${tallest}`, row.height <= tallest + 8);
  };
  /** What "…" offers, by its menu's lines, opened by a press and put away by Escape. */
  const menuOf = async (page, touch = false) => {
    const more = page.locator('.topic-page-head .tools-more');
    await (touch ? more.tap() : more.click());
    const menu = page.locator('.tools-more-menu[role="menu"]');
    await menu.waitFor();
    const lines = await menu.locator('[role="menuitem"]').evaluateAll((all) => all.map((one) => ({ tool: one.dataset.tool, name: one.querySelector('.grow').textContent })));
    const box = await menu.evaluate((one) => one.getBoundingClientRect().toJSON());
    const width = await page.evaluate(() => window.innerWidth);
    expect(`the menu inside the window across, got ${JSON.stringify(box)} of ${width}`, box.left >= 0 && box.right <= width + 0.5);
    return { lines, box };
  };
  /** Every tool there is, `all`, reached by the row or by "…": none missing, none twice, and the row's in the row's own order. */
  const reached = (row, lines, all, what) => {
    const onRow = row.things.map((one) => one.name);
    const names = lines.map((one) => one.name);
    const kinds = KINDS.every((one) => names.includes(one));
    const offered = [...names.filter((one) => !KINDS.includes(one)), ...(kinds ? ['Kind of line'] : [])];
    const both = [...onRow, ...offered];
    const said = JSON.stringify({ onRow, offered: names });
    expect(`every tool reached ${what}, by the row or by "…", got ${said} of ${JSON.stringify(all)}`, all.every((one) => both.filter((each) => each === one).length === 1) && both.length === all.length);
    // What is on the row is its first tools in order (the last dropping first), Comment at its end while it is there.
    const tools = onRow.filter((one) => one !== 'Comment');
    expect(`the row's first tools on it in order ${what}, got ${said}`, JSON.stringify(tools) === JSON.stringify(all.filter((one) => one !== 'Comment').slice(0, tools.length)));
    expect(`Comment the last to drop ${what}, got ${said}`, onRow.includes('Comment') || tools.length === 0);
    expect(`"…"'s lines in the row's own order ${what}, got ${said}`, JSON.stringify(offered.filter((one) => one !== 'Kind of line' && one !== 'Comment')) === JSON.stringify(all.filter((one) => offered.includes(one) && one !== 'Kind of line' && one !== 'Comment')));
  };
  const laid = async (page, what) => {
    const wrong = await pageCrowded(page, '.topic-page-head');
    expect(`nothing of the head over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => [document.documentElement, document.querySelector('.topic-page')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };

  // ── Wide: every tool on the row ────────────────────────────────────────
  const desk = await signedIn({ viewport: { width: 1680, height: 900 } });
  // Nothing moves as writing starts: the head as tall and where it was, the line hidden with the tools till then.
  await desk.locator('.topic-page-head .tools-folded').waitFor({ state: 'attached' });
  const resting = await desk.evaluate(() => window.lineOf());
  expect(`no line while nothing is written, got ${JSON.stringify(resting)}`, !resting.drawn && !resting.headDrawn);
  await writing(desk, 'first paragraph');
  const wide = await rowOf(desk);
  oneRow(wide, 'at 1680');
  expect(`the head as tall and where it was as writing starts, got ${JSON.stringify({ resting, writing: wide.line })}`, Math.abs(resting.headHeight - wide.line.headHeight) <= 0.5 && Math.abs(resting.headTop - wide.line.headTop) <= 0.5);
  lined(wide, 'at 1680');
  await headShot(desk, 'wide');
  expect(`nothing dropped at 1680, got ${JSON.stringify(wide)}`, wide.dropped === 0 && (await desk.locator('.topic-page-head .tools-more').count()) === 0);
  const all = wide.things.map((one) => one.name);
  expect(`Comment the row's last tool, got ${all}`, all.at(-1) === 'Comment' && all.includes('Kind of line') && all.includes('Block of code'));
  await desk.screenshot({ path: `${out}/toolsfolded-1-wide-${scheme}.png` });

  // ── 1280 with the drawer open: the page about 585px across ─────────────
  await desk.setViewportSize({ width: 1280, height: 860 });
  await desk.locator('.topic-top .topic-drawer-open').click();
  await drawerAtRest(desk).waitFor();
  await writing(desk, 'second paragraph');
  const narrow = await rowOf(desk);
  expect(`the page narrowed by the drawer to about 585px, got ${narrow.page}`, narrow.page >= 540 && narrow.page <= 640);
  oneRow(narrow, 'beside the drawer');
  lined(narrow, 'beside the drawer');
  await headShot(desk, 'beside');
  const besideMore = narrow.things.at(-1).name === 'More tools';
  expect(`"…" there just when something dropped, got ${JSON.stringify(narrow)}`, besideMore === narrow.dropped > 0);
  if (besideMore) narrow.things.pop();
  await laid(desk, 'beside the drawer');
  const beside = besideMore ? await menuOf(desk) : { lines: [] };
  reached(narrow, beside.lines, all, 'beside the drawer');
  await desk.screenshot({ path: `${out}/toolsfolded-2-beside-${scheme}.png` });
  if (besideMore) {
    await desk.keyboard.press('Escape');
    await desk.locator('.tools-more-menu').waitFor({ state: 'detached' });
  }

  // ── Narrower, the drawer still open over the page: some tools under "…", the line ending past it ──
  // The document keeps the keyboard: at this width the drawer lies over the page's right, the head's tools left beside it.
  await desk.setViewportSize({ width: 1060, height: 860 });
  await desk.locator('.topic-page-head.is-writing .tools-more').waitFor();
  const folded = await rowOf(desk);
  oneRow(folded, 'at 1060 with the drawer over the page');
  expect(`some tools under "…" at 1060 with the drawer over the page, got ${JSON.stringify(folded)}`, folded.dropped > 0 && folded.things.at(-1).name === 'More tools');
  lined(folded, 'at 1060 with the drawer over the page');
  await laid(desk, 'at 1060 with the drawer over the page');
  await headShot(desk, 'folded');
  // Wider again, every tool tried again: as many on the row as at 1280.
  // The drawer comes back beside the page as it widens: the row is held to once it has, by what it shows.
  await desk.setViewportSize({ width: 1280, height: 860 });
  await drawerAtRest(desk).waitFor();
  await desk
    .waitForFunction((was) => Number(document.querySelector('.topic-page-head .tools-folded')?.dataset.dropped) === was, narrow.dropped, { timeout: 10000 })
    .catch(async () => {
      const dropped = await desk.evaluate(() => document.querySelector('.topic-page-head .tools-folded')?.dataset.dropped);
      throw new Error(`expected as many tools dropped at 1280 again as before (${narrow.dropped}), got ${dropped}`);
    });
  const again = await rowOf(desk);
  lined(again, 'at 1280 again');

  // ── A phone's width: one row, every tool reached ───────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await writing(phone, 'third paragraph', true);
  const small = await rowOf(phone);
  oneRow(small, 'on a phone');
  lined(small, 'on a phone');
  await headShot(phone, 'phone');
  expect(`some tools under "…" on a phone, got ${JSON.stringify(small)}`, small.dropped > 0 && small.things.at(-1).name === 'More tools');
  small.things.pop();
  await laid(phone, 'on a phone');
  const offered = await menuOf(phone, true);
  reached(small, offered.lines, all, 'on a phone');
  await phone.screenshot({ path: `${out}/toolsfolded-3-phone-${scheme}.png` });
  await phone.locator('.tools-more').tap();
  const menu = phone.locator('.tools-more-menu[role="menu"]');
  await menu.waitFor({ state: 'detached' });

  // By the keys, as the side panel's menus: Enter on "…" gives the menu the keyboard, End its last line, Escape puts
  // it away with the keyboard back on "…", and Enter on a line takes it.
  await writing(phone, 'second paragraph', true);
  const more = phone.locator('.topic-page-head .tools-more');
  await more.focus();
  await phone.keyboard.press('Enter');
  await menu.waitFor();
  await phone.waitForFunction(() => document.activeElement === document.querySelector('.tools-more-menu [role="menuitem"]'), null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the keyboard on "…"\'s first line once Enter opens it');
  });
  await phone.keyboard.press('End');
  expect('End on the last line, Block of code (the first to drop)', (await phone.evaluate(() => document.activeElement?.dataset.tool)) === 'block');
  await phone.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  expect('Escape puts it away with the keyboard back on "…"', await phone.evaluate(() => document.activeElement?.classList.contains('tools-more')));
  await writing(phone, 'second paragraph', true);
  await more.focus();
  await phone.keyboard.press('Enter');
  await menu.waitFor();
  await phone.keyboard.press('End');
  await phone.keyboard.press('Enter');
  await phone.locator('.topic-post .ProseMirror pre', { hasText: 'second paragraph' }).waitFor({ timeout: 10000 }).catch(() => {
    throw new Error('expected Block of code from "…" to make the paragraph a block of code');
  });
  expect('the menu put away once a line is taken', (await menu.count()) === 0);

  console.log(`the line under the tools (px outside the first and last tool): ${JSON.stringify(measured)}`);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/toolsfolded-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
